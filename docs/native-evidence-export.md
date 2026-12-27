# Local native fixture evidence export

A scoped export of the exact verified native greeting. It does not execute a
program, publish an executable, or grant general verification or release authority.

    soulforge native-evidence-export-plan demo
    soulforge export-native-evidence demo --approve --manifest-sha256 SHA
    soulforge native-evidence-export-status demo

After a valid native source package and successful native fixture run, the
read-only plan binds 16 fixed files (nine package files, six observed receipts,
and the generated fixture plan) to a deterministic SHA-256 manifest. The
approved digest must match under the existing job writer lock. A new exclusive
artifacts/job-demo/native-fixture-evidence directory is reserved; source and
receipts are copied with create-new writes, and the manifest is published last
after rechecking inputs. Partial output is retained and never overwritten.
Status revalidates the original package and fixture receipts, copied bytes and
exact directory entries; extra files, reparse points and stale inputs fail.
The Docker config directory is not copied. This local package assumes a trusted
workspace/daemon and is not cryptographic attestation against hostile writers.
No v1 state transition, arbitrary source execution, executable export,
original Python parity evidence or performance claims are included.

Local test (27 December 2026): the pinned generated Rust greeting matched
expected stdout and exit zero; the 16-entry local evidence manifest matched
SHA-256 2ac29afa3e2b69536490aaca34f644d58b74d0fa308cd1daaa093ee78179e45b.
The CLI regression denies missing evidence, stale/absent approval, held writer
lock, repeated destination, all 16 changed file contents, extra entries and
changed upstream cleanup evidence. Exact job journal remains unchanged.
This is a disposable run-specific observation, not a release artifact.
