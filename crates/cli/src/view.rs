//! What people see at a terminal. Piped output, JSON and exit codes never come from here.
use crate::Job;
use soulforge_core::{
    project::{ArtifactKind, JobAction, JobState, Project, SymbolKind, VerificationReport},
    store::JobStore,
};
use std::{
    fmt::Write as _,
    io::{IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const ACCENT: &str = "\x1b[38;5;208m";
const END: &str = "\x1b[0m";

const STEPS: [(JobState, &str); 5] = [
    (JobState::Imported, "Imported"),
    (JobState::Analyzed, "Analyzed"),
    (JobState::Drafted, "Drafted"),
    (JobState::Verified, "Verified"),
    (JobState::Exported, "Exported"),
];

/// A person is reading: a real terminal, or `CLICOLOR_FORCE` for recordings.
pub(super) fn is_person() -> bool {
    std::io::stdout().is_terminal()
        || std::env::var_os("CLICOLOR_FORCE").is_some_and(|value| !value.is_empty() && value != "0")
}

/// `anstream` drops the colors for `NO_COLOR` and for output that can't show them.
fn show(text: &str) {
    let _ = writeln!(anstream::stdout(), "{text}");
}

fn complain(text: &str) {
    let _ = writeln!(anstream::stderr(), "{text}");
}

fn command(verb: &str, job: &Job, rest: &str) -> String {
    let mut line = format!("soulforge {verb} {}{rest}", job.id);
    if job.workspace != Path::new("workspace") {
        let folder = job.workspace.display().to_string();
        let quote = if folder.contains(' ') { "\"" } else { "" };
        let _ = write!(line, " --workspace {quote}{folder}{quote}");
    }
    line
}

fn done(title: &str) -> String {
    format!("\n  {GREEN}✓{END} {BOLD}{title}{END}")
}

fn next(line: &str) -> String {
    format!("\n\n  {DIM}Next{END}  {ACCENT}{line}{END}\n")
}

/// Source files are untrusted: control and text-direction characters could hide
/// code from the person reviewing it, so show them as escapes.
fn visible(line: &str) -> String {
    line.chars()
        .map(|c| match c {
            '\t' => "    ".into(),
            c if c.is_control()
                || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}') =>
            {
                c.escape_unicode().to_string()
            }
            c => c.to_string(),
        })
        .collect()
}

fn listing(title: &str, note: &str, text: &str) -> String {
    let mut out = format!("\n  {BOLD}{title}{END}  {DIM}{note}{END}\n");
    for (index, line) in text.lines().enumerate() {
        let _ = writeln!(out, "  {DIM}{:>3} │{END} {}", index + 1, visible(line));
    }
    out
}

pub(super) fn welcome() {
    show(&format!(
        "\n  {BOLD}SoulForge{END}  Rewrites small Python programs in Rust and checks both print the same.

  {BOLD}The steps, in order{END}
    {ACCENT}init{END}                   Make a workspace folder
    {ACCENT}import{END}  ID FILE.py     Copy a Python file into a new job
    {ACCENT}analyze{END} ID             List what is in the file, without running it
    {ACCENT}draft{END}   ID             Write the Rust version
    {ACCENT}review{END}  ID             Read both versions and what they should print
    {ACCENT}verify{END}  ID --approve   Run both in Docker and compare what they print
    {ACCENT}export{END}  ID --approve   Check again, then package the Rust project

  {BOLD}Any time{END}
    {ACCENT}status{END}  ID             See how far a job is and what to do next

  {DIM}Every command: soulforge --help{END}\n"
    ));
}

pub(super) fn created(path: &Path) {
    let mut line = "soulforge import demo FILE.py".to_owned();
    if path != Path::new("workspace") {
        let _ = write!(line, " --workspace \"{}\"", path.display());
    }
    show(&format!(
        "{}\n    {}{}",
        done("Workspace ready"),
        path.display(),
        next(&line)
    ));
}

pub(super) fn imported(job: &Job, source: &Path) {
    let name = source.file_name().unwrap_or(source.as_os_str());
    show(&format!(
        "{}\n    SoulForge works on its own copy. Your file stays as it is.{}",
        done(&format!(
            "Imported {} as {}",
            name.to_string_lossy(),
            job.id
        )),
        next(&command("analyze", job, ""))
    ));
}

pub(super) fn started(action: JobAction) {
    if matches!(action, JobAction::Verify | JobAction::Export) {
        complain(&format!(
            "\n  {DIM}Running both programs in Docker, with no network…{END}"
        ));
    }
}

fn timing(report: &VerificationReport) -> String {
    format!(
        "    Python ran in {:.1} s. Rust compiled and ran in {:.1} s.\n    {DIM}Times include starting the containers, so they don't compare speed.{END}",
        report.python_container_ms / 1000.0,
        report.rust_build_and_run_container_ms / 1000.0
    )
}

pub(super) fn finished(action: JobAction, job: &Job, project: &Project) {
    show(&match action {
        JobAction::Analyze => {
            let mut out = done("Read the file without running it");
            let symbols = project.ir.as_ref().map_or(&[][..], |ir| &ir.symbols);
            if symbols.is_empty() {
                out.push_str("\n    No functions, classes or imports.");
            }
            for symbol in symbols {
                let kind = match symbol.kind {
                    SymbolKind::FunctionDef => "function",
                    SymbolKind::AsyncFunctionDef => "async function",
                    SymbolKind::ClassDef => "class",
                    SymbolKind::Import | SymbolKind::ImportFrom => "import",
                };
                let _ = write!(
                    out,
                    "\n    {kind} {BOLD}{}{END}  {DIM}line {}{END}",
                    visible(&symbol.name),
                    symbol.line
                );
            }
            out + &next(&command("draft", job, ""))
        }
        JobAction::Draft => format!(
            "{}\n    {}\n    Nothing has run yet. Read it before you approve it.{}",
            done("Wrote the Rust version"),
            artifact(job, ArtifactKind::Rust).display(),
            next(&command("review", job, ""))
        ),
        JobAction::Verify => format!(
            "{}\n{}{}",
            done("Both programs printed exactly the same"),
            project.verification.as_ref().map_or(String::new(), timing),
            next(&command("export", job, " --approve"))
        ),
        JobAction::Export => format!(
            "{}\n    {}\n    {DIM}The Rust project, the reports and a checksum for every file.{END}\n",
            done("Checked again and packaged"),
            artifact(job, ArtifactKind::Archive).display()
        ),
    });
}

pub(super) fn status(job: &Job, project: &Project) {
    let reached = STEPS
        .iter()
        .position(|(state, _)| *state == project.state)
        .unwrap_or(0);
    let mut out = format!("\n  {BOLD}{}{END}\n", project.id);
    for (index, (state, name)) in STEPS.iter().enumerate() {
        // Export runs its own check, so a job can get there without a separate verify.
        let _ = if index > reached {
            write!(out, "\n    {DIM}○ {name}{END}")
        } else if *state == JobState::Verified && project.verification.is_none() {
            write!(out, "\n    {GREEN}✓{END} {name} {DIM}during export{END}")
        } else {
            write!(out, "\n    {GREEN}✓{END} {name}")
        };
    }
    if let Some(action) = project.active_action {
        let _ = write!(
            out,
            "\n\n  {RED}!{END} {} started but never finished.",
            verb(action)
        );
        show(&(out + &next(&command("recovery-plan", job, ""))));
        return;
    }
    if let Some(error) = &project.last_error {
        let _ = write!(
            out,
            "\n\n  {RED}✗{END} The last step failed.\n    {}",
            visible(error)
        );
    }
    let failed = project.last_error.is_some();
    let line = match project.state {
        // A failed read or translation is final for this job, so the file has to change.
        JobState::Imported | JobState::Analyzed if failed => {
            out.push_str("\n\n  Change the Python file, then import it with a new ID.\n");
            show(&out);
            return;
        }
        JobState::Drafted if failed => command("verify", job, " --approve"),
        JobState::Imported => command("analyze", job, ""),
        JobState::Analyzed => command("draft", job, ""),
        JobState::Drafted => command("review", job, ""),
        JobState::Verified => command("export", job, " --approve"),
        JobState::Exported => {
            let _ = write!(
                out,
                "\n\n  Your package\n    {}\n",
                artifact(job, ArtifactKind::Archive).display()
            );
            show(&out);
            return;
        }
    };
    show(&(out + &next(&line)));
}

/// Read-only. Shows the exact committed bytes that `verify` would run.
pub(super) fn review(job: &Job, store: &JobStore) -> Result<(), String> {
    let plan = store.review_plan().map_err(|error| error.to_string())?;
    let source = store.manifest_path().with_file_name("source.py");
    let draft = artifact(job, ArtifactKind::Rust);
    let read = |path: &Path, digest: &str| {
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        if soulforge_core::project::sha256(&bytes) != digest {
            return Err("a file changed while it was being read; try again".to_owned());
        }
        String::from_utf8(bytes).map_err(|error| error.to_string())
    };
    let python = read(&source, plan.behavior.source_sha256())?;
    let rust = read(&draft, plan.behavior.rust_sha256())?;
    show(&format!(
        "{}{}{}\n  {BOLD}If both versions look right{END}\n    {ACCENT}{}{END}\n",
        listing("Python", "your program", &python),
        listing("Rust", "the draft", &rust),
        listing("Should print", "from both", plan.behavior.expected_stdout()),
        command("verify", job, " --approve")
    ));
    Ok(())
}

/// One kind of slash, so the path can be copied.
fn artifact(job: &Job, kind: ArtifactKind) -> PathBuf {
    job.workspace
        .join("artifacts")
        .join(format!("job-{}", job.id))
        .join(kind.path())
        .components()
        .collect()
}

fn verb(action: JobAction) -> &'static str {
    match action {
        JobAction::Analyze => "Analyze",
        JobAction::Draft => "Draft",
        JobAction::Verify => "Verify",
        JobAction::Export => "Export",
    }
}

fn docker_answers() -> bool {
    Command::new("docker")
        .args(["version", "--format", "{{.Server.Version}}"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// What to try, only where the cause is known. The recorded message always follows.
fn advice(message: &str, action: Option<JobAction>) -> Option<&'static str> {
    if message.contains("unsupported Python syntax") {
        Some(
            "This program uses Python that SoulForge can't translate yet.\n    It handles small programs that build text and print it.",
        )
    } else if message.starts_with("[worker_exit_failure]")
        && matches!(action, Some(JobAction::Verify | JobAction::Export))
    {
        Some(if docker_answers() {
            "The check did not pass. Either the output was different, a program failed,\n    or a Docker image is missing: python:3.13-slim and rust:1.90-slim."
        } else {
            "Docker isn't running. Start Docker Desktop, then run this again."
        })
    } else if message.starts_with("[worker_spawn_failed]") {
        Some("Python 3.13 is needed for this step. Install it, then run this again.")
    } else if message.starts_with("static worker already started") {
        Some("This step already ran for this job. Check the job's status to see what is next.")
    } else if message.contains("job is locked") {
        Some("Another command is working on this job. Wait for it to finish.")
    } else if message.contains("source changed") {
        Some("SoulForge's copy of the Python file was edited. Import it again with a new ID.")
    } else {
        None
    }
}

pub(super) fn failed(message: &str, action: Option<JobAction>, job: Option<&Job>) {
    if let Some(job) = job
        && !job
            .workspace
            .join("projects")
            .join(format!("job-{}", job.id))
            .is_dir()
    {
        complain(&format!(
            "\n  {RED}✗{END} {BOLD}There is no job called {} in {}.{END}\n",
            visible(&job.id),
            job.workspace.display()
        ));
        return;
    }
    let mut out = match advice(message, action) {
        Some(advice) => format!(
            "\n  {RED}✗{END} {BOLD}{advice}{END}\n\n    {DIM}{}{END}\n",
            visible(message)
        ),
        None => format!("\n  {RED}✗{END} {BOLD}{}{END}\n", visible(message)),
    };
    if let Some(job) = job.filter(|_| {
        message.contains("a job in state") || message.starts_with("static worker already started")
    }) {
        out.push_str(&next(&command("status", job, ""))[1..]);
    }
    complain(&out);
}

pub(super) fn needs_approval() {
    complain(&format!(
        "\n  {DIM}Read both versions first with{END} {ACCENT}soulforge review ID{END}{DIM}, then add{END} {ACCENT}--approve{END}{DIM}.{END}"
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_characters_in_reviewed_source_are_shown() {
        assert_eq!(
            visible("a\u{202e}b\u{1b}[2J\tc"),
            "a\\u{202e}b\\u{1b}[2J    c"
        );
        assert_eq!(visible("नमस्ते ✓"), "नमस्ते ✓");
    }

    #[test]
    fn commands_repeat_a_custom_workspace_only() {
        let mut job = Job {
            id: "demo".into(),
            workspace: "workspace".into(),
        };
        assert_eq!(command("draft", &job, ""), "soulforge draft demo");
        job.workspace = "my work".into();
        assert_eq!(
            command("verify", &job, " --approve"),
            "soulforge verify demo --approve --workspace \"my work\""
        );
    }
}
