# Changelog

All notable changes to Workflow OS will be documented in this file.

This project follows the versioning policy in [docs/release/SEMVER.md](docs/release/SEMVER.md).

## Unreleased

- Separate new first-run analysis from exact retry and historical inspection.
- Correct the steward review wording for non-authorizing decisions and explain
  missing draft fields. These fixes are not in the preview.2 downloads.
- Add an experimental native Python SDK for in-process Rust Core calls,
  explicitly registered local Python callbacks, and the existing GitHub
  repository-metadata fixture approval path. No subprocess, live provider
  expansion, sandbox, or Python package publication is implied.
- Add local approval examples for a lockfile comparison and a type-export
  check, with separate declarations and state outside the adopter's project.

## 0.4.0-preview.2 - Developer Prerelease

Published December 19, 2026 (UTC) from `52528f2a`. Use this
[prerelease](https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.2)
for the dependency remediation since preview.1. The [publication record](docs/release/0.4.0-preview.2_PUBLICATION.md)
identifies the verified macOS arm64 and Linux x86-64 musl archives and checksums.

**Known limitation:** a steward decision marked `not_authorized` does not
allow promotion, even if `approval_allows` suggests otherwise. Leave the
draft inactive. The source build and the download can display the same
version. Check the archive manifest and checksum to identify the download.

## 0.4.0-preview.1 - Governed Authority And Repository Adoption Preview

Published as a [separate prerelease](docs/release/0.4.0-preview.1_RELEASE_CHECKLIST.md)
from `7c5e5801` without moving the `v0.3.0-preview.1` tag. Superseded by
preview.2 for new installations.

### Added

- Proof-backed approval presentation, delegated authority projection, scoped
  capabilities, current-fact reassessment, and fail-closed resume integrity.
- Authoritative continuation context, source coverage, replacement-executor
  delivery, and bounded post-compaction understanding foundations.
- Existing-repository metadata discovery, concise first-run posture, concrete
  workflow recommendations, inactive authoring drafts, stewardship,
  promotion, catalog inspection, repair proposals, and archival.
- A real first-run report-artifact path with authoritative project validation,
  durable WorkReport evidence, and terminal replay.
- Shared PostgreSQL state, hosted recovery, trusted-host execution boundaries,
  and narrow GitHub fixture/write proofs with explicit product limits.

### Changed

- All Rust crates, npm packages, CLI version output, active provider user
  agents, and current product documentation align on `0.4.0-preview.1`.
- Active GitHub, Jira, GitHub Actions, and draft-PR provider user agents derive
  from the Rust crate version instead of manually synchronized literals.
- Fresh-clone top-level validation no longer depends on an ambient debug
  binary for non-executing dogfood helper dry-runs.

### Compatibility And Boundaries

- This remains a v0 preview with experimental Rust, CLI JSON, state, schema,
  SDK, hosted, and adapter contracts.
- The release does not claim production hosting, broad provider writes,
  arbitrary repository command execution, enterprise identity, an autonomous
  scheduler, agent swarms, or Level 3/4 autonomy.
- Historical `0.3.0-preview.1` records and public release identity remain
  immutable evidence.

## 0.3.0-preview.1 - Governed Execution And Continuity Preview

This release advances Workflow OS from a local/read-only foundation into a
composed governed-execution preview. It remains intended for evaluation and
development, not production deployment.

### Added

- Governed sequential multi-step execution with immutable run bundles,
  restart-safe event history, bounded retry/escalation, and fail-closed
  approval resume.
- Proof-bound approval presentation, current-authority reassessment, scoped
  capability and required-context models, and proportional-governance routing
  across quiet capture, visible disclosure, blocking approval, and denial.
- EvidenceReference, SideEffect, WorkReport, report-artifact, authority-receipt,
  and referential-integrity foundations with explicit report-bearing paths.
- Existing-repository onboarding, bounded first-run analysis, workflow
  recommendations, inactive draft authoring, stewardship, promotion, catalog,
  archive, and repair-preview commands.
- A distinct first-run quiet-success report-artifact workflow that performs a
  real bounded analysis and authoritative project-validation check without
  fabricating approval proof.
- Local filesystem state inspection, explicit SQLite migration/activation,
  PostgreSQL shared-state conformance, and durable execution-continuity models.
- Reviewed private trusted-host no-write execution compositions, fixed local
  check profiles, typed waits, execution windows, yields, and bounded
  redispatch helpers.
- Single-tenant no-write hosted alpha surfaces and optional OpenShell no-write
  provider contracts.
- Narrow, explicit GitHub sandbox proofs for pull-request comments and managed
  draft pull requests; these are not general write-capable adapters.

### Changed

- The public product framing now centers the kernel contract: agent executes;
  Workflow OS governs identity, policy, authority, evidence, checks,
  approvals, side effects, events, reports, and lawful continuation.
- Approval and continuation paths increasingly derive decisions from durable
  kernel state instead of conversation memory or caller-selected posture.
- First-run onboarding preserves existing agent guidance by default and
  separates real bounded posture analysis from the mock approval/audit demo.
- Rust crate, CLI, local-host, hosted-alpha, and TypeScript package versions
  move together to `0.3.0-preview.1`.

### Compatibility And Migration

- This is a v0 minor preview with intentional Rust API and experimental CLI
  JSON evolution since `0.2.0-preview.1`; consumers must review the current
  product contract and rebuild against this release.
- No automatic persisted-state migration is claimed. Preserve old preview
  state as evidence and prefer fresh state for evaluation. Filesystem-to-SQLite
  migration is explicit, staged, verified, and separately activated.
- Existing generated repository scaffolds can be upgraded additively with
  `workflow-os init-repo-governance`; conflicting customized files still fail
  closed rather than being overwritten.

### Limitations And Non-Goals

- No production multi-tenant service, HA/SLO posture, enterprise identity,
  broad scheduler, recursive agents, agent swarms, or Level 3/4 autonomy.
- No arbitrary repository command execution by default and no general
  write-capable GitHub, Jira, CI, SaaS, or HTTP adapter product.
- Hosted, OpenShell, trusted-host, PostgreSQL, and provider-write surfaces are
  bounded alpha/proof paths, not production support claims.
- CLI JSON, local state layouts, public Rust construction surfaces, schemas,
  and TypeScript ergonomics remain preview contracts.
- `serde_yaml` remains accepted only for trusted local specs; malicious remote
  YAML hardening is not claimed.

## 0.2.0-preview.1 - Public Read-Only Integration Preview

This release posture adds a narrow public preview for read-only GitHub, Jira, and GitHub Actions / CI integration capability.

It is not production-ready, not hosted, not distributed-runtime-ready, not write-capable, and not Level 3/4 autonomy-ready. Live provider use is opt-in. Normal CI remains fixture-first and credential-free.

### Added

- GitHub read-only adapter preview with fixture and opt-in live-client paths for repository metadata, default branch, file content references, pull request metadata, pull request diff summaries, changed files, comments, and check-run summaries.
- Jira read-only adapter preview with fixture and opt-in live-client paths for issue metadata, summary, description references, comments, status, priority, labels, assignee/reporter display data, and project metadata.
- GitHub Actions / CI read-only adapter preview with fixture and opt-in live-client paths for workflow run metadata, job summaries, check summaries, failure summaries, log references, and bounded redacted log excerpts.
- Adapter telemetry mapping for controlled fixture-backed examples into local runtime-visible adapter audit and observability telemetry records.
- GitHub, Jira, and GitHub Actions maintainer live smoke evidence for one narrow read path per provider family.
- Read-only integration setup, token-scope, live-smoke, troubleshooting, and preview-readiness documentation.

### Limitations And Non-Goals

- GitHub live smoke exercised `octocat/Hello-World` repository metadata, not the approved `rcs2153/workflow-os` repository.
- GitHub Actions live smoke exercised workflow run metadata only.
- Jira live smoke exercised issue metadata only.
- Jira sandbox API token rotation is recommended because a sandbox token was pasted into the local evaluation thread.
- Adapter telemetry is local/runtime-preview telemetry, not production telemetry export.
- Redaction is deterministic preview redaction, not enterprise DLP.
- No generic live adapter execution from arbitrary workflow specs exists.
- No write-capable GitHub, Jira, CI, generic HTTP, webhook, OAuth, hosted, distributed-worker, production-backend, production-telemetry-export, domain-pack, or Level 3/4 autonomy behavior is included.

## 0.1.0-preview.1 - v0 Local Kernel Preview

This is the first public preview posture for Workflow OS: a local-first kernel preview, not a production enterprise runtime or adapter-complete framework.

### Implemented Kernel Capabilities

- Rust-owned canonical core primitives, identifiers, diagnostics, errors, timestamps, content hashing, and redaction helpers.
- Versioned YAML project/spec loading for `workflow-os.yml`, workflows, skills, policies, and tests.
- Checked-in JSON Schemas under `schemas/v0/`.
- Deterministic semantic validation with structured diagnostics.
- Event-sourced workflow run model with schema version, workflow version, spec hash, sequence numbers, transition validation, and deterministic rehydration.
- Local filesystem development backend with safe append validation, duplicate detection, idempotency storage, local locking, corruption detection, and health checks.
- Single-step local executor for explicitly registered local skills.
- Approval pause/resume and CLI approval grant/denial.
- Bounded retry, escalation, cancellation, and timeout representation for the local runtime path.
- Conservative policy and capability model that denies unknown capabilities, Level 3/4 execution, adapter invocation, and external writes by default.
- Runtime audit and observability foundations with local sinks and durable local policy audit records.
- CLI commands: `validate`, `run`, `status`, `approve`, `inspect`, and `doctor`.
- TypeScript SDK helpers for generating Workflow OS specs, with Rust validation contract checks.
- Vertical-slice approval example using an explicitly enabled deterministic local mock skill.
- Generic adapter contracts for future integrations without real external API clients.

### Non-Goals And Unsupported Features

- No production distributed runtime.
- No production database backend.
- No distributed workers.
- No real GitHub adapter.
- No Jira write adapter.
- No CI write, rerun, dispatch, or cancellation adapter.
- No generic HTTP or SaaS adapter.
- No active timeout scheduler.
- No trigger ingestion service.
- No UI.
- No marketplace or package registry.
- No Level 3/4 autonomy enablement.
- No enterprise RBAC, IdP, or secret-provider integration.
- No production skill plugin system; local mock handlers are trusted preview tooling only.
- No generated Rust-to-TypeScript schema pipeline; schemas and TypeScript types are manually synchronized with contract tests.
- No production-readiness claim for sensitive real-world workflow automation.
