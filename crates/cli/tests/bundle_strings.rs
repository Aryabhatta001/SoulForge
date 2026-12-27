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

/// These are original, inert, test-owned sources. Never execute user inputs.
/// This opt-in test requires Python 3.13 and Cargo/Rust; all Cargo builds are
/// locked, offline, and use disposable target directories outside the candidate.
#[test]
#[ignore = "requires local Python 3.13 and Rust toolchain; test-owned sources only"]
fn authored_string_bundles_match_actual_python_and_rust_output() {
    type Fixture<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);
    let fixtures: &[Fixture<'_>] = &[
        (
            "multi",
            &[
                (
                    "main.py",
                    "from sf_combine import compose\nif __name__ == \"__main__\":\n    print(compose(\"right\", \"left\"))\n    print(\"第二行\")\n",
                ),
                (
                    "sf_combine.py",
                    "from sf_join import join\ndef compose(right, left):\n    return join(left, right) + \"!\"\n",
                ),
                (
                    "sf_join.py",
                    "def join(a, b):\n    return a + \" / \" + b\n",
                ),
            ],
            "left / right!\n第二行\n",
        ),
        (
            "nested",
            &[
                (
                    "main.py",
                    "from sf_helper import combine\nif __name__ == \"__main__\":\n    print(combine(\"{}\", \"雪\"))\n",
                ),
                (
                    "sf_helper.py",
                    "def wrap(x):\n    return \"[\" + x + \"]\"\ndef combine(x, y):\n    return wrap(wrap(x)) + wrap(y)\n",
                ),
            ],
            "[[{}]][雪]\n",
        ),
        (
            "empty",
            &[
                (
                    "main.py",
                    "from sf_helper import empty\nfrom sf_other import text\nif __name__ == \"__main__\":\n    print(empty())\n    print(text() + empty())\n",
                ),
                ("sf_helper.py", "def empty():\n    return \"\"\n"),
                ("sf_other.py", "def text():\n    return \"ok\"\n"),
            ],
            "\nok\n",
        ),
    ];
    for (id, inputs, expected) in fixtures {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        import(root, id, inputs);
        let plan = passed(
            root,
            &["bundle-string-plan", id, "--workspace", "workspace"],
        );
        let digest = plan["plan_sha256"].as_str().unwrap();
        let status = passed(
            root,
            &[
                "bundle-assemble-strings",
                id,
                "--workspace",
                "workspace",
                "--approve",
                "--plan-sha256",
                digest,
            ],
        );
        let candidate = root.join(format!(
            "workspace/bundles/bundle-{id}/string-candidate/files"
        ));
        let target = root.join("build-target");
        let mut python = if cfg!(windows) {
            let mut command = Command::new("py");
            command.arg("-3.13");
            command
        } else {
            Command::new("python3")
        };
        // Isolate user/site packages and explicitly allow only the authored
        // fixture directory. Never execute the bundle's external input path.
        let original = python
            .current_dir(root)
            .args(["-I", "-X", "utf8", "-c",
                "import runpy,sys; sys.path.insert(0,sys.argv[1]); runpy.run_path(sys.argv[1]+'/main.py',run_name='__main__')"])
            .arg(root.join("source"))
            .output()
            .unwrap();
        let build = Command::new(env!("CARGO"))
            .current_dir(&candidate)
            .args(["build", "--offline", "--locked", "--target-dir"])
            .arg(&target)
            .output()
            .unwrap();
        assert!(build.status.success(), "{id}: {build:?}");
        let rust = Command::new(target.join("debug").join(format!(
            "soulforge_bundle_strings{}",
            std::env::consts::EXE_SUFFIX
        )))
        .current_dir(root)
        .output()
        .unwrap();
        assert!(original.status.success(), "{id}: {original:?}");
        assert!(rust.status.success(), "{id}: {rust:?}");
        assert!(original.stderr.is_empty(), "{id}: {original:?}");
        assert!(rust.stderr.is_empty(), "{id}: {rust:?}");
        // Windows Python's text stdout uses CRLF, but the static prediction
        // is LF. Normalize only newline representation, never other bytes.
        let normalized = String::from_utf8(original.stdout)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(normalized.as_bytes(), expected.as_bytes(), "{id}");
        assert_eq!(rust.stdout, expected.as_bytes(), "{id}");
        assert_eq!(
            fs::read(candidate.join("static-prediction.txt")).unwrap(),
            expected.as_bytes(),
            "{id}",
        );
        assert_eq!(
            plan["plan"]["predicted_stdout_sha256"],
            sha256(expected.as_bytes()),
            "{id}"
        );
        assert_eq!(
            passed(
                root,
                &["bundle-string-status", id, "--workspace", "workspace"]
            ),
            status
        );
    }
}

#[test]
fn deep_acyclic_calls_and_oversized_expansion_fail_before_assembly() {
    // Construct a 70-function acyclic chain in five modules. This fits the
    // per-module limits and fuel budget but must hit the evaluation depth cap.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut modules = vec![(
        "main.py".to_owned(),
        "from sf_m0 import f0\nif __name__ == \"__main__\":\n    print(f0(\"x\"))\n".to_owned(),
    )];
    for module in 0..5 {
        let mut text = String::new();
        if module < 4 {
            text.push_str(&format!(
                "from sf_m{} import f{}\n",
                module + 1,
                (module + 1) * 14
            ));
        }
        for function in module * 14..(module + 1) * 14 {
            let expr = if function == 69 {
                "x".to_owned()
            } else {
                format!("f{}(x)", function + 1)
            };
            text.push_str(&format!("def f{function}(x):\n    return {expr}\n"));
        }
        modules.push((format!("sf_m{module}.py"), text));
    }
    let inputs: Vec<_> = modules
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    import(root, "deep", &inputs);
    rejected(
        root,
        &["bundle-string-plan", "deep", "--workspace", "workspace"],
    );
    assert!(
        !root
            .join("workspace/bundles/bundle-deep/string-candidate")
            .exists()
    );

    // A small AST can expand far past the output bound without recursion.
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let helper = "def double(x):\n    return x + x\ndef bigger(x):\n    return double(double(double(double(x))))\n";
    let main = format!(
        "from sf_helper import bigger\nif __name__ == \"__main__\":\n    print(bigger(\"{}\"))\n",
        "x".repeat(600)
    );
    import(
        root,
        "expand",
        &[("main.py", &main), ("sf_helper.py", helper)],
    );
    rejected(
        root,
        &["bundle-string-plan", "expand", "--workspace", "workspace"],
    );
    assert!(
        !root
            .join("workspace/bundles/bundle-expand/string-candidate")
            .exists()
    );
}
