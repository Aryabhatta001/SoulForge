//! Classify child outcomes without recording raw worker streams.
use soulforge_core::project::JobAction;
use std::{
    fmt,
    io::{self, Read},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug)]
pub(super) struct WorkerOutput {
    exit_code: Option<i32>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

const MAX_CAPTURE_BYTES: usize = 64 * 1024;

#[derive(Debug)]
struct CapturedStream {
    bytes: Vec<u8>,
    total: u64,
}

/// Drain to EOF while retaining at most the fixed byte cap. Never stop reading
/// on overflow: closing a live pipe could alter producer behavior or deadlock
/// another stream. Wall time and process-tree supervision remain out of scope.
fn drain_bounded(mut stream: impl Read) -> io::Result<CapturedStream> {
    let mut bytes = Vec::with_capacity(MAX_CAPTURE_BYTES);
    let mut total = 0_u64;
    let mut buffer = [0_u8; 8192];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                total = total.saturating_add(count as u64);
                let retained = count.min(MAX_CAPTURE_BYTES - bytes.len());
                bytes.extend_from_slice(&buffer[..retained]);
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(CapturedStream { bytes, total })
}

#[derive(Debug)]
pub(super) enum WorkerFailure {
    ExecutableLocation(io::ErrorKind),
    MissingWorker,
    Spawn(io::ErrorKind),
    Wait(io::ErrorKind),
    StaticTimeout {
        direct_child_reaped: bool,
    },
    StaticCancelled {
        direct_child_reaped: bool,
        owned_job_empty_before_close: bool,
    },
    CaptureLimit {
        stdout_bytes: u64,
        stderr_bytes: u64,
    },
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
            Self::Spawn(kind) => {
                write!(
                    f,
                    "[worker_spawn_failed] Cannot spawn Python worker ({kind:?})"
                )
            }
            Self::Wait(kind) => {
                write!(
                    f,
                    "[worker_wait_failed] Worker terminal state unknown ({kind:?}); do not retry"
                )
            }
            Self::StaticTimeout {
                direct_child_reaped,
            } => write!(
                f,
                "[worker_static_timeout] Static worker deadline exceeded (direct child reaped: {direct_child_reaped}); descendants and residual artifacts unproven; do not retry"
            ),
            Self::StaticCancelled {
                direct_child_reaped,
                owned_job_empty_before_close,
            } => write!(
                f,
                "[worker_static_cancel_requested] Contained static cancellation observed (direct child reaped: {direct_child_reaped}; owned job empty before close: {owned_job_empty_before_close}); authenticated stop and residual reconciliation unproven; do not retry"
            ),
            Self::CaptureLimit {
                stdout_bytes,
                stderr_bytes,
            } => {
                write!(
                    f,
                    "[worker_capture_limit] worker streams exceed {} bytes per stream (stdout: {stdout_bytes} bytes; stderr: {stderr_bytes} bytes); output withheld",
                    MAX_CAPTURE_BYTES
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

/// Classify only an actual spawn error as no-child. Once a child exists,
/// a wait/read error is ambiguous and cannot authorize another start.
/// No timeout, child kill, descendant supervision or wall-time bound is claimed.
pub(super) fn spawn_worker(cmd: &mut Command) -> Result<WorkerOutput, WorkerFailure> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| WorkerFailure::Spawn(error.kind()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or(WorkerFailure::Wait(io::ErrorKind::Other))?;
    let stderr = child
        .stderr
        .take()
        .ok_or(WorkerFailure::Wait(io::ErrorKind::Other))?;
    // Drain both streams concurrently. Wait and both EOFs must succeed before
    // inspecting output or recording a terminal capture-limit failure.
    thread::scope(|scope| {
        let reader = thread::Builder::new()
            .spawn_scoped(scope, move || drain_bounded(stdout))
            .map_err(|error| WorkerFailure::Wait(error.kind()))?;
        let stderr = drain_bounded(stderr);
        let status = child.wait();
        let stdout = reader
            .join()
            .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other))?;
        let stdout = stdout.map_err(|error| WorkerFailure::Wait(error.kind()))?;
        let stderr = stderr.map_err(|error| WorkerFailure::Wait(error.kind()))?;
        let status = status.map_err(|error| WorkerFailure::Wait(error.kind()))?;
        if stdout.total > MAX_CAPTURE_BYTES as u64 || stderr.total > MAX_CAPTURE_BYTES as u64 {
            return Err(WorkerFailure::CaptureLimit {
                stdout_bytes: stdout.total,
                stderr_bytes: stderr.total,
            });
        }
        Ok(WorkerOutput {
            exit_code: status.code(),
            stdout: stdout.bytes,
            stderr: stderr.bytes,
        })
    })
}

/// Static actions have a fixed local CLI deadline. The Windows launcher can
/// spawn descendants; only the directly owned child handle is ever killed.
/// Timeout remains an unfinished action even after successful direct reaping.
pub(super) fn spawn_static_worker(cmd: &mut Command) -> Result<WorkerOutput, WorkerFailure> {
    spawn_static_with_deadline(cmd, Duration::from_secs(60))
}

fn before_static_deadline(now: Instant, deadline: Instant) -> bool {
    now < deadline
}

/// Own the directly spawned child across every static setup/polling exit.
/// A failure in pipe extraction or reader creation must not silently abandon
/// that child. The guard never enumerates processes or claims tree termination.
struct StaticChild {
    child: Child,
    cleanup_attempted: bool,
    #[cfg(windows)]
    job: Option<win32job::Job>,
}

impl StaticChild {
    fn new(child: Child) -> Self {
        Self {
            child,
            cleanup_attempted: false,
            #[cfg(windows)]
            job: None,
        }
    }

    fn group_empty(&self) -> Result<bool, WorkerFailure> {
        #[cfg(windows)]
        if let Some(job) = &self.job {
            return job
                .query_basic_and_io_accounting_info()
                .map(|info| info.active_processes == 0)
                .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other));
        }
        Ok(true)
    }

    fn cancel_and_observe(&mut self) -> WorkerFailure {
        // Kill only the owned helper handle. If the retained anonymous job
        // has at most one active member, attempt a bounded direct reap and
        // query it again *before* closing it. This can observe a pre-gate stop
        // or completed race. More than one member (or an accounting error)
        // uses the established kill-on-close fallback immediately.
        #[cfg(windows)]
        if let Some(job) = &self.job {
            let may_observe = job
                .query_basic_and_io_accounting_info()
                .is_ok_and(|info| info.active_processes <= 1);
            if may_observe {
                let initial = self.child.try_wait();
                if matches!(initial, Ok(None)) {
                    let _ = self.child.kill();
                }
                // Accounting may be slightly delayed relative to wait.
                // Never infer zero active processes from direct reaping.
                let limit = Instant::now() + Duration::from_millis(200);
                while initial.is_ok() && Instant::now() < limit {
                    match self.child.try_wait() {
                        Ok(Some(_))
                            if job
                                .query_basic_and_io_accounting_info()
                                .is_ok_and(|info| info.active_processes == 0) =>
                        {
                            self.cleanup_attempted = true;
                            drop(self.job.take());
                            return WorkerFailure::StaticCancelled {
                                direct_child_reaped: true,
                                owned_job_empty_before_close: true,
                            };
                        }
                        Ok(_) => thread::sleep(Duration::from_millis(10)),
                        Err(_) => break,
                    }
                }
                // No terminal claim: an active member may still exist or
                // accounting may be unavailable. Drop the job and reap the
                // owned helper using the previous fail-closed path.
            }
        }
        WorkerFailure::StaticCancelled {
            direct_child_reaped: self.stop_and_reap(),
            owned_job_empty_before_close: false,
        }
    }

    fn stop_and_reap(&mut self) -> bool {
        self.cleanup_attempted = true;
        // Closing our anonymous job requests termination of its members. After
        // close we cannot query membership, so terminal tree state is unproven.
        #[cfg(windows)]
        drop(self.job.take());
        match self.child.try_wait() {
            Ok(Some(_)) => return true,
            Ok(None) => {}
            // If terminal state cannot be checked, do not issue a blind kill.
            Err(_) => return false,
        }
        let _ = self.child.kill();
        let grace = Instant::now() + Duration::from_secs(2);
        while Instant::now() < grace {
            match self.child.try_wait() {
                Ok(Some(_)) => return true,
                Ok(None) => thread::sleep(Duration::from_millis(10)),
                Err(_) => break,
            }
        }
        false
    }
}

impl Drop for StaticChild {
    fn drop(&mut self) {
        if !self.cleanup_attempted {
            self.stop_and_reap();
        }
    }
}

fn spawn_static_with_deadline(
    cmd: &mut Command,
    timeout: Duration,
) -> Result<WorkerOutput, WorkerFailure> {
    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| WorkerFailure::Spawn(error.kind()))?;
    let deadline = Instant::now() + timeout;
    // Install the ownership guard before any fallible post-spawn operation.
    collect_static_child(StaticChild::new(child), deadline, || Ok(false))
}

#[cfg(windows)]
pub(super) const STATIC_GATE: &[u8] = b"SOULFORGE-STATIC-GATE-v1\n";

/// The supervisor launches a trusted inert helper that cannot start the
/// worker before the exact gate bytes and EOF arrive. Unlike suspended-spawn
/// attachment, a supervisor exit before assignment closes that pipe and the
/// helper refuses to launch. A setup error is never reported as spawn retry
/// authority; the unfinished journal remains visible.
#[cfg(windows)]
pub(super) fn spawn_contained_static_worker(
    cmd: &mut Command,
    mut cancelled: impl FnMut() -> io::Result<bool>,
) -> Result<WorkerOutput, WorkerFailure> {
    use std::{io::Write, os::windows::io::AsRawHandle};
    let mut limits = win32job::ExtendedLimitInfo::new();
    limits.limit_kill_on_job_close();
    let job = win32job::Job::create_with_limit_info(&limits)
        .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other))?;
    let child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut child = StaticChild::new(child);
    job.assign_process(child.child.as_raw_handle() as isize)
        .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other))?;
    child.job = Some(job);
    if !before_static_deadline(Instant::now(), deadline) {
        return Err(WorkerFailure::StaticTimeout {
            direct_child_reaped: child.stop_and_reap(),
        });
    }
    if cancelled().map_err(|error| WorkerFailure::Wait(error.kind()))? {
        return Err(child.cancel_and_observe());
    }
    let mut gate = child
        .child
        .stdin
        .take()
        .ok_or(WorkerFailure::Wait(io::ErrorKind::Other))?;
    gate.write_all(STATIC_GATE)
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    drop(gate);
    collect_static_child(child, deadline, cancelled)
}

fn collect_static_child(
    mut child: StaticChild,
    deadline: Instant,
    mut cancelled: impl FnMut() -> io::Result<bool>,
) -> Result<WorkerOutput, WorkerFailure> {
    let stdout = child
        .child
        .stdout
        .take()
        .ok_or(WorkerFailure::Wait(io::ErrorKind::Other))?;
    let stderr = child
        .child
        .stderr
        .take()
        .ok_or(WorkerFailure::Wait(io::ErrorKind::Other))?;
    // Unscoped readers permit returning on an unproven inherited pipe without
    // blocking the CLI on that pipe. The executable exits after reporting.
    let out = thread::Builder::new()
        .spawn(move || drain_bounded(stdout))
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    let err = thread::Builder::new()
        .spawn(move || drain_bounded(stderr))
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    let mut status = None;
    loop {
        if cancelled().map_err(|error| WorkerFailure::Wait(error.kind()))? {
            return Err(child.cancel_and_observe());
        }
        if !before_static_deadline(Instant::now(), deadline) {
            let direct_child_reaped = status.is_some() || child.stop_and_reap();
            return Err(WorkerFailure::StaticTimeout {
                direct_child_reaped,
            });
        }
        if status.is_none() {
            status = child
                .child
                .try_wait()
                .map_err(|error| WorkerFailure::Wait(error.kind()))?;
        }
        if status.is_some() && out.is_finished() && err.is_finished() && child.group_empty()? {
            // Readiness polling can cross the deadline. Return timeout rather
            // than accepting even a seemingly successful late outcome.
            if !before_static_deadline(Instant::now(), deadline) {
                return Err(WorkerFailure::StaticTimeout {
                    direct_child_reaped: true,
                });
            }
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    let out = out
        .join()
        .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other))?
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    let err = err
        .join()
        .map_err(|_| WorkerFailure::Wait(io::ErrorKind::Other))?
        .map_err(|error| WorkerFailure::Wait(error.kind()))?;
    if cancelled().map_err(|error| WorkerFailure::Wait(error.kind()))? {
        return Err(child.cancel_and_observe());
    }
    // Even joining already-finished readers can be delayed by scheduling.
    if !before_static_deadline(Instant::now(), deadline) {
        return Err(WorkerFailure::StaticTimeout {
            direct_child_reaped: true,
        });
    }
    if out.total > MAX_CAPTURE_BYTES as u64 || err.total > MAX_CAPTURE_BYTES as u64 {
        return Err(WorkerFailure::CaptureLimit {
            stdout_bytes: out.total,
            stderr_bytes: err.total,
        });
    }
    Ok(WorkerOutput {
        exit_code: status.and_then(|status| status.code()),
        stdout: out.bytes,
        stderr: err.bytes,
    })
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
            if matches!(
                failure,
                WorkerFailure::Wait(_)
                    | WorkerFailure::StaticTimeout { .. }
                    | WorkerFailure::StaticCancelled { .. }
            ) {
                // An owned child was spawned but terminal state is unknown.
                // Preserve the unfinished journal start; do not record a false terminal
                // failure or allow a second action. The lock guard still releases only
                // its own CLI writer lock when this call returns.
                return message;
            }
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
    fn bounded_capture_retains_exact_boundary_and_counts_discarded_bytes() {
        for count in [
            0,
            MAX_CAPTURE_BYTES - 1,
            MAX_CAPTURE_BYTES,
            MAX_CAPTURE_BYTES + 1,
            4 * MAX_CAPTURE_BYTES,
        ] {
            let raw = vec![b'x'; count];
            let captured = drain_bounded(raw.as_slice()).unwrap();
            assert_eq!(captured.total, count as u64);
            assert_eq!(captured.bytes.len(), count.min(MAX_CAPTURE_BYTES));
            assert!(captured.bytes.iter().all(|&byte| byte == b'x'));
        }
        struct Unreadable;
        impl Read for Unreadable {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "synthetic read error",
                ))
            }
        }
        assert_eq!(
            drain_bounded(Unreadable).unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
    }

    // Only the owned test process launched by the following test sets this
    // environment variable; the standalone test invocation is inert.
    #[test]
    fn owned_capture_fixture_child() {
        use std::io::Write;
        match std::env::var("SOULFORGE_CAPTURE_TEST_CHILD").as_deref() {
            Ok("both") => {
                let stdout_writer = thread::spawn(|| {
                    let mut out = io::stdout().lock();
                    for _ in 0..32 {
                        out.write_all(&[b'o'; 4096]).unwrap();
                    }
                    out.flush().unwrap();
                });
                let mut err = io::stderr().lock();
                for _ in 0..32 {
                    err.write_all(&[b'e'; 4096]).unwrap();
                }
                err.flush().unwrap();
                stdout_writer.join().unwrap();
            }
            Ok("inherited-pipe") => {
                let mut child = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "worker_result::tests::owned_capture_fixture_child",
                        "--nocapture",
                    ])
                    .env("SOULFORGE_CAPTURE_TEST_CHILD", "inherited-pipe-leaf")
                    .spawn()
                    .unwrap();
                // Deliberately exit before the independently bounded leaf.
                // The leaf inherits both streams and self-exits; never kill it.
                let _ = child.try_wait().unwrap();
                std::process::exit(0);
            }
            Ok("inherited-pipe-leaf") => {
                thread::sleep(Duration::from_secs(2));
                std::fs::write(
                    std::env::var_os("SOULFORGE_CAPTURE_TEST_MARKER").unwrap(),
                    b"leaf exited",
                )
                .unwrap();
            }
            #[cfg(windows)]
            Ok("contained-cancel-gate") => {
                let mut gate = Vec::new();
                io::stdin().read_to_end(&mut gate).unwrap();
                assert_eq!(gate, STATIC_GATE);
                let mut leaf = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "worker_result::tests::owned_capture_fixture_child",
                        "--nocapture",
                    ])
                    .env("SOULFORGE_CAPTURE_TEST_CHILD", "guard-ready")
                    .spawn()
                    .unwrap();
                assert!(leaf.wait().unwrap().success());
            }
            Ok("sleep") => {
                thread::sleep(Duration::from_secs(30));
            }
            Ok("guard-ready") => {
                let ready = std::env::var_os("SOULFORGE_CAPTURE_TEST_MARKER").unwrap();
                let finished = std::env::var_os("SOULFORGE_CAPTURE_TEST_FINISHED").unwrap();
                std::fs::write(ready, b"owned child started").unwrap();
                // Independently self-ending if a regression abandons the child.
                thread::sleep(Duration::from_secs(2));
                std::fs::write(finished, b"owned child was abandoned").unwrap();
            }
            Ok("exit") => {
                io::stdout().write_all(b"owned fixture output").unwrap();
                io::stdout().flush().unwrap();
                io::stderr().write_all(b"owned fixture diagnostic").unwrap();
                io::stderr().flush().unwrap();
                std::process::exit(9);
            }
            _ => {}
        }
    }

    #[test]
    fn actual_owned_child_drains_both_overflows_and_captures_nonzero_exit() {
        let exe = std::env::current_exe().unwrap();
        let child = |mode: &str| {
            let mut cmd = Command::new(&exe);
            cmd.args([
                "--exact",
                "worker_result::tests::owned_capture_fixture_child",
                "--nocapture",
            ])
            .env("SOULFORGE_CAPTURE_TEST_CHILD", mode);
            spawn_worker(&mut cmd)
        };
        match child("both").unwrap_err() {
            WorkerFailure::CaptureLimit {
                stdout_bytes,
                stderr_bytes,
            } => {
                assert!(stdout_bytes >= 131072 && stderr_bytes >= 131072);
            }
            other => panic!("unexpected outcome: {other}"),
        }
        let result = child("exit").unwrap();
        assert_eq!(result.exit_code, Some(9));
        assert!(
            result
                .stdout
                .windows(20)
                .any(|part| part == b"owned fixture output")
        );
        assert!(
            result
                .stderr
                .windows(24)
                .any(|part| part == b"owned fixture diagnostic")
        );
    }

    #[test]
    fn static_child_guard_reaps_an_owned_fixture_on_early_exit() {
        let folder = tempfile::tempdir().unwrap();
        let ready = folder.path().join("ready");
        let finished = folder.path().join("finished");
        let child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "worker_result::tests::owned_capture_fixture_child",
                "--nocapture",
            ])
            .env("SOULFORGE_CAPTURE_TEST_CHILD", "guard-ready")
            .env("SOULFORGE_CAPTURE_TEST_MARKER", &ready)
            .env("SOULFORGE_CAPTURE_TEST_FINISHED", &finished)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let owned = StaticChild::new(child);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !ready.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(ready.exists());
        // Simulate returning before setting up either output reader.
        drop(owned);
        thread::sleep(Duration::from_millis(2200));
        assert!(
            !finished.exists(),
            "owned child survived early-exit cleanup"
        );
    }

    #[cfg(windows)]
    #[test]
    fn contained_cancel_request_stops_owned_fixture_and_preserves_unfinished_journal() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('not executed')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let ticket = writer.prepare_static_cancel().unwrap();
        let plan = store.static_cancel_plan().unwrap();
        let events = store.events().unwrap();
        let ready = folder.path().join("leaf-ready");
        let finished = folder.path().join("leaf-finished");
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "worker_result::tests::owned_capture_fixture_child",
            "--nocapture",
        ])
        .env("SOULFORGE_CAPTURE_TEST_CHILD", "contained-cancel-gate")
        .env("SOULFORGE_CAPTURE_TEST_MARKER", &ready)
        .env("SOULFORGE_CAPTURE_TEST_FINISHED", &finished);
        let result = spawn_contained_static_worker(&mut cmd, || {
            if ready.is_file() {
                store.request_static_cancel(true, &plan.approval_sha256)?;
            }
            ticket.acknowledge_request()
        });
        assert!(ready.exists(), "contained leaf actually started");
        assert!(matches!(
            result,
            Err(WorkerFailure::StaticCancelled {
                direct_child_reaped: true,
                owned_job_empty_before_close: false
            })
        ));
        let refusal = finish_worker(
            JobAction::Analyze,
            result,
            |_| panic!("cancellation may not promote output"),
            |_| panic!("unproven descendants may not record a terminal event"),
        )
        .unwrap_err();
        assert!(refusal.contains("worker_static_cancel_requested"));
        assert_eq!(store.events().unwrap(), events);
        assert!(store.static_cancel_plan().unwrap().request_observed);
        assert!(store.static_cancel_plan().unwrap().supervisor_acknowledged);
        assert!(!store.static_cancel_plan().unwrap().termination_proven);
        drop(writer);
        assert!(!store.static_cancel_plan().unwrap().lock_observed);
        assert!(
            store
                .writer()
                .unwrap()
                .start_worker_action(JobAction::Analyze)
                .is_err()
        );
        thread::sleep(Duration::from_millis(2300));
        assert!(!finished.exists(), "owned test leaf survived cancellation");
        // This fixture demonstrates a contained leaf stopped; it does not prove
        // arbitrary process trees or authorize same-job resume.
        let recovered = JobStore::recover_fresh(
            &workspace,
            "demo",
            "recovered",
            true,
            plan.revision,
            &plan.source_sha256,
        )
        .unwrap();
        assert_eq!(recovered.new_job_id, "recovered");
        assert_eq!(store.events().unwrap(), events);
    }

    #[cfg(windows)]
    #[test]
    fn contained_pre_gate_cancel_observes_empty_owned_job_without_resuming() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('not executed')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let events = store.events().unwrap();
        let ticket = writer.prepare_static_cancel().unwrap();
        let plan = store.static_cancel_plan().unwrap();
        let ready = folder.path().join("leaf-ready");
        let finished = folder.path().join("leaf-finished");
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "worker_result::tests::owned_capture_fixture_child",
            "--nocapture",
        ])
        .env("SOULFORGE_CAPTURE_TEST_CHILD", "contained-cancel-gate")
        .env("SOULFORGE_CAPTURE_TEST_MARKER", &ready)
        .env("SOULFORGE_CAPTURE_TEST_FINISHED", &finished);
        let result = spawn_contained_static_worker(&mut cmd, || {
            store.request_static_cancel(true, &plan.approval_sha256)?;
            ticket.acknowledge_request()
        });
        let Err(WorkerFailure::StaticCancelled {
            direct_child_reaped,
            owned_job_empty_before_close,
        }) = &result
        else {
            panic!("expected pre-gate cancellation, got {result:?}");
        };
        assert!(*direct_child_reaped && *owned_job_empty_before_close);
        ticket
            .record_stop_observation(*direct_child_reaped, *owned_job_empty_before_close)
            .unwrap();
        assert!(!ready.exists());
        assert!(!finished.exists());
        assert!(
            finish_worker(
                JobAction::Analyze,
                result,
                |_| panic!("cancelled run must not promote"),
                |_| panic!("stop observation must not grant terminal authority"),
            )
            .is_err()
        );
        let observed = store.static_cancel_plan().unwrap();
        assert!(observed.direct_child_reaped_observed);
        assert!(observed.owned_job_empty_observed_before_close);
        assert!(!observed.termination_proven);
        assert_eq!(store.events().unwrap(), events);
        drop(writer);
        assert!(
            store
                .writer()
                .unwrap()
                .start_worker_action(JobAction::Analyze)
                .is_err()
        );
    }

    #[test]
    fn static_deadline_boundary_is_strict_even_when_ready() {
        let start = Instant::now();
        let deadline = start + Duration::from_secs(60);
        assert!(before_static_deadline(
            deadline - Duration::from_nanos(1),
            deadline
        ));
        assert!(!before_static_deadline(deadline, deadline));
        assert!(!before_static_deadline(
            deadline + Duration::from_nanos(1),
            deadline
        ));
    }

    #[test]
    fn static_timeout_reaps_only_owned_direct_fixture_and_preserves_journal() {
        let exe = std::env::current_exe().unwrap();
        let mut cmd = Command::new(exe);
        cmd.args([
            "--exact",
            "worker_result::tests::owned_capture_fixture_child",
            "--nocapture",
        ])
        .env("SOULFORGE_CAPTURE_TEST_CHILD", "sleep");
        let now = Instant::now();
        let result = spawn_static_with_deadline(&mut cmd, Duration::from_millis(250));
        assert!(now.elapsed() < Duration::from_secs(5));
        assert!(matches!(
            result,
            Err(WorkerFailure::StaticTimeout {
                direct_child_reaped: true
            })
        ));
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('static fixture')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let before = store.events().unwrap();
        let error = finish_worker(
            JobAction::Analyze,
            result,
            |_| panic!("timeout cannot promote"),
            |_| panic!("unproven descendants cannot record terminal failure"),
        )
        .unwrap_err();
        assert!(error.contains("direct child reaped: true"));
        assert_eq!(store.events().unwrap(), before);
        assert_eq!(
            store.project().unwrap().active_action,
            Some(JobAction::Analyze)
        );
        assert!(
            writer
                .start_reviewed_static_retry(
                    JobAction::Analyze,
                    true,
                    2,
                    &store.project().unwrap().source.sha256
                )
                .is_err()
        );
    }

    #[test]
    fn static_deadline_returns_when_owned_leaf_keeps_inherited_pipes_open() {
        let folder = tempfile::tempdir().unwrap();
        let marker = folder.path().join("leaf-finished");
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.args([
            "--exact",
            "worker_result::tests::owned_capture_fixture_child",
            "--nocapture",
        ])
        .env("SOULFORGE_CAPTURE_TEST_CHILD", "inherited-pipe")
        .env("SOULFORGE_CAPTURE_TEST_MARKER", &marker);
        let now = Instant::now();
        let result = spawn_static_with_deadline(&mut cmd, Duration::from_millis(500));
        assert!(matches!(
            result,
            Err(WorkerFailure::StaticTimeout {
                direct_child_reaped: true
            })
        ));
        assert!(now.elapsed() < Duration::from_millis(1600));
        assert!(!marker.exists());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !marker.exists() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(std::fs::read(&marker).unwrap(), b"leaf exited");
    }

    #[test]
    fn overflow_never_completes_or_emits_raw_streams() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('static fixture')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let error = finish_worker(
            JobAction::Analyze,
            Err(WorkerFailure::CaptureLimit {
                stdout_bytes: 65537,
                stderr_bytes: 65538,
            }),
            |_| panic!("oversized output cannot complete"),
            |message| writer.fail(JobAction::Analyze, message),
        )
        .unwrap_err();
        assert_eq!(
            error,
            "[worker_capture_limit] worker streams exceed 65536 bytes per stream (stdout: 65537 bytes; stderr: 65538 bytes); output withheld"
        );
        assert_eq!(store.project().unwrap().state, JobState::Imported);
        assert_eq!(
            store.project().unwrap().last_error.as_deref(),
            Some(error.as_str())
        );
        assert!(
            writer
                .start_reviewed_static_retry(
                    JobAction::Analyze,
                    true,
                    3,
                    &store.project().unwrap().source.sha256
                )
                .is_err()
        );
    }

    #[test]
    fn actual_missing_executable_is_classified_before_child_creation() {
        let folder = tempfile::tempdir().unwrap();
        let missing = folder.path().join("never-created-worker.exe");
        let error = spawn_worker(&mut Command::new(missing)).unwrap_err();
        assert!(matches!(
            error,
            WorkerFailure::Spawn(io::ErrorKind::NotFound)
        ));
        assert_eq!(
            error.to_string(),
            "[worker_spawn_failed] Cannot spawn Python worker (NotFound)"
        );
        assert_eq!(
            WorkerFailure::Wait(io::ErrorKind::Other).to_string(),
            "[worker_wait_failed] Worker terminal state unknown (Other); do not retry"
        );
    }

    #[test]
    fn ambiguous_wait_error_preserves_unfinished_journal_start() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = folder.path().join("fixture.py");
        std::fs::write(&input, b"print('static fixture')\n").unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
        let writer = store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        let before = store.events().unwrap();
        let result = finish_worker(
            JobAction::Analyze,
            Err(WorkerFailure::Wait(io::ErrorKind::Other)),
            |_| panic!("unknown termination cannot complete"),
            |_| panic!("unknown termination cannot record terminal failure"),
        )
        .unwrap_err();
        assert!(result.contains("terminal state unknown"));
        assert_eq!(store.events().unwrap(), before);
        assert_eq!(
            store.project().unwrap().active_action,
            Some(JobAction::Analyze)
        );
        drop(writer);
        let observed = store.recovery_plan().unwrap();
        assert_eq!(observed.unfinished_action, Some(JobAction::Analyze));
        assert!(observed.recorded_failure.is_none());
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
                Err(WorkerFailure::Spawn(io::ErrorKind::NotFound)),
                "[worker_spawn_failed] Cannot spawn Python worker (NotFound)",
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
