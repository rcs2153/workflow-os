# Release Process

Workflow OS is not production-ready yet. This process defines the release shape the project will use as it matures.

## Release Requirements

Before any release:

- CI must pass.
- Changelog entries must be current.
- Public contracts must be documented.
- Breaking changes must reference migration notes.
- Security-sensitive changes must be reviewed.
- Known limitations must be reviewed and linked from release notes.
- Version numbers must follow [SEMVER.md](SEMVER.md).

## Release Steps

1. Confirm the release scope.
2. Confirm CI is passing on the release commit.
3. Update `CHANGELOG.md`.
4. Update package and crate versions consistently.
5. Tag the release.
6. Publish artifacts only after maintainers approve.
7. Announce known limitations and experimental features.

Native archive layout, target verification, install, uninstall, checksum, and
state-preservation requirements are defined in
[Native Archive Contract](NATIVE_ARCHIVE_CONTRACT.md). The packager requires
explicit `--provisional` or `--final-candidate` posture. Final posture cannot
disable native-binary or exact-clean-checkout verification through the exported
API. Supporting final admission does not authorize candidate production:
candidates must be rebuilt after merge from one frozen exact commit under a
separate governed release phase, followed by a separate publication decision.

For the v0 readiness baseline, see [V0_READINESS.md](V0_READINESS.md) and [V0_KNOWN_LIMITATIONS.md](V0_KNOWN_LIMITATIONS.md).

## Public Preview Releases

The first public v0 posture is **Workflow OS v0 local kernel preview**.

The first local-kernel-preview version is `0.1.0-preview.1`, applied consistently to Rust crates and TypeScript packages. Future preview versions must keep Rust and TypeScript package versions aligned unless a release note explicitly documents why they differ.

The first public read-only integration preview version is `0.2.0-preview.1`. It is a separate public preview posture layered on the local kernel. It must remain read-only, opt-in for live providers, fixture-first in normal CI, and explicit that it is not production-ready, not write-capable, not hosted, not distributed-runtime-ready, and not Level 3/4 autonomy-ready.

The first governed-execution and continuity preview version is
`0.3.0-preview.1`. It composes local governed execution, immutable run and
approval-resume integrity, proportional governance, evidence/report artifacts,
continuity models, shared-state previews, and bounded alpha/proof execution
paths. It must remain explicit that these paths do not establish production
hosting, a general agent runtime, broad provider writes, arbitrary command
execution, an autonomous scheduler, enterprise administration, or Level 3/4
autonomy.

The first governed authority and repository adoption preview version is
`0.4.0-preview.1`. It carries the current kernel, onboarding, authoring,
continuation, authority-projection, and bounded provider-proof work under a new
immutable identity because the public `v0.3.0-preview.1` tag remains bound to
its original source commit. Version alignment does not itself authorize a tag,
artifact, package, GitHub Release, or announcement.

### Public Download Evidence

The published `v0.2.0-preview.1` and `v0.3.0-preview.1` prereleases were
observed on November 29, 2026 with no attached assets (GitHub release IDs
`342028523` and `430452229`). Their GitHub-generated source downloads are
not native binaries or checksum files. Build from source for those previews.

After an authorized publication, capture the current public GitHub release
JSON for the exact tag and resolve that tag, peeling it if annotated, to its
actual commit separately. Before adding a native-download claim in the README,
release notes, or announcement, verify that evidence against the committed
release record:

```sh
node scripts/check-release-state.mjs --public-release /path/to/public-release.json --tag-commit <resolved-tag-commit>
```

Use the commit hash in place of the angle-bracket placeholder. The checker
requires each native archive and its corresponding checksum file as attached
uploaded assets, with digests matching the candidate archive and the exact
packager checksum text. This offline check verifies the supplied observation;
maintainers must collect it from the public release and record when it was
observed. Update the README source-only statement and its documentation check
together only after verification. An Actions artifact, draft release, planned
attachment, or GitHub-generated source archive is not publication evidence.

A local-kernel-preview release is acceptable when:

- the release is clearly labeled as a local kernel preview
- CI and local quality gates pass
- README, changelog, release notes, and known limitations are aligned
- the vertical-slice example validates and runs locally
- schemas, SDK-generated specs, and checked-in examples pass Rust validation
- security review and dependency audits are current
- limitations are prominent, especially local-only state, no production DB, no distributed workers, no unsupported adapters or write-capable adapters, no UI, no marketplace, no active timeout scheduler, no trigger ingestion service, no Level 3/4 enablement, trusted local mock handlers only, manual schema/TypeScript synchronization, and the deprecated YAML parser risk

A local-kernel-preview release must be blocked when:

- docs imply production deployment readiness
- docs imply production distributed runtime support
- docs imply unsupported GitHub/Jira write behavior, CI, SaaS, generic HTTP, or other external adapters exist
- docs imply Level 3/4 autonomy is enabled by default
- validation, CLI, SDK contract, example, docs, or dependency checks fail
- known security or privacy limitations are hidden or softened
- mock-only behavior is presented as production behavior

A read-only-integration-preview release is acceptable when:

- the local kernel release posture remains honest
- GitHub, Jira, and CI/GitHub Actions read-only adapters pass fixture contract gates
- opt-in live smoke evidence is recorded for each provider family
- accepted live-smoke limitations are visible in release notes
- write, rerun, dispatch, webhook, OAuth, hosted, distributed-worker, production-backend, production-telemetry-export, generic live adapter execution, domain-pack, and Level 3/4 autonomy exclusions remain explicit

A read-only-integration-preview release must be blocked when:

- docs imply write support or production integration readiness
- live-provider limitations are hidden
- normal CI requires live credentials
- provider credentials appear in specs, fixtures, docs, release notes, or recorded evidence
- adapter telemetry is presented as production SIEM/OpenTelemetry export

A governed-execution-and-continuity preview is acceptable when:

- exact current product capabilities and path-specific enforcement are
  documented;
- immutable run, approval, report, and continuation tests pass;
- quiet-success paths prove they create no fabricated approval evidence;
- alpha/proof surfaces remain labeled and disabled by default; and
- state migration, experimental JSON, Rust API, parser, and production-hosting
  limitations remain visible.

It must be blocked when model vocabulary is described as automatically
enforced behavior, bounded write proofs are described as general write
support, private trusted-host helpers are described as arbitrary command
execution, or hosted/shared-state previews are described as production-ready.

## Future Public Release Candidates

A future public release candidate is a stronger posture than the v0 local kernel preview. It requires a separate maintainer decision and should be blocked until the project has:

- a settled public version and release artifact strategy
- generated or stronger mechanically enforced schema/SDK synchronization, or an explicit maintainer acceptance of manual synchronization
- a production backend plan or an explicit statement that the release candidate remains local-only
- production-grade audit/export posture or an explicit limitation
- resolved or explicitly accepted YAML parser risk
- documented upgrade and migration expectations for persisted local state
- maintained release notes and security review for the candidate scope

## Production Readiness

A release tag does not imply production readiness. Production readiness must be stated explicitly and supported by documentation, tests, security review, and operational runbooks.
