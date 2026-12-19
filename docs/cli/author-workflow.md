# author workflow

`workflow-os author workflow --from-recommendation <id> --dry-run` previews inactive workflow authoring obligations for one existing first-run recommendation.

`workflow-os author workflow --from-recommendation <id> --output workflows/drafts/<name>.workflow.yml` writes one inactive draft workflow file for review.

`workflow-os author workflow preflight --draft workflows/drafts/<name>.workflow.yml` inspects whether an inactive draft has promotion blockers.

`workflow-os author workflow steward-review --draft workflows/drafts/<name>.workflow.yml --decision <decision> --reviewer <actor> --reason <reason>` previews steward review of a preflight-passing inactive draft.

`workflow-os author workflow steward-review --draft workflows/drafts/<name>.workflow.yml --decision <decision> --reviewer <actor> --reason <reason> --persist-stewardship [--catalog-root .workflow-os/catalog]` writes one validated local catalog stewardship record for that decision.

`workflow-os author workflow promote --draft workflows/drafts/<name>.workflow.yml --reviewer <actor> --reason <reason>` promotes one reviewed draft into the active `workflows/` surface.

`workflow-os author workflow promote --draft workflows/drafts/<name>.workflow.yml --reviewer <actor> --reason <reason> --persist-catalog-record [--catalog-root .workflow-os/catalog] [--stewardship-decision-id stewardship/<id>]` promotes one reviewed draft and writes one validated local workflow catalog record.

`workflow-os author workflow catalog-status [--catalog-root <path>] [--strict-catalog-coverage]` inspects active workflow, draft, archived draft, and optional local catalog-store inventory without writing files.

This command is an authoring surface. It is designed to help a maintainer or agent understand what would need to be authored before a recommendation can become active governance. Draft file output is explicit and review-only; active promotion is a separate explicit mutation boundary.

**Published preview.2 limitation:** the released Mac package returned
`status: not_authorized` for a `needs_changes` decision while emitting
`approval_allows` text suggesting future promotion. Treat any non-authorizing
decision as no permission to promote; keep the draft inactive and stop on
contradictory review output. The correction in [PR #1031](https://github.com/rcs2153/workflow-os/pull/1031)
is on current source, not the released binary. During the supervised
preview.2 evaluation, use only non-persisting review; do not promote or
execute the candidate. See [shipped evidence](../release/0.4.0-preview.2_PUBLICATION.md#shipped-authoring-review-limitation).

## First-Use Workflow

1. Run `workflow-os first-run` from the initialized repository, then follow
   its recommendation detail or authoring preview. Both print a suggested
   inactive draft path and a read-only command to preview that exact path:

   ```sh
   workflow-os author workflow --from-recommendation first_run.repo_implementation --output workflows/drafts/repo-implementation.workflow.yml --dry-run
   ```

2. To create the inactive draft, explicitly run the same command without
   `--dry-run`. This writes one file and refuses overwrites. Review the
   generated obligations and finish the draft's identity, ownership,
   escalation, triggers, steps, policies, and evidence details before
   attempting promotion. Follow the printed preflight command:

   ```sh
   workflow-os author workflow preflight --draft workflows/drafts/repo-implementation.workflow.yml
   ```

3. Fix any blockers and rerun preflight. Once it passes, set `DECISION`,
   `REVIEWER`, and `REASON` to the actual steward's decision, actor ID, and
   review reason. Preview the decision first. No decision is assumed.

   ```sh
   workflow-os author workflow steward-review --draft workflows/drafts/repo-implementation.workflow.yml --decision "$DECISION" --reviewer "$REVIEWER" --reason "$REASON"
   ```

4. To record a reviewed decision, rerun with `--persist-stewardship`. Only
   an unchanged draft with an approved decision can proceed to promotion.
   The approved record's output prints a promotion **dry run**, with the
   exact catalog root and stewardship decision ID. To do this manually, set
   `STEWARDSHIP_ID` to the printed ID:

   ```sh
   workflow-os author workflow promote --draft workflows/drafts/repo-implementation.workflow.yml --reviewer "$REVIEWER" --reason "$REASON" --persist-catalog-record --stewardship-decision-id "$STEWARDSHIP_ID" --dry-run
   ```

   Removing `--dry-run` is a separate, explicit choice to write an active
   workflow and matching catalog record. It does not execute that workflow.
5. Validate and inspect the catalog; preview repairs or archive the inactive
   draft only after verifying its status. Repairs are suggestions, not writes.
   The archive command below is a preview; only an explicit rerun without
   `--dry-run` moves an eligible draft.

   ```sh
   workflow-os validate
   workflow-os author workflow catalog-status
   workflow-os author workflow catalog-repair --dry-run
   workflow-os author workflow draft-status --draft workflows/drafts/repo-implementation.workflow.yml
   workflow-os author workflow archive-draft --draft workflows/drafts/repo-implementation.workflow.yml --reviewer "$REVIEWER" --reason "$REASON" --dry-run
   ```

   When promotion recorded a stewardship ID, its suggested archive preview
   includes the matching `--persist-archive-record` and stewardship ID. Use
   the same catalog root throughout if you override the default. Leaving a
   draft inactive or deciding that it needs changes is valid; none of these
   previews runs a workflow or calls a provider.

## Resolve Preflight Blockers Without Activating The Draft

In current source builds, blocked preflight and blocked steward review print
field-level `remediation` hints as well as the original blocker codes. JSON
contains the same bounded fields and advice, not draft contents or secrets.
The published preview.2 binary still has the earlier blocker-code output.

Edit the candidate only under `workflows/drafts/` and leave the normal
`workflows/` loader layout unchanged. The `id` and lifecycle are the intended
future workflow's properties, not permission to register the draft today.
`draft-status` may say `active_candidate`; this means the draft is eligible
for authoring review and has no matching active workflow or occupied target,
not that it is active, executable, approved, or passing preflight.

For example, the following is a schema-shaped review candidate using the
skill and policies already present in an ordinary `init-repo-governance`
scaffold. It is not a real implementation handler. Adapt the fields to the
actual recurring procedure, owner, escalation contact, skill contract, policy,
approval requirements, and evidence expectations. Never manufacture owner
identities or use the scaffold skill to claim real work occurred. In a
disposable fixture, review it at `workflows/drafts/repo-implementation.workflow.yml`:

```yaml
schema_version: workflowos.dev/v0
id: local/repo-implementation
version: v0
display_name: Repository Implementation Review
description: Review a proposed recurring implementation procedure.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: experimental
autonomy_level: level_1
disabled_by_default: false
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: review-procedure-only
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events: [RunCreated, RunCompleted]
observability_requirements:
  tracing: true
  latency_tracking: true
```

`disabled_by_default: false` and the experimental lifecycle above are
appropriate only for a genuinely intended low-autonomy runnable candidate
after review and explicit promotion. Do not change those fields merely to
pass preflight when the workflow ought to remain disabled or when current
policy forbids execution. The file location is what keeps this example out
of the normal active loader during review.

Run the same preflight command again. A passing preflight is only a structural
readiness result. Use `steward-review` without persistence with the actual
reviewer and their actual decision, including `needs-changes` when appropriate.
Current source review output explicitly says that `denied`, `needs-changes`
and `deferred` grant no future promotion authority. Only an actual approved
decision can disclose authority for a separately controlled promotion.
The draft remains unchanged by either command; no active file, approval,
catalog record, execution, or provider interaction is created. If a required
skill, policy, evidence obligation, or authority is unclear, stop the review
and resolve it with the responsible maintainer.

## Usage

```sh
workflow-os author workflow --from-recommendation first_run.repo_implementation --dry-run
workflow-os --json author workflow --from-recommendation first_run.assign_ownership --dry-run
workflow-os author workflow --from-recommendation first_run.repo_implementation --output workflows/drafts/repo-implementation.workflow.yml
workflow-os author workflow --from-recommendation first_run.repo_implementation --output workflows/drafts/repo-implementation.workflow.yml --dry-run
workflow-os author workflow preflight --draft workflows/drafts/repo-implementation.workflow.yml
workflow-os --json author workflow preflight --draft workflows/drafts/repo-implementation.workflow.yml
workflow-os author workflow steward-review --draft workflows/drafts/repo-implementation.workflow.yml --decision approved-for-promotion --reviewer user/workflow-steward --reason bounded-review-reason
workflow-os --json author workflow steward-review --draft workflows/drafts/repo-implementation.workflow.yml --decision needs-changes --reviewer user/workflow-steward --reason bounded-review-reason
workflow-os author workflow steward-review --draft workflows/drafts/repo-implementation.workflow.yml --decision approved-for-promotion --reviewer user/workflow-steward --reason bounded-review-reason --persist-stewardship
workflow-os --json author workflow steward-review --draft workflows/drafts/repo-implementation.workflow.yml --decision approved-for-promotion --reviewer user/workflow-steward --reason bounded-review-reason --persist-stewardship --catalog-root .workflow-os/catalog
workflow-os author workflow promote --draft workflows/drafts/repo-implementation.workflow.yml --reviewer user/workflow-steward --reason bounded-review-reason --dry-run
workflow-os author workflow promote --draft workflows/drafts/repo-implementation.workflow.yml --reviewer user/workflow-steward --reason bounded-review-reason --persist-catalog-record --stewardship-decision-id stewardship/<id>
workflow-os --json author workflow promote --draft workflows/drafts/repo-implementation.workflow.yml --reviewer user/workflow-steward --reason bounded-review-reason
workflow-os author workflow catalog-status
workflow-os --json author workflow catalog-status --strict-catalog-coverage
```

`--dry-run` is required unless `--output workflows/drafts/<name>.workflow.yml` is provided.

With `--output`, the path must be a relative draft path under `workflows/drafts/` and must end in `.workflow.yml`. Existing files are never overwritten.

## What It Does

- loads and validates the local Workflow OS project;
- recomputes the bounded first-run recommendation set;
- finds the requested recommendation id;
- builds the existing inactive draft proposal summary;
- prints required authoring decisions, validation expectations, missing fields, non-goals, privacy posture, and next action;
- when `--output` is provided without `--dry-run`, writes one inactive draft file under `workflows/drafts/`;
- when `--output` is provided with `--dry-run`, previews the proposed file path and workflow id without writing.
- when `preflight --draft` is provided, parses one inactive draft in isolation, compares its workflow id against active workflows, validates it as a candidate, and reports bounded blocker/warning codes.
- when `steward-review --draft` is provided, derives fresh preflight context in the same process, calls the bounded in-memory steward-review helper, and prints a review card and decision result.
- when `promote --draft` is provided, derives fresh preflight context, validates the candidate as an active workflow in memory, requires same-process steward approval input, refuses active-path overwrites, and writes exactly one active workflow file unless `--dry-run` is present.
- when `promote --draft --persist-catalog-record` is provided, validates the catalog root and optional stewardship decision before active workflow mutation, then writes one validated local workflow catalog record after active promotion and post-write project validation.
- when `catalog-status` is provided, derives active workflow, draft, archived draft, and optional local catalog-store summaries, calls the pure catalog index helper, and prints bounded inventory and conflict counts.

Generated draft files are intentionally review-only. They are nested under `workflows/drafts/`, which the current project loader does not treat as active workflow specs. They also include inactive posture fields such as `disabled_by_default: true`, empty triggers, empty steps, and authoring-obligation comments.

Preflight is also review-only. It does not move a draft into `workflows/`, does not register or activate a workflow, does not create runtime state, and does not approve promotion. Passing preflight means the draft is ready for steward review before any separately planned active-promotion step.

Steward review is preview-only by default. It requires a preflight-passing draft, explicit reviewer, explicit decision, and bounded reason. `approved-for-promotion` authorizes only a separate active promotion command for the exact unchanged draft. Default preview does not move files, persist approval records, create runtime state, execute commands, call providers, write artifacts, or approve future draft changes.

With `--persist-stewardship`, steward review writes one validated local catalog stewardship record under `.workflow-os/catalog/stewardship/` by default or under a safe repository-relative `--catalog-root`. This is an explicit persistence boundary. It records a bounded decision reference for later promotion/archive integrations to cite. It does not write workflow files, promote drafts, register workflows for runtime execution, persist approval records, create runtime state, execute commands, call providers, write report artifacts, update schemas, add examples, or authorize external writes. `--catalog-root` is accepted only with `--persist-stewardship`.

Active promotion is the first explicit mutation boundary. It promotes one preflight-passing draft from `workflows/drafts/<name>.workflow.yml` to `workflows/<name>.workflow.yml`, preserving the draft file. It does not persist the approval, start a run, create runtime state, execute commands, call providers, write report artifacts, update schemas, add examples, or authorize external writes. Promotion validates the candidate in active-placement context before writing and reloads the project after writing.

With `--persist-catalog-record`, active promotion also writes one validated local workflow catalog record under `.workflow-os/catalog/workflows/` by default or under a safe repository-relative `--catalog-root`. If `--stewardship-decision-id` is supplied, the command reads the persisted stewardship record before active workflow mutation and verifies that it is an `ApprovedForPromotion` decision for the same workflow id, draft path, and current draft content hash. A missing, stale, non-approving, invalid, or mismatched stewardship record fails closed before the active workflow file is written. If no stewardship decision id is supplied, the catalog record is still allowed but discloses that no persisted stewardship decision was cited. `--catalog-root` and `--stewardship-decision-id` are accepted only with `--persist-catalog-record`.

Catalog status is review-only. By default it reads `.workflow-os/catalog` only when that directory exists and otherwise reports `catalog_store: not_available` without creating it. `--catalog-root <path>` may point at an explicit safe repository-relative local catalog root. `--strict-catalog-coverage` turns missing catalog records for active workflows into blocker conflicts for the status command only; it does not change promotion or archive behavior.

## What It Does Not Do

The command does not:

- persist workflow catalog records beyond explicit `--persist-stewardship` stewardship decision records and explicit `author workflow promote --persist-catalog-record` workflow catalog records;
- create a workflow catalog root during status inspection;
- automatically promote or activate workflows;
- enforce catalog status in promotion or archive commands;
- persist steward approval records;
- execute commands;
- register or execute local checks;
- call providers;
- create runtime state;
- append events;
- inspect raw source contents;
- copy manifest bodies, package script bodies, dependency values, CI logs, provider payloads, parser payloads, environment values, credentials, or token-like values;
- create examples;
- change schemas;
- enable provider writes.

The command does not write files unless `--output` is explicitly supplied for inactive draft output, `author workflow promote` is invoked without `--dry-run`, `author workflow promote --persist-catalog-record` is invoked, or `author workflow steward-review --persist-stewardship` is invoked. Draft output is limited to one inactive file under `workflows/drafts/`. Active promotion is limited to one active file under `workflows/` and refuses overwrites. Stewardship persistence is limited to one local catalog stewardship record and rejects duplicate decision records. Promotion catalog persistence is limited to one local workflow catalog record and rejects duplicate record writes.

## Failure Behavior

The command fails closed when:

- `--dry-run` is missing;
- `--dry-run` is missing and no `--output` path is supplied;
- `--from-recommendation <id>` is missing;
- the recommendation id is unknown;
- the recommendation id is invalid or secret-like;
- the output path is absolute, traverses outside the draft boundary, contains unsafe or secret-like segments, or does not end in `.workflow.yml`;
- the output path already exists;
- the proposed workflow id conflicts with an active workflow id;
- the preflight draft path is missing, unsafe, or not under `workflows/drafts/`;
- the preflight draft cannot be parsed;
- preflight detects blockers such as a still-draft workflow id, incomplete owner/escalation posture, missing triggers, missing steps, active workflow id conflicts, or validation errors;
- steward review is attempted against a draft with preflight blockers;
- steward review has an unknown decision;
- steward review has an invalid reviewer;
- steward review has a missing, too-long, or secret-like reason;
- steward review is supplied `--catalog-root` without `--persist-stewardship`;
- steward review persistence is supplied an unsafe, absolute, traversal-shaped, or secret-like catalog root;
- steward review persistence would overwrite an existing stewardship decision record;
- steward review persistence cannot construct or write a valid local catalog stewardship record;
- active promotion is attempted without an explicit reviewer or reason;
- active promotion is attempted for a draft with preflight blockers;
- active promotion is supplied `--catalog-root` or `--stewardship-decision-id` without `--persist-catalog-record`;
- active promotion catalog persistence is supplied an unsafe, absolute, traversal-shaped, or secret-like catalog root;
- active promotion catalog persistence is supplied an invalid, missing, stale, non-approving, corrupt, or mismatched stewardship decision id;
- active promotion would overwrite an existing active workflow path;
- active promotion fails active-context validation before writing;
- active promotion fails post-write project validation;
- active promotion catalog persistence cannot construct or write a valid local workflow catalog record;
- catalog-status is supplied an unsafe, absolute, traversal-shaped, or secret-like catalog root;
- catalog-status finds blocker conflicts;
- catalog-status cannot read valid local catalog, stewardship, or archive records;
- catalog-status cannot parse a draft or archived draft;
- project validation fails;
- proposal construction fails;
- draft writing fails.

Errors are bounded and do not echo unsafe recommendation ids, unsafe output paths, private directory material, or raw repository payloads.

## Compatibility

The JSON output is preview-only through `0.4.0-preview.1`. It is intended for local tooling and tests, not as a stable integration contract.

The draft file format is also preview-only. Draft output is a repository authoring aid, not a stable workflow-generation contract.
