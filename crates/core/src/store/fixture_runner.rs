//! Explicit, isolated verification of exact project-authored greeting fixtures.
//! No v1 job transitions, worker, host mounts, arbitrary images or source execution.
use super::{
    JobStore,
    assembly::{LOCK as SINGLE_LOCK, RUST as SINGLE_RUST, cargo_manifest},
    bundle_assembly::{CARGO, EXPECTED, GREETINGS, LOCK, MAIN},
    bundle_package_status, directory, read_file, write_new,
};
use crate::project::{invalid, sha256};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

mod differential;

const IMAGE: &str = "sha256:7fa728f3678acf5980d5db70960cf8491aff9411976789086676bdf0c19db39e";
const OUTPUT_CAP: usize = 8192;
const QUALIFICATION: &str = "Exact locked Rust fixture built and matched fixed stdout in local network-none Docker isolation. No v1 verification/export, original Python execution, general parity, signature or release claim.";
const FILES: [(&str, &[u8]); 4] = [
    ("Cargo.toml", CARGO),
    ("Cargo.lock", LOCK),
    ("src/main.rs", MAIN),
    ("src/greetings.rs", GREETINGS),
];
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FixturePlan {
    version: String,
    bundle_id: String,
    package_manifest_sha256: String,
    candidate_receipt_sha256: String,
    cargo_lock_sha256: String,
    rust_main_sha256: String,
    rust_greetings_sha256: String,
    expected_stdout_sha256: String,
    image_id: String,
    protocol: String,
    qualification: String,
}
#[derive(Serialize)]
pub struct FixturePlanReport {
    plan_sha256: String,
    plan: FixturePlan,
}
fn plan_digest(plan: &FixturePlan) -> io::Result<String> {
    Ok(sha256(&serde_json::to_vec_pretty(plan).map_err(invalid)?))
}
pub fn fixture_plan(workspace: &Path, id: &str) -> io::Result<FixturePlanReport> {
    let package = bundle_package_status(workspace, id)?;
    let plan=FixturePlan{version:"2".into(),bundle_id:id.into(),package_manifest_sha256:package.manifest_sha256().into(),
    candidate_receipt_sha256:package.candidate_receipt_sha256().into(),cargo_lock_sha256:sha256(LOCK),
    rust_main_sha256:sha256(MAIN),rust_greetings_sha256:sha256(GREETINGS),expected_stdout_sha256:sha256(EXPECTED),
    image_id:IMAGE.into(),protocol:"docker-local-locked-fixture-v2".into(),qualification:"Exact project-authored zero-dependency Rust fixture only; isolated Linux build and fixed expected stdout; no v1 Verify/Export, general adapter, source execution, or release approval.".into()};
    Ok(FixturePlanReport {
        plan_sha256: plan_digest(&plan)?,
        plan,
    })
}
fn json<T: Serialize>(value: &T) -> io::Result<Vec<u8>> {
    serde_json::to_vec_pretty(value).map_err(invalid)
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn docker_command(config: &Path) -> io::Result<Command> {
    // Resolve only the known local installation and local daemon; no configured remote context or PATH search.
    #[cfg(windows)]
    let (path, host) = (
        r"C:\Program Files\Docker\Docker\resources\bin\docker.exe",
        "npipe:////./pipe/dockerDesktopLinuxEngine",
    );
    #[cfg(target_os = "linux")]
    let (path, host) = ("/usr/bin/docker", "unix:///var/run/docker.sock");
    #[cfg(not(any(windows, target_os = "linux")))]
    let (path, host) = ("", "");
    if path.is_empty() || !Path::new(path).is_file() {
        return Err(invalid("known local Docker executable is unavailable"));
    }
    let mut cmd = Command::new(path);
    directory(config)?;
    if fs::read_dir(config)?.next().is_some() {
        return Err(invalid("Fixture Docker configuration must remain empty"));
    }
    cmd.arg("--config").arg(config).arg("--host").arg(host);
    for key in [
        "DOCKER_HOST",
        "DOCKER_CONTEXT",
        "DOCKER_TLS_VERIFY",
        "DOCKER_CERT_PATH",
        "DOCKER_CONFIG",
    ] {
        cmd.env_remove(key);
    }
    Ok(cmd)
}
#[derive(Debug)]
struct Capture {
    code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    truncated: bool,
    timed_out: bool,
}
impl Capture {
    fn ok(&self) -> bool {
        self.code == Some(0) && !self.truncated && !self.timed_out
    }
}
fn drain(mut pipe: impl Read, limit: usize) -> io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    let mut buf = [0; 1024];
    let mut overflow = false;
    loop {
        let n = pipe.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let count = n.min(limit.saturating_sub(bytes.len()));
        bytes.extend_from_slice(&buf[..count]);
        overflow |= count < n;
    }
    Ok((bytes, overflow))
}
fn docker(config: &Path, args: &[&str], data: &[u8], timeout: u64) -> io::Result<Capture> {
    docker_capture(config, args, data, timeout, OUTPUT_CAP)
}
fn docker_capture(
    config: &Path,
    args: &[&str],
    data: &[u8],
    timeout: u64,
    stdout_limit: usize,
) -> io::Result<Capture> {
    let mut child = docker_command(config)?
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| invalid("Docker stdin unavailable"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| invalid("Docker stdout unavailable"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| invalid("Docker stderr unavailable"))?;
    let data = data.to_vec();
    let write = thread::spawn(move || stdin.write_all(&data));
    let out = thread::spawn(move || drain(stdout, stdout_limit));
    let err = thread::spawn(move || drain(stderr, OUTPUT_CAP));
    let deadline = Instant::now() + Duration::from_secs(timeout);
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            timed_out = true;
            if child.kill().is_err() && child.try_wait()?.is_none() {
                return Err(invalid("Docker client termination uncertain"));
            }
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(25));
    };
    let pipe_deadline = Instant::now() + Duration::from_secs(2);
    while !write.is_finished() || !out.is_finished() || !err.is_finished() {
        if Instant::now() >= pipe_deadline {
            return Err(invalid("Docker client stream closure unproven"));
        }
        thread::sleep(Duration::from_millis(25));
    }
    let input = write
        .join()
        .map_err(|_| invalid("Docker input thread failed"))?;
    let (stdout, out_truncated) = out
        .join()
        .map_err(|_| invalid("Docker output thread failed"))??;
    let (stderr, err_truncated) = err
        .join()
        .map_err(|_| invalid("Docker error thread failed"))??;
    if status.success() && !timed_out {
        input?;
    }
    Ok(Capture {
        code: status.code(),
        stdout,
        stderr,
        truncated: out_truncated || err_truncated,
        timed_out,
    })
}
fn input_script(files: &[(&str, &[u8])]) -> String {
    let mut s = "set -eu\nmkdir -p /tmp/fixture/src\ncd /tmp/fixture\n".to_owned();
    for (name, bytes) in files {
        s.push_str(&format!(
            "dd bs=1 count={} status=none > {}\nprintf '%s  %s\\n' {} {} | sha256sum -c --status\n",
            bytes.len(),
            name,
            sha256(bytes),
            name
        ));
    }
    s
}
fn script(files: &[(&str, &[u8])], executable: &str) -> String {
    let mut s = input_script(files);
    s.push_str(&format!("cargo build --offline --locked --frozen --quiet\nsha256sum /tmp/target/debug/{executable}\n/tmp/target/debug/{executable}\n"));
    s
}
fn text_line(out: &Capture) -> io::Result<&str> {
    if !out.ok() || !out.stderr.is_empty() {
        return Err(invalid("Docker operation failed or exceeded bound"));
    }
    let text = std::str::from_utf8(&out.stdout)
        .map_err(invalid)?
        .trim_end_matches(['\r', '\n']);
    if text.contains(['\r', '\n']) {
        return Err(invalid("Docker identity report length differs"));
    }
    Ok(text)
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Terminal {
    container_id: String,
    status: String,
    exit_code: i32,
}
fn inspect(config: &Path, id: &str, run_id: &str) -> io::Result<Terminal> {
    inspect_image(config, id, run_id, IMAGE)
}
fn inspect_image(config: &Path, id: &str, run_id: &str, image: &str) -> io::Result<Terminal> {
    let fmt = "{{.Id}}|{{index .Config.Labels \"soulforge.fixture.run\"}}|{{.Image}}|{{.State.Running}}|{{.State.Status}}|{{.State.ExitCode}}";
    let out = docker(
        config,
        &["container", "inspect", "--format", fmt, id],
        b"",
        10,
    )?;
    let parts: Vec<_> = text_line(&out)?.split('|').collect();
    if parts.len() != 6
        || parts[0] != id
        || parts[1] != run_id
        || parts[2] != image
        || parts[3] != "false"
        || !matches!(parts[4], "created" | "exited" | "dead")
    {
        return Err(invalid(
            "Owned container terminal identity/state is unproven",
        ));
    }
    Ok(Terminal {
        container_id: id.into(),
        status: parts[4].into(),
        exit_code: parts[5].parse().map_err(invalid)?,
    })
}
// Query only the fixed, execution-relevant projection. No full config or
// environment values are returned or persisted.
const SANDBOX_FORMAT: &str = r#"{"network":{{json .HostConfig.NetworkMode}},"read_only":{{json .HostConfig.ReadonlyRootfs}},"privileged":{{json .HostConfig.Privileged}},"binds":{{json .HostConfig.Binds}},"mounts":{{json .Mounts}},"volumes_from":{{json .HostConfig.VolumesFrom}},"user":{{json .Config.User}},"pids":{{json .HostConfig.PidsLimit}},"memory":{{json .HostConfig.Memory}},"nano_cpus":{{json .HostConfig.NanoCpus}},"cap_drop":{{json .HostConfig.CapDrop}},"cap_add":{{json .HostConfig.CapAdd}},"security_opt":{{json .HostConfig.SecurityOpt}},"tmpfs":{{json .HostConfig.Tmpfs}},"devices":{{json .HostConfig.Devices}},"device_requests":{{json .HostConfig.DeviceRequests}},"entrypoint":{{json .Config.Entrypoint}},"cmd":{{json .Config.Cmd}}}"#;

fn empty_list(value: &serde_json::Value) -> bool {
    value.is_null() || value.as_array().is_some_and(Vec::is_empty)
}

fn valid_sandbox(value: &serde_json::Value, command: &str) -> bool {
    let Some(fields) = value.as_object() else {
        return false;
    };
    let empty = [
        "binds",
        "mounts",
        "volumes_from",
        "cap_add",
        "devices",
        "device_requests",
    ];
    fields.len() == 18
        && empty
            .iter()
            .all(|key| fields.get(*key).is_some_and(empty_list))
        && value["network"] == "none"
        && value["read_only"] == true
        && value["privileged"] == false
        && value["user"] == "65534:65534"
        && value["pids"] == 64
        && value["memory"] == 805306368
        && value["nano_cpus"] == 1000000000
        && value["cap_drop"] == serde_json::json!(["ALL"])
        && (value["security_opt"] == serde_json::json!(["no-new-privileges"])
            || value["security_opt"] == serde_json::json!(["no-new-privileges:true"]))
        && value["tmpfs"] == serde_json::json!({"/tmp":"rw,exec,nosuid,nodev,size=128m"})
        && value["entrypoint"] == serde_json::json!(["/bin/sh"])
        && value["cmd"] == serde_json::json!(["-ec", command])
}

fn inspect_sandbox(config: &Path, id: &str, command: &str) -> io::Result<serde_json::Value> {
    let out = docker(
        config,
        &["container", "inspect", "--format", SANDBOX_FORMAT, id],
        b"",
        10,
    )?;
    let value = serde_json::from_str(text_line(&out)?).map_err(invalid)?;
    if !valid_sandbox(&value, command) {
        return Err(invalid("Owned container sandbox configuration differs"));
    }
    Ok(value)
}

fn cleanup_absent(config: &Path, id: &str) -> io::Result<()> {
    let filter = format!("id={id}");
    let out = docker(
        config,
        &[
            "container",
            "ls",
            "--all",
            "--no-trunc",
            "--filter",
            &filter,
            "--format",
            "{{.ID}}",
        ],
        b"",
        10,
    )?;
    if !text_line(&out)?.is_empty() {
        return Err(invalid("Owned container absence unproven"));
    }
    Ok(())
}

fn output_hash<'a>(
    out: &'a Capture,
    executable: &str,
    expected_binary: Option<&str>,
) -> io::Result<(String, Option<&'a [u8]>)> {
    if !out.ok() || !out.stderr.is_empty() {
        return Err(invalid(
            "Fixture build or execution failed or output was truncated",
        ));
    }
    let Some(newline) = out.stdout.iter().position(|b| *b == b'\n') else {
        return Err(invalid("Fixture artifact hash missing"));
    };
    let line = std::str::from_utf8(&out.stdout[..newline]).map_err(invalid)?;
    let suffix = format!("  /tmp/target/debug/{executable}");
    let Some(hash) = line.strip_suffix(&suffix) else {
        return Err(invalid("Fixture artifact hash report differs"));
    };
    let tail = &out.stdout[newline + 1..];
    if !digest(hash) || !tail.starts_with(EXPECTED) {
        return Err(invalid("Fixture expected output differs"));
    }
    let extra = &tail[EXPECTED.len()..];
    match expected_binary {
        Some(expected) if hash == expected => {
            validate_export_binary(extra, expected)?;
            Ok((hash.into(), Some(extra)))
        }
        None if extra.is_empty() => Ok((hash.into(), None)),
        _ => Err(invalid("Fixture artifact or trailing output differs")),
    }
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FixtureResult {
    version: String,
    plan_sha256: String,
    run_id: String,
    container_id: String,
    artifact_sha256: String,
    sandbox_receipt_sha256: String,
    cleanup_receipt_sha256: String,
    stdout_sha256: String,
    exit_code: i32,
    image_id: String,
    state: String,
    qualification: String,
}
fn fail(path: &Path, reason: &str, terminal_proven: bool) -> io::Result<()> {
    write_new(
        &path.join("failure.json"),
        &json(
            &serde_json::json!({"version":"2","state":"not_verified","reason":reason,"container_terminal_proven":terminal_proven,"retry_authority":"none"}),
        )?,
    )
}
/// Explicit fixture-only run. All mutable output is a distinct exclusive reservation.
pub fn verify_fixture(
    workspace: &Path,
    id: &str,
    approved: bool,
    expected_plan: &str,
) -> io::Result<FixtureResult> {
    let path = workspace.join("bundles/bundle-greeting/fixture-run");
    run_fixture(
        &path,
        approved,
        expected_plan,
        &FILES,
        "soulforge-bundle-greeting",
        FixtureMode::Output,
        || Ok(fixture_plan(workspace, id)?.plan_sha256),
    )
}

/// Call only with project-owned fixed files and a fixed executable name.
/// Approval and current evidence are checked before reservation, before start,
/// and after execution; the bytes streamed are the captured reviewed bytes.
fn run_fixture(
    path: &Path,
    approved: bool,
    expected_plan: &str,
    files: &[(&str, &[u8])],
    executable: &str,
    mode: FixtureMode<'_>,
    current_plan: impl Fn() -> io::Result<String>,
) -> io::Result<FixtureResult> {
    if !approved || expected_plan != current_plan()? {
        return Err(invalid(
            "Explicit approval and exact fixture plan SHA-256 required",
        ));
    }
    fs::create_dir(path)?;
    let config = path.join("docker-config");
    fs::create_dir(&config)?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(invalid)?
        .as_nanos();
    let run_id = format!("soulforge-native-{}-{nonce}", std::process::id());
    let started = serde_json::json!({"version":"2","plan_sha256":expected_plan,"run_id":run_id});
    write_new(&path.join("started.json"), &json(&started)?)?;
    // Use a fresh empty CLI config; never read the user's registry auth/proxy configuration.
    let image = docker(
        &config,
        &["image", "inspect", "--format", "{{.Id}}", IMAGE],
        b"",
        10,
    );
    if !matches!(image.as_ref().ok().and_then(|r|text_line(r).ok()),Some(s) if s==IMAGE) {
        fail(path, "pinned_image_unavailable", true)?;
        return Err(invalid(
            "Pinned cached Rust image unavailable; no container created",
        ));
    }
    let command = match mode {
        FixtureMode::Output => script(files, executable),
        FixtureMode::Binary(_) => export_script(files, executable),
        FixtureMode::Repair(_) => repair_script(files, executable),
    };
    let label = format!("soulforge.fixture.run={run_id}");
    let created = docker(
        &config,
        &[
            "create",
            "--name",
            &run_id,
            "--label",
            &label,
            "--pull=never",
            "-i",
            "--network=none",
            "--read-only",
            "--cap-drop=ALL",
            "--security-opt=no-new-privileges",
            "--user=65534:65534",
            "--pids-limit=64",
            "--memory=768m",
            "--cpus=1",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m",
            "-w",
            "/tmp",
            "--env",
            "CARGO_HOME=/tmp/cargo",
            "--env",
            "CARGO_TARGET_DIR=/tmp/target",
            "--entrypoint=/bin/sh",
            IMAGE,
            "-ec",
            &command,
        ],
        b"",
        15,
    );
    let container_id = match created.as_ref().ok().and_then(|c| text_line(c).ok()) {
        Some(s) if digest(s) => s.to_owned(),
        _ => {
            fail(path, "container_creation_unproven", false)?;
            return Err(invalid("Container creation unproven; reservation retained"));
        }
    };
    write_new(
        &path.join("container.json"),
        &json(
            &serde_json::json!({"version":"2","run_id":run_id,"container_id":container_id,"image_id":IMAGE}),
        )?,
    )?;
    let initial = inspect(&config, &container_id, &run_id);
    if !matches!(initial,Ok(Terminal{status, ..}) if status=="created") {
        fail(path, "owned_created_state_unproven", false)?;
        return Err(invalid(
            "Created container state unproven; reservation retained",
        ));
    }
    let projection = match inspect_sandbox(&config, &container_id, &command) {
        Ok(value) => value,
        Err(_) => {
            fail(path, "owned_sandbox_unproven", true)?;
            return Err(invalid(
                "Created container sandbox unproven; container not started",
            ));
        }
    };
    let sandbox_bytes = json(&serde_json::json!({
        "version":"2","plan_sha256":expected_plan,"run_id":run_id,
        "container_id":container_id,"image_id":IMAGE,"projection":projection
    }))?;
    write_new(&path.join("sandbox.json"), &sandbox_bytes)?;
    if !matches!(current_plan(), Ok(digest) if digest == expected_plan) {
        fail(path, "plan_changed_before_start", true)?;
        return Err(invalid("Fixture plan changed; container not started"));
    }
    let input = files
        .iter()
        .flat_map(|(_, b)| b.iter().copied())
        .collect::<Vec<_>>();
    let limit = match mode {
        FixtureMode::Output => OUTPUT_CAP,
        FixtureMode::Binary(_) => BINARY_CAP + OUTPUT_CAP,
        FixtureMode::Repair(_) => REPAIR_DIAG_CAP + OUTPUT_CAP,
    };
    let run = docker_capture(
        &config,
        &["start", "-a", "-i", &container_id],
        &input,
        60,
        limit,
    );
    let mut terminal = inspect(&config, &container_id, &run_id);
    if terminal.is_err() {
        // Stop only the exact created and inspected owned ID. Never force-remove.
        let _ = docker(&config, &["stop", "--time", "2", &container_id], b"", 12);
        terminal = inspect(&config, &container_id, &run_id);
    }
    let terminal = match terminal {
        Ok(t) if t.status == "exited" || t.status == "dead" => t,
        _ => {
            fail(path, "container_termination_unproven", false)?;
            return Err(invalid(
                "Container termination unproven; reservation retained",
            ));
        }
    };
    let terminal_bytes = json(&terminal)?;
    write_new(&path.join("terminal.json"), &terminal_bytes)?;
    let capture = match run
        .as_ref()
        .ok()
        .and_then(|r| capture_fixture_output(r, executable, mode).ok())
    {
        Some(a) if terminal.exit_code == 0 && terminal.status == "exited" => a,
        _ => {
            fail(path, "fixture_run_not_verified", true)?;
            return Err(invalid(
                "Fixture run did not verify; stopped container retained",
            ));
        }
    };
    if !matches!(current_plan(), Ok(digest) if digest == expected_plan) {
        fail(path, "plan_changed_after_run", true)?;
        return Err(invalid(
            "Fixture evidence changed; stopped container retained",
        ));
    }
    let removed = docker(&config, &["rm", &container_id], b"", 12);
    if !matches!(removed.as_ref().ok().and_then(|r|text_line(r).ok()),Some(s) if s==container_id) {
        fail(path, "terminal_container_cleanup_unproven", true)?;
        return Err(invalid("Container cleanup unproven; result not committed"));
    }
    if cleanup_absent(&config, &container_id).is_err() {
        fail(path, "terminal_container_absence_unproven", true)?;
        return Err(invalid("Container absence unproven; result not committed"));
    }
    let cleanup_bytes = json(&serde_json::json!({
        "version":"2","plan_sha256":expected_plan,"run_id":run_id,
        "container_id":container_id,"image_id":IMAGE,
        "terminal_sha256":sha256(&terminal_bytes),"state":"removed_absent"
    }))?;
    write_new(&path.join("cleanup.json"), &cleanup_bytes)?;
    let result = FixtureResult {
        version: "2".into(),
        plan_sha256: expected_plan.into(),
        run_id,
        container_id,
        artifact_sha256: capture.artifact,
        sandbox_receipt_sha256: sha256(&sandbox_bytes),
        cleanup_receipt_sha256: sha256(&cleanup_bytes),
        stdout_sha256: sha256(EXPECTED),
        exit_code: 0,
        image_id: IMAGE.into(),
        state: "fixture_output_matched".into(),
        qualification: QUALIFICATION.into(),
    };
    if !matches!(current_plan(), Ok(digest) if digest == expected_plan) {
        fail(path, "plan_changed_after_cleanup", true)?;
        return Err(invalid("Fixture evidence changed after cleanup"));
    }
    if let Some(bytes) = capture.binary {
        write_new(&path.join(BINARY_FILE), bytes)?;
        validate_export_binary(
            &read_file(&path.join(BINARY_FILE), BINARY_CAP)?,
            &result.artifact_sha256,
        )?;
    }
    if let Some(diagnostic) = capture.diagnostic {
        write_new(&path.join("diagnostic.jsonl"), diagnostic)?;
        write_new(
            &path.join("repair-receipt.json"),
            &json(&repair_receipt(&result, diagnostic))?,
        )?;
    }
    if !matches!(current_plan(), Ok(digest) if digest == expected_plan) {
        fail(path, "plan_changed_before_result", true)?;
        return Err(invalid("Fixture evidence changed before final result"));
    }
    write_new(&path.join("result.json"), &json(&result)?)?;
    read_fixture_result(path, expected_plan, &command)
}
pub fn fixture_status(workspace: &Path, id: &str) -> io::Result<FixtureResult> {
    let plan = fixture_plan(workspace, id)?;
    let path = workspace.join("bundles/bundle-greeting/fixture-run");
    let result = read_fixture_result(
        &path,
        &plan.plan_sha256,
        &script(&FILES, "soulforge-bundle-greeting"),
    )?;
    if fixture_plan(workspace, id)?.plan_sha256 != plan.plan_sha256 {
        return Err(invalid("Fixture plan changed during status inspection"));
    }
    Ok(result)
}

fn read_fixture_result(path: &Path, plan_sha256: &str, command: &str) -> io::Result<FixtureResult> {
    directory(path)?;
    let result: FixtureResult =
        serde_json::from_slice(&read_file(&path.join("result.json"), 4096)?).map_err(invalid)?;
    let terminal_bytes = read_file(&path.join("terminal.json"), 4096)?;
    let terminal: Terminal = serde_json::from_slice(&terminal_bytes).map_err(invalid)?;
    let sandbox_bytes = read_file(&path.join("sandbox.json"), 4096)?;
    let sandbox: serde_json::Value = serde_json::from_slice(&sandbox_bytes).map_err(invalid)?;
    let cleanup_bytes = read_file(&path.join("cleanup.json"), 4096)?;
    let cleanup: serde_json::Value = serde_json::from_slice(&cleanup_bytes).map_err(invalid)?;
    let started: serde_json::Value =
        serde_json::from_slice(&read_file(&path.join("started.json"), 4096)?).map_err(invalid)?;
    let container: serde_json::Value =
        serde_json::from_slice(&read_file(&path.join("container.json"), 4096)?).map_err(invalid)?;
    if result.version != "2"
        || result.qualification != QUALIFICATION
        || result.state != "fixture_output_matched"
        || result.plan_sha256 != plan_sha256
        || result.image_id != IMAGE
        || result.stdout_sha256 != sha256(EXPECTED)
        || result.exit_code != 0
        || !digest(&result.artifact_sha256)
        || !digest(&result.container_id)
        || terminal.container_id != result.container_id
        || terminal.exit_code != 0
        || terminal.status != "exited"
        || started
            != serde_json::json!({"version":"2","plan_sha256":result.plan_sha256,"run_id":result.run_id})
        || container
            != serde_json::json!({"version":"2","run_id":result.run_id,"container_id":result.container_id,"image_id":IMAGE})
        || result.sandbox_receipt_sha256 != sha256(&sandbox_bytes)
        || result.cleanup_receipt_sha256 != sha256(&cleanup_bytes)
        || !valid_sandbox(&sandbox["projection"], command)
        || sandbox
            != serde_json::json!({"version":"2","plan_sha256":result.plan_sha256,"run_id":result.run_id,"container_id":result.container_id,"image_id":IMAGE,"projection":sandbox["projection"]})
        || cleanup
            != serde_json::json!({"version":"2","plan_sha256":result.plan_sha256,"run_id":result.run_id,"container_id":result.container_id,"image_id":IMAGE,"terminal_sha256":sha256(&terminal_bytes),"state":"removed_absent"})
        || !matches!(fs::symlink_metadata(path.join("failure.json")),Err(e) if e.kind()==io::ErrorKind::NotFound)
    {
        return Err(invalid("Fixture result/terminal/approval evidence differs"));
    }
    Ok(result)
}

/// Separate identity domain; old bundle plan/result format stays unchanged.
#[derive(Serialize)]
pub struct NativeFixturePlanReport {
    plan_sha256: String,
    plan: NativeFixturePlan,
}

#[derive(Serialize)]
struct NativeFixturePlan {
    version: &'static str,
    authority: &'static str,
    protocol: &'static str,
    job_id: String,
    revision: u64,
    package_manifest_sha256: String,
    cargo_manifest_sha256: String,
    cargo_lock_sha256: String,
    rust_main_sha256: String,
    expected_stdout_sha256: String,
    command_sha256: String,
    image_id: &'static str,
    qualification: &'static str,
}

impl JobStore {
    fn native_fixture_capture(&self) -> io::Result<(NativeFixturePlanReport, String)> {
        let package = self.native_source_package_status()?;
        let project = self.project()?;
        let evidence = self
            .native_review_evidence(&project)?
            .ok_or_else(|| invalid("Exact native greeting required"))?;
        let cargo = cargo_manifest(evidence.approved_revision);
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        let plan = NativeFixturePlan {
            version: "2",
            authority: "none",
            protocol: "docker-local-locked-native-single-fixture-v2",
            job_id: project.id,
            revision: project.revision,
            package_manifest_sha256: package.manifest_sha256().into(),
            cargo_manifest_sha256: sha256(cargo.as_bytes()),
            cargo_lock_sha256: sha256(SINGLE_LOCK),
            rust_main_sha256: sha256(SINGLE_RUST),
            expected_stdout_sha256: sha256(EXPECTED),
            command_sha256: sha256(script(&files, "soulforge-greeting").as_bytes()),
            image_id: IMAGE,
            qualification: "Exact reviewed single-job native greeting plan only; no execution, verification, export, or release authority.",
        };
        if self.native_source_package_status()?.manifest_sha256() != plan.package_manifest_sha256 {
            return Err(invalid("Native package changed during fixture planning"));
        }
        let plan_sha256 = sha256(&json(&plan)?);
        Ok((NativeFixturePlanReport { plan_sha256, plan }, cargo))
    }

    pub fn native_fixture_plan(&self) -> io::Result<NativeFixturePlanReport> {
        Ok(self.native_fixture_capture()?.0)
    }

    pub fn verify_native_fixture(
        &self,
        approved: bool,
        expected_plan: &str,
    ) -> io::Result<FixtureResult> {
        if !approved {
            return Err(invalid("Explicit native fixture approval required"));
        }
        let _writer = self.writer()?;
        let (plan, cargo) = self.native_fixture_capture()?;
        if plan.plan_sha256 != expected_plan {
            return Err(invalid("Native fixture plan digest differs"));
        }
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        run_fixture(
            &self.artifacts.join("native-fixture-run"),
            approved,
            expected_plan,
            &files,
            "soulforge-greeting",
            FixtureMode::Output,
            || Ok(self.native_fixture_plan()?.plan_sha256),
        )
    }

    pub fn native_fixture_status(&self) -> io::Result<FixtureResult> {
        let (plan, cargo) = self.native_fixture_capture()?;
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        let result = read_fixture_result(
            &self.artifacts.join("native-fixture-run"),
            &plan.plan_sha256,
            &script(&files, "soulforge-greeting"),
        )?;
        if self.native_fixture_plan()?.plan_sha256 != plan.plan_sha256 {
            return Err(invalid(
                "Native fixture plan changed during status inspection",
            ));
        }
        Ok(result)
    }
}

const BINARY_FILE: &str = "soulforge-greeting-linux-x86_64";
const BINARY_CAP: usize = 8 * 1024 * 1024;

fn export_script(files: &[(&str, &[u8])], executable: &str) -> String {
    let mut command = script(files, executable);
    command.push_str(&format!("cat /tmp/target/debug/{executable}\n"));
    command
}

fn validate_export_binary(bytes: &[u8], expected: &str) -> io::Result<()> {
    if bytes.len() < 64
        || bytes.len() > BINARY_CAP
        || &bytes[..7] != b"\x7fELF\x02\x01\x01"
        || bytes[18..20] != [0x3e, 0]
        || !matches!(u16::from_le_bytes([bytes[16], bytes[17]]), 2 | 3)
        || sha256(bytes) != expected
    {
        return Err(invalid("Exact Linux x86-64 executable identity differs"));
    }
    Ok(())
}

#[derive(Serialize)]
pub struct NativeBinaryExportPlan {
    plan_sha256: String,
    plan: serde_json::Value,
}

#[derive(Serialize)]
pub struct NativeBinaryExportResult {
    plan: NativeBinaryExportPlan,
    fixture: FixtureResult,
    artifact_bytes: usize,
    artifact_name: &'static str,
    qualification: &'static str,
}

impl JobStore {
    fn capture_binary_export(&self) -> io::Result<(NativeBinaryExportPlan, String, String)> {
        let (fixture_plan, cargo) = self.native_fixture_capture()?;
        let prior = self.native_fixture_status()?;
        let evidence = self.native_evidence_export_status()?;
        let evidence = serde_json::to_value(evidence).map_err(invalid)?;
        let evidence_digest = evidence["manifest_sha256"]
            .as_str()
            .ok_or_else(|| invalid("missing evidence manifest"))?;
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        if prior.plan_sha256 != fixture_plan.plan_sha256 {
            return Err(invalid("Prior native fixture plan differs"));
        }
        let plan = serde_json::json!({
            "version":"1", "authority":"none",
            "protocol":"docker-local-exact-linux-greeting-binary-export-v1",
            "job_id":fixture_plan.plan.job_id,
            "revision":fixture_plan.plan.revision,
            "fixture_plan_sha256":fixture_plan.plan_sha256,
            "prior_fixture_result_sha256":sha256(&json(&prior)?),
            "evidence_manifest_sha256":evidence_digest,
            "expected_artifact_sha256":prior.artifact_sha256,
            "command_sha256":sha256(export_script(&files,"soulforge-greeting").as_bytes()),
            "image_id":IMAGE, "artifact_name":BINARY_FILE, "max_artifact_bytes":BINARY_CAP,
            "qualification":"Exact Linux x86-64 greeting only; explicit local export approval required; no arbitrary source, Windows executable, installation, general Verify/Export or release."
        });
        let plan_sha256 = sha256(&json(&plan)?);
        Ok((
            NativeBinaryExportPlan { plan_sha256, plan },
            cargo,
            prior.artifact_sha256,
        ))
    }

    pub fn native_binary_export_plan(&self) -> io::Result<NativeBinaryExportPlan> {
        Ok(self.capture_binary_export()?.0)
    }

    pub fn export_native_binary(
        &self,
        approved: bool,
        expected: &str,
    ) -> io::Result<NativeBinaryExportResult> {
        if !approved {
            return Err(invalid("Explicit binary export approval required"));
        }
        let _writer = self.writer()?;
        let (plan, cargo, artifact) = self.capture_binary_export()?;
        if plan.plan_sha256 != expected {
            return Err(invalid("Reviewed binary export plan differs"));
        }
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        run_fixture(
            &self.artifacts.join("native-binary-export"),
            approved,
            expected,
            &files,
            "soulforge-greeting",
            FixtureMode::Binary(&artifact),
            || Ok(self.native_binary_export_plan()?.plan_sha256),
        )?;
        self.native_binary_export_status()
    }

    pub fn native_binary_export_status(&self) -> io::Result<NativeBinaryExportResult> {
        let (plan, cargo, artifact) = self.capture_binary_export()?;
        let files = [
            ("Cargo.toml", cargo.as_bytes()),
            ("Cargo.lock", SINGLE_LOCK),
            ("src/main.rs", SINGLE_RUST),
        ];
        let path = self.artifacts.join("native-binary-export");
        super::exact_directory_entries(
            &path,
            &[
                "started.json",
                "container.json",
                "sandbox.json",
                "terminal.json",
                "cleanup.json",
                "result.json",
                "docker-config",
                BINARY_FILE,
            ],
        )?;
        super::exact_directory_entries(&path.join("docker-config"), &[])?;
        let fixture = read_fixture_result(
            &path,
            &plan.plan_sha256,
            &export_script(&files, "soulforge-greeting"),
        )?;
        let bytes = read_file(&path.join(BINARY_FILE), BINARY_CAP)?;
        validate_export_binary(&bytes, &artifact)?;
        if fixture.artifact_sha256 != artifact
            || self.native_binary_export_plan()?.plan_sha256 != plan.plan_sha256
        {
            return Err(invalid("Binary export result differs from prior evidence"));
        }
        Ok(NativeBinaryExportResult {
            plan,
            fixture,
            artifact_bytes: bytes.len(),
            artifact_name: BINARY_FILE,
            qualification: "Verified exact local Linux x86-64 greeting bytes, not a general export, signed binary, installer or release.",
        })
    }
}

const BROKEN_RUST: &[u8] = b"fn greet(name: &str) -> String { format!(\"Hello, {name}!\") }\nfn main() { println!(\"{}\", greet(7)); }\n";
const REPAIR_DIAG_CAP: usize = 16 * 1024;
const REPAIR_PREFIX: &[u8] = b"SOULFORGE_REPAIR_EXIT=101\n";
const REPAIR_END: &[u8] = b"SOULFORGE_REPAIR_END\n";

#[derive(Clone, Copy)]
enum FixtureMode<'a> {
    Output,
    Binary(&'a str),
    Repair(&'a str),
}

struct FixtureCapture<'a> {
    artifact: String,
    binary: Option<&'a [u8]>,
    diagnostic: Option<&'a [u8]>,
}

fn repair_files(cargo: &str) -> [(&str, &[u8]); 4] {
    [
        ("Cargo.toml", cargo.as_bytes()),
        ("Cargo.lock", SINGLE_LOCK),
        ("src/main.rs", BROKEN_RUST),
        ("reviewed.rs", SINGLE_RUST),
    ]
}

fn repair_script(files: &[(&str, &[u8])], executable: &str) -> String {
    let mut s = input_script(files);
    s.push_str(&format!(
        "set +e\ncargo build --offline --locked --frozen --quiet --message-format=json > /tmp/repair.jsonl 2>/tmp/repair.stderr\ncode=$?\nset -e\ntest \"$code\" -eq 101\ntest \"$(wc -c < /tmp/repair.jsonl)\" -le {REPAIR_DIAG_CAP}\ntest ! -e /tmp/target/debug/{executable}\ngrep -F '\"code\":\"E0308\"' /tmp/repair.jsonl >/dev/null\ntest \"$(grep -c '\"code\":{{\"code\":' /tmp/repair.jsonl)\" -eq 1\nprintf '%s  %s\\n' {} src/main.rs | sha256sum -c --status\nprintf 'SOULFORGE_REPAIR_EXIT=101\\n'\ncat /tmp/repair.jsonl\nprintf 'SOULFORGE_REPAIR_END\\n'\ncp reviewed.rs src/main.rs\nprintf '%s  %s\\n' {} src/main.rs | sha256sum -c --status\ncargo build --offline --locked --frozen --quiet\nsha256sum /tmp/target/debug/{executable}\n/tmp/target/debug/{executable}\n",
        sha256(BROKEN_RUST), sha256(SINGLE_RUST)
    ));
    s
}

fn validate_repair_diagnostic(bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() || bytes.len() > REPAIR_DIAG_CAP || !bytes.ends_with(b"\n") {
        return Err(invalid("Repair compiler diagnostic bounds differ"));
    }
    let text = std::str::from_utf8(bytes).map_err(invalid)?;
    let mut coded = 0;
    let mut finish = 0;
    for line in text.lines() {
        let record: serde_json::Value = serde_json::from_str(line).map_err(invalid)?;
        match record["reason"].as_str() {
            Some("compiler-message") => {
                let msg = &record["message"];
                if msg["level"] == "error" {
                    if msg["code"]["code"] == "E0308" {
                        let spans = msg["spans"]
                            .as_array()
                            .ok_or_else(|| invalid("Missing diagnostic spans"))?;
                        if !spans
                            .iter()
                            .any(|s| s["is_primary"] == true && s["file_name"] == "src/main.rs")
                        {
                            return Err(invalid("Repair diagnostic does not bind the fixed input"));
                        }
                        coded += 1;
                    } else if !msg["code"].is_null()
                        || msg["message"] != "aborting due to 1 previous error"
                    {
                        return Err(invalid("Unexpected compiler error in repair diagnostic"));
                    }
                } else if msg["level"] != "failure-note" {
                    return Err(invalid("Unexpected compiler message in fixed repair"));
                }
            }
            Some("build-finished") if record["success"] == false => finish += 1,
            _ => return Err(invalid("Unexpected diagnostic record")),
        }
    }
    if coded != 1 || finish != 1 {
        return Err(invalid(
            "Exactly one E0308 failure and unsuccessful build required",
        ));
    }
    Ok(())
}

fn capture_fixture_output<'a>(
    out: &'a Capture,
    executable: &str,
    mode: FixtureMode<'_>,
) -> io::Result<FixtureCapture<'a>> {
    match mode {
        FixtureMode::Output | FixtureMode::Binary(_) => {
            let expected = if let FixtureMode::Binary(hash) = mode {
                Some(hash)
            } else {
                None
            };
            let (artifact, binary) = output_hash(out, executable, expected)?;
            Ok(FixtureCapture {
                artifact,
                binary,
                diagnostic: None,
            })
        }
        FixtureMode::Repair(expected) => {
            if !out.ok() || !out.stderr.is_empty() {
                return Err(invalid("Repair execution failed or exceeded bound"));
            }
            let raw = out
                .stdout
                .strip_prefix(REPAIR_PREFIX)
                .ok_or_else(|| invalid("Repair exit marker missing"))?;
            let end = raw
                .windows(REPAIR_END.len())
                .position(|w| w == REPAIR_END)
                .ok_or_else(|| invalid("Repair diagnostic end missing"))?;
            let diag = &raw[..end];
            validate_repair_diagnostic(diag)?;
            let tail = Capture {
                code: Some(0),
                stdout: raw[end + REPAIR_END.len()..].to_vec(),
                stderr: Vec::new(),
                truncated: false,
                timed_out: false,
            };
            let (artifact, _) = output_hash(&tail, executable, None)?;
            if artifact != expected {
                return Err(invalid(
                    "Repaired binary differs from previously verified artifact",
                ));
            }
            Ok(FixtureCapture {
                artifact,
                binary: None,
                diagnostic: Some(diag),
            })
        }
    }
}

fn repair_receipt(result: &FixtureResult, diagnostic: &[u8]) -> serde_json::Value {
    serde_json::json!({
        "version":"1","authority":"none","plan_sha256":result.plan_sha256,
        "run_id":result.run_id,"container_id":result.container_id,
        "diagnostic_sha256":sha256(diagnostic),"diagnostic_code":"E0308",
        "first_exit_code":101,"second_exit_code":0,"attempts":2,"maximum_attempts":2,
        "broken_rust_sha256":sha256(BROKEN_RUST),"reviewed_rust_sha256":sha256(SINGLE_RUST),
        "artifact_sha256":result.artifact_sha256, "stdout_sha256":result.stdout_sha256,
        "cleanup_receipt_sha256":result.cleanup_receipt_sha256
    })
}

#[derive(Serialize)]
pub struct NativeRepairPlan {
    plan_sha256: String,
    plan: serde_json::Value,
}

#[derive(Serialize)]
pub struct NativeRepairResult {
    plan: NativeRepairPlan,
    fixture: FixtureResult,
    repair: serde_json::Value,
    qualification: &'static str,
}

impl JobStore {
    fn capture_native_repair(&self) -> io::Result<(NativeRepairPlan, String, String)> {
        let (fixture_plan, cargo) = self.native_fixture_capture()?;
        let export = self.native_binary_export_status()?;
        let artifact = export.fixture.artifact_sha256.clone();
        let files = repair_files(&cargo);
        let plan = serde_json::json!({
            "version":"1","authority":"none","protocol":"docker-local-bounded-native-greeting-repair-v1",
            "job_id":fixture_plan.plan.job_id,"revision":fixture_plan.plan.revision,
            "fixture_plan_sha256":fixture_plan.plan_sha256,
            "export_plan_sha256":export.plan.plan_sha256,
            "prior_export_result_sha256":sha256(&json(&export)?),
            "expected_artifact_sha256":artifact,
            "broken_rust_sha256":sha256(BROKEN_RUST),"reviewed_rust_sha256":sha256(SINGLE_RUST),
            "expected_diagnostic":"E0308","maximum_attempts":2,"image_id":IMAGE,
            "command_sha256":sha256(repair_script(&files,"soulforge-greeting").as_bytes()),
            "qualification":"Exact injected type mismatch and one fixed reviewed repair only; no automatic generic repair, job mutation, source execution, export, or release."
        });
        let plan_sha256 = sha256(&json(&plan)?);
        Ok((NativeRepairPlan { plan_sha256, plan }, cargo, artifact))
    }

    pub fn native_repair_plan(&self) -> io::Result<NativeRepairPlan> {
        Ok(self.capture_native_repair()?.0)
    }

    pub fn verify_native_repair(
        &self,
        approved: bool,
        expected: &str,
    ) -> io::Result<NativeRepairResult> {
        if !approved {
            return Err(invalid("Explicit bounded repair approval required"));
        }
        let _writer = self.writer()?;
        let (plan, cargo, artifact) = self.capture_native_repair()?;
        if plan.plan_sha256 != expected {
            return Err(invalid("Reviewed repair plan differs"));
        }
        let files = repair_files(&cargo);
        run_fixture(
            &self.artifacts.join("native-repair-run"),
            approved,
            expected,
            &files,
            "soulforge-greeting",
            FixtureMode::Repair(&artifact),
            || Ok(self.native_repair_plan()?.plan_sha256),
        )?;
        self.native_repair_status()
    }

    pub fn native_repair_status(&self) -> io::Result<NativeRepairResult> {
        let (plan, cargo, artifact) = self.capture_native_repair()?;
        let files = repair_files(&cargo);
        let path = self.artifacts.join("native-repair-run");
        super::exact_directory_entries(
            &path,
            &[
                "started.json",
                "container.json",
                "sandbox.json",
                "terminal.json",
                "cleanup.json",
                "result.json",
                "docker-config",
                "diagnostic.jsonl",
                "repair-receipt.json",
            ],
        )?;
        super::exact_directory_entries(&path.join("docker-config"), &[])?;
        let fixture = read_fixture_result(
            &path,
            &plan.plan_sha256,
            &repair_script(&files, "soulforge-greeting"),
        )?;
        let diagnostic = read_file(&path.join("diagnostic.jsonl"), REPAIR_DIAG_CAP)?;
        validate_repair_diagnostic(&diagnostic)?;
        let repair = repair_receipt(&fixture, &diagnostic);
        if fixture.artifact_sha256 != artifact
            || read_file(&path.join("repair-receipt.json"), 4096)? != json(&repair)?
            || self.native_repair_plan()?.plan_sha256 != plan.plan_sha256
        {
            return Err(invalid("Repair result or retained evidence differs"));
        }
        Ok(NativeRepairResult {
            plan,
            fixture,
            repair,
            qualification: "One deliberate E0308 failure and one reviewed repair against exact greeting, not general provider repair or release acceptance.",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_repair_rejects_unrelated_or_incomplete_diagnostics() {
        let good = serde_json::json!({"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"spans":[{"is_primary":true,"file_name":"src/main.rs"}]}});
        let finish = serde_json::json!({"reason":"build-finished","success":false});
        let stream = |records: &[serde_json::Value]| {
            records.iter().map(|v| format!("{v}\n")).collect::<String>()
        };
        assert!(
            validate_repair_diagnostic(stream(&[good.clone(), finish.clone()]).as_bytes()).is_ok()
        );
        for records in [
            vec![good.clone()],
            vec![finish.clone()],
            vec![good.clone(), good.clone(), finish.clone()],
            vec![
                good.clone(),
                serde_json::json!({"reason":"build-finished","success":true}),
            ],
        ] {
            assert!(validate_repair_diagnostic(stream(&records).as_bytes()).is_err());
        }
        let mut wrong = good.clone();
        wrong["message"]["code"]["code"] = serde_json::json!("E0001");
        assert!(validate_repair_diagnostic(stream(&[wrong, finish.clone()]).as_bytes()).is_err());
        let mut wrong = good;
        wrong["message"]["spans"][0]["file_name"] = serde_json::json!("elsewhere.rs");
        assert!(validate_repair_diagnostic(stream(&[wrong, finish]).as_bytes()).is_err());
        assert!(validate_repair_diagnostic(&vec![b'x'; REPAIR_DIAG_CAP + 1]).is_err());
    }

    #[test]
    fn sandbox_projection_rejects_each_missing_or_altered_field() {
        let command = script(&FILES, "soulforge-bundle-greeting");
        let expected = serde_json::json!({
            "network":"none","read_only":true,"privileged":false,"binds":null,
            "mounts":[],"volumes_from":null,"user":"65534:65534","pids":64,
            "memory":805306368,"nano_cpus":1000000000_u64,"cap_drop":["ALL"],
            "cap_add":null,"security_opt":["no-new-privileges"],"tmpfs":{"/tmp":"rw,exec,nosuid,nodev,size=128m"},
            "devices":[],"device_requests":null,"entrypoint":["/bin/sh"],"cmd":["-ec",command]
        });
        assert!(valid_sandbox(&expected, &command));
        for key in expected.as_object().unwrap().keys() {
            let mut missing = expected.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(!valid_sandbox(&missing, &command), "missing {key}");
            let mut altered = expected.clone();
            altered[key] = serde_json::json!("unexpected");
            assert!(!valid_sandbox(&altered, &command), "altered {key}");
        }
        let mut extra = expected;
        extra["unexpected"] = serde_json::json!(true);
        assert!(!valid_sandbox(&extra, &command));
    }
}
