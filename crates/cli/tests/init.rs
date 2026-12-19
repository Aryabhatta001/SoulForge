use std::{fs, process::Command};

#[test]
fn init_creates_layout_and_refuses_to_overwrite() {
    let parent = std::env::temp_dir().join(format!("soulforge-test-{}", std::process::id()));
    fs::create_dir(&parent).unwrap();
    let mut cli = Command::new(env!("CARGO_BIN_EXE_soulforge"));
    cli.current_dir(&parent).arg("init");
    let first = cli.output().unwrap();
    assert!(first.status.success(), "{first:?}");
    let root = parent.join("workspace");
    assert!(root.join("projects").is_dir());
    assert!(root.join("artifacts").is_dir());

    let existing = root.join("projects/example");
    fs::write(&existing, "preserve").unwrap();
    let repeat = cli.output().unwrap();
    assert_eq!(repeat.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&repeat.stderr).contains("workspace"));
    assert_eq!(fs::read_to_string(&existing).unwrap(), "preserve");

    fs::remove_file(existing).unwrap();
    fs::remove_dir(root.join("projects")).unwrap();
    fs::remove_dir(root.join("artifacts")).unwrap();
    fs::remove_dir(root).unwrap();
    fs::remove_dir(parent).unwrap();
}

#[test]
fn missing_parent_is_an_error() {
    let parent = std::env::temp_dir().join(format!("soulforge-missing-{}", std::process::id()));
    fs::create_dir(&parent).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(&parent)
        .args(["init", "missing-parent/new-workspace"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(!result.stderr.is_empty());
    fs::remove_dir(parent).unwrap();
}
