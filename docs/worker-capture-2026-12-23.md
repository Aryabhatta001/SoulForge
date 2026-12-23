# Bounded worker stream capture (Akshay scope, local checkpoint)

Base combined main `652b49cc7c22a8d8064c26ea1c60188a57f92b1a`. Prior local CI, provisional inventory-v2 and static-retry checkpoints retained. No shared release acceptance.

## Behavior

The Rust CLI now drains the directly launched worker's stdout and stderr concurrently, retaining at most **65,536 bytes per stream** plus fixed read chunks. The receiver continues draining to EOF after a stream exceeds the cap, counting bytes with saturating u64 arithmetic without retaining the excess. This avoids stopping one pipe while another may still be writing. It does not bound duration, total producer output, host/process/Docker memory, CPU, child descendants, or internal capture inside Python. A child/descendant that never closes a pipe may still cause a wait; cancellation, timeouts and authenticated process-tree supervision are separate requirements.

Both pipe readers must reach EOF and the direct child wait must succeed before evaluating the outcome. Exactly 65,536 bytes is permitted; the existing action-specific completion checks (including smaller verification report limit) remain authoritative. If either stream exceeds the cap, the CLI refuses completion and returns only a count-based diagnostic:

```text
[worker_capture_limit] worker streams exceed 65536 bytes per stream (stdout: ... bytes; stderr: ... bytes); output withheld
```

The last state is unchanged, any outputs are not newly promoted, raw streams are withheld and the eligible static no-child retry policy does not match this diagnostic. If a read, thread creation/join, or direct-child wait cannot be observed successfully, the existing ambiguity rule applies: keep the action unfinished and refuse later starts, no claim that a process tree was terminated. No process is killed or inspected by PID. A nonzero direct child exit within the cap retains existing safe count-only handling. Valid completion forwards bounded stdout only after journal/artifact validation; stderr never reaches output/events. The shared Python worker source, Studio and native fixture runner are unchanged.

The bounded Rust capture is not an execution sandbox or a claim of all-flow resource limits; full process-tree proof, cleanup, recovery and release gates remain open.

## Local verification (final snapshot)

- Locked offline Rust Debug and Release each 91/91 ordinary tests passed; three explicit local Python integrations were ignored by default and then all passed. Format, all-target Clippy, debug build and diff check passed.
- Concurrent actual owned Rust test child produced at least 128 KiB on both streams; count-only overflow returned after wait/EOF, with bounded retained data. A separate owned nonzero test child exited 9 and its bounded captured streams were classified. Unit test checks zero, 65,535, 65,536, 65,537 bytes and 4x cap, discarded-byte counts and a synthetic read failure. Existing ambiguity regression keeps the journal unfinished; overflow regression records safe failure without completion or retry eligibility.
- Explicit temporary local bundled-worker CLI fixture passed 2/2: both streams exactly 65,536 bytes with valid analysis successfully committed and only bounded stdout forwarded; both streams 65,537/65,538 bytes with a valid-looking residual analysis were rejected, last committed state imported at revision 3, zero committed artifacts, raw streams withheld, partial output preserved and retry refused. Nonzero child exit 7 with 8 bytes each was reported count-only. These worker fixtures are owned synthetic scripts, not imported/generated source execution. Prior reviewed static retry actual greeting integration passed 1/1.
- Unchanged Python 3.13.14 standalone runner 21/21 (12.51s) and CLI 10/10 (7.799s), with existing cached Docker fixture opt-in, and Studio passed. No hosted CI, commit, push or release.
