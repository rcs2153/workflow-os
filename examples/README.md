# Five ways to try Workflow OS

Use disposable copies without credentials. The first path needs only the
published CLI. The others use examples or tests in the source checkout.
None requires a live provider.

| Question | Try it | What to verify |
| --- | --- | --- |
| Can a check finish quietly? | [Installed CLI and first report](../docs/user-guide/agent-harness-quickstart.md#one-minute-setup) | A qualifying project check completes with one persisted WorkReport. It does not run your test suite. |
| Can I keep my Python runner? | [Native SDK](../docs/sdk/python.md#after-scaffolding-a-second-local-action) | Approve one check of a type export or lockfile. Inspect the same ID in a new process. The trusted callback runs once; the event trail is not independent target attestation. |
| Can a replacement recover a pending decision? | [Offline metadata fixture](github-repository-metadata-fixture/README.md) | Stop at the prompt, reopen the same state, approve and continue the same ID. Expect adapter events, no network call and no WorkReport. |
| What if the inputs change? | [Change a snapshot](#change-a-snapshot) | A changed input blocks approval before the callback starts. Explicit denial is a separate decision. |
| What if the outcome is unknown? | [Simulate a lost acknowledgement](#simulate-a-lost-acknowledgement) | The kernel records an attempt, blocks retry and requires reconciliation. This is a test provider, not a real write. |

## Change a snapshot

Use the [Python setup](../docs/sdk/python.md#install-from-source). From the
source root, create a new disposable trial:

```sh
trial=$(mktemp -d)
mkdir "$trial/package"
printf '%s\n' '{"exports":{"types":"./index.d.ts"}}' > "$trial/package/package.json"
printf '%s\n' 'export declare const value: number;' > "$trial/package/index.d.ts"
example="$PWD/packages/sdk-python/examples/package_check/run.py"
python "$example" --repo "$trial/package" --work "$trial/work" --check types start
```

Keep the printed review command. Before running it, change the declaration:

```sh
printf '%s\n' 'export declare const value: string;' > "$trial/package/index.d.ts"
```

Run the original review command. Expect `Review unavailable`, exit 3,
no approval prompt and no invocation. Check the pending decision:

```sh
python "$example" --work "$trial/work" inspect
```

To close the trial, use the printed denial command, choose `deny` and
give a reason. Inspect again: expect `ApprovalDenied` and no
`SkillInvocationStarted`. Inspection of this failed run exits 1.
For a positive control, repeat in a fresh directory without changing the
file and approve only the reviewed pair.

## Simulate a lost acknowledgement

From the Workflow OS source root with Rust installed:

```sh
cargo test --locked -p workflow-core --test github_draft_pull_request ambiguous_create_is_not_retried_and_does_not_claim_post_observation -- --exact
```

Expect one passing [test](../crates/workflow-core/tests/github_draft_pull_request.rs).
The simulated target returns an ambiguous result. The test checks one
create call, an attempted transition, no outcome transition and no retry.
It does not prove that a target accepted a change. An authorized operator
must check the target; neither a second write nor success is implied.

## Evidence and limits

- [Release checksums and known limitations](../docs/release/0.4.0-preview.2_PUBLICATION.md)
  identify the packaged CLI. Record the source commit for SDK experiments.
- [Local SDK regression tests](../packages/sdk-python/tests/test_package_check.py)
  cover changed input, competing decisions and process restarts. The
  [mock approval example](vertical-slice-approval/README.md) exercises the
  event sequence only.
- [PostgreSQL conformance tests](../crates/workflow-core/tests/postgres_state_backend.rs)
  exercise shared state, not a production availability guarantee.
- [Historical checkpoint comparison](../docs/implementation-plans/compact-recovery-checkpoint-evaluation-plan.md):
  across three paired compaction scenarios both arms made nine correct
  decisions. Providing the checkpoint used 83,857 versus 167,470 gross
  recovery tokens (49.93% fewer). Cache conditions differed. This is not
  a billed or whole-task savings claim.
- [Authenticated handoff criteria](../ROADMAP.md#cross-harness-exit-criteria)
  remain separate from these exercises. A local actor label is not proof
  of identity.
