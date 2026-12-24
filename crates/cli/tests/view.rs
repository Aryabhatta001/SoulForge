//! People get a guided view. Scripts keep the exact plain output.
use std::{path::Path, process::Command};

fn run(folder: &Path, person: bool, arguments: &[&str]) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_soulforge"));
    command
        .current_dir(folder)
        .args(arguments)
        .env("NO_COLOR", "1")
        .env_remove("CLICOLOR_FORCE");
    if person {
        command.env("CLICOLOR_FORCE", "1");
    }
    let output = command.output().unwrap();
    (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn people_see_progress_and_scripts_see_the_same_plain_lines() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("hi.py"), "print('hi')\n").unwrap();
    let (code, out, _) = run(folder.path(), true, &["init"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("Workspace ready"));
    let (code, out, _) = run(folder.path(), true, &["import", "demo", "hi.py"]);
    assert_eq!(code, Some(0));
    assert!(out.contains("soulforge analyze demo"));

    let (_, person, _) = run(folder.path(), true, &["status", "demo"]);
    assert!(person.contains("✓ Imported") && person.contains("○ Analyzed"));
    assert!(!person.contains('\u{1b}'), "NO_COLOR must win");
    let (_, plain, _) = run(folder.path(), false, &["status", "demo"]);
    assert!(plain.starts_with("Job demo / Imported\nSource SHA-256 "));
    let (_, json, _) = run(folder.path(), true, &["status", "demo", "--json"]);
    assert_eq!(
        json,
        run(folder.path(), false, &["status", "demo", "--json"]).1
    );
}

#[test]
fn failures_keep_their_exit_codes_and_explain_themselves() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), false, &["init"]);
    for person in [false, true] {
        assert_eq!(run(folder.path(), person, &["status", "nope"]).0, Some(1));
        assert_eq!(run(folder.path(), person, &["verify", "nope"]).0, Some(2));
        assert_eq!(run(folder.path(), person, &[]).0, Some(2));
        assert_eq!(run(folder.path(), person, &["-h"]).0, Some(0));
        assert_eq!(run(folder.path(), person, &["--version"]).0, Some(0));
    }
    let (_, _, error) = run(folder.path(), true, &["status", "nope"]);
    assert!(error.contains("There is no job called nope"));
    assert!(
        run(folder.path(), true, &[])
            .1
            .contains("The steps, in order")
    );
}
