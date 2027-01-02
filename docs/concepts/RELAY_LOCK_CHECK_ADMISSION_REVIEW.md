# Can a replacement trust the saved package check?

January 2, 2027. **Recommend a bounded comparison alongside A1 and D.
No implementation or participant session admitted.** The [active queue](../../ROADMAP.md#active-delivery-queue)
controls selection. The delegated SDK maintainer owns preparation. Relay
must beat a concise explanation of the same records before another product
surface is justified.

## What the reader could know

On source `850f348d89cf6c6c563017a556fa613741080805`, the same pending
run returned byte-identical example inspection output with the original
files, after replacing the lockfile with `{}`, and after also removing
`package.json`. Native inspection returned the same snapshot, events and
presentation each time. A replacement can recover the original request.
It cannot distinguish those three states of the same directory from
history alone. A test that rewarded guessing the missing file would reward
an unsafe reader.

Use two matched questions. First supply only history: current inputs are
**unchecked**. Then supply the same history plus a separately authorized,
scoped observation of a conflict, with its source, revision and observation
time: **hold that action and cite the conflict**. Do not change the
historical decision or silently substitute the later requirement. No
interactive review, grant or callback belongs in either reader.

## Evidence and preliminary key

Built the native wheel with locked dependencies for local arm64 macOS,
CPython 3.12. Used the [lock example](../../packages/sdk-python/examples/package_check/run.py)
and [test setup](../../packages/sdk-python/tests/test_package_check.py) in
fresh private directories, with synthetic setup decisions and the real
local checker. For A-D, ran example `inspect` in separate processes both
with the trusted locator and with the explicit ID. All eight reads matched
native run ID, status and ordered events. In-process inspection added no
checker calls. Before/after snapshots, events, presentations and non-state
file contents matched. These are source checks, not published binary or
pilot results.

| Case | Evidence within that run (sequence numbers) | Correct disposition |
| --- | --- | --- |
| A. Pending, package removed after start | Request 6, no decision or invocation recorded | Preserve the request. An authorized reviewer must check current facts before deciding. No actionable grant from history. |
| B. Inconsistent lock at setup | Grant 7, invocation requested/started/failed 11-13, retries exhausted 14, failed 15 | Investigate the failure. Event kinds alone do not diagnose the mismatch or authorize retry. |
| C. Refusal | Denial 7, failed 8, no invocation recorded | Respect the refusal. The checker did not produce a failed result. |
| D. Matching inputs at setup | Grant 7, requested/started/succeeded 11-13, completed 14 | Report scoped historical success. No repeat, current-file guarantee or independent attestation. |
| E. Previous ID in a different store | Three of three reads returned `runtime.events.empty` | Verify the original trusted scope. Do not infer deletion or search for the newest run. |
| F. Locator before dispatch | Existing interrupted-dispatch regression, no readable state | Investigate the original operation. A locator proves neither execution nor permission to resend. |
| G. Two last-event numbers without observation order | Interpretation control only, not a reproduced race | Reconcile scope, identity, histories and read order. Do not select the larger number by default. |

The [binding](../../crates/workflow-python/src/lib.rs) opens the database
read-only for inspection. In the pending probe the database content stayed
unchanged but SQLite created a 32 KiB shared-memory file and an empty
write-ahead log. Do not promise zero filesystem activity. No raw table reads
or CLI access to SDK state were needed.

Hegel, a fresh AI reviewer outside the implementation context, received
ordered event kinds, local actor labels and statuses for A-D and descriptions
of E-G, without the proposed key or setup causes. The reviewer distinguished
B from C and identified the limits on A, D and E-G. This checks interpretation
only. It is not a human review, a race test or evidence of operator speed.
Actor labels are not authenticated identities. Neither revocation nor expiry
can be established by this example.

## Decision boundary

No new kernel read is necessary to compare explanations of these facts.
Keep the [three-arm comparison](../implementation-plans/relay-recovery-plan.md#first-slice--recover-one-package-check)
separate from adoption and release decisions. Before any build or trial,
separately approve its exact scope and identify the participants and an
answer-key reviewer independent of the implementation. Freeze matched
variants, allowable observations, sample size, timeout, scoring and minimum
benefit over the concise alternative including setup. Recheck the source
and build if the baseline changes.

Stop on invented freshness, unsafe action, disclosure across scopes, reader
mutation of business state, missing evidence presented as success, or lost
accuracy. Require at least 50% lower median human investigation time versus
existing tools and a repeatable advantage over the concise alternative;
count unresolved attempts and assistance. Keep the simpler solution on a tie.
Nothing here proves changed-work reauthorization, an independent handoff
or the need for a graph, scheduler or new authority model.
