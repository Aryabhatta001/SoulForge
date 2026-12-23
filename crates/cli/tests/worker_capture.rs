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
