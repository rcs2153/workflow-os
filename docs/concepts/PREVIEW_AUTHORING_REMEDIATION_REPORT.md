# Preview Authoring Remediation Report

## Finding And Boundary

The [published preview.2 admission](../release/0.4.0-preview.2_EXACT_PAIR_ADMISSION.md)
records a real cold-agent WorkReport followed by an incomplete inactive draft
and a correctly refused steward review. The missing field-level remediation
made the safe path hard to discover without repository-specific knowledge.
This source correction does not change or repackage the published binary;
the supervised human pilot must still measure the released artifact.

## Implementation

Preflight and preflight-blocked steward review retain all existing blocker
codes, non-mutation flags, and nonzero refusal exits. Both now render a
deterministic, deduplicated list of fixed field-level hints in text and JSON.
The hints cover the first-use blockers for identity, owner, escalation,
trigger, step, lifecycle and audit requirements. Unrecognized blockers get
bounded advice to consult the actual validation diagnostics, not a fabricated
fix. No draft values or approval reasons are printed by the new hints.

`active_candidate` retains its compatibility value and gains an explanation
that it is an inactive authoring candidate, not an approval or a registered
workflow. The [guide](../cli/author-workflow.md#resolve-preflight-blockers-without-activating-the-draft)
provides a worked local scaffold example with explicit boundaries; the user
must choose their own actual scope, ownership, skills and policy. There is no
automatic YAML fill, registration, execution, promotion or permission change.

## Validation And Observations

- The focused CLI authoring suite passed all 68 tests. The new end-to-end
  test generated the incomplete draft, compared JSON remediation from
  preflight and refused steward review, checked no output of fixture-private
  content and unchanged bytes, explicitly wrote a completed fixture,
  passed preflight, and obtained a `needs_changes` review without promotion,
  persisted approval, catalog state or runtime state. Existing project
  validation passed and the draft remained an inactive candidate.
- A separate disposable fixture used the exact YAML from the guide. The
  generated draft initially refused preflight with nine codes and seven
  actionable fields. The explicitly edited example passed preflight, then
  `steward-review --decision needs-changes` returned `not_authorized`.
  Draft status and validation passed; there was no active candidate file,
  `.workflow-os/state`, or catalog directory. This was an engineering
  rehearsal, not a fresh-agent or human usability result.
- All 199 CLI integration tests with all features passed; warnings-denied
  Clippy over CLI targets/features, formatting and docs validation also
  passed. The current source-only correction is not credited
  to preview.2's public artifacts.

## Additional Defect Observed During Review

The explicit `needs_changes` decision was correctly non-authorizing, but
the core review card still said in `approval_allows` that future promotion
was permitted. This contradicts the typed `NotAuthorized` decision and
the next action to keep the draft inactive. Treat as a separate scoped
approval-disclosure correction before claiming reliable review UX. Do not
change the authorization gate or treat this text as permission to promote.

### Separate Disclosure Correction

The subsequent bounded phase derives both approval disclosure strings from
the existing typed authorization. Approved review retains its conditional
future-promotion wording. `Denied`, `NeedsChanges`, and `Deferred` now
explicitly grant no future promotion authority and list future promotion
among prohibited actions. The decision, promotion gate, and persistence
semantics did not change.

All seven Core authoring tests and all 68 focused CLI authoring tests passed
after the correction. The CLI tests inspect text and JSON for all three
non-authorizing decisions, ensure unchanged draft bytes and absent active,
catalog and runtime state, and retain the existing approved-review tests.
The same documented-example fixture was rerun with all three decisions:
each returned `not_authorized`, `approval_allows` none, and explicit
prohibition of future promotion. No state was activated.

This phase was `dg/blocker`, run `run-1797669675282069000-2`, approval
`approval/run-1797669675282069000-2/fix-approved`, presentation
`presentation/4d0251b4146bed10`, granted under delegated maintainer authority.
The observed discrepancy and correction concern source; neither changes
preview.2's already published binaries.

## Governance

`dg/blocker`, run `run-1797669384490313000-2`, approval
`approval/run-1797669384490313000-2/fix-approved`, presentation
`presentation/2a45447c6246e088`, granted under delegated maintainer authority.
Source editing, CLI commands, fixtures, tests, build and report writing were
executor work outside the mock governance handlers. No provider interaction,
outreach, runtime activation, release mutation or new promotion authority.
