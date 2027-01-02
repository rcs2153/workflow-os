# Agent Harness Quickstart

**Agent executes. Workflow OS governs.** Start with a local project check
that can finish without interrupting you. Your agent still owns ordinary
edits and tool calls. Adding instruction files does not intercept them.

## One-Minute Setup

[Verify and install the preview.2 archive](../../README.md#install-and-try-it).
From a disposable copy of your own repository, without a Workflow OS
project, use the installed binary. Change the absolute path if you chose
a different installation directory.

```sh
export WORKFLOW_OS="$HOME/.local/bin/workflow-os"
"$WORKFLOW_OS" --version
"$WORKFLOW_OS" init-repo-governance --agent codex --dry-run
```

Review the proposed files before continuing. The scaffold preserves unmanaged
`AGENTS.md` guidance. No source checkout, SDK or `dg/*` workflow is required.

```sh
"$WORKFLOW_OS" init-repo-governance --agent codex
"$WORKFLOW_OS" validate
"$WORKFLOW_OS" first-run
```

The summary uses bounded metadata. Recommendations are inactive. For
a **new** analysis with a real local WorkReport, run:

```sh
"$WORKFLOW_OS" first-run --write-report-artifact
```

Save the run ID. In the same project, substitute it for `YOUR_RUN_ID`:

```sh
"$WORKFLOW_OS" inspect YOUR_RUN_ID
```

A qualifying quiet success shows a completed run with one report. Check
the actual result before continuing. This validates the Workflow OS project,
not the application's test suite. The [optional mock approval demo](../../examples/vertical-slice-approval/README.md)
is separate; mock completion does not establish application work.

**Preview.2:** if a steward decision says `not_authorized`, leave the draft
inactive even if the wording conflicts. See the [shipped limitation](../release/0.4.0-preview.2_PUBLICATION.md#shipped-authoring-review-limitation).

## When To Use This

Use this path to review what an agent should check, what remains unassigned
and which procedures you might want to adopt. A replacement must inspect the
same run before acting. A prompt summary cannot renew a permission. See
[process replacement](../../examples/vertical-slice-approval/README.md#recover-from-a-new-process)
or [govern a Python function separately](../sdk/python.md).

The explicit report command binds
the bounded first-run analysis and one-use local request to the immutable
run, executes the declared authoritative project-validation profile, and lets
Core select quiet, visible, approval-required, or denied posture. Exact
complete low-risk facts can persist one create-only report artifact without a
human interruption or approval records. Any approval minimum or incomplete,
changed, or unsafe fact remains blocking or denied. It does not run repository
build, test, lint, or typecheck commands; read arbitrary source; use mock
output as evidence; call providers; or create external side effects.

**New analysis or historical result?** Without `--run-id`, every explicit
report command starts a new run, even if metadata is unchanged. Save the
printed ID. Use `workflow-os inspect <run-id>` to read history without
executing anything. For an exact retry use
`workflow-os first-run --write-report-artifact --run-id <run-id>` with
the original ID. A completed run returns the original analysis, even if
the current recommendations differ. This includes the `launch-first-run-v1`
ID suggested in preview.2. Omit the ID to intentionally check current facts.

## Alternative scaffold settings

These are alternatives for new projects, not steps to repeat on your existing project.
The scaffold includes the fixed project-validation and
authoritative observe-and-report path by default. The positive compatibility
spelling produces the same scaffold:

```sh
"$WORKFLOW_OS" init-repo-governance --authoritative-governance
```

The explicit legacy scaffold remains available through:

```sh
"$WORKFLOW_OS" init-repo-governance --no-authoritative-governance
```

Scaffolding does not execute, infer repository commands, or authorize
providers or writes. Later runs from the default scaffold use the accepted
authoritative disclosure, approval, WorkReport, and artifact gates.

## Workflow OS contributors only

Stop here for downstream adoption. The rest of this guide describes the
Workflow OS source checkout, not commands to run in your own project.
For material work use the [governed phase runner](self-governed-build-benchmark.md);
the underlying workflow examples below do not replace its gate or proof requirements.

From the Workflow OS source root, build the local CLI:

```sh
cargo build -p workflow-cli --bin workflow-os
```

Validate the self-governance dogfood project:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  validate
```

Start a governed dogfood run using a temporary state directory:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-self-governance-state \
  --mock-all-local-skills \
  run dg/d
```

The run should pause for approval. Copy the `run_id` and `approval_id`.

For PR preparation or conflict-avoidance work, use the PR hygiene workflow instead:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-pr-hygiene-state \
  --mock-all-local-skills \
  run dg/pr
```

That workflow governs main-sync disclosure, hot-file risk scoping, validation disclosure, conflict-resolution disclosure, and PR readiness reporting. It does not run git, inspect GitHub, resolve conflicts, push branches, or open PRs.

For accepted implementation phases, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-implementation-state \
  --mock-all-local-skills \
  run dg/implement
```

For maintainer review phases, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-review-state \
  --mock-all-local-skills \
  run dg/review
```

For runtime-composition phases, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-runtime-composition-state \
  --mock-all-local-skills \
  run dg/runtime-composition
```

For focused blocker fixes, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-blocker-fix-state \
  --mock-all-local-skills \
  run dg/blocker
```

For release hygiene phases, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-release-hygiene-state \
  --mock-all-local-skills \
  run dg/release
```

For merged-branch cleanup readiness, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-branch-cleanup-state \
  --mock-all-local-skills \
  run dg/branch-cleanup
```

That workflow governs branch inventory, deletion-candidate review, explicit cleanup approval, post-cleanup validation, and cleanup reporting. It does not run git, delete branches, inspect GitHub, force-push, or bypass branch protection.

For recommendation-only workflow discovery, use:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-workflow-discovery-state \
  --mock-all-local-skills \
  run dg/workflow-discovery
```

That workflow governs discovery of repeated work patterns, missing gates, overlap/conflict risk, workflow split/merge/retirement candidates, stewardship approval, and recommendation handoff. It does not generate workflow files, register workflows, mutate specs, modify roadmap state, inspect GitHub, or approve itself.

These workflows govern the lifecycle and approval/checkpoint posture. They do not execute repository edits, validation commands, GitHub operations, or PR actions on behalf of the agent.

They are also not community defaults. Use them to understand the pattern; do not copy them blindly into a downstream repository.

## Copy/Paste Agent Prompt

Paste this into Codex, Claude Code, or another coding agent in the repository:

```text
You are working in this repository with Workflow OS installed locally.

Use Workflow OS as the governing layer for this task.

Before making changes:
1. Read the repository engineering standard and relevant roadmap/planning docs.
2. Validate the Workflow OS project or the relevant Workflow OS dogfood project.
3. Start or resume the appropriate governed workflow when the task requires it.
4. Treat workflow approvals as mandatory checkpoints.
5. Do not bypass failed validation, denied policy, missing approvals, failed checks, or explicit scope limits.

While working:
1. Stay inside the approved phase scope.
2. Do not invent workflow state, approvals, evidence references, audit events, work reports, validation results, or command outputs.
3. Do not claim runtime automation, write support, hosted execution, recursive agents, or agent swarms unless those are explicitly implemented and reviewed.
4. Use existing Workflow OS commands, tests, and docs as the source of truth.
5. Preserve deterministic validation, durable state, auditability, and human approval boundaries.

Before finishing:
1. Run the validation commands required by the phase.
2. Report completed scope, explicitly deferred scope, validation results, and the recommended next phase.
3. If a governed run was used, include the run status and approval/checkpoint context.
```

## Approve The Kernel Checkpoint

When the kernel pauses, approve with a bounded reason:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-self-governance-state \
  --mock-all-local-skills \
  approve <run-id> <approval-id> \
  --actor user/dogfood-reviewer \
  --reason reviewed-governance-task
```

Inspect the completed run:

```sh
target/debug/workflow-os \
  --project-dir dogfood/workflow-os-self-governance \
  --state-dir /tmp/workflow-os-self-governance-state \
  inspect <run-id>
```

## What The Agent Should Do

The agent should:

- use Workflow OS as the governance wrapper;
- keep useful automation moving inside the approved boundaries;
- keep the work phase-bounded;
- ask for approval when the governed workflow requires it;
- gather and cite evidence through implemented Workflow OS surfaces where available;
- run requested local checks outside the kernel unless a real handler is explicitly registered and reviewed;
- produce a structured implementation or review report;
- distinguish implemented behavior from planned or deferred behavior.

## What The Agent Must Not Do

The agent must not:

- treat YAML authoring as the entire Workflow OS experience;
- treat Workflow OS as a brittle graph that must model every internal agent edge;
- bypass Workflow OS validation, policy, approvals, or failed checks;
- mutate workflow state manually;
- fabricate run IDs, approval IDs, evidence references, audit events, or reports;
- claim automatic local check execution when only explicit/manual checks are available;
- claim production self-hosting;
- frame Workflow OS as recursive agents, agent swarms, or arbitrary multi-agent orchestration;
- claim write-capable adapters, hosted runtime, production backend, or Level 3/4 autonomy.

## Setup Helper

Use the scaffold helper to create or update local agent instruction files:

```sh
workflow-os init-agent-harness
```

The command generates `AGENTS.md` and `.workflow-os/agent-harness-prompt.md`. Existing Workflow OS managed blocks are updated in place. If `AGENTS.md` already contains repository-specific guidance, Workflow OS preserves that content and appends or updates only the managed Workflow OS block. Other unmanaged scaffold targets still fail closed unless `--force` is supplied.

This helper is explicit and safe: no silent command execution, no workflow runs, no approvals, no local check execution, no handler registration, no writes, no hosted behavior, no schema change, and no default Level 3/4 autonomy.

The command is documented in [Agent Harness CLI Scaffold Plan](../implementation-plans/agent-harness-cli-scaffold-plan.md) and [CLI init-agent-harness](../cli/init-agent-harness.md). Dogfood and adoption review planning is documented in [Agent Harness Scaffold Dogfood And Adoption Plan](../implementation-plans/agent-harness-scaffold-dogfood-adoption-plan.md). The root `AGENTS.md` and this quickstart remain the canonical human-readable setup path.

This helper is not the existing-repo governance scaffold. It does not create `workflow-os.yml`, workflows, policies, skills, or a runnable Workflow OS project for a normal repository. Use `workflow-os init-repo-governance` for the current minimal in-repo project scaffold.

Both commands report byte-identical targets as `unchanged` and leave them
untouched. A dry run lists only pending changes as `would_write`; a live run
reports actual file writes as `created_or_updated`.

## Future Hook Layer

The scaffold is a human/agent orientation layer: useful for declaring conventions, expectations, and structure, but not itself an enforcement layer.

The next maturity layer is governed hooks: deterministic, named checkpoints that the harness invokes before or after important phases of work. Hook integration is planned in [Agent Harness Hook Integration Plan](../implementation-plans/agent-harness-hook-integration-plan.md), the first hook contract model is implemented as vocabulary and validation only, and the in-memory invocation helper model is implemented for explicit context validation. Hook audit/event semantics planning is documented in [Agent Harness Hook Audit/Event Semantics Plan](../implementation-plans/agent-harness-hook-audit-event-semantics-plan.md), and the hook audit record core model is implemented as model-only vocabulary and validation. Runtime hook execution is not implemented yet.

Future hooks should make governance less dependent on the agent remembering prose instructions. They should not silently enable command execution, workflow runs, approvals, local checks, writes, hosted behavior, recursive agents, agent swarms, or Level 3/4 autonomy.
