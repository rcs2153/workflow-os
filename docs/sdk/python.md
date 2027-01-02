# Native Python SDK (experimental)

The `workflow-os-native` package exposes `workflow_os.WorkflowOS` through a
PyO3 extension linked directly to `workflow-core`. Runtime calls do not launch
the CLI, another Python interpreter, a daemon, or a subprocess. Rust still owns
validation, policy, approvals, immutable definitions, execution, and durable
state. Python supplies ergonomics and explicitly registered trusted callbacks.

## Install from source

From `packages/sdk-python`, using CPython 3.10 or newer and a Rust toolchain
capable of building the locked workspace dependencies:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install 'maturin>=1.9,<2'
maturin develop --locked
```

For this checkout, Rust 1.96 has been exercised. The workspace's declared
minimum Rust version alone is not evidence that the current lockfile builds
on that version. No wheel or package publication is part of this change. The current Core
platforms are Unix; this change does not claim Windows support.
The Python package uses PEP 440 version `0.4.0.dev1` for the Rust preview identity.

## After scaffolding: a second local action

Keep the CLI project intact. A successful `workflow-os validate` means the
scaffold is valid, not that a Python callback can enforce its profile.
Opening that project directly in the native SDK intentionally fails with
`python.governance.unsupported`. Do not delete the profile. If the same
controls are required for the callback, stop here: this example cannot
provide them.

For a **separately authorized local check**, the maintainer reviews and
owns the [example declarations](../../packages/sdk-python/examples/package_check/types)
and the [shared local policies](../../packages/sdk-python/examples/package_check/project/policies).
The host registers one trusted checker and a local reviewer decides on
one snapshot pair. Neither the CLI report nor its approvals transfer.
The example copies its project into `--work/project` and keeps its event
history in `--work/state`, outside the package. Protect both directories.

After the source install above, run from the Workflow OS source root.
Set `repo` to the absolute path of a trusted package with a literal
`"exports": {"types": "./index.d.ts"}` entry and a nonempty root
`index.d.ts`. No lockfile, handwritten YAML or callback glue is needed
for this specific check.

```sh
repo=/absolute/path/to/package
trial=$(mktemp -d)
example="$PWD/packages/sdk-python/examples/package_check/run.py"
python "$example" --repo "$repo" --check types --work "$trial/types" start
```

Run the printed `next_action` to review the action and digests. Approval
immediately checks those bytes. A changed snapshot blocks approval; denial
ends the run without calling the checker. To read the same history in a
fresh process, even after moving the package, retain the work directory:

```sh
python "$example" --work "$trial/types" inspect
```

An approved success has one `SkillInvocationSucceeded`. A denial has
`ApprovalDenied` and no invocation. Inspection prints valid history but
exits **1** for a failed run. If the last confirmed fact is
`SkillInvocationStarted` without a result, reconcile with the host first:
this proves neither liveness nor a crash and is not permission to retry.
Use a new work directory only for an intentional new attempt.

This checks the literal export and nonblank declaration bytes, not TypeScript
correctness, package publishing, repository identity or independent attestation.
It never follows the export path or executes package scripts. Both files
must be regular, non-symlink files up to 4 MiB each. The default
`--check lock` remains a distinct workflow, never a fallback.

## Govern one existing check

Try the [package check](../../packages/sdk-python/examples/package_check/run.py)
from the Workflow OS source root after the installation above. It compares
the root name and version in `package.json` and `package-lock.json` (npm
lockfile with a root `packages[""]` entry). It does not run npm or package
scripts. The example expects trusted local files, not an untrusted checkout.

```sh
trial=$(mktemp -d)
example=packages/sdk-python/examples/package_check/run.py
python "$example" --work "$trial/run" start
```

To check another package, add `--repo /path/to/package` **before** `start`.
Keep the work directory new, private and outside that package. Start reads
two regular, non-symlink files (up to 4 MiB each), binds their SHA-256
digests into the workflow and pauses **before** calling the checker. This
creates declarations and local state under the work directory.

1. Run the printed `next_action` command. If the check is available, review
   the complete approval card, action and input hashes. Use `cancel` to leave
   the decision pending.
2. Choose `approve` or `deny` and provide a reason. Approval invokes the
   checker immediately on the reviewed bytes. Denial ends the run as
   failed without invoking it. A mismatched package also fails, but after
   invocation. Inspect the events to distinguish the two.
3. In a new process, use the same work directory and printed run ID:

```sh
python "$example" --work "$trial/run" inspect RUN_ID
```

**Lost the start output?** For a new example directory, omit the ID:

```sh
python "$example" --work "$trial/run" inspect
```

Before dispatch, `start` saves only the lookup ID in `--work`'s `run-id`
file. Inspection asks Core for the actual status and events. It does not
resume, approve or rerun anything. A saved ID does not prove the run started.
If inspection fails, preserve the directory and investigate; do not restart
on that basis. For older directories or a missing or damaged locator, use
`inspect RUN_ID` with the original ID. Keep the directory trusted and private.
`review` and `deny` always require an explicit ID. Use the original `--repo`
when reviewing another package.

**Repeated a command after losing a response?** If `start` finds an existing
work directory, it stops before reading the package, even if the inputs have
changed. Use the printed `inspect` command only if this is your original
trusted directory. If `review` or `deny` finds the decision already made,
it prints an inspection command with the explicit run ID instead of prompting.
These repeated commands exit **1** without starting work or submitting a
decision. That exit code describes the command, not the original run's outcome.

Look for one `SkillInvocationSucceeded` in a completed run. Inspection
does not require the original files or call the checker. Check the printed
status: a return to the shell with `waiting_for_approval` is not completion.
If inputs are missing or changed, review stops without asking for a decision.
Inspect the pending run. Restore the exact inputs to retry review, or use the
separate `deny RUN_ID` command with the same options to explicitly refuse it.
Use a new work directory for new inputs. A new start is a new operation, not a retry.

For this example, `review` and `deny` exit **3** when the preflight blocks,
you cancel, input closes, or your prompt is superseded. This process submitted
no decision. After each answer the example inspects the same run again.
If another reviewer has already decided, it discards the answer and prints
the observed status and an inspection command. Even `status: completed` with
exit **3** means the other process finished the work. Inspect that run instead
of starting another.

If you choose `approve`, the example checks the original presentation,
resume context and package bytes again before asking for a reason and
after you answer. If the inputs changed, it discards the answer, exits
**3** and prints an inspection command for the same run. It never switches
the check to the new bytes. Denial still requires a reason but does not
require the package files. These reads do not lock the gate while you type;
Core still checks the submitted decision and may reject a competing update.

An explicit denial or failed check exits **1**. A successful check exits **0**.
A successful `start` or `inspect` can exit **0** for a still-pending run.
Use the printed status and event trail to determine the outcome. The denial-only
view shows the entire original presentation as historical context. Its original
instructions are not current actions. You can only deny or cancel in this view.
If the project cannot validate or the proof is stale, restore valid context
or seek operator help; do not treat a failed decision as a denial.

Before displaying a prompt, `check_approval_context` reads the pending local
step, validates its persisted presentation and reconstructs the resume context
in Core. It does not grant access, invoke a handler, check external facts or
replace decision-time validation. The example checks the actual files separately.
The SDK limits presentation age to 24 hours. The workflow's `expires_after`
is [recorded metadata](../runtime/approvals.md#expiration), **not** an enforced
30-minute timer. This local example has no identity or revocation service.
Do not use it where those controls are required.

**What to adapt.** Keep your ordinary function free of SDK types. Declare
its input and output contract and policy, bind digests in the
[workflow template](../../packages/sdk-python/examples/package_check/check.workflow.yml.in),
and explicitly register a callback that checks the binding before calling
the function. The local reviewer label is not identity verification. The
host supplies the callback and snapshots; Core does not attest their
implementation or protect against a malicious host. Callback summaries
are ephemeral. The event trail is not a WorkReport or independent evidence
of a repository change.

### Integration baseline

Before the read-only preflight, one developer rehearsal on Apple Silicon with CPython 3.12 and a warm
Cargo cache used six declarative files (135 lines) and a 139-line Python
runner including the checker, input handling and review UI. Building the
native wheel took 8 min 57 s; installing that local wheel took 0.25 s.
With this repository's manifests in a disposable checkout and a synthetic
decision, start took 167 ms, review and execution 42 ms, and fresh-process
inspection 32 ms. After correcting the prompt for changed files, a second
run took 59, 34 and 29 ms respectively. Each run invoked the checker once
and recorded 14 events. The
[regression tests](../../packages/sdk-python/tests/test_package_check.py)
also reopen the terminal run with a callback registered and count zero
additional calls.

The printed review command carries the paths and run ID so a reviewer
need not reconstruct them. Most of the setup remains declarations and
glue. These are local measurements, not a latency guarantee,
a human onboarding time, help count or evidence of repeat use. They
exclude writing the integration and installing prerequisites. This
example uses the source SDK, not a feature of the published CLI archive.

### Prompt comparison

Two local runs of the same six synthetic cases used identical declarations,
policy and package files. A prompt is one call to Python's `input`, including
the reason. In the baseline, missing and changed files got a cancel response;
paired drift and policy drift got an attempted grant which Core rejected.

| Case | Prompts before / after | Events before / after | Checker calls before / after |
| --- | --- | --- | --- |
| Approve unchanged inputs | 2 / 2 | 14 / 14 | 1 / 1 |
| Deny unchanged inputs | 2 / 2 | 8 / 8 | 0 / 0 |
| Missing file | 1 / 0 | 6 / 6 | 0 / 0 |
| Changed bytes | 1 / 0 | 6 / 6 | 0 / 0 |
| Change both file and declaration | 2 / 0 | 6 / 6 | 0 / 0 |
| Referenced policy change | 2 / 0 | 6 / 6 | 0 / 0 |

Both decision paths kept their human decision and reason. In the four blocked
cases, the full event sequence stayed identical to the pending run in each
trial. This measures redundant prompts, not human time saved or proof of an
external outcome.

In a separate comparison, changing a file, removing it or changing the
referenced policy **while the card was open** reduced prompts from two to
one per case. All three runs retained the original six events and made
zero checker calls before and after the change. Drift during the reason
still took two prompts and made zero calls. Explicit denial after file
drift still took two prompts, recorded eight events and made zero calls.
Unchanged approval kept both prompts, 14 events and one call.

## The same fixture agent, without subprocesses

The [agent example](../../packages/sdk-python/examples/agent.py) keeps the
start, review, resume, and inspect flow of the CLI-based example. From the
repository root, with the package installed:

```sh
python packages/sdk-python/examples/agent.py \
  --project examples/github-repository-metadata-fixture start
```

Copy the resulting `run_id`, then use `review RUN_ID`, `resume RUN_ID`, and
`inspect RUN_ID` with the same project and state directory. By default the
example shows a run summary with status and the next step when known. Add
`--json` after `start`, `resume RUN_ID`, or `inspect RUN_ID` for the full
structured SDK result, including the snapshot and events. A saved presentation
is history, not permission to approve.

`review` checks the current gate, presentation proof and exact fixture context
before showing the full approval card. It checks the chosen path again before
asking for a reason. Core checks the actual decision separately. If a grant
is unavailable, inspect the original run. When the proof still permits a
refusal, the example also prints a `deny RUN_ID` command. That path displays
the historical card and accepts only denial or cancellation. It never needs
the missing fixture. A blocked prompt, cancellation or closed input exits
**3** without submitting a decision. A competing decision can still win.

In paired local source rehearsals with the same policy and synthetic answers,
changing the fixture, removing it or changing the policy name reduced prompts
from two to zero in each case. Each kept all six pending events and added
none. Unchanged grant and denial each kept two prompts, with nine and eight
events respectively. Neither decision by itself invoked the fixture adapter.
These are prompt counts, not time saved or evidence of a human pilot.

The embedding application's grant preflight is:

```python
from workflow_os import WorkflowOS

kernel = WorkflowOS(
    project_dir="examples/github-repository-metadata-fixture",
    state_dir=".workflow-agent-state",
    mode="github_repository_metadata_fixture",
)
run = kernel.run("example/github-repository-metadata-fixture")
kernel.check_fixture_approval_context(
    run.run_id, run.approval_id, presentation_id=run.presentation["presentation_id"]
)
print(run.run_id, run.status, run.presentation)
```

This mode uses the existing exact GitHub fixture composition, immutable fixture
commitment, proof-bound approval, SQLite state, and terminal replay. It reads no
credentials and performs no network call. It does not expose arbitrary GitHub
operations. It can inspect current-schema fixture state produced by the CLI
when explicitly pointed at that same state directory. Older SQLite schemas
must be upgraded separately with the documented CLI migration commands.

## Route a Python tool through Core

Local mode connects a Python callable to the existing Rust `SkillHandler`
interface. The workflow and skill must already be declared and validated in
YAML. Registration itself does not grant permission or activate a workflow.

```python
from workflow_os import WorkflowOS

kernel = WorkflowOS("examples/vertical-slice-approval", ".python-local-state")

def recommend(values: dict[str, str]) -> dict[str, str]:
    return {"summary": "Reviewed " + values["request"]}

kernel.register("local/rec", "v0", recommend)
run = kernel.run("ex/review")  # Callback has not executed: approval is required.
# Human-facing application displays run.presentation and obtains a decision.
run = kernel.approve(run.run_id, run.approval_id,
                     presentation_id=run.presentation["presentation_id"],
                     actor="user/reviewer", reason="Reviewed local recommendation")
print(run.outputs)  # Callback runs inside Core's approved execution path.
```

A replacement Python process reopens the same state directory, registers the
same trusted handlers, and uses the same run ID. Do not create a new run for an
old logical request merely because the harness restarted.

**Approval semantics differ by mode:** the existing local executor's
`approve()` operation also executes/resumes the approved local workflow. The
GitHub fixture composition grants approval first and executes on the next
`run()` call. This SDK preserves those Core semantics; it does not invent a
separate generic resume operation. An existing local `run()` projects/replays
state rather than redispatching interrupted arbitrary callbacks.

## API and result contract

- `WorkflowOS(project_dir, state_dir, mode="local", actor="system/python-agent")`
  pins explicit project/state paths and an audit actor label.
- `register(skill_id, version, handler)` accepts one synchronous callable per
  `local/` skill and version. Duplicate registration is rejected. Callbacks
  receive and return `dict[str, str]`, matching Core's current skill boundary.
- `validate()` uses the canonical Rust project validator.
  It does not open or create runtime state. Inspection opens an existing
  database read-only and does not take the SDK writer lock. SQLite may still
  maintain its [WAL coordination files](https://sqlite.org/wal.html#read_only_databases).
- `run(workflow_id, run_id=None)` starts or reopens the explicit declared work.
- `check_approval_context(run_id, approval_id, presentation_id=...)` checks
  local step context. `check_fixture_approval_context(run_id, approval_id,
  presentation_id=..., deny=False)` checks the GitHub metadata fixture
  instead. With `deny=True` it checks the pending gate and presentation
  only, never grant eligibility. Both use a read-only state connection and
  a 24-hour presentation age limit. Neither reserves a gate, verifies an
  external identity or revocation service, or replaces decision-time checks.
- `approve(run_id, approval_id, presentation_id=..., actor=..., reason=..., deny=False)`
  records the decision through Core using the exact presentation shown to the
  reviewer. The application is responsible for actually presenting the record
  and obtaining the human decision. A nonempty reason is required.
- `inspect(run_id)` and `status(run_id)` return the durable projection.
- `Run` exposes `run_id`, `status`, pending `approval_id`, full `presentation`,
  ordered `events`, `snapshot`, ephemeral callback `outputs`, and fixture
  `provider_posture`. Status/event serialization is Rust's preview contract.
- `WorkflowError.code` preserves a stable kernel/binding error code. Callback
  exception messages and tracebacks are not copied into durable evidence.

Callback outputs are returned to the current caller for convenience; they are
not durable report artifacts. Terminal replay returns no old callback payload.
A callback may run and then fail output validation; outputs are not proof of
successful completion. Check the kernel status and events. Persist sensitive
application results outside the audit log under an application-owned contract.

Local mode rejects project-level governance profiles instead of silently
ignoring authoritative-execution requirements it does not implement. Use an
explicitly supported Core composition for advanced governance or providers.

## Trust and concurrency boundary

This is a synchronous, trusted-host embedding API, not a sandbox or an
untrusted Python plugin runtime. Python and native code share a process and OS
permissions. Registered handlers remain `RegisteredUnattested`; a matching
skill version does not attest callback bytecode, dependencies, or credentials.
Do not grant an untrusted model arbitrary callback registration, project
mutation, state mutation, direct provider access, or the approval API.

The application must display the entire returned approval presentation and
collect a real human decision. Persisting the presentation records the SDK's
handoff to the application; it does not prove an authenticated human viewed a
UI. Actor strings are audit labels, not identity authentication.

One SDK operation per state directory is admitted at a time using a
nonblocking file lock. Concurrent/reentrant calls fail with `python.state.busy`
rather than waiting while holding the Python interpreter lock. This serializes
cooperating SDK callers only; CLI and other Core users do not take this wrapper
lock. Do not mix concurrent writers from those surfaces. Core retains its own
backend checks. In-process callbacks cannot be forcibly killed or timed out by
this wrapper and may block the caller. No asyncio integration is provided.

No generic provider writes, arbitrary-tool interception, cross-process callback
attestation, recovery from uncertain external effects, or production readiness
is claimed. Existing local callback execution is not an exactly-once external
side-effect protocol. Never retry an uncertain external write based solely on
this local SDK's result.

## Validation

With the native package installed, from the repository root:

```sh
python -m unittest discover -s packages/sdk-python/tests -v
cargo fmt --all --check
cargo clippy -p workflow-python --all-targets -- -D warnings
```

The tests exercise real Rust approval/denial, restart projections, immutable
input drift, callback failures, missing handlers, reentrancy, terminal replay,
and fixture execution with Python subprocess entry points disabled. Approvals
in tests are explicitly synthetic. The example itself requires human input.
