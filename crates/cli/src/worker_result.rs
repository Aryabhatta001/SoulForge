//! Classify child outcomes without recording raw worker streams.
use soulforge_core::project::JobAction;
use std::{fmt, io, process::Output};

pub(super) struct WorkerOutput {
    exit_code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl From<Output> for WorkerOutput {
    fn from(output: Output) -> Self {
        Self {
            exit_code: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        }
    }
}

#[derive(Debug)]
pub(super) enum WorkerFailure {
    ExecutableLocation(io::ErrorKind),
    MissingWorker,
    Launch(io::ErrorKind),
    Exited {
        exit_code: Option<i32>,
        stdout_bytes: usize,
        stderr_bytes: usize,
        unsupported_python: bool,
    },
    OutputRejected {
        kind: io::ErrorKind,
        stdout_bytes: usize,
        stderr_bytes: usize,
    },
}

impl fmt::Display for WorkerFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExecutableLocation(kind) => {
                write!(
                    f,
                    "[worker_location_failed] Cannot locate the CLI executable ({kind:?})"
                )
            }
            Self::MissingWorker => {
                write!(
                    f,
                    "[worker_missing] Worker missing. Rebuild the CLI from the SoulForge checkout."
                )
            }
            Self::Launch(kind) => {
                write!(
                    f,
                    "[worker_launch_failed] Cannot launch Python worker ({kind:?})"
                )
            }
            Self::Exited {
                exit_code,
                stdout_bytes,
                stderr_bytes,
                unsupported_python,
            } => {
                write!(f, "[worker_exit_failure] worker exited ")?;
                match exit_code {
                    Some(code) => write!(f, "with code {code}")?,
                    None => f.write_str("without an exit code")?,
                }
                if *unsupported_python {
                    f.write_str(": unsupported Python syntax in the current translation subset")?;
                }
                write!(
                    f,
                    " (stdout: {stdout_bytes} bytes; stderr: {stderr_bytes} bytes)"
                )
            }
            Self::OutputRejected {
                kind,
                stdout_bytes,
                stderr_bytes,
            } => write!(
                f,
                "[worker_output_rejected] worker output was not accepted ({kind:?}; stdout: {stdout_bytes} bytes; stderr: {stderr_bytes} bytes)"
            ),
        }
    }
}

fn known_unsupported_python(action: JobAction, output: &WorkerOutput) -> bool {
    // Compatibility with the existing draft diagnostic for a non-string
    // literal. Match a single bounded translator message, never echo it.
    if action != JobAction::Draft || output.exit_code != Some(1) || output.stderr.len() > 64 {
        return false;
    }
    let Ok(line) = std::str::from_utf8(&output.stderr) else {
        return false;
    };
    let line = line
        .strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(line);
    line.strip_prefix("line ")
        .and_then(|line| line.strip_suffix(": unsupported Constant"))
        .is_some_and(|line| {
            line.bytes().all(|byte| byte.is_ascii_digit())
                && line.parse::<u32>().is_ok_and(|number| number > 0)
        })
}

/// Only successfully recorded worker output can reach CLI stdout. Both
/// streams are withheld on failure; stderr never enters CLI output or events.
pub(super) fn finish_worker(
    action: JobAction,
    result: Result<WorkerOutput, WorkerFailure>,
    complete: impl FnOnce(&[u8]) -> io::Result<()>,
    record_failure: impl FnOnce(&str) -> io::Result<()>,
) -> Result<Vec<u8>, String> {
    result
        .and_then(|output| {
            let stdout_bytes = output.stdout.len();
            let stderr_bytes = output.stderr.len();
            if output.exit_code != Some(0) {
                return Err(WorkerFailure::Exited {
                    exit_code: output.exit_code,
                    stdout_bytes,
                    stderr_bytes,
                    unsupported_python: known_unsupported_python(action, &output),
                });
            }
            complete(&output.stdout).map_err(|error| WorkerFailure::OutputRejected {
                kind: error.kind(),
                stdout_bytes,
                stderr_bytes,
            })?;
            Ok(output.stdout)
        })
        .map_err(|failure| {
            let message = failure.to_string();
            match record_failure(&message) {
                Ok(()) => message,
                Err(error) => format!("{message}; cannot record failure ({:?})", error.kind()),
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cli;
    use clap::{Parser, error::ErrorKind as ClapErrorKind};
    use soulforge_core::{init_workspace, project::JobState, store::JobStore};

    fn fake(exit_code: Option<i32>, stdout: &[u8], stderr: &[u8]) -> WorkerOutput {
        WorkerOutput {
            exit_code,
            stdout: stdout.into(),
            stderr: stderr.into(),
        }
    }

    #[test]
    fn failed_child_records_only_safe_process_metadata() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('static fixture')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
        let error = finish_worker(
            JobAction::Analyze,
            Ok(fake(
                Some(23),
                b"stdout-fixture-value",
                b"stderr-fixture-value",
            )),
            |_| panic!("a failed process must not complete the job"),
            |message| writer.fail(JobAction::Analyze, message),
        )
        .unwrap_err();
        assert_eq!(
            error,
            "[worker_exit_failure] worker exited with code 23 (stdout: 20 bytes; stderr: 20 bytes)"
        );
        drop(writer);

        let project = store.project().unwrap();
        assert_eq!(project.state, JobState::Imported);
        assert_eq!(project.revision, 3);
        assert!(project.active_action.is_none());
        assert!(project.artifacts.is_empty());
        assert_eq!(project.last_error.as_deref(), Some(error.as_str()));
        let recovery = store.recovery_plan().unwrap();
        assert_eq!(recovery.recorded_failure.unwrap().message, error);
    }

    #[test]
    fn compatibility_hint_never_copies_the_child_message() {
        for (stderr, expected_hint) in [
            (&b"line 88: unsupported Constant\r\n"[..], true),
            (&b"line 1: unsupported Constant\nprivate detail"[..], false),
            (&b"line 1: unsupported private detail\n"[..], false),
        ] {
            let error = finish_worker(
                JobAction::Draft,
                Ok(fake(Some(1), b"", stderr)),
                |_| panic!("failed draft must not complete"),
                |_| Ok(()),
            )
            .unwrap_err();
            assert_eq!(error.contains("unsupported Python syntax"), expected_hint);
            assert!(!error.contains("private detail"));
            assert!(!error.contains("line 88"));
        }
    }

    #[test]
    fn successful_stdout_is_forwarded_only_after_recording_completion() {
        let stdout = b"{\"status\":\"passed\"}\n";
        let output = finish_worker(
            JobAction::Verify,
            Ok(fake(Some(0), stdout, b"stderr-fixture-value")),
            |received| {
                assert_eq!(received, stdout);
                Ok(())
            },
            |_| panic!("accepted reports must not record failure"),
        )
        .unwrap();
        assert_eq!(output, stdout);
    }

    #[test]
    fn rejected_report_and_failed_record_do_not_expose_raw_details() {
        let mut recorded = None;
        let error = finish_worker(
            JobAction::Verify,
            Ok(fake(
                Some(0),
                b"stdout-fixture-value",
                b"stderr-fixture-value",
            )),
            |_| {
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "parse-fixture-value",
                ))
            },
            |message| {
                recorded = Some(message.to_owned());
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "record-fixture-value",
                ))
            },
        )
        .unwrap_err();
        assert_eq!(
            recorded.unwrap(),
            "[worker_output_rejected] worker output was not accepted (InvalidData; stdout: 20 bytes; stderr: 20 bytes)"
        );
        assert!(error.ends_with("cannot record failure (PermissionDenied)"));
        assert!(!error.contains("fixture-value"));
    }

    #[test]
    fn launch_and_termination_diagnostics_do_not_complete_a_job() {
        for (result, expected) in [
            (
                Err(WorkerFailure::Launch(io::ErrorKind::NotFound)),
                "[worker_launch_failed] Cannot launch Python worker (NotFound)",
            ),
            (
                Ok(fake(None, b"", b"")),
                "[worker_exit_failure] worker exited without an exit code (stdout: 0 bytes; stderr: 0 bytes)",
            ),
        ] {
            let error = finish_worker(
                JobAction::Analyze,
                result,
                |_| panic!("unfinished processes cannot complete"),
                |message| {
                    assert_eq!(message, expected);
                    Ok(())
                },
            )
            .unwrap_err();
            assert_eq!(error, expected);
        }
    }

    #[test]
    fn verify_and_export_still_require_explicit_approval_at_parse_time() {
        for action in ["verify", "export"] {
            let error = Cli::try_parse_from(["soulforge", action, "demo"])
                .err()
                .expect("missing approval must be rejected");
            assert_eq!(error.kind(), ClapErrorKind::MissingRequiredArgument);
            assert!(Cli::try_parse_from(["soulforge", action, "demo", "--approve"]).is_ok());
        }
    }
}
