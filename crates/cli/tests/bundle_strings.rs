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
fn passed(root: &Path, args: &[&str]) -> Value {
    let out = cli(root, args);
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}
fn rejected(root: &Path, args: &[&str]) {
    let out = cli(root, args);
    assert!(!out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}
fn import(root: &Path, id: &str, input: &[(&str, &str)]) {
    init_workspace(&root.join("workspace")).unwrap();
    fs::create_dir(root.join("source")).unwrap();
    let mut files = input.to_vec();
    files.sort_by_key(|(name, _)| *name);
    let records: Vec<_> = files
        .iter()
        .map(|(name, text)| {
            fs::write(root.join("source").join(name), text).unwrap();
            json!({"path":name,"bytes":text.len(),"sha256":sha256(text.as_bytes())})
        })
        .collect();
    let manifest = serde_json::to_vec(
        &json!({"version":"1","bundle_id":id,"entry":"main.py","files":records}),
    )
    .unwrap();
    fs::write(root.join("manifest.json"), &manifest).unwrap();
    passed(
        root,
        &[
            "bundle-import",
            "manifest.json",
            "source",
            "--workspace",
            "workspace",
            "--manifest-sha256",
            &sha256(&manifest),
            "--approve",
        ],
    );
}

#[test]
fn three_module_string_bundle_plan_approval_status_and_tamper() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    import(
        root,
        "compose",
        &[
            (
                "main.py",
                "from sf_combine import compose\r\n\r\nif __name__ == \"__main__\":\r\n    print(compose(\"right\", \"left\"))\r\n    print(\"第二行\")\r\n",
            ),
            (
                "sf_combine.py",
                "from sf_join import join\n\ndef compose(right, left):\n    return join(left, right) + \"!\"\n",
            ),
            (
                "sf_join.py",
                "def join(a, b):\n    return a + \" / \" + b\n",
            ),
        ],
    );
    let dest = root.join("workspace/bundles/bundle-compose/string-candidate");
    let plan = passed(
        root,
        &["bundle-string-plan", "compose", "--workspace", "workspace"],
    );
    assert_eq!(plan["plan"]["authority"], "none");
    assert_eq!(plan["plan"]["imports"]["main"], json!(["sf_combine"]));
    assert_eq!(plan["plan"]["imports"]["sf_combine"], json!(["sf_join"]));
    assert_eq!(
        plan["plan"]["predicted_stdout_sha256"],
        sha256("left / right!\n第二行\n".as_bytes())
    );
    assert!(!dest.exists());
    let digest = plan["plan_sha256"].as_str().unwrap();
    rejected(
        root,
        &[
            "bundle-assemble-strings",
            "compose",
            "--workspace",
            "workspace",
            "--plan-sha256",
            digest,
        ],
    );
    rejected(
        root,
        &[
            "bundle-assemble-strings",
            "compose",
            "--workspace",
            "workspace",
            "--plan-sha256",
            &"0".repeat(64),
            "--approve",
        ],
    );
    assert!(!dest.exists());
    let status = passed(
        root,
        &[
            "bundle-assemble-strings",
            "compose",
            "--workspace",
            "workspace",
            "--plan-sha256",
            digest,
            "--approve",
        ],
    );
    assert_eq!(status["state"], "assembled_unverified");
    assert_eq!(status["plan"], plan);
    assert_eq!(
        passed(
            root,
            &[
                "bundle-string-status",
                "compose",
                "--workspace",
                "workspace"
            ]
        ),
        status
    );
    assert_eq!(
        fs::read(dest.join("files/static-prediction.txt")).unwrap(),
        "left / right!\n第二行\n".as_bytes()
    );
    let files = plan["plan"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 6);
    for entry in files {
        let bytes = fs::read(dest.join("files").join(entry["path"].as_str().unwrap())).unwrap();
        assert_eq!(entry["sha256"], sha256(&bytes));
        assert_eq!(entry["bytes"], bytes.len());
    }
    let code = fs::read_to_string(dest.join("files/src/m_sf_combine.rs")).unwrap();
    assert!(code.contains("crate::m_sf_join::f_join(p_left.clone(), p_right.clone())"));
    assert!(!root.join("workspace/projects/job-compose").exists());
    rejected(
        root,
        &[
            "bundle-assemble-strings",
            "compose",
            "--workspace",
            "workspace",
            "--plan-sha256",
            digest,
            "--approve",
        ],
    );
    let extra = dest.join("files/src/extra.rs");
    fs::write(&extra, "").unwrap();
    rejected(
        root,
        &[
            "bundle-string-status",
            "compose",
            "--workspace",
            "workspace",
        ],
    );
    fs::remove_file(extra).unwrap();
    let artifact = dest.join("files/src/m_sf_join.rs");
    fs::write(artifact, "changed").unwrap();
    rejected(
        root,
        &[
            "bundle-string-status",
            "compose",
            "--workspace",
            "workspace",
        ],
    );
}

#[test]
fn unsafe_or_unsupported_module_programs_never_reserve_candidate() {
    let fixtures = [
        // Side effect and external import.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\"))\n",
            "import os\ndef f(x):\n    return x\n",
        ),
        // Parameter shadowing of an imported/local callable.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\"))\n",
            "def f(f):\n    return f(f)\n",
        ),
        // Recursive function call.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\"))\n",
            "def f(x):\n    return f(x)\n",
        ),
        // Arity mismatch.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\", \"y\"))\n",
            "def f(x):\n    return x\n",
        ),
        // Unused disconnected helper module.
        (
            "if __name__ == \"__main__\":\n    print(\"x\")\n",
            "def f(x):\n    return x\n",
        ),
        // Escape syntax not in supported literal grammar.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"a\\nb\"))\n",
            "def f(x):\n    return x\n",
        ),
        // Imported function not defined.
        (
            "from sf_helper import missing\nif __name__ == \"__main__\":\n    print(missing(\"x\"))\n",
            "def f(x):\n    return x\n",
        ),
        // Malformed expression with trailing code.
        (
            "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\")); print(\"extra\")\n",
            "def f(x):\n    return x\n",
        ),
    ];
    for (main, helper) in fixtures {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        import(
            root,
            "rejected",
            &[("main.py", main), ("sf_helper.py", helper)],
        );
        rejected(
            root,
            &["bundle-string-plan", "rejected", "--workspace", "workspace"],
        );
        rejected(
            root,
            &[
                "bundle-assemble-strings",
                "rejected",
                "--workspace",
                "workspace",
                "--plan-sha256",
                &"0".repeat(64),
                "--approve",
            ],
        );
        assert!(
            !root
                .join("workspace/bundles/bundle-rejected/string-candidate")
                .exists()
        );
    }
}

#[test]
fn stale_source_copy_never_reserves_candidate() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    import(
        root,
        "stale",
        &[
            (
                "main.py",
                "from sf_helper import f\nif __name__ == \"__main__\":\n    print(f(\"x\"))\n",
            ),
            ("sf_helper.py", "def f(x):\n    return x + \"!\"\n"),
        ],
    );
    let plan = passed(
        root,
        &["bundle-string-plan", "stale", "--workspace", "workspace"],
    );
    fs::write(
        root.join("workspace/bundles/bundle-stale/files/sf_helper.py"),
        "def f(x):\n    return x\n",
    )
    .unwrap();
    rejected(
        root,
        &[
            "bundle-assemble-strings",
            "stale",
            "--workspace",
            "workspace",
            "--approve",
            "--plan-sha256",
            plan["plan_sha256"].as_str().unwrap(),
        ],
    );
    assert!(
        !root
            .join("workspace/bundles/bundle-stale/string-candidate")
            .exists()
    );
}
