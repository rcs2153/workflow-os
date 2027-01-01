# Contributing

Thank you for helping build Workflow OS. Start by reading:

- [docs/ENGINEERING_STANDARD.md](docs/ENGINEERING_STANDARD.md)
- [docs/PROJECT_CHARTER.md](docs/PROJECT_CHARTER.md)
- [docs/release/SEMVER.md](docs/release/SEMVER.md)

## Build with Workflow OS

[The Python SDK contribution](https://github.com/rcs2153/workflow-os/pull/918)
shows how a contributor used the kernel while extending it. For material
agent-led roadmap work here, follow the [build runbook](docs/user-guide/self-governed-build-benchmark.md)
before editing. Start the matching phase, review its scope, record the
decision and inspect the events at close. If explicitly exempted, say who
granted the exception, what it covered and why. These are this project's
workflows, not defaults for projects using Workflow OS.

In your PR, distinguish the [implementation and PR decisions](https://github.com/rcs2153/workflow-os/pull/1040).
For example, adapt this disclosure using actual results for each phase:

> Workflow and run: `<workflow_id>`, `<run_id>`. Approval: `<approval_id>`,
> <outcome and scope>. Events: <summary, retries and escalations>.
> Outside the kernel: <edits, checks and results, skipped checks and why,
> Git and GitHub actions>. Mock steps: <which checkpoints>. Report:
> <artifact reference or none>. Exceptions: <scope and authority or none>.

## Development Principles

- Keep [adopter examples](examples/README.md) separate from this repository's
  [self-governed build](docs/user-guide/self-governed-build-benchmark.md).
  Identify the tested version, expected outcome and limits. Distinguish
  source-only features from published downloads.
- Keep changes minimal and scoped.
- Do not implement speculative features.
- Do not add integrations before the local-first kernel is correct.
- Do not present mock-only or placeholder behavior as production behavior.
- Preserve the Rust core as the canonical model.
- Keep TypeScript compatible with the Rust-owned contracts.
- Deny unsafe Rust code unless a future ADR explicitly justifies an exception.

## Local Checks

Run before opening a pull request:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
npm ci
npm run check
npm run check:integrations
```

`npm run check:integrations` is the Phase 2 read-only integration gate. It runs offline GitHub, Jira, and CI/GitHub Actions adapter contract tests plus the fixture-backed examples. It must not require live credentials.

Opt-in live read-only tests are documented in:

- [docs/operations/github-read-only-setup.md](docs/operations/github-read-only-setup.md)
- [docs/operations/jira-read-only-setup.md](docs/operations/jira-read-only-setup.md)
- [docs/operations/github-actions-read-only-setup.md](docs/operations/github-actions-read-only-setup.md)

Do not enable live tests in normal CI. Do not use write-capable provider credentials for read-only integration work.

## ADRs

Architecture-significant decisions require an ADR in [docs/adr](docs/adr). ADRs should explain the context, decision, consequences, and alternatives considered.

## Pull Requests

Pull requests must include the structured implementation report required by the engineering standard. The report must disclose incomplete, placeholder, or mock-only work explicitly.
