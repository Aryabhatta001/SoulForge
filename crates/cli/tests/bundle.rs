use serde_json::{Value, json};
use soulforge_core::{init_workspace, project::sha256};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn approved_known_multifile_bundle_copies_exact_source_and_binds_graph() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let source = root.join("source");
    fs::create_dir(&source).unwrap();
    let first = include_bytes!("../../../schemas/fixtures/bundle-greeting/greetings.py");
    let second = include_bytes!("../../../schemas/fixtures/bundle-greeting/main.py");
    fs::write(source.join("greetings.py"), first).unwrap();
    fs::write(source.join("main.py"), second).unwrap();
    let manifest = json!({"version":"1","bundle_id":"greeting","entry":"main.py","files":[{"path":"greetings.py","bytes":first.len(),"sha256":sha256(first)},{"path":"main.py","bytes":second.len(),"sha256":sha256(second)}]});
    let raw = serde_json::to_vec(&manifest).unwrap();
    fs::write(root.join("bundle.json"), &raw).unwrap();
    let digest = sha256(&raw);
    let args = [
        "bundle-import",
        "bundle.json",
        "source",
        "--workspace",
        "workspace",
        "--manifest-sha256",
        &digest,
    ];
    assert!(!cli(root, &args).status.success());
    assert!(!workspace.join("bundles").exists());
    let mut approved = args.to_vec();
    approved.push("--approve");
    let out = cli(root, &approved);
    assert!(out.status.success(), "{out:?}");
    let out: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(out["state"], "imported_bundle");
    assert_eq!(out["manifest_sha256"], digest);
    let bundle = workspace.join("bundles/bundle-greeting");
    assert_eq!(fs::read(bundle.join("files/greetings.py")).unwrap(), first);
    assert_eq!(fs::read(bundle.join("files/main.py")).unwrap(), second);
    assert!(!cli(root, &approved).status.success());
    fs::write(source.join("main.py"), b"# original edited after import\n").unwrap();
    assert!(
        cli(
            root,
            &["bundle-status", "greeting", "--workspace", "workspace"]
        )
        .status
        .success()
    );
    let graph = json!({"version":"1","entry_module":"main","modules":[{"id":"main","relative_path":"main.py","source_sha256":sha256(second),"imports":["greetings"]},{"id":"greetings","relative_path":"greetings.py","source_sha256":sha256(first),"imports":[]}],"dependencies":[],"allowlist":[],"unresolved_imports":[]});
    fs::write(root.join("graph.json"), serde_json::to_vec(&graph).unwrap()).unwrap();
    let out = cli(
        root,
        &[
            "bundle-graph",
            "greeting",
            "graph.json",
            "--workspace",
            "workspace",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        report["plan"]["dependency_order"],
        json!(["greetings", "main"])
    );
    assert_eq!(report["bundle_manifest_sha256"], digest);
    fs::write(bundle.join("files/main.py"), b"# fixture copy edited\n").unwrap();
    assert!(
        !cli(
            root,
            &["bundle-status", "greeting", "--workspace", "workspace"]
        )
        .status
        .success()
    );
    assert!(
        !cli(
            root,
            &[
                "bundle-graph",
                "greeting",
                "graph.json",
                "--workspace",
                "workspace"
            ]
        )
        .status
        .success()
    );
}
#[test]
fn unapproved_or_stale_bundle_manifest_never_reserves_output() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let input = root.join("source");
    fs::create_dir(&input).unwrap();
    let source = include_bytes!("../../../schemas/fixtures/bundle-greeting/main.py");
    fs::write(input.join("main.py"), source).unwrap();
    let manifest = json!({"version":"1","bundle_id":"greeting","entry":"main.py","files":[{"path":"main.py","bytes":source.len(),"sha256":sha256(source)}]});
    fs::write(
        root.join("bundle.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    assert!(
        !cli(
            root,
            &[
                "bundle-import",
                "bundle.json",
                "source",
                "--workspace",
                "workspace",
                "--approve",
                "--manifest-sha256",
                &"0".repeat(64)
            ]
        )
        .status
        .success()
    );
    assert!(!workspace.join("bundles").exists());
}

#[test]
fn exact_approved_multifile_bundle_assembles_fixed_unverified_candidate_once() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let source = root.join("source");
    fs::create_dir(&source).unwrap();
    fs::write(
        source.join("greetings.py"),
        include_bytes!("../../../schemas/fixtures/bundle-greeting/greetings.py"),
    )
    .unwrap();
    fs::write(
        source.join("main.py"),
        include_bytes!("../../../schemas/fixtures/bundle-greeting/main.py"),
    )
    .unwrap();
    let manifest = include_bytes!("../../../schemas/bundle-greeting-manifest.json");
    let graph = include_bytes!("../../../schemas/bundle-greeting-graph.json");
    let spec = include_bytes!("../../../schemas/bundle-greeting-spec.json");
    fs::write(root.join("manifest.json"), manifest).unwrap();
    fs::write(root.join("graph.json"), graph).unwrap();
    fs::write(root.join("spec.json"), spec).unwrap();
    let md = sha256(manifest);
    let gd = sha256(graph);
    let sd = sha256(spec);
    let out = cli(
        root,
        &[
            "bundle-import",
            "manifest.json",
            "source",
            "--workspace",
            "workspace",
            "--manifest-sha256",
            &md,
            "--approve",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let args = [
        "bundle-assemble-greeting",
        "greeting",
        "graph.json",
        "spec.json",
        "--workspace",
        "workspace",
        "--manifest-sha256",
        &md,
        "--graph-sha256",
        &gd,
        "--spec-sha256",
        &sd,
    ];
    assert!(!cli(root, &args).status.success());
    let candidate = workspace.join("bundles/bundle-greeting/candidate");
    assert!(!candidate.exists());
    let mut approved = args.to_vec();
    approved.push("--approve");
    let out = cli(root, &approved);
    assert!(out.status.success(), "{out:?}");
    let receipt: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(receipt["state"], "assembled_unverified");
    assert_eq!(receipt["files"].as_array().unwrap().len(), 7);
    assert!(candidate.join("files/src/greetings.rs").is_file());
    assert!(candidate.join("files/Cargo.lock").is_file());
    assert!(!workspace.join("projects/job-greeting").exists());
    assert!(!cli(root, &approved).status.success());
    assert!(
        cli(
            root,
            &[
                "bundle-candidate-status",
                "greeting",
                "--workspace",
                "workspace"
            ]
        )
        .status
        .success()
    );
    let out = cli(
        root,
        &[
            "bundle-package-plan",
            "greeting",
            "--workspace",
            "workspace",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let plan: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(plan["manifest"]["files"].as_array().unwrap().len(), 12);
    assert_eq!(plan["manifest"]["state"], "source_only_unverified_package");
    let package = workspace.join("bundles/bundle-greeting/source-package");
    assert!(!package.exists());
    let md = plan["manifest_sha256"].as_str().unwrap();
    let args = [
        "bundle-package",
        "greeting",
        "--workspace",
        "workspace",
        "--manifest-sha256",
        md,
    ];
    assert!(!cli(root, &args).status.success());
    let mut approved = args.to_vec();
    approved.push("--approve");
    let out = cli(root, &approved);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(serde_json::from_slice::<Value>(&out.stdout).unwrap(), plan);
    assert!(!cli(root, &approved).status.success());
    let out = cli(
        root,
        &[
            "bundle-package-status",
            "greeting",
            "--workspace",
            "workspace",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(serde_json::from_slice::<Value>(&out.stdout).unwrap(), plan);
    assert!(package.join("candidate/files/src/main.rs").is_file());
    fs::write(candidate.join("files/Cargo.lock"), b"# edited lock\n").unwrap();
    assert!(
        !cli(
            root,
            &[
                "bundle-candidate-status",
                "greeting",
                "--workspace",
                "workspace"
            ]
        )
        .status
        .success()
    );
}
