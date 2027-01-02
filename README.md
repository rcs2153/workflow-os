# Workflow OS

[![CI](https://github.com/rcs2153/workflow-os/actions/workflows/ci.yml/badge.svg)](https://github.com/rcs2153/workflow-os/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/rcs2153/workflow-os?include_prereleases)](https://github.com/rcs2153/workflow-os/releases)
[![License](https://img.shields.io/github/license/rcs2153/workflow-os)](LICENSE)

**Delegate more work to AI agents without losing track of what happened.**

An agent submits an approved change and disappears before recording the
result. The next person on call needs to know: did the change land?
Can they check the target? Are they allowed to send it again?

Workflow OS is an open-source, local-first governance kernel for AI agents.
Keep your runner. Route one action through the kernel to check policy,
record decisions and recover the run without the original chat. A missing
acknowledgement is **not** permission to retry.

**Agent executes. Workflow OS governs.**

## Built with Workflow OS

We use Workflow OS to govern its own development. When
[eliasdefaria contributed the native Python SDK](https://github.com/rcs2153/workflow-os/pull/918),
he used the kernel to record approval for the implementation. The same PR
documents a separate approval for the maintainer's follow-up changes.

The kernel recorded decisions. People and agents edited code, ran checks
and used Git and GitHub. Permission to implement did not grant permission
to merge or publish. [See separate implementation and PR approvals](https://github.com/rcs2153/workflow-os/pull/1040)
or [explore this repository's workflows](dogfood/workflow-os-self-governance).

| Start here | What you get |
| --- | --- |
| [Install the CLI](#install-and-try-it) | Validate a repository and inspect a real local WorkReport. No compiler required. |
| [Embed the experimental Python SDK](docs/sdk/python.md) | Register a trusted Python function with Rust Core in process. Separate source build, policy and state. |

[Examples](examples/README.md) · [Product contract](docs/user-guide/current-product-contract.md) · [Manifesto](MANIFESTO.md) · [Strategy](STRATEGY.md)

## Install And Try It

Published preview archives and checksums are available for macOS arm64 and
Linux x86-64 musl on the [preview.2 release](https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.2).
Match the archive to its [published SHA-256](docs/release/0.4.0-preview.2_PUBLICATION.md#verified-public-downloads),
extract it, then run these commands **inside the extracted directory**:

```sh
./install.sh
export WORKFLOW_OS="$HOME/.local/bin/workflow-os"
"$WORKFLOW_OS" --version
```

In a disposable copy of a repository without Workflow OS, preview the
proposed files. Continue only if you want the scaffold. It preserves existing
unmanaged `AGENTS.md` guidance.

```sh
cd /path/to/your-repository
"$WORKFLOW_OS" init-repo-governance --agent codex --dry-run
"$WORKFLOW_OS" init-repo-governance --agent codex
"$WORKFLOW_OS" validate
"$WORKFLOW_OS" first-run
```

`first-run` reads bounded repository metadata and suggests procedures.
It does not activate recommendations or start a run. To check the generated
Workflow OS project and persist a local WorkReport:

```sh
"$WORKFLOW_OS" first-run --write-report-artifact
```

A qualifying run completes without a human prompt. Save the printed
`run_id`. In the same project, replace `YOUR_RUN_ID` with that value:

```sh
"$WORKFLOW_OS" inspect YOUR_RUN_ID
```

Look for the completed run and one report. This checked project
configuration, **not** the repository's tests. If the run paused, inspect
the unmet requirement instead of starting over. To analyze changed metadata,
intentionally start a new report **without** `--run-id`. An exact retry
returns the old completed result, including for preview.2's suggested
`launch-first-run-v1`.

**Preview.2 authoring notice:** a non-authorizing steward review can display
contradictory `approval_allows` wording. `not_authorized` means no promotion
authority. Keep the draft inactive. The [source correction](docs/release/0.4.0-preview.2_PUBLICATION.md#shipped-authoring-review-limitation)
is not in the archive. Check its manifest, not just the version string.

## See The Kernel Work

Try the [Python type-export check](docs/sdk/python.md#after-scaffolding-a-second-local-action)
on a package without a lockfile. Approve one snapshot pair and the checker
runs once. In a separate trial, change an input before review. The checker
must not run. A refusal is useful evidence, not an obstacle to bypass.

The [offline GitHub fixture](examples/github-repository-metadata-fixture/README.md)
works differently. Approval leaves the run **Running**. From that example
directory, use the original ID to run the read and inspect the outcome:

```sh
"$WORKFLOW_OS" run example/github-repository-metadata-fixture --run-id YOUR_RUN_ID
"$WORKFLOW_OS" inspect YOUR_RUN_ID
```

Expect recorded adapter events, not a live GitHub call or a WorkReport.
[Try all five scenarios](examples/README.md), including an interrupted
invocation with no confirmed outcome.

## How It Works

```text
Person, agent or automation using an existing runner
                   | explicit CLI or native SDK call
                   v
            Workflow OS kernel <----> durable run state
          policy, checks, approval       |
                   | if admitted         | inspect from another process
                   v                     v
       Registered handler or adapter   Operator / reviewer
                   |
                   v
       Local inputs or supported target
```

Workflow OS checks work routed through supported paths. It does not intercept
arbitrary tool calls. The executor performs the action. The kernel records
the result it receives. An invocation start alone cannot prove what a
target accepted. An operator may need a separate, authorized observation
before deciding whether to proceed, wait, reconcile or stop.

For platform teams, this keeps three decisions distinct:

- **Procedure:** who can define, review, promote or retire this workflow?
- **Invocation:** was this exact action allowed on these inputs, and is it still allowed?
- **Outcome:** what was attempted, what was recorded and what did the target independently confirm?

Keeping those distinctions through interruption is **continuity of authority**.
A [replacement executor](docs/implementation-plans/durable-authority-continuation-profile-plan.md)
needs current authority. A transcript, prior approval, run ID or signature
cannot grant it.

## Evidence And Status

| Scope | What you can rely on |
| --- | --- |
| [Published CLI preview](https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.2) | Local onboarding, policy gates, approvals, durable history and governed project-validation reports on the generated path. |
| Experimental source integrations | [Python callbacks](packages/sdk-python/README.md) embed Rust Core. [TypeScript](packages/sdk-typescript/) supports contract authoring, not another executor. |
| Storage | The CLI uses local files by default. SQLite migration and activation are explicit. Shared PostgreSQL has separate conformance and single-tenant no-write hosted tests, not production availability guarantees. |
| Demonstrated, not bundled | An evaluator-built Codex-to-LangGraph trial used synthetic identities. Denial and changed facts stopped the bounded effect. |
| Planned proof | [Codex to Claude Desktop](ROADMAP.md#cross-harness-exit-criteria): distinct authenticated principals, one accepted effect, interrupted acknowledgement and independent reconciliation without resending. Not yet accepted. |

See [public download verification](docs/release/RELEASE_PROCESS.md#public-download-evidence),
[reproducible checks and limits](examples/README.md#evidence-and-limits)
and the [current product contract](docs/user-guide/current-product-contract.md).

## Why Workflow OS

Memory and traces preserve context; workflow engines preserve execution
progress; sandboxes constrain runtime access. Workflow OS preserves current
work authority and effect truth across replacement. These layers can compose
with substrates such as [Temporal](https://docs.temporal.io/durable-execution)
and [OpenShell](https://docs.nvidia.com/openshell/about/architecture); neither is
a bundled dependency or a shipped interoperability claim.

Most agent infrastructure governs one layer of the problem:

| Category | What it does well | What Workflow OS adds |
| --- | --- | --- |
| Agent frameworks and graph orchestrators | Run model loops, tools, handoffs, and durable execution | A separate authority boundary that does not require every reasoning or execution edge to be encoded in a graph |
| Sandboxes and security runtimes | Contain processes, files, networks, credentials, and tool access | The work-level contract that explains why execution was authorized, which evidence was required, and what the result may claim |
| Action-governance runtimes and gateways | Enforce identity, capability, policy, and approval around individual agent actions | A repository-adoptable contract spanning declared work, immutable inputs, required evidence and checks, side-effect accounting, terminal WorkReports, and lawful continuation |
| Policy and authorization engines | Decide whether a principal may perform an action | Durable workflow identity, approval context, evidence and check obligations, side-effect records, and terminal reporting |
| Observability and evaluation platforms | Trace, inspect, score, and debug what ran | Fail-closed decisions before material actions plus an assurance-labeled record of what was approved and completed |
| Workflow OS | Governs the complete unit of work across those layers | One inspectable chain from declared intent and authority to evidence references, side-effect records, outcome, WorkReport, and next permitted action |

This makes Workflow OS complementary to agent SDKs, deterministic workflow
engines, policy systems, observability platforms, and sandboxes. Those systems
can execute, contain, authorize, or observe individual parts of a run. Workflow
OS keeps the governed work contract durable across them.

The distinction is deliberate:

- **Govern the work, not the model loop.** Agents may plan and adapt without
  forcing every internal decision into a brittle graph.
- **Authority is not a prompt.** Scope, policy, approval, and capability state
  live outside model context and are reassessed at material boundaries.
- **A trace is not proof of permission.** Events are connected to the exact
  workflow, immutable inputs, checks, approvals, side-effect records, and
  evidence references whose assurance remains explicit.
- **Completion is a governed claim.** A WorkReport records what happened, what
  did not happen, what remains incomplete, and what may happen next.
- **Low risk does not mean no record.** Proportional governance can proceed
  quietly while preserving an inspectable governance and evidence-reference
  trail.

## What Is Implemented

- Deterministic YAML loading and validation.
- Sequential multi-step local workflows.
- Immutable run inputs and approval-resume integrity.
- Policy decisions and proof-bound approvals.
- Durable event history, retries, escalation, cancellation, and rehydration.
- Evidence references, side-effect records, and terminal WorkReports, with
  path-specific assurance and explicit local storage-owner limits.
- Proportional governance: quiet capture, visible disclosure, approval, or
  denial.
- Scoped capability, current-authority, required-context, and check models.
- Local filesystem, SQLite continuity, and PostgreSQL state implementations.
- Fixture-first read-only GitHub, Jira, and GitHub Actions adapters, with
  opt-in live reads for documented operations.
- Narrow, explicit GitHub sandbox write paths for pull-request comments and
  managed draft pull requests, not general provider automation.
- A single-tenant hosted no-write alpha and optional OpenShell boundary.

Not every Core capability is exposed through the CLI. The
[Current Product Contract](docs/user-guide/current-product-contract.md)
distinguishes public execution paths from reviewed internal foundations.

## Current Boundaries

The strongest supported path is local governed execution with durable evidence and WorkReports.
The hosted API/worker is a single-tenant no-write alpha, not production hosting.
External writes are limited to explicit GitHub sandbox paths for PR comments and managed draft PRs.
Side-effect governance is implemented on documented paths; it is not general provider automation.

Workflow OS is not an agent runtime, prompt router, agent swarm, CI system, or
general automation engine. The current preview does not provide production
multi-tenant hosting, enterprise identity administration, broad provider
writes, arbitrary shell execution, or proof that caller-asserted work happened.

Missing handlers, unsupported authority, and ambiguous actions fail closed. A
model or schema in the repository is not a runtime capability until a tested
execution path enforces it.

Evidence assurance is path-specific. Content-bound dispatch proves which
selected executable bytes and request were used; it does not authenticate an
operator-selected executable as an official validator. Supported WorkReport
stores enforce exact artifact identity and a retained complete-body commitment
across accepted read, inspect, recovery, reconciliation, and replay paths. That
detects report-only substitution while the local anchor remains intact; local
storage still does not provide cryptographic tamper evidence against an owner
who can rewrite both record and anchor. See the [Current Product
Contract](docs/user-guide/current-product-contract.md) for the exact trust
boundary.

## Use It With An Agent

Give the coding agent one operating instruction:

```text
Use Workflow OS as the governing layer for this task.
Treat kernel state, not conversation history, as authoritative.
Execute only the work currently authorized by the kernel.
Do not bypass validation, policy, approval, evidence, check, or scope failures.
At closure, report checks, evidence, side effects, incomplete work, and the
kernel-authorized next action.
```

The agent still edits files and uses ordinary tools unless a reviewed Workflow
OS handler owns that execution. Workflow OS governs the work; an instruction
file alone does not give the kernel control of the agent.

## Read Next

- [Manifesto](MANIFESTO.md): what people should be able to delegate and verify.
- [Strategy](STRATEGY.md): why start with one existing action and how we will
  measure whether teams use it again.
- [Current Product Contract](docs/user-guide/current-product-contract.md): the
  implemented, experimental, and unavailable product surfaces.
- [Agent Harness Quickstart](docs/user-guide/agent-harness-quickstart.md): using
  Workflow OS with a coding agent.
- [Workflow OS Explainer](docs/concepts/WORKFLOW_OS_EXPLAINER.md): architecture
  and execution model.
- [Engineering Standard](docs/ENGINEERING_STANDARD.md): invariants for changing
  the kernel.
- [Roadmap](ROADMAP.md#active-delivery-queue): current priorities and gates.
- [Delivery history](DELIVERY_HISTORY.md): prior decisions and supporting evidence.

## Repository

```text
crates/workflow-core/    canonical Rust kernel
crates/workflow-cli/     local CLI and onboarding
crates/workflow-hosted/  single-tenant hosted alpha
packages/sdk-python/     experimental native Python bindings and examples
packages/sdk-typescript/ spec-authoring helpers
examples/                evaluation paths and evidence limits
dogfood/                 this repository's governed workflows
docs/                    contracts, architecture, plans, and reports
```

The `dogfood/` workflows govern development of Workflow OS itself. They are
reference implementations, not defaults installed into downstream projects.

### Build From Source

- Rust stable
- Node.js 20 for repository checks and SDK development

Build the current CLI from source:

```sh
git clone https://github.com/rcs2153/workflow-os.git
cd workflow-os
cargo build --release -p workflow-cli --bin workflow-os
export WORKFLOW_OS="$PWD/target/release/workflow-os"
```

## Develop

Building the locked Rust workspace, including native Python bindings, requires
Rust 1.89 or newer. Native release packaging retains its separately pinned
toolchain and bundles SQLite; it does not depend on the system SQLite version.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm ci
npm run check
npm run check:integrations
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and
[SECURITY.md](SECURITY.md) before opening a change or reporting a vulnerability.

## License

Apache License 2.0. See [LICENSE](LICENSE).
