//! Explicit actual local CLI fixture; never executes imported or generated source.
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn run(executable: &Path, root: &Path, args: &[&str]) -> Output {
    Command::new(executable)
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}

#[test]
#[ignore = "explicit actual Python worker capture fixtures, temporary bundled worker"]
fn actual_cli_oversized_streams_and_nonzero_exit_fail_closed() {
    for (script, expected, residual) in [
        (
            r#"import sys, threading
from pathlib import Path
slot = Path('workspace/artifacts/job-demo')
slot.mkdir()
(slot/'analysis.json').write_bytes(Path('analysis-fixture.json').read_bytes())
def output():
    sys.stdout.buffer.write(b'x' * 65537)
    sys.stdout.buffer.flush()
thread = threading.Thread(target=output)
thread.start()
sys.stderr.buffer.write(b'y' * 65538)
sys.stderr.buffer.flush()
thread.join()
"#,
            "[worker_capture_limit] worker streams exceed 65536 bytes per stream (stdout: 65537 bytes; stderr: 65538 bytes); output withheld",
            true,
        ),
        (
            r#"import sys
sys.stdout.buffer.write(b'secret-o')
sys.stderr.buffer.write(b'secret-e')
sys.stdout.buffer.flush()
sys.stderr.buffer.flush()
sys.exit(7)
"#,
            "[worker_exit_failure] worker exited with code 7 (stdout: 8 bytes; stderr: 8 bytes)",
            false,
        ),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let executable = root.join(if cfg!(windows) {
            "soulforge.exe"
        } else {
            "soulforge"
        });
        fs::copy(env!("CARGO_BIN_EXE_soulforge"), &executable).unwrap();
        fs::create_dir(root.join("intelligence")).unwrap();
        fs::write(root.join("intelligence/worker.py"), script).unwrap();
        fs::write(
            root.join("input.py"),
            include_bytes!("../../../verification/greeting.py"),
        )
        .unwrap();
        fs::write(
            root.join("analysis-fixture.json"),
            include_bytes!("../../../schemas/analysis.json"),
        )
        .unwrap();
        assert!(
            run(&executable, root, &["init", "workspace"])
                .status
                .success()
        );
        assert!(
            run(
                &executable,
                root,
                &["import", "demo", "input.py", "--workspace", "workspace"]
            )
            .status
            .success()
        );
        let result = run(
            &executable,
            root,
            &["analyze", "demo", "--workspace", "workspace"],
        );
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert_eq!(String::from_utf8_lossy(&result.stderr).trim(), expected);
        let status = run(
            &executable,
            root,
            &["status", "demo", "--json", "--workspace", "workspace"],
        );
        assert!(status.status.success(), "{status:?}");
        let status: Value = serde_json::from_slice(&status.stdout).unwrap();
        assert_eq!(status["state"], "imported");
        assert_eq!(status["revision"], 3);
        assert_eq!(status["last_error"], expected);
        assert_eq!(status["active_action"], Value::Null);
        assert_eq!(status["artifacts"], serde_json::json!([]));
        let output = root.join("workspace/artifacts/job-demo/analysis.json");
        assert_eq!(output.exists(), residual);
        if residual {
            assert_eq!(
                fs::read(output).unwrap(),
                include_bytes!("../../../schemas/analysis.json")
            );
        }
        let retry = run(
            &executable,
            root,
            &[
                "retry-static",
                "demo",
                "--action",
                "analyze",
                "--approve",
                "--revision",
                "3",
                "--source-sha256",
                status["source"]["sha256"].as_str().unwrap(),
                "--workspace",
                "workspace",
            ],
        );
        assert!(!retry.status.success());
        assert!(retry.stdout.is_empty());
    }
}

#[test]
#[ignore = "explicit actual Python worker capture boundary fixture, temporary bundled worker"]
fn actual_cli_accepts_exact_limit_when_existing_completion_is_valid() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let executable = root.join(if cfg!(windows) {
        "soulforge.exe"
    } else {
        "soulforge"
    });
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &executable).unwrap();
    fs::create_dir(root.join("intelligence")).unwrap();
    fs::write(
        root.join("intelligence/worker.py"),
        r#"import sys, threading
from pathlib import Path
slot = Path('workspace/artifacts/job-demo')
slot.mkdir()
(slot/'analysis.json').write_bytes(Path('analysis-fixture.json').read_bytes())
def output():
    sys.stdout.buffer.write(b'x' * 65536)
    sys.stdout.buffer.flush()
thread = threading.Thread(target=output)
thread.start()
sys.stderr.buffer.write(b'y' * 65536)
sys.stderr.buffer.flush()
thread.join()
"#,
    )
    .unwrap();
    fs::write(
        root.join("input.py"),
        include_bytes!("../../../verification/greeting.py"),
    )
    .unwrap();
    fs::write(
        root.join("analysis-fixture.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    assert!(
        run(&executable, root, &["init", "workspace"])
            .status
            .success()
    );
    assert!(
        run(
            &executable,
            root,
            &["import", "demo", "input.py", "--workspace", "workspace"]
        )
        .status
        .success()
    );
    let result = run(
        &executable,
        root,
        &["analyze", "demo", "--workspace", "workspace"],
    );
    assert!(result.status.success());
    assert_eq!(result.stdout.len(), 65536);
    assert!(result.stdout.iter().all(|byte| *byte == b'x'));
    assert!(result.stderr.is_empty());
    let status = run(
        &executable,
        root,
        &["status", "demo", "--json", "--workspace", "workspace"],
    );
    assert!(status.status.success());
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["state"], "analyzed");
    assert_eq!(status["revision"], 3);
    assert_eq!(status["active_action"], Value::Null);
    assert_eq!(status["artifacts"].as_array().unwrap().len(), 1);
}

#[test]
#[ignore = "explicit 60-second actual CLI static timeout; inert worker self-exits"]
fn actual_cli_static_timeout_preserves_unfinished_start() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let executable = root.join(if cfg!(windows) {
        "soulforge.exe"
    } else {
        "soulforge"
    });
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &executable).unwrap();
    fs::create_dir(root.join("intelligence")).unwrap();
    fs::write(
        root.join("intelligence/worker.py"),
        r#"import time
from pathlib import Path
slot = Path('workspace/artifacts/job-demo')
slot.mkdir()
(slot/'analysis.json').write_bytes(Path('analysis-fixture.json').read_bytes())
time.sleep(61)
"#,
    )
    .unwrap();
    fs::write(
        root.join("input.py"),
        include_bytes!("../../../verification/greeting.py"),
    )
    .unwrap();
    fs::write(
        root.join("analysis-fixture.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    assert!(
        run(&executable, root, &["init", "workspace"])
            .status
            .success()
    );
    assert!(
        run(
            &executable,
            root,
            &["import", "demo", "input.py", "--workspace", "workspace"]
        )
        .status
        .success()
    );
    let now = std::time::Instant::now();
    let result = run(
        &executable,
        root,
        &["analyze", "demo", "--workspace", "workspace"],
    );
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("[worker_static_timeout]"));
    assert!(now.elapsed() < std::time::Duration::from_secs(65));
    let status = run(
        &executable,
        root,
        &["status", "demo", "--json", "--workspace", "workspace"],
    );
    assert!(status.status.success(), "{status:?}");
    let status: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["state"], "imported");
    assert_eq!(status["revision"], 2);
    assert_eq!(status["active_action"], "analyze");
    assert_eq!(status["last_error"], Value::Null);
    assert_eq!(status["artifacts"], serde_json::json!([]));
    assert_eq!(
        fs::read(root.join("workspace/artifacts/job-demo/analysis.json")).unwrap(),
        include_bytes!("../../../schemas/analysis.json")
    );
    let retry = run(
        &executable,
        root,
        &[
            "retry-static",
            "demo",
            "--action",
            "analyze",
            "--approve",
            "--revision",
            "2",
            "--source-sha256",
            status["source"]["sha256"].as_str().unwrap(),
            "--workspace",
            "workspace",
        ],
    );
    assert!(!retry.status.success());
    assert!(retry.stdout.is_empty());
    // Windows launcher can have a leaf; this inert fixture self-exits after
    // its own 61 seconds even if the direct launcher has been terminated.
    std::thread::sleep(std::time::Duration::from_secs(3));
}

#[cfg(windows)]
#[test]
fn static_gate_refuses_missing_extra_and_stale_identity_without_running_a_worker() {
    use soulforge_core::{project::JobAction, store::JobStore};
    use std::io::Write;
    use std::process::Stdio;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let exe = root.join("soulforge.exe");
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &exe).unwrap();
    fs::create_dir(root.join("intelligence")).unwrap();
    fs::write(
        root.join("intelligence/worker.py"),
        b"from pathlib import Path\nPath('unexpected-worker-start').write_text('started')\n",
    )
    .unwrap();
    fs::write(root.join("input.py"), b"print('never executed')\n").unwrap();
    let initialized = run(&exe, root, &["init", "workspace"]);
    assert!(initialized.status.success(), "{initialized:?}");
    assert!(
        run(&exe, root, &["import", "demo", "input.py"])
            .status
            .success()
    );
    let store = JobStore::open(&root.join("workspace"), "demo").unwrap();
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let project = store.project().unwrap();
    let journal = store.events().unwrap();
    let run_gate = |input: &[u8], revision: &str, digest: &str| {
        let mut child = Command::new(&exe)
            .current_dir(root)
            .args([
                "--soulforge-static-gate-internal",
                "demo",
                "workspace",
                revision,
                digest,
                "analyze",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    };
    for (input, revision, digest) in [
        (&b""[..], "2", project.source.sha256.as_str()),
        (
            &b"SOULFORGE-STATIC-GATE-v1\nX"[..],
            "2",
            project.source.sha256.as_str(),
        ),
        (
            &b"SOULFORGE-STATIC-GATE-v1\n"[..],
            "1",
            project.source.sha256.as_str(),
        ),
        (&b"SOULFORGE-STATIC-GATE-v1\n"[..], "2", "bad-digest"),
    ] {
        assert!(!run_gate(input, revision, digest).status.success());
        assert!(!root.join("unexpected-worker-start").exists());
    }
    drop(writer);
    assert!(
        !run_gate(b"SOULFORGE-STATIC-GATE-v1\n", "2", &project.source.sha256)
            .status
            .success()
    );
    assert!(!root.join("unexpected-worker-start").exists());
    assert_eq!(store.events().unwrap(), journal);
}

#[cfg(windows)]
#[test]
#[ignore = "explicit Windows contained static Python fixture; no imported source execution"]
fn contained_static_cli_waits_for_descendant_without_inherited_capture_pipes() {
    use std::time::{Duration, Instant};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let exe = root.join("soulforge.exe");
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &exe).unwrap();
    fs::create_dir(root.join("intelligence")).unwrap();
    fs::write(root.join("intelligence/worker.py"), r#"import sys, subprocess
from pathlib import Path
slot = Path('workspace/artifacts/job-demo')
slot.mkdir()
(slot/'analysis.json').write_bytes(Path('analysis-fixture.json').read_bytes())
import time
with open('leaf-stderr.txt','w') as err:
    leaf = subprocess.Popen([sys.executable, '-I', '-c', "import time; from pathlib import Path; Path('descendant-ready').write_text('ok'); time.sleep(2); Path('descendant-complete').write_text('ok')"],
                 stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=err)
    time.sleep(0.2)
    print('fixture launch complete', leaf.poll())

"#).unwrap();
    fs::write(
        root.join("input.py"),
        include_bytes!("../../../verification/greeting.py"),
    )
    .unwrap();
    fs::write(
        root.join("analysis-fixture.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    let initialized = run(&exe, root, &["init", "workspace"]);
    assert!(initialized.status.success(), "{initialized:?}");
    assert!(
        run(&exe, root, &["import", "demo", "input.py"])
            .status
            .success()
    );
    let now = Instant::now();
    let output = Command::new(&exe)
        .current_dir(root)
        .env("SOULFORGE_WINDOWS_CONTAINED_STATIC", "1")
        .args(["analyze", "demo"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let elapsed = now.elapsed();
    let ready_at_return = root.join("descendant-ready").exists();
    let done_at_return = root.join("descendant-complete").exists();
    if !done_at_return {
        std::thread::sleep(Duration::from_secs(3));
    }
    assert!(
        done_at_return,
        "{output:?}; elapsed {elapsed:?}; ready {ready_at_return}; late {}; leaf err {:?}",
        root.join("descendant-complete").exists(),
        fs::read_to_string(root.join("leaf-stderr.txt"))
    );
    assert!(
        now.elapsed() >= Duration::from_secs(2),
        "elapsed {:?}",
        now.elapsed()
    );
    let status: Value =
        serde_json::from_slice(&run(&exe, root, &["status", "demo", "--json"]).stdout).unwrap();
    assert_eq!(status["state"], "analyzed");
    assert_eq!(status["revision"], 3);
}

#[cfg(windows)]
#[test]
fn contained_mode_without_native_python_refuses_before_journal_start() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let exe = root.join("soulforge.exe");
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &exe).unwrap();
    fs::write(root.join("input.py"), b"raise RuntimeError('never run')\n").unwrap();
    assert!(run(&exe, root, &["init", "workspace"]).status.success());
    assert!(
        run(&exe, root, &["import", "demo", "input.py"])
            .status
            .success()
    );
    let try_start = |path: Option<&str>| {
        let mut cmd = Command::new(&exe);
        cmd.current_dir(root)
            .env("SOULFORGE_WINDOWS_CONTAINED_STATIC", "1")
            .env_remove("SOULFORGE_WINDOWS_CONTAINED_PYTHON")
            .args(["analyze", "demo"]);
        if let Some(path) = path {
            cmd.env("SOULFORGE_WINDOWS_CONTAINED_PYTHON", path);
        }
        cmd.output().unwrap()
    };
    for path in [
        None,
        Some("python.exe"),
        Some("C:/nonexistent/soulforge-test/python.exe"),
    ] {
        let result = try_start(path);
        assert!(!result.status.success(), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("contained"));
    }
    let status: Value =
        serde_json::from_slice(&run(&exe, root, &["status", "demo", "--json"]).stdout).unwrap();
    assert_eq!(status["revision"], 1);
    assert!(status["active_action"].is_null());
    assert!(!root.join("workspace/artifacts/job-demo").exists());
}
