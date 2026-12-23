//! Explicit, isolated verification of the exact project-authored bundle fixture.
//! No v1 job transitions, worker, host mounts, arbitrary images or source execution.
use super::{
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
fn drain(mut pipe: impl Read) -> io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    let mut buf = [0; 1024];
    let mut overflow = false;
    loop {
        let n = pipe.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let count = n.min(OUTPUT_CAP.saturating_sub(bytes.len()));
        bytes.extend_from_slice(&buf[..count]);
        overflow |= count < n;
    }
    Ok((bytes, overflow))
}
fn docker(config: &Path, args: &[&str], data: &[u8], timeout: u64) -> io::Result<Capture> {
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
    let out = thread::spawn(move || drain(stdout));
    let err = thread::spawn(move || drain(stderr));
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
fn script() -> String {
    let mut s = "set -eu\nmkdir -p /tmp/fixture/src\ncd /tmp/fixture\n".to_owned();
    for (name, bytes) in FILES {
        s.push_str(&format!(
            "dd bs=1 count={} status=none > {}\nprintf '%s  %s\\n' {} {} | sha256sum -c --status\n",
            bytes.len(),
            name,
            sha256(bytes),
            name
        ));
    }
    s.push_str("cargo build --offline --locked --frozen --quiet\nsha256sum /tmp/target/debug/soulforge-bundle-greeting\n/tmp/target/debug/soulforge-bundle-greeting\n");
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
        || parts[2] != IMAGE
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

fn valid_sandbox(value: &serde_json::Value) -> bool {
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
        && value["cmd"] == serde_json::json!(["-ec", script()])
}

fn inspect_sandbox(config: &Path, id: &str) -> io::Result<serde_json::Value> {
    let out = docker(
        config,
        &["container", "inspect", "--format", SANDBOX_FORMAT, id],
        b"",
        10,
    )?;
    let value = serde_json::from_str(text_line(&out)?).map_err(invalid)?;
    if !valid_sandbox(&value) {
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

fn output_hash(out: &Capture) -> io::Result<String> {
    if !out.ok() || !out.stderr.is_empty() {
        return Err(invalid(
            "Fixture build or execution failed or output was truncated",
        ));
    }
    let Some(newline) = out.stdout.iter().position(|b| *b == b'\n') else {
        return Err(invalid("Fixture artifact hash missing"));
    };
    let line = std::str::from_utf8(&out.stdout[..newline]).map_err(invalid)?;
    let Some(hash) = line.strip_suffix("  /tmp/target/debug/soulforge-bundle-greeting") else {
        return Err(invalid("Fixture artifact hash report differs"));
    };
    if !digest(hash) || &out.stdout[newline + 1..] != EXPECTED {
        return Err(invalid("Fixture expected output differs"));
    }
    Ok(hash.into())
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
    let report = fixture_plan(workspace, id)?;
    if !approved || expected_plan != report.plan_sha256 {
        return Err(invalid(
            "Explicit approval and exact fixture plan SHA-256 required",
        ));
    }
    let path = workspace.join("bundles/bundle-greeting/fixture-run");
    fs::create_dir(&path)?;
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
        fail(&path, "pinned_image_unavailable", true)?;
        return Err(invalid(
            "Pinned cached Rust image unavailable; no container created",
        ));
    }
    let command = script();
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
            fail(&path, "container_creation_unproven", false)?;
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
        fail(&path, "owned_created_state_unproven", false)?;
        return Err(invalid(
            "Created container state unproven; reservation retained",
        ));
    }
    let projection = match inspect_sandbox(&config, &container_id) {
        Ok(value) => value,
        Err(_) => {
            fail(&path, "owned_sandbox_unproven", true)?;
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
    if fixture_plan(workspace, id)?.plan_sha256 != expected_plan {
        fail(&path, "plan_changed_before_start", true)?;
        return Err(invalid("Fixture plan changed; container not started"));
    }
    let input = FILES
        .iter()
        .flat_map(|(_, b)| b.iter().copied())
        .collect::<Vec<_>>();
    let run = docker(&config, &["start", "-a", "-i", &container_id], &input, 60);
    let mut terminal = inspect(&config, &container_id, &run_id);
    if terminal.is_err() {
        // Stop only the exact created and inspected owned ID. Never force-remove.
        let _ = docker(&config, &["stop", "--time", "2", &container_id], b"", 12);
        terminal = inspect(&config, &container_id, &run_id);
    }
    let terminal = match terminal {
        Ok(t) if t.status == "exited" || t.status == "dead" => t,
        _ => {
            fail(&path, "container_termination_unproven", false)?;
            return Err(invalid(
                "Container termination unproven; reservation retained",
            ));
        }
    };
    let terminal_bytes = json(&terminal)?;
    write_new(&path.join("terminal.json"), &terminal_bytes)?;
    let artifact = match run.as_ref().ok().and_then(|r| output_hash(r).ok()) {
        Some(a) if terminal.exit_code == 0 && terminal.status == "exited" => a,
        _ => {
            fail(&path, "fixture_run_not_verified", true)?;
            return Err(invalid(
                "Fixture run did not verify; stopped container retained",
            ));
        }
    };
    if fixture_plan(workspace, id)?.plan_sha256 != expected_plan {
        fail(&path, "plan_changed_after_run", true)?;
        return Err(invalid(
            "Fixture evidence changed; stopped container retained",
        ));
    }
    let removed = docker(&config, &["rm", &container_id], b"", 12);
    if !matches!(removed.as_ref().ok().and_then(|r|text_line(r).ok()),Some(s) if s==container_id) {
        fail(&path, "terminal_container_cleanup_unproven", true)?;
        return Err(invalid("Container cleanup unproven; result not committed"));
    }
    if cleanup_absent(&config, &container_id).is_err() {
        fail(&path, "terminal_container_absence_unproven", true)?;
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
        artifact_sha256: artifact,
        sandbox_receipt_sha256: sha256(&sandbox_bytes),
        cleanup_receipt_sha256: sha256(&cleanup_bytes),
        stdout_sha256: sha256(EXPECTED),
        exit_code: 0,
        image_id: IMAGE.into(),
        state: "fixture_output_matched".into(),
        qualification: QUALIFICATION.into(),
    };
    write_new(&path.join("result.json"), &json(&result)?)?;
    fixture_status(workspace, id)
}
pub fn fixture_status(workspace: &Path, id: &str) -> io::Result<FixtureResult> {
    let plan = fixture_plan(workspace, id)?;
    let path = workspace.join("bundles/bundle-greeting/fixture-run");
    directory(&path)?;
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
        || result.plan_sha256 != plan.plan_sha256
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
        || !valid_sandbox(&sandbox["projection"])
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sandbox_projection_rejects_each_missing_or_altered_field() {
        let expected = serde_json::json!({
            "network":"none","read_only":true,"privileged":false,"binds":null,
            "mounts":[],"volumes_from":null,"user":"65534:65534","pids":64,
            "memory":805306368,"nano_cpus":1000000000_u64,"cap_drop":["ALL"],
            "cap_add":null,"security_opt":["no-new-privileges"],"tmpfs":{"/tmp":"rw,exec,nosuid,nodev,size=128m"},
            "devices":[],"device_requests":null,"entrypoint":["/bin/sh"],"cmd":["-ec",script()]
        });
        assert!(valid_sandbox(&expected));
        for key in expected.as_object().unwrap().keys() {
            let mut missing = expected.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(!valid_sandbox(&missing), "missing {key}");
            let mut altered = expected.clone();
            altered[key] = serde_json::json!("unexpected");
            assert!(!valid_sandbox(&altered), "altered {key}");
        }
        let mut extra = expected;
        extra["unexpected"] = serde_json::json!(true);
        assert!(!valid_sandbox(&extra));
    }
}
