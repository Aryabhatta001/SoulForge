# Windows contained static worker (experimental opt-in)

This Akshay-owned development candidate is separate from the released
v0.1.0-alpha.1 tag. It does not implement an untrusted-code sandbox, explicit
in-app cancel button, same-job resume, or container cleanup.

## Configuration and narrow scope

Enable only on a trusted local Windows development machine with an explicitly
reviewed native Python 3.13 executable. In PowerShell, set:

    $env:SOULFORGE_WINDOWS_CONTAINED_STATIC = '1'
    $env:SOULFORGE_WINDOWS_CONTAINED_PYTHON = 'C:\path\to\native\python.exe'

Run the usual Analyze or Draft CLI command. The default mode is unchanged
and still selects py -3.13 on Windows. Verify and Export remain separate.
This experimental mode does not silently fall back to the legacy launcher.

A missing, relative, unavailable or reparse interpreter path is denied before
job start. The path must be an absolute local-drive python.exe with regular
non-reparse ancestors. Version 3.13 is checked within the same native process
before loading the trusted worker. Interpreter identity and workspace trust
are operator prerequisites, not protection against a malicious executable.

## Why the direct interpreter is required

The initial real CLI test with the Microsoft Store Python 3.13 app alias
returned while its descendant continued outside the owned Job Object: accounting
reported two members and then zero, while a separately self-ending descendant
wrote its completion marker later. The alias was a zero-length reparse entry.
The candidate refuses aliases and requires a conventional native interpreter;
it never treats successful Python output alone as tree completion.

The locked isolated test runtime is the official [Python 3.13.17 embeddable
distribution for Windows x64](https://www.python.org/downloads/release/python-31317/),
archive SHA-256 9E35319BFFEDAB8B36AD44D8F377CB4F1733BCEC257A0B6D04D94F01486DDB38.
The runtime was extracted in a private ignored test directory: no system
installation or PATH changes, no runtime binaries shipped in this commit.

## Lifecycle and fail-closed behavior

A trusted inert copy of the CLI is started with a private inherited stdin pipe.
The parent creates a private anonymous kill-on-close Job Object, assigns only
the directly owned helper handle, and then sends the fixed one-shot gate and
EOF. If the parent exits before assignment, the closed pipe denies launch;
after assignment, handle closure requests termination of all Job members.
The helper also checks exact committed revision, source digest, action and an
observed job writer lock. The fixed token is a cooperation mechanism, NOT
authentication against hostile local users.

Normal completion requires the direct helper's terminal status, both bounded
capture readers to finish, and the Job Object's active-process count to reach
zero within the existing monotonic deadline. On timeout or setup/polling error
the supervisor closes its owned job and attempts bounded direct-child cleanup.
Post-close member count is unavailable, so cancellation/termination is not
recorded as a terminal event, and retry/resume remains forbidden. The previous
journal and residual outputs are preserved. No process-name/PID sweep is used.

Dependency: exact win32job 2.1.0, dual MIT/Apache-2.0, archive SHA-256
21B25ACAC91041257D64F5625690B626133E0CA9E4E17814552B5803B1A82F7C.
Relevant source for job creation, handle assignment, accounting and close was
reviewed; the locked Windows-target dependency graph is new and formal
dependency/security acceptance remains open. Existing workspace unsafe-code
forbid remains unchanged. Unix has no new containment claim.

## Isolated evidence

A separate ignored prototype passed seven inert scenarios: EOF before assignment,
malformed gate, simulated assignment-error path, normal group completion,
owned job close with unrelated sentinel intact, supervisor exit before
assignment, and supervisor exit after assignment. The prototype did not prove
post-close group counts, actual kernel assignment denial, hostile-process or
container isolation. The actual CLI tests additionally cover gate/revision/
digest/lock mismatch and native interpreter preflight and descendant completion.

Author verification, 27 December 2026 IST: final local locked ordinary Rust
Debug and Release each passed 107 tests, zero failures and five ignored. All
five distinct opt-in Debug static tests passed with the official native
3.13.17 runtime, including the sixty-second timeout and the descendant with no
inherited output pipes; the descendant case was repeated on the final source.
Formatting, all-target Clippy with warnings denied and diff check passed. The
experimental mode is not the default or a general cancellation/resume claim.
