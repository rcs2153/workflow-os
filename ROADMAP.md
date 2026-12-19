# Roadmap

Workflow OS grows from the local-first kernel outward.

## Current Status

Status date: 2026-11-19.

Workflow OS is a working local-first governance kernel with governed sequential
multi-step execution, durable run and event state, policy and approval gates,
immutable run bundles, current-fact reassessment, independent local-check proof,
SideEffect governance, evidence-backed WorkReports, existing-repository
onboarding, and bounded workflow recommendation and authoring paths. Selected
runtime paths now prove authoritative continuation rehydration, atomic execution
continuity, trusted-host admission, one-step no-write execution, and terminal
workflow reconciliation without treating agent memory or a host process as the
governance authority.

The shared `PostgreSQL` state milestone and the single-tenant hosted no-write
evaluation milestone are implemented and reviewed. The hosted milestone proves
one authenticated trust domain, stateless fenced workers, Core-owned dispatch,
provider outcome reconciliation, terminal report persistence, restart behavior,
and database-interruption recovery. It is not a production-readiness,
multi-tenancy, enterprise-identity, high-availability, or hosted-SaaS claim.

Project-scoped approval routing and its PostgreSQL authority integration are
implemented and reviewed. The collaborative identity lifecycle Core model and
its blocker fix are implemented and reviewed. Caller-assembled identity facts
now produce only an explicitly non-authorizing validated claim. Planning for a
genuinely authorizing identity source is complete. The first persistent source
slice is implemented: a Core-owned PostgreSQL source stores complete
canonical identity revisions, activates them monotonically, rejects rollback
and conflicting replay, reconstructs and validates the full revision at
database time, and emits payload-free complete exact-query source evidence.
Its focused maintainer/security review is accepted after first-activation
serialization, durable source-version verification, ambiguous-grant failure,
query-minimized count disclosure, and recovery-rehearsal fixes. The source
now has one explicit opt-in consumer: an executor-facing collaborative project
approval decision proves current exact-project `ApprovalDecide` authority in
the same PostgreSQL transaction that records the decision event, approval
projection, and payload-free receipt. It rehydrates committed state before
continuation and reconciles exact restart replay without duplicating the
decision event. No hosted authentication cutover is implemented. A dedicated payload-free
collaborative approval-authority receipt and PostgreSQL v4 create-only store
are implemented and their required-CI and recovery verification blocker is
fixed and accepted. The receipt remains point-in-time trusted evidence and
cannot authorize another action. Focused maintainer/security review found a
narrow runtime-boundary evidence blocker: backend conformance is present, but
the public executor-facing consumer is not invoked by tests, and the exact
run-binding read did not use the accepted locking helper. The focused blocker
fix is implemented and accepted: the exact binding is locked, public-consumer
tests prove success, replay, post-commit recovery, project-scope substitution
rejection, and revoked-authority non-invocation, and required PostgreSQL CI
proves the corrected receipt replay and backup/restore behavior. No additional
identity consumer is authorized by that acceptance.

The first provider-write sandbox is implemented and accepted for GitHub pull
request comments only. The second bounded Core slice now implements an
explicit injected-provider helper for managed draft GitHub pull request
creation from an already-pushed branch. The phase-level maintainer and security
review is accepted after fix-forward hardening added exact terminal report
artifact identity, current V3 runtime-fact reassessment, adapter-write policy
semantics, and granted approval-presentation proof-marker enforcement. Both
paths remain explicit and sandbox-bound. No provider write is enabled by
default. Concrete GitHub.com transport and environment-gated live-smoke
planning is documented, and the explicit GitHub.com transport is now
implemented behind the accepted provider trait. It pins API version
`2026-03-10`, disables redirects and retries, bounds response parsing, supports
same-repository branches only, and conservatively treats uncertainty after the
create call boundary as may-have-started. Ordinary tests are network-free; one
full-helper smoke is ignored by default and compile-time allowlisted to a
dedicated sandbox repository. The phase review is accepted with non-blocking
follow-ups. The live sandbox smoke has passed against the exact allowlisted
repository and pinned refs. It created one managed draft pull request and the
same unchanged test independently reconciled that draft without a second
create. Focused maintainer/security review accepts the proof with non-blocking
operational follow-ups. No default write behavior or additional mutation
family is authorized by this proof.

## Roadmap At A Glance

Only **Active Delivery Queue** is the authoritative forward-looking sequence.
The lane records and historical phase evidence below preserve accepted
boundaries and explain how the project arrived here; their embedded `next
phase` language does not supersede the active queue.

| Stage | Status |
| --- | --- |
| Now | Prepare the quiet maintainer cohort on the [published and anonymously verified patched preview.2 pair](docs/release/0.4.0-preview.2_PUBLICATION.md#verified-public-downloads). The previously [published preview.1](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#verified-public-downloads) remains historically verified but has an affected dependency. Outreach remains separately authorized; human first-use is unmeasured. |
| Next | Review first-use evidence before considering a separate announcement. Return to the [finite cross-harness proof](#cross-harness-exit-criteria) and scoped v1 decision in active-queue order. The intended-host gate remains unmet. |
| After Scoped V1 Decision | [Authority Continuation Profile Phases 1–3](#post-v1-authority-continuation-tranche), then the first bounded cross-host proof. |
| Later | Terminal proof, federation, comparative evaluation, reasoning lineage, and [broader runtime and provider work](#later-strategic-capabilities). |
| Closed | [Hosted partial-run recovery](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_FINAL_ACCEPTANCE.md), [public positioning](https://github.com/rcs2153/workflow-os/pull/907), and the [four independently reverified local fixes](#closed-evaluation-findings). These do not admit hosted production, live dispatch, or publication. |

### Preview Migration Release Blocker

The [independent November 29 finding and denial](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#exact-pair-admission-decision)
bind to `0bd55c9f021a6dbe63eaeb6ca887e97382ef546e` and remain historical.
The correction had to migrate authority receipts explicitly or retain them as a verified
immutable companion. Never discard receipts. Bind them to the migration
inventory, fingerprint, stage verification, activation and replay; verify
address, identity, references, counts and digests. Test ordinary onboarding
through both approvals, report creation, staging, activation, inspection
and recovery, plus tamper, wrong address, duplicates/conflicts, interruptions
and bounded diagnostics without path or payload disclosure. Recheck filesystem,
SQLite, shared PostgreSQL, hosted recovery and fresh checkout; check whether
the shared and hosted stores preserve the same receipt family coherently.

See the [receipt-preserving migration implementation report](docs/concepts/RECEIPT_PRESERVING_SQLITE_MIGRATION_REPORT.md).
The attempted release remains denied for that old pair. The replacement passed
both native maintainer trials including receipt-aware migration and completed
its [separate admission](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#current-exact-pair-admission-decision)
and publication.

Separate corrections from the same review: align root `AGENTS.md` with the
actual local, hosted-alpha and narrow provider boundaries and add a
product-surface truth check; guide the full inactive-draft lifecycle with
exact safe commands; and correct native archive availability in the README
and verify assets and checksums when claiming they are published. These are
recorded in PRs #1008, #1009 and #1014. Preserve
the preview-only cold-agent substitution without claiming human usability.
Do not reopen unrelated cross-harness scope.

### Closed Evaluation Findings

The November 16 independent clean-checkout evaluation at
[`d6dccf1c`](https://github.com/rcs2153/workflow-os/commit/d6dccf1c3b596a5a7fb952d873aa3242ca7bb7e8)
reverified these corrections. They are not forward work:

- **P0, SQLite and advisory freshness:** [#963](https://github.com/rcs2153/workflow-os/pull/963)
  (`16d3497d`) patched the bundled SQLite code affected by
  [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html)
  and added a seven-day RustSec freshness limit to required CI. The fresh
  audit reported no vulnerabilities.
- **P1, waiting approval recovery:** [#964](https://github.com/rcs2153/workflow-os/pull/964)
  (`881b07c2`) lets a replacement process recover the exact pending approval
  and saved review context without granting approval or refreshing proof.
- **P2, first-run wording:** [#965](https://github.com/rcs2153/workflow-os/pull/965)
  (`cf891d7e`) distinguishes analysis, eligible configured validation, and a
  check that actually ran. No enforcement behavior changed.
- **P3, unchanged scaffold:** [#966](https://github.com/rcs2153/workflow-os/pull/966)
  (`2ed9299a`) reports byte-identical targets as `unchanged` without rewriting
  them in a dry or live rerun.

The evaluator judged the **bounded local kernel a v1 candidate** based on
onboarding, proof-bound approval and denial, cold recovery, WorkReports,
filesystem-to-SQLite migration, and native Python wheel and process handoff.
That judgment supports a bounded local pilot, not unconditional v1. The
evaluation did not independently reproduce hosted Docker/PostgreSQL operation
or exercise live provider writes or packaged cross-harness continuity.

The remaining RustSec maintenance warning, `RUSTSEC-2024-0449`, is tracked
under [`YAML-001`](#v0-local-kernel-preview-release-hygiene) and
[accepted only for trusted local project files through this preview](docs/security/DEPENDENCIES.md).
It is not a vulnerability finding or a claim of hardened YAML parsing.

### Active Delivery Queue

This queue incorporates the independent roadmap review of `05d9f0fb` and the
verified fixes reconciled in [#980](https://github.com/rcs2153/workflow-os/pull/980).
It is the only forward-looking product delivery sequence.

On November 19 the user explicitly approved prioritizing the bounded local
developer preview. The [release-scope decision](docs/release/0.4.0-preview.1_RELEASE_SCOPE_DECISION.md)
separates its supported-path release gates from advanced cross-harness evidence.
This is an explicit authority transition, not a second queue or an inference
from historical lane notes. Shared-code, installer and default-path defects
still block the preview; VM review, host qualification and v1 gates are not waived.

Engineering validation starts on infrastructure the maintainer can provision:
disposable local fixtures and services first, then an isolated VM or managed
runner when a different OS or architecture is required. Run these tests without
waiting for an outside reviewer. Record the actual environment, operator, inputs,
results and limits. A missing reviewer or platform blocks only the named
acceptance decision that needs that evidence; it does not block testing or
unrelated otherwise-authorized engineering, and it does not reorder this queue.
See the [release evidence rules](docs/release/0.4.0-preview.1_RELEASE_SCOPE_DECISION.md#engineering-tests-and-release-assurance).

| Item | Status and exact remaining gate | Decision authority | Evidence | Updated | Exit |
| --- | --- | --- | --- | --- | --- |
| P0 bounded local developer preview | **Patched preview.2 pair `52528f2` published and anonymously verified.** Four exact assets matched; the earlier `.1` tag and assets remain unchanged. Prepare the quiet cohort using `.2`; keep outreach separately authorized. | Delegated maintainer owns evidence, preparation and [bounded preview-publication decisions](docs/release/0.4.0-preview.2_PUBLICATION.md#standing-delegated-preview-publication) after all gates pass; external outreach and announcement remain separate. | [Exact preview.2 admission](docs/release/0.4.0-preview.2_EXACT_PAIR_ADMISSION.md), [public download evidence](docs/release/0.4.0-preview.2_PUBLICATION.md#verified-public-downloads) | 2026-12-18 | Collect human first-use cohort evidence before considering broader announcement. |
| P0 cross-harness authoritative continuation | **Offline hold and cleanup verified; intended-host qualification remains open.** Verify the preboot/NAT boundary and attributable outside capture, bind trusted time and external generation custody, then measure no-dispatch behavior under a separate scoped decision. | Host operator supplies and owns the boundary evidence; independent reviewer assesses it; delegated maintainer records the governed decision. A live sandbox action needs its own exact-target grant. | [Attended offline hold and cleanup](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#attended-offline-hold-and-cleanup) and [milestone plan](docs/implementation-plans/cross-harness-authoritative-continuation-milestone-plan.md) | 2026-12-07 | All [exit criteria](#cross-harness-exit-criteria) are evidenced on the declared boundary, including independent reconstruction. |
| Scoped v1 decision | **Queued, not declared.** Review the completed proof and decide whether the local kernel plus one supported consequential handoff is the v1 contract. | Maintainer and release decision authority, informed by independent evidence. | [Current Product Contract](docs/user-guide/current-product-contract.md) and [closed local evaluation](#closed-evaluation-findings) | 2026-11-16 | Record the supported contract and enter release hardening, or name the remaining non-negotiable criteria before adding work. |

#### Published Preview Feedback

An isolated independent review of `545a8cde9b19af0140fe2a9908aec33520768f73`
verified both public package identities and exercised macOS arm64 end to end
on an unrelated repository. It did not execute Linux natively or establish
production hosting, provider-write, or cross-harness readiness. The old
receipt-bearing migration P0 did not reproduce on the shipped binary.

- **P2, contradictory release wording:** [#1015](https://github.com/rcs2153/workflow-os/pull/1015)
  reconciled the roadmap and release-scope document. The current product
  contract now follows that decision; focused checks reject contradictory
  current summaries when verified public download evidence exists.
- **P2, companion backup guidance:** current source adds a human CLI reminder
  after staging and activation when authority receipts require the original
  filesystem companion. This does not change migration or JSON behavior or
  alter the already published binaries.
- **Review disclosure and assisted authoring:** the shipped preview.2 Mac
  package refused an incomplete draft, then passed after explicit assisted
  field edits. `needs_changes` returned `not_authorized` alongside
  contradictory promotion wording. [PR #1031](https://github.com/rcs2153/workflow-os/pull/1031)
  corrected the wording and field-level guidance in source only; the
  [released limitation](docs/release/0.4.0-preview.2_PUBLICATION.md#shipped-authoring-review-limitation)
  remains relevant to the non-persisting pilot. No new human outcome or
  binary admission follows from this engineering rehearsal.

Use these dispositions before directing the quiet cohort to current source
guidance. Participant success should include a first real WorkReport and a
reviewed useful procedure, with first-time human outcomes separate from
engineering rehearsals. Cohort and announcement authority are unchanged.

#### Cross-Harness Exit Criteria

This milestone follows the local developer-preview lane above. Its independent
review and execution requirements remain unchanged; no local-preview release
decision is authority to boot, connect transport or perform its live effect.

The user selected an attended same-Mac isolation path rather than requiring
another machine. The [power-control result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#same-mac-power-and-capture-controls)
demonstrates observed restoration only. The original PKTAP capture exceeded its
requested snapshot bound; the corrected native capture now passed one attended
live control with the exact 14-byte Ethernet-header bound. A stopped supervisor
candidate passed launcher-death and cleanup tests using harmless processes,
not a VM. On November 19 an inactive seven-artifact no-uplink candidate was
copied into protected root custody and separately rehashed by an
owner-operated read-only command. This is not independent reviewer acceptance.
See the [staging result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#inactive-no-uplink-bootstrap-staging).
On December 7, a separately reviewed and authorized [attended offline
trial](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#attended-offline-hold-and-cleanup)
observed the held guest and confirmed owned-process cleanup with one TERM
and no KILL. That proves the observed offline lifecycle for the exact
candidate, not composed host/capture qualification. The connected-boundary
review remains open. Do not repeat the successful trial or treat it as
authority to activate another launch.

The [offline routed-sink result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#offline-routed-sink-and-pre-forwarding-refusals)
also passed on the Mac: the lab kept forwarding disabled until its Linux
filter and sink observation were verified, and the separate synthetic sink
counted only the allowed IPv4 and IPv6 requests. This closes that fixture,
not the intended-host gate. The next admissible host work must bind an exact
carrier, outside observer and operator custody before connected testing.

Use Codex to start and Claude Desktop as the distinct replacement principal.
Both use the same kernel-owned durable run through public surfaces, not direct
store access or conversation authority. The sole consequential effect is one
GitHub PR comment on an explicitly approved disposable target.

1. Verify the exact intended-host preboot/NAT boundary and outside capture on
   an isolated host. The Unix-socket result does not qualify NAT.
2. Bind the authenticated time reference and bootstrap, generation outside
   guest rollback, collector/verifier custody, and protected ingress posture.
3. Pass the [no-dispatch deadline controls](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#deadline-measurement-checklist):
   a positive control and fail-closed generation loss or drift, stale
   observation, and expiry. No provider egress or credentials in this phase.
4. Separately authorize one exact disposable target and bounded effect, with
   immutable request, evidence requirements, execution window and effect key.
5. Demonstrate authenticated distinct-principal delegation; interrupt before
   dispatch and recover the permitted next action from the public boundary.
6. Observe one accepted effect at the pinned provider boundary. Interrupt
   after provider acceptance and before durable kernel acknowledgement.
7. Recover the same run and effect without a resend, stale authority reuse,
   or fabricated success; verify the negative controls in the milestone plan.
8. Obtain independent reconstruction of who approved what, how delegation
   held, and why the provider record demonstrates one effect. Record custom
   integration work, recovery turns, lookups, latency, and tokens.

This is the finite milestone contract; the linked plans define verification
details. Add a rehearsal only if a named criterion fails or a documented
new threat invalidates its evidence. Fixture results stay fixture results.
The list grants no boot, provider dispatch, or broader product authority.

#### Post-V1 Authority Continuation Tranche

The preview, finite cross-harness proof, and scoped v1 decision above retain
their order and gates. After a positive scoped v1 decision, the next delivery
tranche is [Authority Continuation Profile Phases 1–3](docs/implementation-plans/durable-authority-continuation-profile-plan.md):
the ADR and threat model, a canonical non-bearer envelope, then one identity
and one A2A or MCP transport profile. Complete the Phase 3A reference enforcement
boundary as needed for Phase 4, the first bounded consequential cross-host
proof. Phase 5 terminal provenance and verification follow. This orders the
existing plan; it does not add a second initiative or authorize implementation
before prerequisites are met.

Durable execution, signed histories, and multi-hop identity already exist in
adjacent products. The hypothesis this tranche tests is whether an independently
authenticated replacement can re-resolve current work authority and safely
reconcile an exact effect across different execution stacks. Comparative
evaluation, reasoning lineage, OpenShell expansion, broad writes, federation,
nested harnesses, and production hosting remain later work.

### Separate Release Lane

The exact patched `v0.4.0-preview.2` pair from `52528f2` is published as a
GitHub prerelease. Its [verified public downloads](docs/release/0.4.0-preview.2_PUBLICATION.md#verified-public-downloads)
record both native archives and checksums. The earlier `v0.4.0-preview.1`
pair from `7c5e5801` remains published with its historical
[verified downloads](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#verified-public-downloads).

The [release-state record](docs/release/0.4.0-preview.1_RELEASE_STATE.json)
keeps `publication_authorized: false` because recording a completed
publication does not grant another transition. The earlier `e3c0a3ad`
candidate remains historical evidence for that source only. Registry
publication, outreach, announcement, and any new release require separate
scoped decisions. The owner has [delegated satisfied preview-publication
decisions](docs/release/0.4.0-preview.2_PUBLICATION.md#standing-delegated-preview-publication)
to the maintainer; the release gate and all validation requirements remain.
Follow the [Active Delivery Queue](#active-delivery-queue)
for the pending cohort evidence and product work.

## Product Delivery Evidence And History

The following records preserve evidence and prior decisions.
Historical expressions such as “next” or “active” describe the state at
the time of each record. They do not add work to the
[Active Delivery Queue](#active-delivery-queue).

Every item in this queue is evaluated against the primary product invariant:
Workflow OS is a **continuity-of-authority kernel for agentic work**. The kernel
must preserve the exact relationship among declared intent, scoped authority,
actual execution, and the next lawful action across people, agents, processes,
retries, recovery, compaction, and interruption. Evidence references, events,
audit records, SideEffects, and WorkReports make that relationship inspectable;
they are not the product category by themselves.

The six governing evaluation contracts are:

1. **Authority integrity:** authority cannot be reused, widened, or applied
   after its scope or required facts change.
2. **Execution admission:** accepted work reaches one lawful executable posture
   at the declared idempotency and reconciliation boundary.
3. **Identity binding:** evidence, outcomes, reports, and authority belong to
   the exact requested run and operation.
4. **Interruption continuity:** a replacement authorized executor can recover
   the correct next action without conversational authority inference.
5. **Adversarial recovery:** stale, misplaced, contradictory, corrupted, or
   restored state fails closed or reconciles through an explicit lawful path.
6. **Operational cost:** evaluations measure the time, interactions, evidence
   lookups, latency, and model work required for correct recovery.

This framing explains the current P0 sequence. Early hosted partial-run
recovery is an execution-admission and adversarial-recovery defect; the
cross-harness milestone is an interruption-continuity and authority-integrity
proof. The approximately `49.9%` and `50.1%` gross recovery-token observations
remain secondary operational evidence, not the primary product claim.

The P0 **hosted invocation-result interruption** preemption closed with
[PR #896](https://github.com/rcs2153/workflow-os/pull/896) at `2660073f` and
all ten exact-head checks green. External evaluation reported worker
death during success persistence, replacement failure after lease expiry,
and create replay with no report. A local PostgreSQL process-death regression
reproduced `hosted.execution_attempt.transition.invalid`. The bounded
correction recognizes a reclaimed `Invoking` attempt, preserves it as a
durable reconciliation wait without invoking again, and returns that
escalated posture on exact replay. It must not invent a receipt or report.
Focused review found a blocking database-time precision issue: PostgreSQL's
integer cast rounds fractional milliseconds and can make a durable attempt
appear later than a subsequent local outcome. The correction floors the
conversion without weakening time-regression rejection. Its deterministic
fractional-millisecond test, mandatory PostgreSQL conformance and rebuilt
worker crash/replay rehearsal passed locally and in CI. Final maintainer
recheck accepts this bounded correction without
claiming independent assurance or recovery of a missing provider receipt.
Recovery of the actual provider outcome remains distinct from classifying
uncertainty. Production no-dispatch preflight implementation resumes. See the
[implementation evidence](docs/concepts/HOSTED_INVOCATION_RESULT_INTERRUPTION_REPORT.md).

A prior P0 **hosted partial-run recovery** preemption is active before further
private Governed Obligation Plan composition, provider-mutation broadening,
nested-harness work, or broader hosted claims. Independent fault injection
against the public hosted path found a narrower failure than the already-closed
**Accepted Means Dispatched** gate: after failures at early creation event
boundaries, including before `RunValidated`, `RunStarted`, or `StepScheduled`,
removing the fault and repeating the exact request can still return conflict
without creating queued work or a terminal report. The API exposes the partial
state, but the caller has no bounded recovery path. An accepted create or exact
retry must never strand an immutable run prefix that ordinary exact retry cannot
repair, reconcile, or classify into an explicit resumable wait. See the
[Hosted Partial-Run Creation Recovery
Plan](docs/implementation-plans/hosted-partial-run-creation-recovery-plan.md).

The hosted admission contention gate reopened during fixture-bridge delivery.
The same 25-job assertion failed on both the exact base and fixture head in
isolated PostgreSQL trials. The bounded coordination repair (`e4df5494`) and
refreshed fixture bridge (`eb92306e`) both passed all nine exact-head CI jobs,
including PostgreSQL 17.5. This closed the fixture delivery blocker, not hosted
pilot admission. Subsequent exact-head CI established two bounded proofs:

- **Public HTTP admission:** [PostgreSQL CI for PR #946](https://github.com/rcs2153/workflow-os/actions/runs/43425347388/job/131885298082)
  completed 25 distinct no-write requests with one terminal run and report each,
  no queued work remaining, and no outer exact retries in that batch. Explicit
  reservation and creation-prefix exhaustion trials each returned HTTP 409
  and recovered once on the unchanged request after fault removal. This does
  not establish a production concurrency or availability guarantee.
- **Supervised worker replacement:** [Hosted Alpha CI for PR #945](https://github.com/rcs2153/workflow-os/actions/runs/43420895290/job/131870311714)
  observed one automatic Docker restart following a rolled-back first queue
  claim, one completed no-write invocation, and stable events and report on
  exact replay. This is not recovery after a provider effect or proof of
  unattended operation.

Conflicting legacy histories remain an open pilot gate. The
[operator runbook](docs/runtime/single-tenant-hosted-alpha.md#conflicting-creation-history)
now documents an opt-in API for non-executing disposition of grammar-valid
creation conflicts. [PostgreSQL CI for PR #955](https://github.com/rcs2153/workflow-os/actions/runs/43446700911/job/131957907789)
verified separate operator access, exact replay and retrieval after
restart, unchanged execution records, and visibility of stale evidence.
Typed events from a grammar-invalid history can be inspected without
creating a disposition. The modeled legacy case with a policy decision
in the missing schedule slot is a distinct, readable prefix conflict.
[PostgreSQL CI for PR #957](https://github.com/rcs2153/workflow-os/actions/runs/43451657709/job/131975071001)
verified that an operator disposition preserves its original conflict and
history, creates no report or work item, and leaves the worker idle.
The [independent rerun](docs/implementation-plans/hosted-partial-run-creation-recovery-plan.md#independent-pilot-rerun)
passed on pinned `6eed202c`. A fresh evaluator session commissioned by
Elias de Faria confirmed the no-write recovery and modeled legacy conflict
disposition against disposable PostgreSQL 14.22. This closes the independent
rehearsal requirement only. It does not authorize pilot admission or
establish that a provider effect occurred.
See the [contention recurrence report](docs/concepts/HOSTED_ADMISSION_CONTENTION_RECURRENCE_REPORT.md).

**Parallel local correctness lane: first-run WorkReport migration.** While
the [independent hosted rerun](https://github.com/rcs2153/workflow-os/issues/959)
was pending, the local lane completed one filesystem-to-SQLite compatibility
correction.
On `1ddd2b1d`, a disposable Git repository initialized with the default
scaffold persisted one real first-run WorkReport, but `state migrate-sqlite`
exited nonzero with `state.migration.source.incompatible`. All source-file
digests stayed unchanged; no destination or receipt was created. The run
produces a previously unrecognized assurance directory and run-encoded paths
that were incorrectly classified as fixed-width content hashes.

The [migration correction](docs/implementation-plans/filesystem-to-sqlite-state-migration-plan.md#4-current-state-boundary)
validates these companion records and fingerprints their exact paths and
bytes. The CLI regression verifies unchanged source evidence, identical
destination reports and run events after explicit activation, and rejection
of corrupt or misaddressed assurance records before creating a destination.
Bundle and assurance records stay on the filesystem; this is not SQLite-only
first-run replay. No hosted pilot admission, protected-host boot, or provider
dispatch follows from this parallel lane. The ordered P0 queue is unchanged.

The original sequence, preserved here for historical context, was:

1. independently reproduce and classify every early hosted creation boundary;
2. implement one Core-owned, transactionally fenced recovery path that repairs
   or explicitly rejects each valid immutable prefix without duplicate events,
   work items, invocation, SideEffects, or reports;
3. complete focused maintainer/security review, fault-by-fault PostgreSQL and
   hosted API tests, exact-head CI, and an independent rerun;
4. reconcile the already-queued P0 public positioning so the README,
   current-product contract, package description, and GitHub repository
   summary describe continuity of authority and its current evidence boundary
   consistently; then
5. execute one **cross-harness authoritative continuation milestone** in which
   one supported harness starts a consequential governed workflow, a separately
   implemented harness resumes it after interruption using only the same
   kernel-owned record and public integration boundary, and an independent
   reviewer proves the approval remained correctly bound and the selected
   bounded effect produced one accepted, reconciled outcome at its declared
   idempotency and provider-observation boundary. Measure the custom integration
   code, recovery turns, latency, evidence lookups, and tokens. See the
   [Cross-Harness Authoritative Continuation Milestone
   Plan](docs/implementation-plans/cross-harness-authoritative-continuation-milestone-plan.md).

The Core/PostgreSQL implementation for item 2 is merged and its focused
maintainer/security review is accepted.
Hosted creation now derives a deterministic semantic prefix from the exact
immutable bundle, classifies and completes a missing suffix under one
transaction-scoped run lock, and repairs the snapshot in the same transaction.
It accepts legacy
random event headers only when every authoritative event field and typed
payload still match; conflicting semantics fail closed. Permanent PostgreSQL
coverage exercises the three reproduced cut points, transaction rollback,
exact replay, backend restart, and concurrent repair. Exact-head CI is green,
and an interrupted prefix now survives PostgreSQL backup and restore before
repairing exactly once. The broader contention gate initially found 22 of 25
simultaneous distinct hosted creates exhausting serialization retries. A
bounded blocker fix assigns retry ownership to the Core hosted no-write
admission seam around only immutable-bundle publication, prefix
reconciliation, dispatch, and final durable-state rehydration. The first
exact-head run completed 24 of 25 requests and exposed that previously
unbounded final read; it was not dismissed as a flake. The corrected fixture
carries all 25 requests to lawful queued posture, and forced exhaustion leaves
bounded stage-specific partial state before exact recovery. Focused review is
accepted after adding per-run replay and all-four-stage exhaustion proof. The
P0 is closed. Renewed exact-head CI passed all nine required jobs, and a
disposable exact-commit checkout passed the contention/exhaustion milestone,
backup/restore repair, and a real PostgreSQL process restart followed by a
second milestone. See the [implementation
report](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_RECOVERY_IMPLEMENTATION_REPORT.md),
the [acceptance rerun](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_ACCEPTANCE_RERUN.md),
the [contention-fix review](docs/concepts/HOSTED_ADMISSION_CONTENTION_BLOCKER_FIX_REVIEW.md),
and the [final acceptance](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_FINAL_ACCEPTANCE.md).

The cross-harness milestone tests a first-class platform property, not a demo
integration: Workflow OS is a **shared governance kernel** whose authority and
execution truth must remain portable across independently implemented
harnesses. The milestone must keep three layers distinct:

1. **Procedure authority:** who may define, revise, activate, or retire the
   workflow and its policy/check requirements.
2. **Invocation authority:** who authorized this exact run, action, resource,
   execution window, and replacement executor.
3. **Execution truth:** what effect was attempted or observed, whether it was
   accepted exactly once at the declared boundary, and what reconciliation is
   still required.

An evaluator-authored Codex-to-LangGraph handoff has already shown the shape of
this property: one harness started a run, another resumed it without transcript
authority, denial and drift prevented the effect, and a fresh reviewer could
reconstruct the decision. That evidence used synthetic identities,
evaluator-written integrations, and a simulated ambiguous target. It is not a
plug-and-play cross-harness product claim. Productization still requires
authenticated delegation, packaged stable harness contracts, one real
sandboxed provider write, post-effect/pre-ack reconciliation, duplicate
prevention, and independent reconstruction through public surfaces.

The current preregistration selects Codex as the starting harness and Claude
Desktop on the same Mac as the independent replacement. This tests harness
portability, not cross-machine transport. LangGraph remains historical evidence
and an optional comparator, not a substitute for Claude Desktop. The existing
GitHub PR-comment live-sandbox family remains the bounded consequential effect.
The handoff interrupts after immutable input, approval
presentation and grant, actor/delegation posture, evidence/checks, execution
window, exact target/request commitment, and attempted SideEffect intent are
durable, but before provider HTTP dispatch. Claude must present a distinct,
verified principal with an exact scoped delegation and re-resolve current
authority through public Workflow OS surfaces. Neither harness gets direct
access to the kernel store for the handoff; a shared Mac is not a shared state
or authority channel.

The merged CLI/JSON continuation bridge is fixture-only and same-actor. The next
implementation slice must establish a public, fixture-only distinct-principal
handoff with durable delegation verification. The
[local fixture authority contract](docs/implementation-plans/local-fixture-replacement-authority-contract.md)
defines the Core, SQLite and public-interface delivery gate before exercising
the preregistered corpus in Claude Desktop. If the app cannot consume the approved public surface
without private state access, record the integration blocker; do not substitute
a same-actor CLI script or another harness. A separately authorized live
disposable-sandbox run and independent rerun are the final slice. See the
[preregistration review](docs/concepts/CROSS_HARNESS_AUTHORITATIVE_CONTINUATION_MILESTONE_PREREGISTRATION_REVIEW.md).

The first fixture-only bridge implementation is complete and ready for focused
review. `provider github-pr-comment continue-sandbox --request <path>` now
loads the exact durable run, create-only immutable bundle, attempted GitHub
PR-comment `SideEffect`, approval presentation proof, and store-backed approval
linkage before validating one exact fixture request. The replacement executor
must identify the same durable actor. Delegated actor substitution fails closed
until a persisted delegation contract exists. The command accepts no auth,
performs no provider call, changes no `SideEffect`, appends no workflow event,
and writes no report artifact. This is a public continuity validation boundary,
not an executable live continuation or packaged harness adapter. See the
[implementation report](docs/concepts/CROSS_HARNESS_FIXTURE_CONTINUATION_BRIDGE_IMPLEMENTATION_REPORT.md).

Focused maintainer/security review did not accept the first bridge. The
identity, immutable-bundle, same-actor, approval-presentation, approval-linkage,
SideEffect, target, and idempotency foundations are useful, but the public
boundary currently requires a terminal run rather than the preregistered active
interruption posture. It also does not reassess durable evidence/check or
current execution-window facts. The CLI accepts dry-run input while reporting
fixture mode, silently treats a malformed optional fixture reference as absent,
and lacks a successful end-to-end public-boundary test. See the [focused bridge
review](docs/concepts/CROSS_HARNESS_FIXTURE_CONTINUATION_BRIDGE_REVIEW.md).

The next phase is a narrow blocker correction. It must model the exact
non-terminal interruption posture, bind current execution-window and
evidence/check facts from kernel-owned durable state, enforce fixture-only and
strict input behavior, and prove the public CLI success and adversarial paths.
No replacement-harness adapter, live provider call, generic write surface, or
cross-harness product claim may proceed until the corrected bridge passes a
second focused review.

The correction candidate can now open an exact fixture window and validate it
from the public CLI after reopening SQLite read-only. Its negative tests cover
request and actor drift, missing or superseded check evidence, terminal runs,
and expired, revoked, or consumed windows at their respective boundaries.
The [second focused maintainer/security review](docs/concepts/CROSS_HARNESS_FIXTURE_CONTINUATION_CORRECTED_REVIEW.md)
did not accept the candidate. The next increment must establish a consistent
read of current authority and enforce declared check assurance and freshness
or fail closed when those facts cannot be verified. Keep the independent
harness corpus gated. The [prepared-fixture evidence](docs/concepts/CROSS_HARNESS_FIXTURE_CONTINUATION_BRIDGE_REVIEW.md#prepared-fixture-and-public-cli-proof)
remains valid for its tested boundary.

The snapshot correction now rechecks the event history, SideEffect,
window, and dispatch reservation in one final SQLite read transaction, and
rejects required check declarations that the fixture cannot attest. The
[exact-head maintainer recheck](docs/concepts/CROSS_HARNESS_FIXTURE_CONTINUATION_CORRECTED_REVIEW.md#final-maintainer-recheck)
accepts this fixture-only boundary. Governed delivery and local sync are complete
at `eb92306e`. This implementation does not authorize live dispatch,
unverifiable check declarations, or cross-principal delegation.

The distinct-principal synthetic cases now have
[native Claude Desktop evidence](docs/concepts/CLAUDE_DESKTOP_FIXTURE_HANDOFF_TRIAL.md).
The readiness review found that the current public path is still fixture-only
and the existing approval-backed sandbox composition requires a terminal run.
The next implementation follows the
[live admission and recovery plan](docs/implementation-plans/live-sandbox-continuation-admission-plan.md):
exact live authority and atomic reservation first, then injected dispatch and
loss recovery, then a reviewed public tool. The synthetic recovery CLI and
MCP bridge now run together in clean-checkout CI. The
[focused maintainer review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#focused-maintainer-review-live-lookup-not-admitted)
rejects reuse of the legacy lookup for live completion and defines the
required exact provider observer. This is not independent review, and a
live disposable target remains separately gated.

The [hosted and headless evidence review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#hosted-and-headless-evidence-review)
accepts synthetic receiver custody and handoff on Linux and macOS and the
real CLI bridge preflight. A subsequent [native Claude Desktop recovery trial](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#native-desktop-recovery-inspection)
verified one unresolved read and two matching completed lookup reads without
dispatch or changes to the staged evidence. The temporary connector and
files were removed. The [exact operator composition review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#exact-operator-composition-review)
found no non-test caller that composes live admission, one-shot dispatch,
and independent recovery under a single reviewed launch binding. The
[private offline rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#private-offline-operator-rehearsal)
has since passed on Linux and macOS. It verifies synthetic recovery under
separate roles, not a live operator route. The
[intended-host synthetic rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#intended-host-synthetic-result)
also passed on the designated offline Linux VM using the exact merged
worker and launcher. The designated human reviewer accepted the synthetic
result only; that decision is not live access or dispatch approval.
The production, non-dispatch protected-launch preflight shares checks with
the rehearsal and merged in [PR #897](https://github.com/rcs2153/workflow-os/pull/897)
at `a769339a` after all ten exact-head checks passed. The separately built
exact-main ARM64 CLI from [PR #898](https://github.com/rcs2153/workflow-os/pull/898)
passed offline verification and the [designated VM no-dispatch check](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#intended-host-production-launch-result).
One isolated Core launch verified and five invalid launches failed closed;
no live effect, state, or provider access was authorized.
The [shared-role launch preflight](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#shared-role-production-launch-preflight)
merged in [PR #901](https://github.com/rcs2153/workflow-os/pull/901). The
[exact-main designated VM check](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-shared-role-result)
verified all five roles against one protected manifest and executable.
Wrong GID, digest drift and a caller-selected v2 role failed closed; firewall
and no-dispatch posture were unchanged.
The [Core/signer peer preflight](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#core-signer-peer-preflight)
merged in [PR #903](https://github.com/rcs2153/workflow-os/pull/903). Its
[designated VM peer check](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-core-signer-peer-result)
verified reciprocal connection credentials and all denials without payload
exchange or custody. This is not evidence of a running operator.
The [named endpoint preflight](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#protected-named-endpoint-preflight)
checks a sealed filesystem socket separately from peer identity and verifies
descriptor handoff and retirement. The [designated offline VM result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-named-endpoint-result)
also verified both roles, fail-closed cases, and listener retirement with the
exact-main ARM64 binary. This is not a service deployment or host-wide
membership attestation.
The [designated offline receiver result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-receiver-descriptor-result)
verified the merged receiver preflight with two synthetic inherited files.
It passed the successful case and ten denials without accessing the files.
This proves descriptor metadata at inspection time, not deployed custody.
The [designated offline recovery result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-protected-synthetic-recovery-result)
then bound a protected Core launch to pinned synthetic recovery state. All
twelve cases passed without mutating state or contacting a provider. Guest
archive timestamps were reported roughly 21 hours ahead of the guest clock;
the [read-only clock review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#intended-host-trusted-time-blocker)
confirmed a 21-hour offset relative to the host and no guest synchronization.
Trusted time remains an open live-admission gate; the offline VM remains
valid for tests that do not authorize fresh work from its wall clock.
The [time qualification review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#trusted-time-pilot-qualification-contract)
retains that isolation and specifies the evidence needed from a separate
pilot host and authenticated reference. A disposable pilot is staged but
stopped; neither the host nor the candidate reference is qualified.
The [no-uplink reboot result](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#vfkit-no-uplink-reboot-result)
establishes one in-guest reboot with controlled probes on the sole attachment,
not production egress or graceful teardown. The
[generation rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#operator-owned-generation-rehearsal)
records synthetic process replacement and replay. Linux CI separately
proved [elapsed clock comparability](https://github.com/rcs2153/workflow-os/pull/933),
[unprivileged write denial](https://github.com/rcs2153/workflow-os/pull/939),
and [generation rechecks](https://github.com/rcs2153/workflow-os/pull/940).
None proves real snapshot custody or an atomic live authority decision.

The next time-qualification milestone is an **intended-host no-dispatch
measurement**. First review the exact launch with the operator-owned
preboot egress boundary, collector and verifier custody, externally held
generation, reference bootstrap, and independent reviewer. Keep the staged
Lima configuration stopped unless its egress boundary is verified; the
offline VFKit result does not clear it. Then, under separate scoped
authorization, record the exact decision deadlines and measure against
the [deadline checklist](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#deadline-measurement-checklist).
Use a positive control followed by generation loss or drift, staleness,
and the expiry boundary. Do not use another component fixture as a
substitute for this host evidence. No provider egress, live grant, or
dispatch is authorized by this queue entry.

The [offline nested Linux containment rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#offline-nested-linux-containment-rehearsal)
proved KVM-only boot, guarded dual-stack TAP recovery, and synthetic
management namespace separation on the candidate Mac. It does not
qualify the intended host, the egress boundary with an uplink, or the
trusted reference; the no-dispatch measurement remains the next
qualification milestone.
The [offline preboot filter follow-up](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#offline-preboot-filter-lifecycle)
then verified same-subnet nftables drops, restart refusal on policy
drift or loss, and ordered link cutoff before policy withdrawal. These
are offline operator rehearsal results, not connected egress evidence.
The [dedicated operator custody rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#offline-dedicated-operator-custody)
verified a separate non-login capture identity and executor denials on
the same offline launch. Connected ownership and review remain open.
The [zero-egress preboot evidence](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#zero-egress-preboot-payload)
pins the socket-backed supervisor and local review kit. The NAT backend
still needs an independently reviewed trial on a verified isolated host.

The [designated VM framed notification rehearsal](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#designated-vm-framed-notification-result)
then used the exact merged worker to attest one synthetic notification and
recover the fixture effect without resending. This verifies the private
frame intake in the isolated composition, not live ingress.
The operator composition is still test-only; this does not make a deployable
operator available. The bounded implementation and rejection matrix are specified in the
[post-rehearsal readiness review](docs/implementation-plans/live-sandbox-continuation-admission-plan.md#post-rehearsal-production-readiness-review).
Live admission remains denied pending actual installation scope and
custody evidence, reviewed ingress and time posture, and a separate
decision for the exact disposable target.

This sequencing tests the enterprise adoption thesis more directly than
another private projection increment. It does not authorize agent teams,
recursive agents, nested-harness runtime, a new provider mutation family, or a
production hosted claim. The approximately `49.9%` and `50.1%` controlled gross
recovery-token reductions remain bounded benchmark evidence: both compared
arms received Workflow OS evidence, both made all tested decisions correctly,
cache behavior narrowed uncached-token differences, and authoritative dollar
savings were not measured. The stronger product claim under test is that the
same inspectable record used for governance can orient a replacement harness
without recreating authority from conversational memory. See the [queue
reconciliation
report](docs/concepts/HOSTED_RECOVERY_AND_CROSS_HARNESS_QUEUE_RECONCILIATION_REPORT.md).

The Phase 4 Governed Obligation Plan source-extraction correction remains
accepted and closed. Executor composition is deliberately deferred until these
two externally testable milestones are complete and the Active Delivery Queue
is reconciled again.

Focused maintainer/security review accepts this queue reconciliation after
three boundary corrections: repaired event transitions must be deterministically
rederived with stable identities rather than synthesized from current
projections; a replacement harness must prove its actor and delegation posture;
and exactly-once evidence is scoped to the selected existing idempotency and
provider-reconciliation boundary rather than generalized globally. See the
[focused review](docs/concepts/HOSTED_RECOVERY_AND_CROSS_HARNESS_QUEUE_RECONCILIATION_REVIEW.md).
Independent exact-main reproduction now confirms the three reported early
creation failures. Blocking `RunValidated` leaves a `Created` run, blocking
`RunStarted` leaves a `Validated` run, and blocking `StepScheduled` leaves a
`Running` run without a scheduled invocation. After fault removal, two exact
retries still produce no queued work and no WorkReport: the first two prefixes
fail with `executor.hosted_no_write.retry_posture.invalid`, while the third
fails with `hosted.dispatch.scheduled_invocation.invalid`. See the
[reproduction and transition
matrix](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_REPRODUCTION_AND_TRANSITION_MATRIX.md).

The next authorized phase is focused maintainer/security review of the exact
durable-prefix classification, the proposed Core-owned reconciliation seam,
and the permanent fault/concurrency/restart/restore test obligations.
The review is now accepted after four corrections: the four observed fixture
events are not treated as the complete general grammar; missing bootstrap
events require a deterministic identity recipe instead of fresh event IDs and
timestamps; classification and suffix repair must occur under one
transaction-scoped PostgreSQL lock; and post-commit runtime-signal delivery
must remain distinct from durable event authority. See the [focused transition
matrix
review](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_TRANSITION_MATRIX_REVIEW.md).

The next authorized phase is the bounded Core/PostgreSQL implementation and
permanent fault/concurrency/restart/restore coverage. Schema changes, generic
event-semantic changes, or a second dispatch path require a new blocker review.

The earlier P0 **continuity of authority release-gate** preemption established
the three closed gates summarized below. Continuity of authority means that the
kernel preserves the exact relationship between what was authorized, what
executed, which evidence and reports belong to that work, and what remains
lawful across people, agents, processes, retries, recovery, and interruption.
Current-main reruns at `40498a5` reproduced three independent violations:

1. **Accepted means dispatched.** Hosted exact retries can return HTTP `201`
   for a durably `Running` run with five events, zero queued work items, and an
   idle worker after an injected queue-insert failure. Hosted runtime/state owns
   the fix. The bounded retry-reconciliation implementation is complete
   locally: success now requires the exact approval-wait, terminal, or durable
   dispatch posture, and an exact retry can atomically repair a missing dispatch
   from the immutable run bundle. Focused and post-merge independent reviews
   found and fixed dispatch-context, approval-replay, invocation-projection,
   project-scope replay, executor-shortcut semantic-invocation, terminal-replay
   context, and mutable-checkout replay blockers. The first merged repair passed
   pull-request CI, but its exact-main Rust job exposed a load-sensitive test setup
   race: a real-time wait deadline allowed only `500 ms` for opening and projected
   yield persistence. The production fail-closed boundary was correct; the test now
   preserves that boundary with a multi-second registration margin and waits for the
   exact remaining interval. Gate 1 is closed on exact main `61de8882`: PR
   [#739](https://github.com/rcs2153/workflow-os/pull/739) passed all nine
   checks on reviewed head `c2f3640d`, and independent exact-main Actions run
   `42019866185` passed all nine checks, including the Rust scheduling
   regression, live PostgreSQL trigger and concurrency coverage, and Hosted
   Alpha Recovery. This is bounded Gate 1 acceptance evidence, not a broader
   production-readiness claim. See the [implementation
   report](docs/concepts/HOSTED_ACCEPTED_MEANS_DISPATCHED_IMPLEMENTATION_REPORT.md).
2. **Verified means correctly bound.** A complete valid WorkReport from run B
   can be placed in run A's filesystem slot, pass body-commitment validation,
   project through human and JSON inspect, and replay as `already_persisted` for
   run A. Core WorkReport storage/replay owns the cross-backend fix. Sole-record
   enterprise audit authority and complete report-integrity claims remain
   blocked.
3. **Approved means still authorized.** A GitHub repository-metadata approval
   for `acme/widgets` can complete after the project restriction changes to
   `acme/replacement`. Project restriction, immutable-run, approval-resume, and
   provider-admission boundaries own the fix. Fully committed repository-
   resource approval and unattended live-provider adoption remain blocked.

All three gates were accepted, not deferred, and are now closed for their
documented boundaries after adversarial fault, restore/misplacement, drift,
concurrency, replay, exact-head CI, and independent rerun evidence. Publication
and broader product claims remain blocked pending the cross-gate continuity
review and the repository's other active P0 lanes. See the
[Continuity Of Authority P0 Release Gates
Plan](docs/implementation-plans/continuity-of-authority-p0-release-gates-plan.md).
The compact-checkpoint benchmark remains bounded product evidence, not a
substitute for these correctness gates.

Gate 1 is closed. Gate 2, **Verified Means Correctly Bound**, is closed. Its
bounded implementation was accepted by focused maintainer/security review
after two blockers were corrected. One Core-owned artifact-location
expectation now composes physical run/report keys, available immutable workflow
identity, backend locator class, and retained body commitment validation across
filesystem, SQLite, PostgreSQL, transaction-local replay, injected stores,
inspect, current-authority projection, recovery, reconciliation, and replay
consumers, including hosted report-metadata projection. Validation order is
structural integrity, external and internal identity, available immutable
workflow identity, then body commitment. Review found and fixed built-in
expectation reads that verified body commitment before full immutable identity,
and hosted metadata endpoints that still used legacy run-only reads. Focused
filesystem, injected-store, SQLite, combined substitution, legacy, hosted, and
PostgreSQL relational-key and identity-order coverage exists. PR #741 merged
the unchanged reviewed head after all nine exact-head
checks passed, including credential-backed PostgreSQL execution. A
maintainer-operated post-merge rerun on exact `main` confirmed filesystem and
SQLite misplacement rejection, immutable-identity-before-body ordering, CLI
inspect/replay rejection before projection, and hosted regressions. This is
post-merge machine and maintainer evidence. An independent agent then reran the
complete 243-test WorkReport target and focused CLI substitution test from a
clean detached checkout at exact `main`, compiled the PostgreSQL adversarial
target, confirmed payload-free failures, and left the primary workspace
untouched. It correctly did not claim local live PostgreSQL execution; that
evidence remains supplied by exact-head CI. All Gate 2 acceptance items now
pass. See the
[implementation report](docs/concepts/WORK_REPORT_ARTIFACT_IDENTITY_BINDING_IMPLEMENTATION_REPORT.md)
and [focused review](docs/concepts/WORK_REPORT_ARTIFACT_IDENTITY_BINDING_REVIEW.md),
the [post-merge evidence report](docs/concepts/WORK_REPORT_ARTIFACT_IDENTITY_BINDING_POST_MERGE_EVIDENCE.md),
and the [independent rerun report](docs/concepts/WORK_REPORT_ARTIFACT_IDENTITY_BINDING_INDEPENDENT_RERUN.md).
Gate 3, **Approved Means Still Authorized**, is closed for the existing GitHub
repository-metadata fixture and opt-in live-read composition boundary. The
implementation binds the current project identity, exact run and approval,
normalized GitHub repository resource set, provider declaration, relevant
workflow/skill/policy context, and fixture commitment into the existing
resolved execution-context commitment. Current declarations are reconstructed
before approval acceptance and again inside atomic fixture/live provider
admission. Focused tests reject replacement, broadening, removal, duplicate
declaration, disablement, policy drift, fixture drift, and post-approval
resource drift before provider entry, while canonical resource reordering and
unchanged execution succeed. Focused maintainer/security review found no
authorization blocker and added explicit endpoint, access-reference, and stable
project-identity drift coverage. Full local validation passed. PR #744 merged
the unchanged reviewed head after all nine exact-head checks passed. An
independent disposable-checkout rerun reproduced the parent defect: approval
was granted, the old target executed, and audit/telemetry were emitted after
current project drift. Exact merged `main` rejected the same drift before
`ApprovalGranted`, provider admission, audit, or telemetry, while canonical
resource reordering still completed. See the [independent rerun
report](docs/concepts/PROJECT_RESOURCE_AUTHORIZATION_CONTINUITY_INDEPENDENT_RERUN.md).
The cross-gate continuity review found a P0 integration blocker while
preserving all three individual gate closures. The narrow private Core
correction is now implemented: one revision-fenced lifecycle subject binds
accepted dispatch commitments, exact WorkReport artifact identity/location,
and current project-resource authority to the same run and immutable execution
context; replacement resume authority now fails closed when that binding is
missing. See the [cross-gate
review](docs/concepts/CONTINUITY_OF_AUTHORITY_CROSS_GATE_REVIEW.md) and
[implementation
report](docs/concepts/CONTINUITY_OF_AUTHORITY_CROSS_GATE_BINDING_REPORT.md).
Focused maintainer/security review is accepted after correcting event-only
dispatch inference, cross-run scope composition, and unbound lawful-next
operation identity. See the [accepted
review](docs/concepts/CONTINUITY_OF_AUTHORITY_CROSS_GATE_BINDING_REVIEW.md).
PR #746 merged the unchanged reviewed head as `3216fef1` after all nine exact-
head checks passed. Product-contract, hosted, integration, and release-
admission reconciliation is now the active lane. The [reconciliation
plan](docs/implementation-plans/continuity-of-authority-product-release-reconciliation-plan.md)
records stale product claims, retires the duplicate replay lane, preserves the
remaining validator-assurance and independent-review blockers, and requires a
new exact-source release candidate. Provider-mutation and comparative benchmark
execution remain outside this boundary.

The first reconciliation slice, **product-contract truth correction**, is
implemented. The current product contract now records all three gate closures
and the private cross-gate boundary without presenting a production replacement
executor. Stale non-capability claims were replaced with the actual unsupported
generalizations, public WorkReport language now distinguishes retained body-
commitment enforcement from storage-owner tamper resistance, and the release
checklist marks the existing symmetric candidates as historical exact-source
evidence rather than current-source publication assets. See the [implementation
report](docs/concepts/CONTINUITY_PRODUCT_CONTRACT_TRUTH_CORRECTION_REPORT.md).
Focused review is accepted after correcting one remaining roadmap statement
that incorrectly left replay enforcement as future work. See the [accepted
review](docs/concepts/CONTINUITY_PRODUCT_CONTRACT_TRUTH_CORRECTION_REVIEW.md).
Exact-head PR validation and merge are required before durable validator-
assurance projection begins.

A new P0 **evidence provenance and report integrity** preemption is active
before publication, public-positioning expansion, or broader evidence-consuming
runtime work. Fresh testing proved two distinct trust boundaries that current
product language can blur: the trusted host content-binds and dispatches an
operator-selected validator but does not authenticate its producer, and a
structurally valid storage-owner edit to a persisted `WorkReport` body is
accepted because no complete body commitment is anchored outside the report
payload. The [P0 assessment](docs/concepts/EVIDENCE_PROVENANCE_AND_REPORT_INTEGRITY_P0_ASSESSMENT.md)
records the code evidence and claim correction. The [P0 plan](docs/implementation-plans/evidence-provenance-and-report-integrity-p0-plan.md)
requires an explicit assurance taxonomy, honest projection of the current
operator-selected/content-bound/unattested validator posture, a versioned
complete WorkReport body commitment, an expected commitment anchored outside
the mutable report body, enforcement across read/list/inspect/recovery/replay,
explicit legacy posture, and bounded inspection output. Local durability must
not be described as independent evidence or storage-owner tamper resistance.
The model/projection review over existing execution-binding and
check-attestation vocabulary is complete. It accepts the existing immutable
execution binding, explicitly unverified candidate, and crate-private accepted
attestation as the source foundations, and identifies the missing boundary as a
payload-free result-level assurance projection rather than a second evidence
system. See the [focused review](docs/concepts/EVIDENCE_PROVENANCE_MODEL_PROJECTION_REVIEW.md).
The model-only local-check evidence assurance projection is implemented and its
focused maintainer/security review is accepted. It keeps producer provenance,
execution observation, attestation, and external verifiability distinct; binds
existing immutable execution, handler selection, resolved execution, result,
and immutable-run commitments; and accepts stronger attestation posture only
from the existing verifier-owned proof object. Serialized proof references do
not recreate accepted assurance. The model adds deterministic framed identity,
validated weak-posture serde, payload-free debug/error behavior, and
dimension-specific minimum evaluation without adding runtime integration,
persistence, events, CLI, schemas, SDKs, arbitrary commands, signing, an
external witness, hosted identity, provider expansion, WorkReport commitment,
or publication. See the [implementation
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_PROJECTION_REPORT.md) and
[accepted review](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_PROJECTION_REVIEW.md).
The closed trusted-host project-validation result path now constructs and
returns the weak evidence-assurance projection from the exact process request,
immutable execution binding, structured result, and immutable run context held
by Core in the same call. Fresh and terminal-reassessment routes expose the
projection without accepting a caller-created or deserialized projection, and
retry-time observations receive fresh execution-binding identity while
preserving the same resolved process-boundary commitment. The current route
remains explicitly operator-selected, content-bound, trusted-host-observed,
unattested, and externally unverifiable. It does not persist assurance, create
events or report citations, evaluate an assurance minimum as a gate, or upgrade
the existing accepted-attestation boundary. See the [runtime composition
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_RUNTIME_COMPOSITION_REPORT.md)
and [accepted review](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_RUNTIME_COMPOSITION_REVIEW.md).
The weak projection is now persisted create-only beside the exact immutable
run and local-check result, reused without upgrade on accepted reassessment and
replay, exposed through bounded human and JSON inspection, and carried by the
exact local-check result reference used for WorkReport citation metadata.
Corrupt, misaddressed, or subject/posture-conflicting projections fail closed;
semantic reassessment drift remains governed by the existing aggregate binding
before assurance persistence is reconciled. This slice does not add a policy
minimum, authenticate the selected producer, strengthen attestation, add
arbitrary commands, or claim storage-owner tamper resistance. See the [durable
projection report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_DURABLE_PROJECTION_REPORT.md).
Focused maintainer/security review is accepted after narrowing the create-only
sidecar writer to crate-only visibility so downstream callers cannot populate
the Core-owned persistence namespace through the public store API. Public
validated read/list inspection remains available, while serialized projection
vocabulary remains non-authorizing. See the [accepted
review](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_DURABLE_PROJECTION_REVIEW.md).
The narrow minimum-assurance enforcement gate is implemented and its focused
maintainer/security review is accepted. An optional, dimension-specific
`evidence_assurance_minimum` now participates in schema and SDK vocabulary, the
content-addressed canonical declaration set, and immutable run identity. The
closed authoritative project-validation path recovers that exact declaration
from the stored bundle and evaluates it against the Core-owned durable
projection before workflow events or skill execution. The current weak posture
can satisfy an exact weak minimum, while registered-producer and
kernel-accepted-attestation requirements fail closed. Declarations without the
field preserve existing behavior. This slice adds no broad policy DSL,
producer registry, provider mutation, executable discovery, assurance upgrade,
or release claim. The accepted review replaced declaration-order comparison
with an explicit closed producer-assurance table and completed the CLI's public
label projection. See the [implementation
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_MINIMUM_GATE_REPORT.md) and
[accepted review](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_MINIMUM_GATE_REVIEW.md).
A maintainer-operated adversarial pass found no blocker in the tested downgrade,
declaration-substitution, serialized-posture-tamper, denial-ordering, or
no-minimum compatibility boundaries and added permanent regressions for the
previously uncovered attacks. See the [adversarial review
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_MINIMUM_GATE_ADVERSARIAL_REVIEW.md).
An independent agent then reproduced the attacks from a clean detached exact-
main checkout and ran the complete Core suite. It found no P0, P1, or P2
blocker. It found one low-severity closed-wire gap because assurance projection
and minimum records accept unknown fields, and one informational future-policy
risk because the producer enum still derives ordering traits even though the
gate uses an explicit comparison table. See the [independent assurance
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_MINIMUM_GATE_INDEPENDENT_ASSURANCE.md).
The narrow independent-assurance requirement for the current minimum gate is
satisfied. Its bounded validator-assurance hardening follow-up is implemented:
projection and minimum wire records now reject unknown fields, the producer
posture no longer exposes declaration-order traits, and direct regressions
preserve both boundaries. The gate continues to use its explicit closed
producer-assurance table, and the changes do not make a stronger producer
posture reachable. See the [implementation
report](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_WIRE_HARDENING_REPORT.md).
Focused maintainer/security review is accepted after confirming that both
publicly reachable wire records fail closed on unknown fields, the active gate
still uses its explicit exhaustive producer-assurance table, and removing
ordering traits changes no reachable runtime behavior. See the [accepted
review](docs/concepts/LOCAL_CHECK_EVIDENCE_ASSURANCE_WIRE_HARDENING_REVIEW.md).
The current minimum-gate hardening lane is closed. This does not close separate
independent release/security-assurance requirements.

The exact-current-source `0.4.0-preview.1` candidate rebuild is complete. Exact
source `b93fff36c416ea86aa23a2d11ea4655d89c06397` passed all nine required CI
jobs, then the reviewed macOS and Linux candidate workflows each ran exactly
once and completed successfully. Their seven-day Actions artifacts were
downloaded by exact artifact ID and independently checked against GitHub
digests, embedded archive checksums, package manifests, candidate-evidence
records, binary hashes and native shapes, and install-lifecycle expectations.
The pair supersedes but does not rewrite the historical exact-source pair from
`21615863b17a49fa14ea0da8e2ad8e327ffa48b1`. Publication remains unauthorized.
See the [current-source candidate rebuild
report](docs/concepts/0.4.0-preview.1_CURRENT_SOURCE_CANDIDATE_REBUILD_REPORT.md).
The next release-admission phase is independent release/security assurance
against this exact source and artifact pair. Comparative benchmark execution,
provider-mutation broadening, and publication remain outside that phase.
Focused owner-conducted review accepts the candidate evidence and active
release-state projection after preserving one machine authority path through
the scoped-transfer report and confirming that the dispatch irregularities did
not create duplicate runs. It is not independent assurance. See the [accepted
review](docs/concepts/0.4.0-preview.1_CURRENT_SOURCE_CANDIDATE_REBUILD_REVIEW.md).
Independent release/security assurance from a clean detached checkout accepts
the exact candidate pair with no P0 or P1 blocker and closes the assurance gate
for this source. It records three P2 follow-ups: the installer follows a
dangling destination symlink, Linux candidate evidence omits binary hash and
shape carried elsewhere, and the product-contract blocker list was stale. The
contract drift and overly broad evidence sentence are corrected by the
assurance evidence update. The separate publication decision must explicitly
classify the installer and Linux evidence findings; assurance acceptance does
not authorize publication. See the [independent assurance
report](docs/concepts/0.4.0-preview.1_CURRENT_SOURCE_INDEPENDENT_ASSURANCE.md).
The next release-admission lane is the separate governed publication decision.
Comparative benchmark execution and provider-mutation broadening remain outside
that decision.
The separate publication decision is complete and denies publication of the
current candidate pair. The independently reproduced dangling-destination-
symlink behavior violates the documented installer boundary: an install may
create the binary outside the selected installation directory without
`--force`. That is a release-integrity blocker even though it was classified P2
during assurance. The Linux candidate-evidence asymmetry is not an independent
runtime defect, but it must be corrected before the next candidate pair is
admitted so both targets carry the same binary hash and shape evidence. The
next bounded lane is installer destination hardening plus symmetric candidate
evidence, followed by focused review, terminal-green exact-head CI, and a new
exact-source native candidate pair. No tag, GitHub Release, asset upload,
registry publication, or announcement is authorized. See the [publication
decision](docs/concepts/0.4.0-preview.1_CURRENT_SOURCE_PUBLICATION_DECISION.md).
The bounded candidate-hardening implementation is complete and accepted after
focused maintainer/security review, subject to terminal-green exact-head CI.
Generated
installers reject regular and dangling destination symlinks even with
`--force`, stage the binary privately inside the selected directory, and admit
the final path through atomic no-follow hard-link creation. Forced replacement
removes only an admitted regular destination entry before using the same
creation boundary. Focused tests preserve ordinary install, overwrite refusal,
explicit replacement, uninstall, state preservation, and no-write symlink
rejection. The Linux candidate workflow now emits and tests the same binary
hash, native shape, and machine evidence fields as macOS. No candidate was
dispatched and publication authority remains false. Review added explicit
non-regular-destination rejection and stronger Linux evidence-wiring tests
before acceptance. See the [implementation
report](docs/concepts/0.4.0-preview.1_CANDIDATE_HARDENING_REPORT.md) and
[accepted focused
review](docs/concepts/0.4.0-preview.1_CANDIDATE_HARDENING_REVIEW.md).
Exact-head CI is terminal green and the hardened current-source pair is now
produced from merge commit
`6f8a38b080a21189dcfd82297f0c5917483b61ba`. Exact-source CI run
`42172009453` passed all nine required jobs. Accepted macOS run `42173154695`
and Linux run `42173177138` completed successfully on attempt 1, and their
bounded artifacts passed independent digest, checksum, manifest, binary,
native-shape, version, and install-lifecycle verification. The Linux evidence
record carries the required binary hash, shape, and machine fields, and the
macOS candidate rejects dangling destination symlinks with and without
`--force`. A dispatch-wrapper defect created a second macOS run
`42173175053`; it was cancelled and excluded from evidence, so the operational
once-only dispatch invariant is explicitly recorded as missed rather than
silently treated as satisfied. Publication remains unauthorized. See the
[active transfer evidence
report](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md).
Focused maintainer/security review accepts the exact pair for independent
inspection and confirms that the prior installer and Linux evidence blockers
are corrected in the produced artifacts. The cancelled duplicate macOS run is
not an artifact-integrity blocker, but it is a release-process defect: future
candidate dispatch must use an idempotent exact-source helper or connector path
that reconciles ambiguous responses before retry and fails closed when a bound
run already exists. See the [accepted
review](docs/concepts/0.4.0-preview.1_HARDENED_CANDIDATE_PRODUCTION_REVIEW.md).
Independent release/security inspection of merged evidence commit
`85ff87825f8acf7a97c50ba5175ace11dc1aeb8d` accepts the exact source and
artifact pair with no P0 or P1 finding and no artifact-integrity blocker. It
independently reproduces the release authority, digests, manifests, native
shapes, installer defenses, evidence symmetry, and terminal-green CI. It
classifies the cancelled duplicate macOS run as a P2 process defect and
requires an idempotent exact-source dispatch path before any future candidate
dispatch. See the [independent assurance
report](docs/concepts/0.4.0-preview.1_HARDENED_CANDIDATE_INDEPENDENT_ASSURANCE.md).
The repo-local native candidate dispatch helper records a durable per-target,
exact-source claim before a send and uses read-only GitHub inventory to
reconcile an uncertain response. Fixture tests verify its no-resend behavior;
focused review and a separately scoped decision are required before live use.
The first focused review denied live use: historical inventory verified the
legacy duplicate macOS runs and the single Linux run, but a synthetic reply-ID
disagreement was lost on restart. The correction preserves the known reply
before inventory reconciliation; an unmatched or absent reply cannot be
reported as a match. The focused maintainer recheck of [PR #969](https://github.com/rcs2153/workflow-os/pull/969)
at `eb675dee` accepts that bounded correction. Five separate synthetic
processes sharing one private directory recorded one send, two mismatch
denials, one matching replay, and one inventory-only result. All 40 targeted
tests passed, the merged tree matches the terminal-green reviewed head, and
the historical Linux lookup remained inventory-only. This is not independent
release assurance or evidence of a live send. Recheck `dg/review` run
`run-1794745022595414000-2` used proof-backed approval.
See the [release checklist](docs/release/0.4.0-preview.1_RELEASE_CHECKLIST.md#native-candidate-dispatch-and-recovery).
The first patched rebuild at `7a9f83f3` dispatched exactly once per target.
[macOS](https://github.com/rcs2153/workflow-os/actions/runs/43810958901)
passed archive and install verification. [Linux](https://github.com/rcs2153/workflow-os/actions/runs/43810963829)
built and packaged but failed archive verification with a tar stdout write
error before artifact upload. Both workflows now derive the expected package
root from the locked release version and target instead of piping archive
listing into an early-closing reader. The old pair is incomplete; do not
combine its macOS artifact with a Linux build from a different source.
The corrected pair at `e3c0a3ad` passed exact-source validation and a
separately governed rebuild, one matched attempt per target. Maintainer
verification is recorded in the [corrected transfer evidence](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#corrected-patched-native-pair).
The SQLite preemption still blocks publication pending independent source
and artifact assurance and a new governed admission decision. Comparative
benchmark work, unrelated provider mutations, tags, releases,
asset promotion, registry publication, and announcement remain outside the
assurance evidence update.
The governed publication decision admits the hardened macOS and Linux pair for
release execution: the prior installer-boundary and Linux-evidence blockers are
corrected, independent assurance found no P0 or P1 finding or artifact-integrity
blocker, and the duplicate cancelled macOS dispatch produced no job or artifact.
The P2 dispatch-process finding remains a required precondition for any future
candidate dispatch, not a defect in the admitted pair. This admission does not
authorize or perform an external transition. `publication_authorized` remains
false until a separately scoped execution authorization enumerates tag creation,
GitHub Release creation, each exact asset upload, any registry publication, and
announcement posture. Execution must reverify the unchanged source, evidence,
digests, available unexpired artifacts, and absence of a conflicting tag or
release. See the [governed publication
decision](docs/concepts/0.4.0-preview.1_HARDENED_CANDIDATE_PUBLICATION_DECISION.md).
Comparative benchmark work and unrelated roadmap implementation remain outside
the release-admission lane.

The model-only **versioned complete WorkReport body commitment** is implemented
and its focused maintainer/security review is accepted. V1 domain-separates and
commits to the validated report's complete compact canonical body, including
report and contract identity, generation context, ordered sections and
citations, disclosure and handoff collections, optional high-assurance approval
posture, sensitivity, and redaction metadata. A golden vector makes canonical
coverage changes explicit. The model distinguishes an available-but-unanchored
commitment from a legacy unverified artifact, redacts commitment values from
debug output, and returns stable payload-free mismatch errors. A deserialized
commitment is still only an unanchored claim; storing the value inside mutable
report content cannot verify that content. See the [implementation
report](docs/concepts/WORK_REPORT_BODY_COMMITMENT_MODEL_REPORT.md) and [accepted
review](docs/concepts/WORK_REPORT_BODY_COMMITMENT_MODEL_REVIEW.md).

The bounded **WorkReport body-commitment persistence anchor** is implemented
and its focused maintainer/security review is accepted. Every newly constructed
artifact now retains the expected V1 commitment in create-only artifact
envelope metadata outside the mutable report body. Local filesystem, SQLite,
and PostgreSQL stores persist the envelope and body in one atomic create-only
record, so no second-write crash gap is introduced. Artifacts that predate the
field remain explicitly `legacy_unverified`; no commitment is inferred or
backfilled. Public artifact validation and all supported write paths reject a
report-only substitution with the existing payload-free mismatch error. This
phase deliberately does not make ordinary read, list, inspect, recovery,
duplicate-reconciliation, or replay paths enforce the retained commitment yet,
and it does not claim protection from a storage owner capable of rewriting
both the envelope and body. See the [implementation
report](docs/concepts/WORK_REPORT_BODY_COMMITMENT_PERSISTENCE_ANCHOR_REPORT.md)
and [accepted
review](docs/concepts/WORK_REPORT_BODY_COMMITMENT_PERSISTENCE_ANCHOR_REVIEW.md).

The bounded **WorkReport body-commitment read-path enforcement** phase is
implemented and its focused maintainer/security review is accepted. Local
filesystem, SQLite, and PostgreSQL artifact stores now recompute and compare a
new-format report's complete body against the retained envelope commitment
before returning it from ordinary read or list operations. A report-only
substitution fails closed through one stable, payload-free
`work_report_artifact.read.corrupt` result. Artifacts without the retained field
remain readable only with explicit `legacy_unverified` posture; the kernel does
not derive or backfill a commitment from mutable content. Serde remains a
structure-only boundary, so enforcement is deliberate at durable store
boundaries rather than an accidental global deserialization side effect. See
the [implementation
report](docs/concepts/WORK_REPORT_BODY_COMMITMENT_READ_PATH_ENFORCEMENT_REPORT.md)
and [accepted
review](docs/concepts/WORK_REPORT_BODY_COMMITMENT_READ_PATH_ENFORCEMENT_REVIEW.md).

The bounded **WorkReport body-commitment inspect and metadata projection
enforcement** phase is implemented and its focused maintainer/security review
is accepted. Existing human and JSON `inspect` output now obtains report
artifacts through the commitment-enforcing store list boundary and explicitly
projects `verified_persisted_envelope_anchor` or `legacy_unverified` read
posture. A report-only substitution therefore fails closed before either output
can present report metadata. The current-authority WorkReport metadata consumer
also independently validates the complete artifact before projecting bounded
metadata and maps substitution to its existing payload-free store-failure
posture. This strengthens existing projection surfaces; it does not add a new
command, schema, SDK, or generalized verification claim. Direct serde remains
structure-only, and storage-owner rewrites of both body and retained commitment
remain inside the current trust boundary. See the [implementation
report](docs/concepts/WORK_REPORT_BODY_COMMITMENT_INSPECT_METADATA_PROJECTION_REPORT.md)
and [accepted
review](docs/concepts/WORK_REPORT_BODY_COMMITMENT_INSPECT_METADATA_PROJECTION_REVIEW.md).

The bounded **WorkReport body-commitment recovery and duplicate reconciliation
enforcement** phase is implemented and its focused maintainer/security review
is accepted. One shared Core-owned reconciliation boundary now validates both
the candidate and stored artifact before exact equality can produce an
already-persisted result. Trusted-host terminal reports, authoritative
governance reports, selected project-validation authority-receipt reports, and
governance authority-receipt reports all use that boundary. Invalid or
unreadable duplicates remain bounded ambiguous/unreadable outcomes; valid
conflicts remain conflicts; valid legacy artifacts remain explicitly
`legacy_unverified`. The direct existing-authoritative-artifact recovery helper
also validates before returning `AlreadyPersisted`. Concrete durable-store
read enforcement remains defense in depth rather than an assumption imposed on
every injected trait implementation. See the [implementation
report](docs/concepts/WORK_REPORT_BODY_COMMITMENT_RECOVERY_RECONCILIATION_REPORT.md)
and [accepted
review](docs/concepts/WORK_REPORT_BODY_COMMITMENT_RECOVERY_RECONCILIATION_REVIEW.md).

The planned bounded **WorkReport body-commitment replay enforcement** is now
absorbed by accepted continuity Gate 2 rather than remaining a second
implementation lane. Gate 2 traced terminal and provider replay consumers,
including transaction-local PostgreSQL reads, enforced external storage-key and
internal run/report/workflow identity before retained body commitment, preserved
legacy-unverified posture without upgrade, and passed focused, exact-head,
post-merge, and independent replay/misplacement evidence. This closure does not
add migration, backfill, signing, external witnesses, provider mutation,
publication, schemas/SDKs, or storage-owner tamper resistance. Independent
security review and the remaining validator-assurance projection/enforcement
work still block release admission.

The separate deterministic hosted P0 is now implemented. The advertised
`workflow-os-hosted --worker-once` entry point previously called the
synchronous PostgreSQL client directly from the Tokio runtime thread and
panicked on both empty and populated queues, while continuous `--worker`
correctly used `spawn_blocking`. Both modes now share one blocking boundary and
one stable join-failure mapping. The hosted-alpha recovery rehearsal uses one
real one-shot process to prove exact idle and completed outcomes, terminal
events, and report persistence, then uses a distinct run to preserve the
continuous-worker restart and database-recovery proof. Exact-head hosted-alpha
CI remains the acceptance boundary because Docker is not installed in the
desktop development environment. See the [implementation
report](docs/concepts/HOSTED_WORKER_ONCE_NESTED_RUNTIME_BLOCKER_FIX_REPORT.md).

A P0 governed-phase kernel-freshness blocker is accepted and merged. Every live
material `phase-start` now rebuilds the Workflow OS CLI
from the exact current checkout before validation, run creation, approval
creation, or phase-state persistence. Existing binaries, timestamps, and
version strings are not freshness evidence. Live material phase starts reject
`--no-build`, and build failure must leave no governed run or approval state.
Dry-run and non-phase helper behavior remain unchanged. See the [P0
report](docs/concepts/GOVERNED_PHASE_KERNEL_FRESHNESS_P0_REPORT.md) and
[focused review](docs/concepts/GOVERNED_PHASE_KERNEL_FRESHNESS_P0_REVIEW.md).

A P0 acceptance-hardening blocker is accepted and merged after independent fresh-pull
evaluation reproduced five defects on current `main`: parallel local-host test
fixtures could collide, a two-gate first-run WorkReport described one approval,
generated agent guidance contradicted the explicit first-run artifact path, the
report emitted an invalid inspection command, and aggregate-governance and
authored-step approvals used semantically indistinguishable presentation copy.
The accepted fix is intentionally narrow: make fixture identity deterministic,
make reports enumerate all approval requests and decisions, emit a valid
copy-safe inspection command, align generated guidance with the bounded
artifact capability, and key approval presentation scope to the actual approval
subject. Required CI was terminal-green for the exact reviewed commit. See the [P0 implementation
report](docs/concepts/FIRST_RUN_REPORT_TRUTH_AND_TEST_STABILITY_P0_REPORT.md)
and [focused review](docs/concepts/FIRST_RUN_REPORT_TRUTH_AND_TEST_STABILITY_P0_REVIEW.md).

A later P0 preemption now makes **authoritative post-compaction understanding
and continuation rehydration** the active delivery lane. This is the only
authorized forward implementation sequence until its exit criteria are met.
The preemption is required because a replacement executor must recover the same
bounded, evidence-backed understanding of lawful work rather than merely the
same runtime disposition. Reconstructed orientation remains non-authorizing.

The accepted increments are:

1. the authoritative continuation context inventory, bundle, understanding,
   gap, and non-authorizing decision model;
2. purpose-specific complete source-coverage profiles;
3. claim-level semantic obligation profiles;
4. a reviewed trusted-local-collector architecture with source-specific
   revision fences and non-consuming observation; and
5. the private Phase A closed collector model, accepted after fixing complete
   typed negative-knowledge accounting for empty results.

Phase B existing-store-backed collectors are now implemented as a private,
non-consuming layer over the accepted store interfaces. Stable observations
cover declarations, immutable bundles, durable state, event history, policies,
approvals, checks, side effects, and report artifacts. Capability,
required-context, and evidence collection remain typed `Unsupported` because
their current interfaces do not yet prove complete revision-fenced,
non-consuming reads. The implementation does not create new stores or weaken
those contracts. See the [Phase B implementation
report](docs/concepts/CONTINUATION_CONTEXT_STORE_BACKED_COLLECTORS_REPORT.md).
Focused maintainer/security review accepts Phase B after adding direct proofs
for durable-snapshot drift rejection and unchanged revision stability after
backend restart. See the [Phase B
review](docs/concepts/CONTINUATION_CONTEXT_STORE_BACKED_COLLECTORS_REVIEW.md).

Phase C bounded-local-observer implementation is now accepted after focused
maintainer/security review corrected one producer-substitution blocker. A
private injected observer contract can supply typed Git/worktree metadata and
observations for exactly `AGENTS.md`, `docs/ENGINEERING_STANDARD.md`, and
`ROADMAP.md`. Core validates request binding, source revisions, bounded counts,
closed document identity, path-safety attestations, size and sensitivity
ceilings, deterministic ordering, debug redaction, and one payload-free observer
contract commitment across anchor capture and collection. That commitment binds
continuity; it does not authenticate or authorize a future host producer. The
implementation does not shell out to Git, read the filesystem, trust arbitrary
paths, or register a runtime consumer. No stable typed-handoff store exists, so
typed handoff remains explicitly `Unsupported` rather than being inferred or
fabricated. See the [Phase C implementation
report](docs/concepts/CONTINUATION_CONTEXT_BOUNDED_LOCAL_OBSERVERS_REPORT.md)
and [focused review](docs/concepts/CONTINUATION_CONTEXT_BOUNDED_LOCAL_OBSERVERS_REVIEW.md).

Phase D accepted-intent capture is now implemented and accepted after focused
maintainer/security review as a Core-private, non-authorizing contract. Accepted
semantic effects are attributable to one actor, bound to exact project,
workflow, run, and phase scope, committed to one directive provenance hash,
bounded by the existing continuation text model, and stored through an atomic
compare-and-replace interface. Capture is idempotent for the exact same record,
rejects identity or directive rebinding, requires explicit same-family
supersession for singleton objective, priority, pause, stop, and resume posture,
and verifies the committed replacement by exact revision readback. The private
collector admits records without manufacturing a generic source payload and
rejects store drift after anchor capture. The phase adds only a store contract
and in-memory conformance fixture; no production persistence backend, host
directive ingestion path, raw conversation storage, public API, or runtime
consumer exists. Review corrected two blocking replay defects by binding exact
supersession lineage into the durable record and accepting replay from the
original pre-write request only when the complete record is identical. See the
[Phase D implementation
report](docs/concepts/CONTINUATION_CONTEXT_ACCEPTED_INTENT_CAPTURE_REPORT.md)
and [focused review](docs/concepts/CONTINUATION_CONTEXT_ACCEPTED_INTENT_CAPTURE_REVIEW.md).

The Phase E reference aggregate composition is implemented and accepted after
focused maintainer/security review. The private closed reference registry can
compose one canonical fixture observation set under equal pre- and
post-collection anchors, derive the existing claim-level non-authorizing
decision in the same call, and return a redaction-safe proof chain binding the
request, exact collector/source/authority contract, anchors, observations,
coverage, understanding, and decision commitments. The proof distinguishes
complete accounting for all 18 collector classes from whether required sources
were actually available; unavailable, unsupported, denied, failed, and stale
sources therefore remain inspectable without fabricating readiness. Review
corrected one blocker by binding the exact closed collector contract into the
proof. The accepted store-backed, bounded-local-observer, and accepted-intent
source sets remain independently tested and are not yet composed through one
integrated aggregate path, so this is not the operational Phase E exit. The
phase adds no production registry, public preview, runtime consumer, projection
delivery, acknowledgment, authority resolution, consumption, provider action,
host ingestion, or Salsa. See the [Phase E implementation
report](docs/concepts/CONTINUATION_CONTEXT_AGGREGATE_COMPOSITION_REPORT.md) and
[focused review](docs/concepts/CONTINUATION_CONTEXT_AGGREGATE_COMPOSITION_REVIEW.md).

Projection delivery and replacement-executor work remain unauthorized until
the integrated private Phase E conformance composition is implemented and
focused-review accepted.

The integrated private Phase E conformance composition is now implemented and
accepted after focused maintainer/security review. One private source set layers the
accepted store-backed anchor, bounded local-observer anchor, and accepted-intent
anchor; invokes those accepted collectors plus explicit closed provider and
agent-advisory postures; rereads the complete layered anchor; and enters the
accepted aggregate proof only when the pre- and post-collection anchors match.
Focused tests prove stable-state composition and reject cross-source drift. This
remains conformance integration rather than a production registry or runtime
consumer. See the [integrated conformance implementation
report](docs/concepts/CONTINUATION_CONTEXT_INTEGRATED_CONFORMANCE_REPORT.md) and
[focused review](docs/concepts/CONTINUATION_CONTEXT_INTEGRATED_CONFORMANCE_REVIEW.md).
The focused review is an owner-conducted repository review, not independent
external security assurance.

Exact private projection delivery and recipient acknowledgment are now
implemented and accepted after focused maintainer/security review. The private delivery
derives purpose, scope, source actor, collection-request commitment, aggregate
proof commitment, decision commitment and posture, and the redacted
understanding projection from the accepted aggregate; callers cannot resupply
those bindings at delivery time. One exact recipient returns a commitment-bound
receipt that proves only receipt of the exact projection. It explicitly does
not claim comprehension or execution authority. Recipient, delivery,
projection, and receipt-commitment substitution fail closed. The slice adds no
persistence, host integration, compaction signal, runtime consumer, next-action
admission, authority consumption, provider operation, public contract, or
Salsa. See the [implementation
report](docs/concepts/CONTINUATION_CONTEXT_PROJECTION_DELIVERY_REPORT.md) and
[focused review](docs/concepts/CONTINUATION_CONTEXT_PROJECTION_DELIVERY_REVIEW.md).
The focused review is an owner-conducted repository review, not independent
external security assurance.

The local end-to-end replacement-executor conformance proof is implemented,
hardened, and accepted after focused maintainer/security re-review.
Two independently composed
orientations from one exact authoritative aggregate deliver the same canonical
understanding to distinct context-free recipients. The private proof preserves
current accepted intent while excluding superseded intent, rejects one exact-
value lawful-next replay fixture, carries bounded decision gaps to the
recipient, withholds fresh authority resolution while blocked, and invokes a
separate fresh-authority boundary only after exact aggregate and semantic
equivalence. It remains an in-process local conformance proof rather than
evidence of host compaction, model comprehension, process replacement, runtime
admission, or automatic WorkReport production. See the [implementation
report](docs/concepts/CONTINUATION_CONTEXT_REPLACEMENT_EXECUTOR_PROOF_REPORT.md)
and [focused review](docs/concepts/CONTINUATION_CONTEXT_REPLACEMENT_EXECUTOR_PROOF_REVIEW.md).

The three initial review blockers and two hardening re-review findings are
corrected in the private conformance boundary.
Typed pause/stop/resume disposition now survives composition and delivery,
stable work identities carried by exact Core-selected authoritative private
sources replace text equality, and a payload-free fresh-
authority request binds the exact scope, aggregate, decision, recipient, and
operation after proof validation. Existing collectors do not fabricate these
identities. Focused re-review accepts this boundary with no remaining blocker.
No public API, runtime consumer, persistence, provider, schema, hosted, nested-
harness, agent-memory, or Salsa work is authorized. See the [hardening
report](docs/concepts/CONTINUATION_CONTEXT_REPLACEMENT_EXECUTOR_PROOF_HARDENING_REPORT.md)
and [hardening focused
review](docs/concepts/CONTINUATION_CONTEXT_REPLACEMENT_EXECUTOR_PROOF_HARDENING_REVIEW.md).

No phase may claim compaction-safe continuation, consume approval or capability
authority during reconstruction, or expose a runtime consumer before the
preceding phase and focused security review are accepted. The P0 queue-integrity
repair is recorded in [Roadmap Active Queue Authority P0
Report](docs/concepts/ROADMAP_ACTIVE_QUEUE_AUTHORITY_P0_REPORT.md).

The first of the two fresh-rerun P1 defects is implemented and accepted after
focused maintainer review corrected one blocker. Generated downstream agent
instructions are context-aware and reference only repository-local artifacts
created by the selected scaffold entry point; neither path references a guide
available only in the Workflow OS source checkout. The bounded correction is
recorded in the [P1 implementation
report](docs/concepts/GENERATED_AGENT_GUIDANCE_PORTABILITY_P1_REPORT.md) and
[focused review](docs/concepts/GENERATED_AGENT_GUIDANCE_PORTABILITY_P1_REVIEW.md).

The remaining authoritative P1 queue item, provider-fixture-aware `next-action`
routing, is implemented and accepted after focused maintainer review. Public
GitHub fixture runs now route `next-action` through the same fixture SQLite
state and immutable-bundle source used by `status` and `inspect`, while
ordinary local runs preserve their existing backend path. The bounded
correction is recorded in the [P1 implementation
report](docs/concepts/PROVIDER_FIXTURE_NEXT_ACTION_ROUTING_P1_REPORT.md) and
[focused review](docs/concepts/PROVIDER_FIXTURE_NEXT_ACTION_ROUTING_P1_REVIEW.md).
This is an acceptance fix, not a broadening of continuation behavior.

The **capability-gated GitHub read-only public adoption and recovery** lane now
resumes from its accepted public fixture milestone. The existing
crate-private executor composition already proves one exact repository-metadata
read through immutable run identity,
current source-backed authority, durable continuity, one-time continuation,
policy evaluation, bounded telemetry, and a payload-free receipt. It is not yet
a user-selectable runtime path, and its claim-only and invocation-started
ambiguous states do not yet have an accepted recovery contract.

The complete public-adoption and recovery boundary is now documented in the
[Capability-Gated GitHub Read-Only Public Adoption And Recovery
Plan](docs/implementation-plans/capability-gated-github-read-only-public-adoption-recovery-plan.md).
It requires exact immutable operation declaration, an explicit project-level
resource allowlist and access reference, Core-owned run-scoped authority
derivation, migration from the private consumed idempotency claim to accepted
atomic authorized-execution continuity, truthful ambiguity recovery, bounded
disclosure, and ordinary governed `run` semantics. It also records the stale
read-only adapter user-agent identity as a baseline compatibility defect that
must be fixed before public live use.

Focused maintainer/security review is accepted after correcting three blocking
ambiguities: provider activation now requires existing authoritative execution,
transient credential delivery is separate from current-authority facts, and
provider dispatch must reuse the complete operational-window and attempt
lifecycle rather than reservation alone. See the [plan
review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_PUBLIC_ADOPTION_RECOVERY_PLAN_REVIEW.md).

The first dark implementation slice and focused maintainer/security review are
accepted. Review found and corrected an incomplete contract closure: the exact
operation now requires the complete accepted skill capability and input shape,
not only the adapter tuple. The implementation adds exact operation and
subordinate project activation contracts, immutable binding, schema/SDK parity,
compatibility behavior, and focused validation. It does not expose public
runtime selection, read access material, call GitHub, or change CLI execution.
See the [implementation
report](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_CONTRACT_FOUNDATION_REPORT.md)
and [focused
review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_CONTRACT_FOUNDATION_REVIEW.md).
Phase 2 Core-private authority derivation, separate transient-access resolution,
and atomic continuity/ambiguity composition is implemented and accepted after
blocker correction. The corrected boundary reloads the exact bundle inside
Core, derives the authored operation, literal target, project allowlist, skill
input, and operation commitment from immutable records, and rejects caller
substitution before lifecycle preparation. Exact SQLite tests prove one-call
success, ambiguity without blind redispatch, terminal replay without provider
re-entry, and access-marker absence from durable bytes. The implementation
remains non-public and no-write. See the [Phase 2 implementation
report](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_CORE_PRIVATE_AUTHORITY_LIFECYCLE_REPORT.md).
Phase 3 public fixture activation is implemented and accepted after focused
maintainer/security review corrected the denial path. The ordinary CLI now selects only the exact
fixture-backed repository metadata operation, binds fixture content into the
approved immutable context, requires durable approval-presentation proof,
persists bounded telemetry, and exposes provider-backed status, inspect,
recovery disclosure, and terminal replay without live transport. See the
[implementation report](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_FIXTURE_ACTIVATION_REPORT.md),
[focused review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_FIXTURE_ACTIVATION_REVIEW.md),
and the preceding [Phase 2 focused
review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_CORE_PRIVATE_AUTHORITY_LIFECYCLE_REVIEW.md).
The authoritative post-compaction understanding lane and its two fresh-rerun
P1 acceptance fixes are complete. Core-private same-call connector authority
verification with a fixture connector is implemented and accepted after
focused review correction. The next authorized connector increment is one
end-to-end fixture-backed pull-request lifecycle proof, including replay,
ambiguity, wait recovery, and authoritative source composition for facts that
remain fixture-injected in the accepted admission slice. Connector credentials,
live GitHub behavior, provider writes, scheduler claims, and any parallel
permission system remain excluded.

Before broader provider mutation families, nested harness work, or claims of
continuous delegated-maintainer autonomy, complete the P0 [Delegated Authority
Projection Into External Connectors
Plan](docs/implementation-plans/delegated-authority-external-connector-projection-plan.md).
Focused maintainer/security review accepted the plan after correcting six
security boundaries: immutable projection is separate from mutable transition
state, serialized projections are non-authorizing claims, draft creation
derives one exact PR successor binding, ref updates are distinct from PR
transitions, evidence and payload commitments are exact, and ambiguous provider
outcomes block redispatch. See the [focused
review](docs/concepts/DELEGATED_AUTHORITY_EXTERNAL_CONNECTOR_PROJECTION_PLAN_REVIEW.md).
The plan integrates existing scoped runtime authority, approval-presentation
proof, same-call current-authority resolution, authorized-execution
continuity, provider reconciliation, proportional governance, and durable wait
conditions. The first model-only slice is implemented: immutable
external-action projection, closed PR transition vocabulary, exact
resource/payload/evidence commitments, successor-resource binding,
canonicalization, deterministic commitment, validated deserialization, and
redaction-safe diagnostics. It remains non-authorizing, non-persistent, and
no-write. See the [model
report](docs/concepts/EXTERNAL_ACTION_AUTHORIZATION_PROJECTION_MODEL_REPORT.md).
Focused maintainer/security review accepted the model after correcting exact
approval-scope/non-goal binding, ready-before-merge dependency, GitHub resource
validation, and successor observation timing. See the [focused
review](docs/concepts/EXTERNAL_ACTION_AUTHORIZATION_PROJECTION_MODEL_REVIEW.md).
The durable transition lifecycle and local state composition slice is
implemented. Core now derives one immutable operation per projected transition,
persists a create-only operation definition and commitment-chained event
history, applies optimistic cursor admission, and models reservation,
admission, attempt, observed outcome, ambiguity reconciliation, retry after
known failure, genuine continuity waits, denial, consumption, and revocation.
Exact replay does not duplicate events, ambiguous outcomes block redispatch,
and corrupt or stale local state fails closed. The slice remains local,
payload-free, non-authorizing, and no-write. See the [lifecycle
report](docs/concepts/EXTERNAL_ACTION_TRANSITION_LIFECYCLE_REPORT.md) and
[focused review](docs/concepts/EXTERNAL_ACTION_TRANSITION_LIFECYCLE_REVIEW.md).
Core-private same-call current-authority verification and a fixture connector
are implemented and accepted after focused maintainer/security review corrected
local retry attempt identity, known-failure classification, and fixture-fact
claim clarity. The dark Core
boundary reloads registered current authority, verifies the exact projected
grant, approval-presentation proof, resource, execution window, revocation
source, policy/governance commitments, and fresh evidence before one injected
fixture connector receives a borrowed payload-free use capability. Durable
lifecycle admission prevents terminal or ambiguous replay from re-entering the
connector. The slice has no credentials, network, live GitHub behavior,
provider writes, public connector API, schema, SDK, CLI, scheduler, or broader
transition family. See the [implementation
report](docs/concepts/EXTERNAL_ACTION_CONNECTOR_SAME_CALL_ADMISSION_REPORT.md)
and [focused
review](docs/concepts/EXTERNAL_ACTION_CONNECTOR_SAME_CALL_ADMISSION_REVIEW.md).
The next authorized increment is delivery-sequence Phase 5: one end-to-end
fixture-backed PR lifecycle proof. No live provider integration or broader
mutation family is authorized by this acceptance.

Planning for Phase 5 is now captured in the [External Action Fixture
Pull-Request Lifecycle Proof
Plan](docs/implementation-plans/external-action-fixture-pr-lifecycle-proof-plan.md).
The plan limits the proof to one credential-free, Core-private create-draft,
mark-ready-after-terminal-green, and squash-merge sequence. It requires
authoritative source composition in place of caller-authored current-fact
booleans, exact successor binding, durable evidence and connector-refusal
waits, ambiguous-outcome reconciliation, and no-redispatch replay. Ref updates,
branch deletion, live GitHub access, credentials, network, provider writes,
public connector APIs, schemas, SDKs, CLI mutation commands, schedulers, and
broader mutation families remain excluded. Focused maintainer/security review
accepts the plan after correcting three blockers: provider operations now
require atomic expected-revision comparison, successor bindings are explicitly
Core-owned, and provider-success/local-persistence ambiguity has a deterministic
reconciliation and repair path. The review also clarifies that closed windows
are not resumable waits, connector refusal requires proof that dispatch did not
begin, and failed checks remain typed evidence blockers unless policy makes
them terminal. See the [focused plan
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_PR_LIFECYCLE_PROOF_PLAN_REVIEW.md).

Phase 5A source and fixture contracts are implemented and accepted after
focused maintainer/security review corrected deterministic replay. A closed ten-source coverage
model rejects missing, duplicate, unavailable, stale, denied, failed, or
drifting required inputs. Stable source anchors bind complete coverage to the
provider revision. A revision-fenced fixture-provider contract proves atomic
compare-and-operate, exact operation replay, and concurrent one-winner behavior
without connector dispatch. A Core-owned in-memory successor-binding store
accepts exact replay and rejects conflicting projection bindings. The slice
adds no complete PR lifecycle, live provider behavior, network, credentials,
public API, schema, SDK, CLI mutation, scheduler, broader mutation, or Salsa.
See the [Phase 5A implementation
report](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5A_REPORT.md) and
[focused
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5A_REVIEW.md).
Phase 5B fixture-backed draft creation and exact successor binding is now
implemented and accepted after focused maintainer/security review corrected
two blockers. The private entrypoint accepts only stable bindings and source
interfaces, derives complete Phase 5A coverage and admission facts in the same
call, enters the accepted same-call current-authority and durable lifecycle
path, atomically compares provider revision, derives the successor from the
exact provider receipt, persists and rereads it through the Core-owned store,
and repairs provider-success/local-persistence read or write ambiguity without
redispatch. Focused tests prove one create, terminal replay, write and read
persistence repair, provider/local successor conflict rejection, and fixture-
source substitution rejection before provider mutation. See the [Phase 5B
implementation
report](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5B_REPORT.md) and
[focused
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5B_REVIEW.md).
Phase 5C evidence wait and exact-successor mark-ready is implemented and
accepted after focused maintainer/security review corrected wait-proof,
successor-replay, dispatch-time-refusal, and resume-drift blockers. The
Core-private fixture now carries the complete create, ready, and later merge
scope before first connector entry; observes exact-head required-check and
pre-dispatch connector posture; binds ready to the persisted successor;
registers pending or failed checks and connector refusal as durable typed
waits; explicitly resolves the same bound wait under fresh source observation;
and resumes only from a typed, rehydration-validated wait-resolution proof
through the same-call authority boundary. Exact ready replay and receipt lookup
bind the immutable provider operation and successor without redispatch.
Dispatch-time pre-mutation check regression or connector refusal becomes a
durable wait, while changed-head or revoked-source re-entry rejects before
connector mutation. See the [Phase 5C implementation
report](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5C_REPORT.md) and
[focused
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5C_REVIEW.md).
Phase 5D exact unchanged-head merge, replay, and bounded ambiguity recovery is
implemented and accepted after focused maintainer/security review corrected an
authoritative-negative-lookup blocker. Squash merge requires the exact
Core-owned successor, unchanged reviewed head, ready posture, terminal-green
checks, current authority, and the expected provider revision in one atomic
fixture operation. Success records a payload-free exact merge result and exact
terminal replay never redispatches the mutation. Ambiguous create, ready, and
merge outcomes require typed lookup: exact found reconciles success;
inconclusive or unavailable preserves ambiguity; and authoritative not-found
may become known failure only when coverage binds the exact operation and the
provider remains at the attempted pre-dispatch revision. A lawful retry then
uses a distinct local attempt while retaining stable provider-operation
identity. Substituted results, revision-drifted negative coverage, and
denied/revoked terminal states fail closed. See the [Phase 5D implementation
report](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5D_REPORT.md) and
[focused
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5D_REVIEW.md).
Phase 5E end-to-end conformance is implemented and accepted after focused
maintainer/security review. One Core-private entrypoint now admits exactly the
closed create-draft, mark-ready, and squash-merge transition set; resolves a
distinct current-authority, evidence, and evaluation-time context for every
transition; carries payload-free source-anchor commitments; returns durable
typed wait posture for create, ready, and merge without collapsing lawful
re-entry into an error; and
inspects the exact successor and successful lifecycle records on completion.
Focused tests prove complete execution, exact replay without duplicate
mutation, zero-mutation rejection of pre-create resource drift and extra
projected transitions, late authority rejection, wrong-evidence rejection,
typed wait resumption, authority-gated lifecycle writes, and zero-write
rejection when current authority is revoked. See the [Phase 5E implementation
report](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5E_REPORT.md) and
[focused
review](docs/concepts/EXTERNAL_ACTION_FIXTURE_LIFECYCLE_PHASE_5E_REVIEW.md).
Live connector work remains unauthorized; Phase 5E acceptance does not select
or authorize a live provider mutation lane.

After the current delegated-authority connector lane is complete, the next
authoritative milestone is **Hacker News launch admission**. This is a bounded
product-admission lane, not another primitive family and not authorization to
publish. It must compose existing kernel capabilities into one credential-free,
non-mock golden path for a fresh external repository: install a verified release
artifact, preserve existing repository guidance while initializing governance,
produce bounded first-run posture and recommendations, execute one exact reviewed
operation through ordinary governed runtime semantics, select proportional
governance from authoritative facts, persist an evidence-backed WorkReport, and
inspect or replay the durable event trail. Two clean-room repositories must pass
the exact released-artifact path without internal repository knowledge, mock
handlers, hidden manual state repair, or unsupported product claims. Launch
admission also requires a concise default UX, explicit limitations, terminal-green
release validation, and a separately governed publication decision. During this
lane, new primitive families, Salsa, broad provider mutation, OpenShell activation,
nested harness execution, enterprise administration, and general arbitrary-command
execution remain deferred unless a clean-room failure proves one is a correctness
blocker. See the [Hacker News Launch Admission
Plan](docs/implementation-plans/hacker-news-launch-admission-plan.md).
Phase 0 focused maintainer/product/security review is accepted after correcting
one P0 product-loop ambiguity and five P1 truth/UX gaps. The lane selects one
exact non-mock operation:
`workflow-os first-run --write-report-artifact --run-id
launch-first-run-v1`. It must preserve the initial project-validation citation,
expose bounded report and citation posture through `inspect`, recommend the real
artifact path instead of mock execution, treat `next-action` as nonterminal-only,
use fault-injected recovery without manual state repair, and rebuild final native
archives from the exact post-composition commit. Generic handler registration,
parallel runtime, provider fixtures, package-manager execution, and publication
remain unauthorized. See the [Phase 0 focused
review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PLAN_REVIEW.md).
Phase 1 packaging-contract implementation is complete subject to terminal-green
exact-head CI. It adds deterministic provisional native archives for Apple
Silicon macOS and musl Linux x86-64, exact source-commit and native-version
verification, checksums, bounded install/uninstall behavior, local-state
preservation, focused tests, and a non-uploading native Linux CI rehearsal. The
local macOS rehearsal passed and truthfully records a dirty provisional
checkout; the macOS archive is not promotable. Artifact publication, final
candidate claims, additional platforms, package managers, signing, and Phase 2
composition remain unauthorized. Final candidates must be rebuilt from the
exact clean post-composition commit. See the [Phase 1
report](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_1_REPORT.md) and [native
archive contract](docs/release/NATIVE_ARCHIVE_CONTRACT.md). Focused review
corrected workspace-wide version verification, fork-origin exact-head checkout,
and installer argument handling; no P0 or unresolved P1 remains locally. Merge
still requires terminal-green exact-head CI, including native Linux packaging.
See the [Phase 1 focused
review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_1_REVIEW.md).
Phase 2 golden-path composition is implemented and accepted by focused
maintainer review, subject to terminal-green exact-head CI. Generated onboarding now recommends
the real credential-free first-run report-artifact operation rather than mock
execution. The initial authoritative project-validation result survives as a
typed WorkReport citation, bounded `inspect` output exposes report and citation
posture in human and JSON forms, recovery remains context-drift rejecting, and
terminal `next-action` remains non-authoritative. The exact same-call check
reference is returned through an additive Core result; the CLI does not
reconstruct validation provenance. Review corrected reference-metadata
validation ordering so malformed caller metadata fails before route mutation.
See the [Phase 2 report](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_2_REPORT.md)
and [focused review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_2_REVIEW.md).
Phase 3 final clean-room evaluation is complete and focused review accepts the
evidence pending terminal-green exact-head CI. A provisional package built from
the exact clean corrected merge passed unrelated TypeScript- and Rust-shaped
repository paths,
preserved existing agent instructions, produced real ten-event runs and cited
WorkReports, exposed stable citation references in human and JSON inspection,
and replayed without duplicate work. A faulted terminal report-artifact write
recovered on exact replay without editing runtime records, and uninstall
preserved every repository state file. No mock, fixture, provider credential,
network call, repository-specific command, artifact upload, or publication was
used. See the [Phase 3 clean-room
report](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_3_CLEAN_ROOM_REPORT.md)
and [focused
review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_3_CLEAN_ROOM_REVIEW.md),
plus the preceding [blocker-fix
report](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_3_INSPECT_REFERENCE_BLOCKER_FIX_REPORT.md).

Phase 4 local release-candidate review is complete and focused review accepts
the evidence, pending terminal-green exact-head pull-request CI. The required Rust, Node,
documentation, contract, integration, dependency-audit, release-identity, and
diff gates pass. External fresh-rerun findings against an earlier commit were
reconciled against current `main`: roadmap queue authority, generated agent
guidance portability, and provider-fixture `next-action` routing are fixed and
covered by focused regression tests. Owner-conducted focused review remains
explicitly distinct from independent external security assurance. Publication,
tagging, package upload, and a broad v1 or production-readiness claim remain
unauthorized. See the [Phase 4 release-candidate
report](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_4_RELEASE_CANDIDATE_REPORT.md).
See the [focused
review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_4_RELEASE_CANDIDATE_REVIEW.md).

Phase 5 separate publication review is complete and denies publication under
the current release identity. `v0.3.0-preview.1` is already a published,
immutable prerelease at commit
`48403d6718eb3ee23dc6365f53541cf492508b68`; it must not be moved, replaced,
or reused for artifacts built from the accepted Phase 4 commit. Thirty-nine
material commits add continuation, connector-authority, fixture-lifecycle, and
launch-admission capabilities after that tag, so the semantic-versioning policy
selects `0.4.0-preview.1` rather than `0.3.0-preview.2`. The lawful next lane is
a separately governed release-identity and final-packaging plan. It must align
versions and release records, promote provisional-only archive tooling through
focused review, build native artifacts from one exact clean commit, and return
for another publication decision. No version change, tag mutation, artifact
upload, registry publication, or Hacker News submission is authorized by this
decision. See the [Phase 5 publication identity
decision](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_5_PUBLICATION_IDENTITY_DECISION.md).
Focused review accepts this fail-closed decision and the proposed
`0.4.0-preview.1` preparation identity with no P0 or P1 blocker. It explicitly
does not authorize a version change or publication and requires a new reviewed
final-candidate packaging path. Owner-conducted review remains distinct from
independent external security assurance. See the [Phase 5 focused
review](docs/concepts/HACKER_NEWS_LAUNCH_ADMISSION_PHASE_5_PUBLICATION_IDENTITY_REVIEW.md).

Planning for the next bounded lane is captured in the
[`0.4.0-preview.1` Release Identity And Final Packaging
Plan](docs/implementation-plans/0.4.0-preview.1-release-identity-and-final-packaging-plan.md).
The lane separates version identity alignment, final-packaging implementation,
native exact-commit candidate production, and publication into distinct
governed boundaries. It requires an explicit closed package posture,
clean-checkout and native-binary admission, a payload-minimal v1 package
manifest, no-overwrite output safety, two-target exact-commit evidence, and a
new publication decision. Planning does not authorize a version change, code
change, artifact, tag, release, registry publication, or announcement. Focused
plan review is the next required action.
Focused review accepts the corrected plan after closing one P0 final-admission
bypass and three P1 inventory, candidate-freeze, and workflow-supply-chain
gaps. Final posture must reject every verification bypass through exported
APIs; all active provider identities must be version-derived; source changes
invalidate both native candidates; and candidate workflows/actions require
immutable revision binding plus separately scoped upload authority. Phase B,
Version Identity Alignment, is the next authorized implementation increment.
Final-packaging implementation remains a later separate phase. See the [focused
plan
review](docs/concepts/0.4.0-preview.1-release-identity-and-final-packaging-plan-review.md).

A fresh-clone external rerun then identified one P1 validation reproducibility
defect before Phase B: `npm run check` depended on an ambient
`target/debug/workflow-os` because six dry-run helper tests used `--no-build`
and the helper incorrectly required the non-executed binary to exist. The
focused blocker fix makes dry-run binary-independent while preserving missing
binary rejection for live `--no-build` commands and mandatory current-checkout
rebuilds for live material phases. Clean-clone replay and focused review must
accept the fix before Version Identity Alignment begins. See the [blocker fix
report](docs/concepts/FRESH_CLONE_NPM_CHECK_DRY_RUN_BINARY_BLOCKER_FIX_REPORT.md).

Phase B **Version Identity Alignment** is implemented, focused-review accepted,
merged, and validated by terminal-green exact-head CI. Active Rust and npm
identities, CLI posture, provider user agents, current product documentation,
changelog, and new `0.4` release records align on `0.4.0-preview.1` while
published `0.3` evidence remains immutable. This does not authorize final
packaging or publication. See the [implementation
report](docs/concepts/0.4.0-preview.1_VERSION_IDENTITY_ALIGNMENT_REPORT.md).

Phase C **Final Packaging Implementation** is implemented, accepted by a
focused release/security review, merged through terminal-green exact-head CI,
and available on `main` through PR #712 at
`0d5a9c2ae26f42fc4efa907942a66e49a9e41c59`. The exported packager and
CLI require an explicit closed posture; final-candidate admission cannot
disable native-binary or exact-clean-checkout verification; the v1 manifest
records posture; outputs refuse replacement; and focused native fixtures prove
deterministic final admission plus fail-closed source, dirtiness, version,
binary, target, and posture handling. The accepted review added explicit
checksum-only collision, Cargo lock drift, and native binary-shape coverage. No
real candidate, tag, release, upload, publication, or announcement is
authorized by this implementation. See the [Phase C
report](docs/concepts/0.4.0-preview.1_FINAL_PACKAGING_IMPLEMENTATION_REPORT.md).

Phase E candidate production is not yet authorized. Its first increment is a
manual-dispatch Linux x86-64 musl candidate workflow implemented, accepted by
focused release/security review, and merged through PR #713 at
`b0bbb4994c8b6b9816e43e38eae8cd17005e908a`. The workflow binds the
candidate source to its reviewed workflow-definition commit, uses read-only
repository permission and immutable action revisions, invokes final-candidate
admission, verifies the package contract, and retains one bounded evidence
artifact for seven days. It does not tag, publish, announce, or dispatch
itself. Independent external assurance remains open. See the [candidate
workflow implementation
report](docs/concepts/0.4.0-preview.1_LINUX_CANDIDATE_WORKFLOW_IMPLEMENTATION_REPORT.md).

A fresh current-main evaluation found one P1 release-governance truth defect:
the final-packaging and Linux candidate-workflow changes were present on
`main`, but active authority still described them as pending and the release
checklist left the merged workflow gate open. The bounded release-state closure
fix records exact PR and merge-commit facts, adds a machine-readable
non-publication state record, and makes documentation validation reject stale
pending language, non-ancestor merge identities, missing implementation
surfaces, and an unchecked merged-workflow gate. The earlier local macOS
candidate attempt from
`b0bbb4994c8b6b9816e43e38eae8cd17005e908a` is explicitly invalidated for
publication; both native candidates must be rebuilt from the later exact
closure merge commit. See the [release-state closure blocker fix
report](docs/concepts/0.4.0-preview.1_RELEASE_STATE_CLOSURE_BLOCKER_FIX_REPORT.md).
The focused owner review accepts the bounded closure check with no unresolved
P0/P1 finding while preserving the independent-assurance requirement; see the
[release-state closure blocker fix
review](docs/concepts/0.4.0-preview.1_RELEASE_STATE_CLOSURE_BLOCKER_FIX_REVIEW.md).

Phase E **Native Candidate Production** is complete for the selected targets.
Both candidates were built from exact clean source commit
`33a77cb27fb989cb4e1695788df5eee591695aa6`; exact-source main CI run
`41896138868` completed all eight required checks, and Linux workflow run
`41903586104` produced bounded seven-day evidence. The macOS archive remains
in ignored local evidence storage, while the Linux archive was retrieved from
the bounded workflow artifact and independently rechecked. The active release
state now fails closed on source drift, missing or duplicate targets, posture,
cleanliness, checksums, archive identity, Linux workflow binding, artifact
identity, retention, report citations, or accidental publication authority.
See the [native candidate production
report](docs/concepts/0.4.0-preview.1_NATIVE_CANDIDATE_PRODUCTION_REPORT.md).
Focused release/security review accepts the persisted evidence after aligning
its storage vocabulary exactly with the source evidence records. No unresolved
P0/P1 finding remains in that bounded scope; publication and independent
assurance remain unauthorized. See the [focused
review](docs/concepts/0.4.0-preview.1_NATIVE_CANDIDATE_PRODUCTION_REVIEW.md).

Publication remains unauthorized. A governed clean-room replay disproved the
later external report that current top-level `npm run check` depends on an
ambient debug binary after only a release build. Exact current `main` completed
the advertised command from a new clone with `target/debug/workflow-os` absent
at command start; the SDK suite built the binary through its maintained test
path. No product change was required. This is distinct from the earlier real
dry-run helper defect, which remains fixed and covered. See the [fresh-clone
self-containment reproduction
report](docs/concepts/FRESH_CLONE_NPM_CHECK_SELF_CONTAINMENT_REPRODUCTION_REPORT.md).
Focused maintainer review accepts the clean-room procedure, evaluator-error
disclosure, and no-code-change decision with no unresolved P0/P1 finding in
that bounded scope. See the [focused
review](docs/concepts/FRESH_CLONE_NPM_CHECK_SELF_CONTAINMENT_REVIEW.md).
The complete frozen release-validation matrix then passed on exact candidate
source `33a77cb27fb989cb4e1695788df5eee591695aa6` in an isolated clean
checkout. All deterministic release-checklist commands passed; guarded live
tests remained explicitly classified and unexecuted; RustSec reported no
vulnerability plus the documented allowed `unsafe-libyaml` maintenance
warning; and npm audit reported zero vulnerabilities. See the [frozen candidate
validation
report](docs/concepts/0.4.0-preview.1_FROZEN_CANDIDATE_VALIDATION_REPORT.md).
Focused maintainer/release review accepts the exact-source evidence and the two
checklist gate closures while preserving the independent-assurance boundary.
See the [focused
review](docs/concepts/0.4.0-preview.1_FROZEN_CANDIDATE_VALIDATION_REVIEW.md).
Independent release/security assurance and scoped candidate transfer remain
open. These gates precede a separate publication decision; no tag, GitHub
Release, registry publication, announcement, or v1 claim is next by default.

The bounded scoped-transfer design is now captured in the
[`0.4.0-preview.1` Scoped Candidate Transfer
Plan](docs/implementation-plans/0.4.0-preview.1-scoped-candidate-transfer-plan.md).
Focused maintainer/security review rejected the initial draft-release staging
design because it created the future publication object early and introduced
an avoidable accidental-publish surface. Current GitHub-hosted public runners
provide native arm64 macOS, so the corrected plan adds one manual read-only
macOS candidate workflow, reuses the Linux workflow, and rebuilds both targets
from one exact post-merge commit into immutable seven-day Actions artifacts.
The earlier candidate pair remains superseded evidence. See the [focused plan
review](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_PLAN_REVIEW.md).
Planning and review do not authorize workflow dispatch, artifact production,
tag creation, publication, or an independent-assurance claim. The next
authorized phase is implementation of the macOS workflow and symmetric
contract tests only.

The native macOS workflow implementation is now complete pending focused
maintainer/release-security review and exact-head CI. The manual workflow uses
read-only permission, exact candidate/workflow-definition equality, native
arm64 host admission, pinned toolchains and actions, final-candidate packaging,
bounded package verification, payload-minimal evidence, and immutable
seven-day artifact storage. Symmetric tests cover the shared Linux and macOS
contract plus target-specific native requirements. No workflow was dispatched
and no artifact, release, tag, or publication authority was created. See the
[implementation
report](docs/concepts/0.4.0-preview.1_MACOS_CANDIDATE_WORKFLOW_REPORT.md).
The next phase is focused review; candidate dispatch remains unauthorized.

Focused maintainer/release-security review accepts the workflow after
correcting one admission blocker: the workflow now fails closed unless the
archive has the exact target-derived filename and the packaged binary is an
arm64 Mach-O executable, rather than merely recording those facts. The
workflow remains manual, read-only, exact-source bound, pinned, native, and
non-publishing. See the [focused
review](docs/concepts/0.4.0-preview.1_MACOS_CANDIDATE_WORKFLOW_REVIEW.md).
Merge remains subject to terminal-green exact-head CI; neither review nor merge
authorizes either candidate dispatch.

Fresh-main evaluation then reproduced one P1 validation-contract defect:
`npm run check` invoked dogfood helper tests that intentionally use
`target/debug/workflow-os`, but the aggregate command did not build that binary
on a clean checkout. The aggregate command now names and runs an explicit
debug-kernel prerequisite before every dependent check. Focused regression
coverage locks the ordering, and a dedicated clean-checkout CI job proves that
the advertised command succeeds without inherited build artifacts. This is a
developer-experience correction only; it does not change runtime, approval,
provider, release-candidate, or publication semantics. Focused owner review
found no blocking defect while preserving the independent-assurance boundary.
See the [P1 implementation
report](docs/concepts/FRESH_CHECKOUT_AGGREGATE_CHECK_P1_REPORT.md).

The first exact-source scoped-transfer attempt produced two valid native
packages, but independent verification found that the active release-state
validator still encoded the superseded asymmetric storage posture: local-only
macOS evidence and one hosted Linux artifact. The pair cannot be admitted
truthfully, and changing validator code after production invalidates both
candidates under the accepted transfer contract. Transfer therefore remains
open and publication remains unauthorized. See the [scoped candidate transfer
blocker
report](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_BLOCKER_REPORT.md).
The next release subphase is the bounded validator correction and focused
review. Only after that change is terminal-green and merged may a new governed
release phase rebuild both candidates from the new exact commit.
Focused maintainer/release-security review found and corrected one P1
evidence-completeness gap by requiring workflow path, actor, run creation,
candidate-evidence schema, and bounded seven-day timing for each hosted target.
The corrected validator is accepted with no remaining P0/P1 finding in that
scope, while exact-head CI, candidate rebuild, independent assurance, and
publication remain open. See the [focused blocker
review](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_BLOCKER_REVIEW.md).

The corrected symmetric transfer is now complete from exact merge commit
`21615863b17a49fa14ea0da8e2ad8e327ffa48b1`. Exact-source CI was terminal
green before dispatch. The reviewed macOS and Linux candidate workflows were
each dispatched once, completed successfully on attempt 1, and produced one
immutable seven-day GitHub Actions artifact. Separate out-of-workflow download
verification matched both GitHub artifact digests, embedded archive checksums,
manifests, binary checksums, native binary shapes, version identity, and
install-lifecycle contracts. The machine-readable release state now represents
the symmetric hosted posture and keeps publication unauthorized. See the
[scoped candidate transfer
report](docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md).
Independent release/security assurance remains open and must precede any
separately governed publication decision. No tag, GitHub Release, registry
publication, release asset upload, announcement, or v1 claim is authorized by
this transfer.

After Hacker News launch admission is accepted, evaluate one future **Governed
Obligation Plan reconciliation** lane. The purpose is to test
whether existing Workflow OS workflows, policies, required context, checks,
approvals, SideEffects, and report contracts can derive one deterministic,
inspectable obligation plan without creating a second source language,
evaluator, authority system, or completion model. Core remains the only
governance and completion authority; any derived plan is non-authorizing,
rebuildable projection data bound to canonical inputs. The lane must begin with
an architecture-to-existing-Core reconciliation matrix, then proceed only
through a model-only derived plan, deterministic explanation and differential
validation, and one separately reviewed opt-in runtime composition. Incremental
computation may be considered only after measured clean-derivation and
reevaluation costs demonstrate a material need. Salsa is not selected,
authorized, or placed on the roadmap by this lane; no dependency or MSRV change
is permitted without a later evidence-backed architecture decision. A separate
`WorkContract` language, public GWP ABI, competing evaluator, optimizer, and
compiler-specific SDK/CLI remain deferred. See the [Governed Obligation Plan
Reconciliation Plan](docs/implementation-plans/governed-obligation-plan-reconciliation-plan.md).
See the
[post-0.3 queue selection
report](docs/concepts/POST_0_3_ROADMAP_QUEUE_SELECTION_REPORT.md) and the
[planning report](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_PUBLIC_ADOPTION_RECOVERY_PLAN_REPORT.md).
The plan is now accepted after focused architecture/security review corrected
three blockers: static requirements are separate from runtime satisfaction,
any future run-bound plan commits the complete canonical source closure and
derivation algorithm, and differential validation uses independently specified
expectations rather than the implementation as its own oracle. The review also
requires explicit reconciliation with existing proportional-governance
workflow derivation and prohibits manufacturing authored SideEffect obligations
from runtime observations. See the [focused plan
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_RECONCILIATION_PLAN_REVIEW.md).
Phase 1 architecture reconciliation is the next authorized increment. Model,
runtime, schema, SDK, CLI, dependency, Salsa, provider, and public-surface work
remain unauthorized.

Phase 1 architecture reconciliation is now complete. The matrix confirms a
real but bounded inspectability gap: Core owns the canonical contracts,
runtime decisions, evidence, event history, reports, and completion state, but
does not expose one deterministic pre-execution inventory that traces all
supported static requirements to canonical sources and later reconciles them
with authoritative terminal evidence. The gap may justify a private,
non-authorizing requirement index only. It does not justify a new authored
language, policy engine, approval system, evidence store, SideEffect inference,
completion model, public schema/SDK/CLI, dependency, incremental engine, or
Salsa. Existing proportional-governance derivation is canonical prior art and
must be reused rather than duplicated. See the [Phase 1 architecture
reconciliation](docs/concepts/GOVERNED_OBLIGATION_PLAN_ARCHITECTURE_RECONCILIATION.md).
The next authorized increment is focused maintainer/security review of this
matrix. Phase 2 model work remains unauthorized until that review accepts the
source-of-truth, immutable-closure, and differential-validation boundaries.

Focused maintainer/security review now accepts the matrix after correcting two
model-boundary blockers and one source-reference defect. A future inventory
must commit both the complete canonical source closure and complete sorted
derived entry set, because per-entry commitments cannot detect omission. Its
identities, kinds, evidence classes, and aggregate roots must be closed and
source-derived rather than caller-authored. An unsupported authored
requirement remains distinct from the absence of an authored requirement, so
runtime SideEffect observations still cannot manufacture obligations. The
review also corrects `ProjectBundle` ownership to the loader path and accepts
the bounded inspectability gap, proportional-governance reuse boundary, and
independent differential-validation design. See the [focused Phase 1
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_ARCHITECTURE_RECONCILIATION_REVIEW.md).
The next authorized increment is the smallest private Phase 2 model-only
requirement index. Persistence, runtime composition, public schema/SDK/CLI,
provider behavior, a second evaluator, incremental dependencies, Salsa, and
release behavior remain unauthorized.

Phase 2 private model-only implementation is now complete. Core contains one
crate-private, non-serializing static requirement inventory with closed source,
obligation, posture, and evidence-reference vocabulary. Canonical sources and
derived obligations are supplied independently; the model commits both the
complete canonical source closure and complete sorted derived inventory so
source omission and derivation omission remain distinguishable. Obligation
identities are source-derived, malformed or conflicting sources fail closed,
and Debug output redacts identities and commitments. Runtime `SideEffects`,
satisfaction state, persistence, loader/executor composition, public
schema/SDK/CLI, providers, incremental dependencies, Salsa, and release
behavior remain absent. See the [Phase 2 model implementation
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_MODEL_IMPLEMENTATION_REPORT.md).
The next authorized increment is focused maintainer/security review of this
private model. Phase 3 deterministic explanation and independent differential
validation remain unauthorized until that review accepts the implementation.

Focused maintainer/security review now accepts the Phase 2 model after one
determinism correction. V1 commitment framing previously encoded segment
length with platform-width `usize`; it now uses fixed-width unsigned 64-bit
big-endian lengths and fixed known vectors for obligation identities, source
closure, ordering, and aggregate inventory. The review accepts independent
source and inventory commitments, source-derived identity, closed static
vocabulary, fail-closed construction, crate-private visibility, and
redaction-safe Debug output. It also records that runtime use still requires
reviewed cardinality bounds and a canonical source extractor, and that V1's
now-locked double-hash representation cannot change without a new algorithm
version. See the [Phase 2 model
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_MODEL_REVIEW.md).
The next authorized increment is a separately governed private Phase 3
deterministic explanation and independent differential-validation slice.
Runtime composition, persistence, public schema/SDK/CLI, providers,
incremental dependencies, Salsa, release behavior, and publication remain
unauthorized.

Private Phase 3 deterministic explanation and differential validation are now
implemented. The explanation binds ordered redaction-safe source traces to the
accepted source-closure and inventory commitments. A separate fail-closed
comparator requires independently authored expected obligations and canonical
outcomes; it rejects stale explanations, omitted or unexpected gates,
unsupported-field loss, unstable order, duplicate observations, and runtime
outcome disagreement rather than selecting a permissive result. Runtime
`SideEffect` observations remain facts and cannot manufacture static
obligations. The implementation is crate-private, non-serializing,
non-authorizing, non-persistent, and disconnected from executor control flow.
See the [Phase 3 implementation
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_3_REPORT.md). The next
authorized increment is focused maintainer/security review of this slice.
Phase 4 runtime composition remains unauthorized until that review accepts the
independent-oracle, omission-detection, redaction, and fail-closed boundaries.

Focused maintainer/security review requests changes to the Phase 3
differential boundary. The deterministic explanation, source-closure and
inventory commitments, redaction posture, unsupported disclosure, and
`SideEffect` non-inference are accepted. The claimed observed outcomes are not:
they are manually authored through a new module-local canonical-outcome enum
rather than obtained from existing authoritative executor or validation
decisions. The current tests prove record comparison, not agreement with Core,
and therefore do not satisfy the accepted Phase 3 plan. Direct regression
coverage is also missing for duplicate expectations, duplicate observations,
and unexpected outcomes. See the [focused Phase 3
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_3_REVIEW.md). The next
authorized increment is one separately governed private blocker correction
that uses existing authoritative Core decisions or their canonical returned
types as the observed side of differential validation and proves the
omitted-gate case while Core still blocks or waits. A second focused review is
required before Phase 3 can be accepted. Phase 4 runtime composition,
persistence, public schema/SDK/CLI, providers, incremental dependencies,
Salsa, release behavior, and publication remain unauthorized.

The focused Phase 3 oracle blocker correction is now implemented. The private
comparator no longer defines a parallel canonical-outcome enum. Its observed
side carries exact existing `PolicyDecision` and
`ProportionalGovernanceWorkloadAssessment` values produced by the conservative
policy engine and workload-assessment selector, plus the exact existing
unsupported error when selection fails closed. The omitted-gate fixture now
proves that Core still requires approval and denies missing required checks
while the independently committed inventory detects the removed check gate.
Direct regressions cover duplicate expectations, duplicate authoritative
decisions, unexpected decisions, and a mismatched decision type. See the
[authoritative-oracle correction
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_3_AUTHORITATIVE_ORACLE_CORRECTION_REPORT.md).
The next authorized increment is a second focused maintainer/security review
of this correction. Phase 3 is not accepted and Phase 4 runtime composition,
persistence, public schema/SDK/CLI, providers, incremental dependencies,
Salsa, release behavior, and publication remain unauthorized until that review
accepts the evidence boundary.

The second focused maintainer/security review now accepts Phase 3. The
correction invokes existing Core policy and proportional-governance decision
paths, carries their exact returned types, and restricts reconciliation to
three closed fail-closed pairings. It cannot select execution, grant approval,
satisfy evidence, mark completion, or mutate runtime state. The review accepts
the omission, duplicate, unexpected-decision, unsupported-requirement,
redaction, and `SideEffect` non-inference evidence. It also makes the Phase 4
boundary explicit: arbitrary caller-supplied decisions cannot become runtime
proof; authoritative observations must be bound to the exact immutable run;
the proportional-governance denial fixture is not local-check-result evidence;
and a bounded canonical source extractor and cardinality limit are required
before consumption. See the [second focused Phase 3
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_3_AUTHORITATIVE_ORACLE_REVIEW.md).
The next authorized increment is one separately governed private Phase 4 plan
for the smallest opt-in runtime composition. Public schema/SDK/CLI,
persistence, providers, incremental dependencies, Salsa, release behavior,
and publication remain unauthorized.

The private Phase 4 runtime-composition plan is now complete. It selects the
existing `ImmutableRunBundleBuildResult` as the sole canonical extraction
boundary because that result already contains the typed validated workflow,
skill, policy, and per-step local-check records committed by the run bundle.
The proposed plan is derived before persistence, bound to the exact run and
immutable bundle root, and deterministically rederived from stored immutable
records before continuation. It may organize and explain requirements but
cannot select policy, grant approval, attest evidence or checks, authorize a
`SideEffect`, append an event, persist a report, or complete a run. Source and
obligation inventories are privately bounded to 256 entries and any missing,
extra, conflicting, unsupported, stale, transplanted, or over-limit input
fails closed before the first runtime event. Implementation is split into a
reviewed source-extractor/binding slice and a later reviewed opt-in executor
composition so that no second resolver enters runtime by implication. See the
[Phase 4 runtime-composition
plan](docs/implementation-plans/governed-obligation-plan-phase4-runtime-composition-plan.md)
and [planning
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_PLAN_REPORT.md). The
next authorized increment is focused maintainer/security review of this plan.
Runtime implementation, persistence, public schema/SDK/CLI, providers,
incremental dependencies, Salsa, release behavior, and publication remain
unauthorized until that review accepts the canonical extraction, immutable
binding, cardinality, provenance, and fail-closed boundaries.

Focused maintainer/security review requests changes to the Phase 4 plan. The
immutable bundle is the required execution base, but it is not the complete
canonical obligation source closure: `RequiredContextContractBinding` remains
a separate content-addressed contract and is bound to a run and step through
the existing `RequiredContextExecutionBinding`. Treating the bundle as the
sole source would silently omit or manufacture required-context posture. The
plan also does not reconcile its proposed private projection binding with the
existing durable `GovernanceAssessmentBinding` and its current-fact
reassessment lifecycle. Finally, its no-artifact promise is stronger than the
create-only local store can provide after a bundle has been persisted but
read-back or rederivation fails. See the [focused Phase 4 plan
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_PLAN_REVIEW.md). The
next authorized increment is one documentation-only blocker correction that
defines a complete canonical input closure using existing exact bindings,
makes the plan projection strictly subordinate to existing governance
assessment, distinguishes pre- and post-persistence failures, shares
cardinality and record-resolution invariants, and names an exact runtime
consumer or leaves executor composition blocked. Runtime implementation,
persistence changes, public schema/SDK/CLI, providers, dependencies, Salsa,
release behavior, and publication remain unauthorized pending a second focused
review.

The Phase 4 plan blocker correction is now complete. The immutable bundle is
the mandatory base but no longer misrepresented as the complete obligation
source: one private canonical input closure also requires exact existing
`RequiredContextContractBinding` and `RequiredContextExecutionBinding` pairs
for every step, including canonical explicit-none posture. The proposed value
is now a non-persistent static projection binding that is strictly subordinate
to the existing durable `GovernanceAssessmentBinding`; it cannot contain or
replace execution, disclosure, completeness, authority, approval, evidence, or
satisfaction. The correction also distinguishes deterministic pre-persistence
failure from post-persistence read-back failure: a create-only immutable bundle
may remain unactivated, but no run event, approval, invocation, report,
`SideEffect`, or external action may follow. Bounds and record bijection must
reuse existing immutable-bundle invariants. The first implementation is
narrowed to canonical-input closure, extraction, and projection binding only;
executor composition remains blocked until a later reviewed amendment names an
exact consumer that already owns required context and durable governance
reassessment. See the [Phase 4 blocker correction
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_PLAN_BLOCKER_CORRECTION_REPORT.md).
The next authorized increment is a second focused maintainer/security review
of the corrected plan. Runtime implementation, persistence changes, public
schema/SDK/CLI, providers, dependencies, Salsa, release behavior, and
publication remain unauthorized until that review accepts the correction.

The second focused maintainer/security review now accepts the corrected Phase
4 plan for one private implementation slice only. The complete canonical input
closure uses the exact stored immutable bundle plus one exact required-context
contract and execution binding for every step; missing posture cannot mean
none. The static projection remains subordinate to the existing durable
`GovernanceAssessmentBinding`, and the persistence contract truthfully permits
only an unactivated immutable bundle after a post-persistence read-back
failure. The implementation must reuse shared bundle cardinality and record
bijection, and it must correct the current private `WorkReportContract` source
label before deriving workflow-authored `ReportArtifactRequirements`. It may
validate required-context execution bindings in memory but cannot claim
durable continuation ownership. See the [second focused corrected-plan
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_PLAN_CORRECTION_REVIEW.md).
The next authorized increment is one separately governed private
canonical-input-closure, source-extractor, corrected-source-vocabulary, and
projection-binding implementation with focused tests. Executor composition,
persistence changes, public schema/SDK/CLI, providers, dependencies, Salsa,
release behavior, and publication remain unauthorized pending focused review
of that implementation.

The first private Phase 4 implementation slice is now complete. One
module-owned canonical input closure requires the store-validated immutable
bundle plus one exact required-context contract and execution binding for every
workflow step. The extractor deterministically inventories supported workflow,
typed policy, required-context, canonical local-check, and authored report
sources under the shared immutable-bundle cardinality bound. The corrected
private vocabulary names `ReportArtifactRequirements` rather than a runtime
`WorkReportContract`. One non-persistent projection commits the exact bundle,
run, required-context closure, algorithm, source closure, inventory, and count
without carrying authority, evidence, satisfaction, or execution posture.
Missing or substituted bindings fail closed, explicit-none remains canonical
source posture, and Debug output redacts identities and commitments. Current
project validation still rejects non-default authored report artifact
requirements because runtime enforcement is unavailable; this slice does not
bypass that boundary. See the [Phase 4 source extraction
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_SOURCE_EXTRACTION_REPORT.md).
The next authorized increment is focused maintainer/security review of the
exact private implementation and tests. Executor composition, persistence,
public schema/SDK/CLI, providers, dependencies, Salsa, release behavior, and
publication remain unauthorized.

Focused maintainer/security review of the merged Phase 4 source extractor
requests changes. The extractor binds each supplied required-context execution
binding to the stored bundle, workflow, run, step, and contract, but it does
not independently prove that the caller-selected actor, sensitivity ceiling,
or binding time matches a consumer-owned execution expectation. A
self-consistent alternative binding can therefore form a different valid
non-authorizing projection. The accepted plan also requires a broader
adversarial and exact-boundary matrix than the merged tests currently provide.
The immutable-record, policy, local-check, report-posture, shared-bound,
projection, and redaction properties are accepted; executor composition is
not. See the [focused source-extraction
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_SOURCE_EXTRACTION_REVIEW.md).
The next authorized increment is one separately governed correction plan that
names a genuinely consumer-owned actor/sensitivity/freshness comparison or
explicitly narrows the extractor to commitment-only posture while preserving
the runtime block. It must also enumerate wrong-actor, wrong-sensitivity,
stale/future-time, wrong-step/run/bundle, duplicate, multi-step ordering, and
exact-max/max-plus-one tests. Implementation edits, executor composition,
persistence, public schema/SDK/CLI, providers, dependencies, Salsa, release
behavior, and publication remain unauthorized.

The Phase 4 source-extraction correction plan is now complete. Inspection did
not find an existing generic consumer that owns the complete multi-step source
closure plus independent expected actor, sensitivity ceiling, trusted time,
freshness policy, and the durable governance-assessment lifecycle. Narrow
trusted-host and GitHub read paths construct bindings inside their own
admission flows, but selecting either as the generic Phase 4 consumer would
overstate its authority and supported workflow shape. The correction therefore
defines the extractor as an immutable commitment closure only. Alternate
actors, known sensitivity ceilings, and non-pre-bundle binding times are valid
different commitments and must change the closure and projection hashes; they
are not rejected as semantically wrong without a future consumer-owned
expectation. Exact bundle/workflow/run/step/contract mismatches, missing or
duplicate posture, pre-bundle time, unknown sensitivity, and bounded-resource
violations continue to fail closed. The plan also requires the complete
identity, alternate-commitment, insertion-order, exact-maximum, and
maximum-plus-one test matrix. See the [Phase 4 source-extraction correction
plan](docs/implementation-plans/governed-obligation-plan-phase4-source-extraction-correction-plan.md).
The next authorized increment is one separately governed private correction
implementation and focused tests, followed by focused maintainer/security
review. Executor composition, persistence, public schema/SDK/CLI, providers,
dependencies, Salsa, release behavior, and publication remain unauthorized.

The private Phase 4 source-extraction correction is now implemented for
focused review. The private type now identifies a canonical commitment closure
rather than implying consumer-owned authority. Bundle, workflow, run, step,
contract, duplicate, missing-posture, unknown-sensitivity, pre-bundle-time,
and resource-bound failures remain fail closed. Different actors, known
sensitivity ceilings, and non-pre-bundle times are instead proven to form
different valid commitments and projection hashes; only a future exact runtime
consumer may compare those commitments to its own authoritative expectation.
Shared pair/source/obligation bounds and checked arithmetic now have explicit
exact-maximum, maximum-plus-one, overflow, redaction, and multi-step ordering
tests. See the [Phase 4 source-extraction correction
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_SOURCE_EXTRACTION_CORRECTION_REPORT.md).
The next authorized increment is focused maintainer/security review of the
exact correction and tests. Executor composition, persistence, public
schema/SDK/CLI, providers, dependencies, Salsa, release behavior, and
publication remain unauthorized.

The focused maintainer/security review accepted the commitment-only production
boundary but requested two test corrections before acceptance. Alternate actor,
known-sensitivity, and later-time tests currently prove only the final
projection hash changes, not the required-context closure commitment directly.
Reachable exact source and obligation maxima are currently asserted against
private bound helpers rather than real extraction fixtures, so
pre-construction counter and extraction-loop agreement is not yet proven at
the boundary. Because extraction derives at most one obligation per source,
obligation-only maximum-plus-one with an in-bounds source count is structurally
unreachable; its independent fail-closed branch remains correctly proven at
helper level and must not be simulated with an invalid product shape. See the [Phase 4
source-extraction correction
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_SOURCE_EXTRACTION_CORRECTION_REVIEW.md).
The next authorized increment is one test-only blocker-fix phase for those two
families, followed by focused review. Production semantics may change only if
the real boundary fixtures expose a concrete defect. Executor composition,
persistence, public schema/SDK/CLI, providers, dependencies, Salsa, release
behavior, and publication remain unauthorized.

The Phase 4 boundary-evidence blocker fix is now implemented for focused
review. Alternate actor, known-sensitivity, and later-time tests directly
compare the required-context closure commitment as well as the final
projection commitment. Generated valid-project fixtures prove successful
extraction at the exact shared source ceiling, the highest obligation count
reachable under the current authored contract (`maximum - 1`), and fail-closed
rejection at source maximum plus one before a complete plan is returned. The
remaining independent obligation maximum-plus-one branch stays helper-level
because extraction admits at most one obligation per source and a real
obligation-only overflow is structurally unreachable. See the [Phase 4
boundary test fix
report](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_BOUNDARY_TEST_FIX_REPORT.md).
The next authorized increment is one focused maintainer/security review of the
exact test-only fix. Executor composition, persistence, public schema/SDK/CLI,
providers, dependencies, Salsa, release behavior, and publication remain
unauthorized.

Focused maintainer/security review accepts the Phase 4 boundary-evidence fix
without production changes. The review confirms that the valid fixture reaches
the exact shared source ceiling through the real extractor, reaches the highest
obligation count currently expressible by a valid authored project, and fails
closed at source maximum plus one. Direct commitment assertions close the
alternate actor, sensitivity, and time evidence gap. The helper-level
independent obligation overflow remains appropriate defense in depth because
the one-obligation-per-source invariant makes an obligation-only real overflow
unreachable. See the [Phase 4 boundary test fix
review](docs/concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_BOUNDARY_TEST_FIX_REVIEW.md).
This closes the source-extraction correction gate. It does not authorize
executor composition. Any composition work must return through the
authoritative Active Delivery Queue and a separately governed plan naming one
exact runtime consumer that owns the required authority and freshness
expectations.

#### Recently Closed Queue Evidence

- **Accepted the capability-gated GitHub read-only contract foundation after
  one security correction.** Review found that a valid adapter tuple could be
  attached to an unrelated skill shape. Rust and TypeScript validation now
  require the complete exact capability and input contract before recognizing
  the operation. The slice remains dark, local, and no-write. See the [focused
  review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_CONTRACT_FOUNDATION_REVIEW.md).

- **Accepted the capability-gated GitHub read-only public-adoption plan after
  security corrections.** Review made authoritative execution a prerequisite,
  separated transient credential delivery from authority state, required the
  complete authorized-execution lifecycle, and split implementation into four
  governed phases so partial contracts cannot expose a provider path. See the
  [review](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_PUBLIC_ADOPTION_RECOVERY_PLAN_REVIEW.md).

- **Planned capability-gated GitHub read-only public adoption and recovery.**
  The plan turns the existing private repository-metadata proof into one
  coherent prospective user path without treating activation as authority or
  adding a one-off provider command. It defines exact authored selection,
  reviewed project constraints, Core-owned current facts, atomic dispatch,
  claim-only and invocation-started recovery, disclosure, compatibility, and a
  complete acceptance matrix. Focused plan review is next; no runtime or
  public contract changed in planning. See the [plan](docs/implementation-plans/capability-gated-github-read-only-public-adoption-recovery-plan.md)
  and [planning report](docs/concepts/CAPABILITY_GATED_GITHUB_READ_ONLY_PUBLIC_ADOPTION_RECOVERY_PLAN_REPORT.md).

- **Selected the post-`0.3.0-preview.1` no-write adoption lane.** Current main
  has enough accepted governance and executor composition to stop adding
  disconnected primitives and make one existing read-only operation safely
  adoptable. OpenShell provider wiring remains blocked on upstream evidence;
  provider mutation broadening and nested harness runtime remain premature.
  Planning the exact public-adoption and recovery boundary is therefore the
  highest-value next step. No implementation, schema, CLI, provider, release,
  or package behavior changed during queue selection. See the [selection
  report](docs/concepts/POST_0_3_ROADMAP_QUEUE_SELECTION_REPORT.md).

- **Prepared and locally validated `0.3.0-preview.1`.** Aligned Rust and npm
  package versions, lockfiles, CLI identity, changelog, current product
  contract, security posture, known limitations, release notes, GitHub release
  draft, checklist, and final review around the governed-execution and
  continuity preview. The required Rust, Node, contract, integration,
  documentation, and dependency-audit gates pass. Six vulnerable or yanked
  transitive dependencies were updated to fixed compatible versions; the
  already documented `serde_yaml` / `unsafe-libyaml` maintenance warning
  remains accepted for trusted local specs. No tag, GitHub Release, package
  publication, provider broadening, production claim, or new runtime lane is
  authorized by this preparation.

- **Implemented and accepted the first-run quiet-success artifact
  composition.** Added the separately identified generated artifact workflow,
  low-sensitivity artifact skill, enforced observe-and-report policy, and
  additive scaffold upgrade. Bound a CLI-private one-use local artifact
  request into immutable run context, kept Core authoritative for route
  selection, created no approval proof on proceed routes, preserved
  proof-backed escalation and denial, and retained legacy run replay/recovery.
  Ordinary first-run and the existing approval/audit demo remain unchanged.
  The closed acceptance matrix, full workspace suite, and
  disposable-repository proof pass. No arbitrary command, provider, network,
  external SideEffect, schema, SDK, hosted, or release broadening was added.
  See the accepted [plan](docs/implementation-plans/first-run-quiet-success-artifact-composition-plan.md),
  [implementation report](docs/concepts/FIRST_RUN_QUIET_SUCCESS_ARTIFACT_IMPLEMENTATION_REPORT.md),
  and [focused review](docs/concepts/FIRST_RUN_QUIET_SUCCESS_ARTIFACT_IMPLEMENTATION_REVIEW.md).
  Review found and resolved one compatibility blocker: shared project reload
  now validates the exact contract selected by durable run identity, so legacy
  pre-upgrade runs remain admissible while a new artifact identity still fails
  closed without the complete new contract.

- **Accepted the first-run quiet-success artifact composition plan after two
  corrections.** The artifact path now has a separate exact low-sensitivity
  skill rather than reusing the medium-sensitivity demo skill. A CLI-private,
  one-use local artifact request supplies narrowly scoped request authority and
  is committed into immutable run context without becoming approval, reusable
  capability, or an authority receipt. The enforced `allow_local` policy,
  Core-owned routing, monotonic escalation, compatibility, and proof-free
  proceed-route artifact gates are accepted. See the [focused review](docs/concepts/FIRST_RUN_QUIET_SUCCESS_ARTIFACT_COMPOSITION_PLAN_REVIEW.md).

- **Planned the first-run quiet-success artifact composition.** New starts use
  a distinct exact generated artifact workflow and observe-and-report policy;
  the existing approval-gated workflow remains the mock audit demo. Core alone
  derives quiet, visible, approval-required, or denied posture from complete
  current facts. Existing in-flight artifact runs retain their durable legacy
  contract, and missing new scaffold files produce an additive-upgrade next
  action rather than fallback or force replacement. Focused plan review is
  required before implementation. See the [plan](docs/implementation-plans/first-run-quiet-success-artifact-composition-plan.md).

- **Selected the first-run quiet-success artifact planning lane.** The accepted
  next move composes the newly accepted first-run governed artifact path with
  existing proportional-governance and quiet-success foundations. Explicit
  invocation expresses intent to request the local artifact but is not itself
  approval or authority. Human interruption may be omitted only for a distinct
  exact contract whose complete authoritative inputs produce `Proceed`; any
  explicit approval minimum, incomplete fact, drift, or escalation remains
  blocking or denied. The existing approval/audit demo and ordinary
  non-mutating first-run command remain unchanged. See the [queue-selection
  report](docs/concepts/FIRST_RUN_QUIET_SUCCESS_ARTIFACT_QUEUE_SELECTION_REPORT.md).

- **Accepted the first-run governed WorkReport artifact implementation.**
  Focused maintainer/security review found and fixed one blocker: current
  repository drift could prevent a proof-backed denial. Denial is now
  source-free and artifact-free while grants still require exact current
  analysis and fresh authoritative check evidence. The review accepts immutable
  context binding, exact contract admission, two distinct approval gates,
  decision-time check citation, create-only persistence, exact replay, and
  check-citing crash recovery. No provider, network, repository-command,
  hosted, publication, or default-mutation behavior was added. See the
  [review](docs/concepts/FIRST_RUN_GOVERNED_WORK_REPORT_ARTIFACT_REVIEW.md).

- **Implemented the first-run governed WorkReport artifact vertical slice.**
  Ordinary `workflow-os first-run` remains non-mutating. The explicit
  `--write-report-artifact` path accepts only the exact generated contract,
  binds the bounded analysis commitment into immutable run identity, executes
  the declared authoritative project-validation check, routes through
  proportional governance, requires proof-backed aggregate and authored-step
  approvals, cites the decision-time check result, and persists one create-only
  local artifact. Exact replay and commitment-gated missing-artifact recovery
  are implemented. No repository command, provider, network, external write,
  OpenShell, hosted, or default-mutation behavior was added. See the
  [implementation report](docs/concepts/FIRST_RUN_GOVERNED_WORK_REPORT_ARTIFACT_IMPLEMENTATION_REPORT.md).

- **Accepted the first-run governed WorkReport artifact implementation plan.**
  Focused maintainer/security review rejected post-approval-only analysis and
  a nonrecoverable artifact crash gap. The accepted design binds a versioned
  bounded analysis commitment into the immutable run before approval, permits
  only exact allowlisted generated contracts to receive the trusted local
  handler, and allows missing-artifact recovery only when current bounded
  analysis exactly matches the immutable commitment. See the [implementation
  plan](docs/implementation-plans/first-run-governed-work-report-artifact-plan.md).

- **Selected the first-run governed WorkReport artifact planning lane.** The
  accepted next move composes existing real first-run posture analysis with
  existing report and local artifact foundations instead of adding another
  model family or crossing a blocked provider boundary. Default first-run
  remains non-mutating, and the generated mock workflow remains explicitly an
  approval/audit demonstration. Entry conditions, exit criteria,
  alternatives, and strict non-goals are recorded in the [queue-selection
  report](docs/concepts/FIRST_RUN_GOVERNED_WORK_REPORT_ARTIFACT_QUEUE_SELECTION_REPORT.md).

- **Posted and verified the accepted OpenShell `v0.1.5` follow-up comment
  exactly once.** Existing Discussion #2661 now contains one stable comment at
  [discussioncomment-19310244](https://github.com/NVIDIA/OpenShell/discussions/2661#discussioncomment-19310244).
  Its raw GitHub body uses CRLF line endings; after explicit LF
  canonicalization, the 4,503-byte content exactly matches accepted SHA-256
  `4541ea7d05380112d86e45f78c225fd98ddf278531031452eb928289a6f700a8`.
  Exact verification caught one rich-paste transformation, and the same
  comment was corrected in place without creating a duplicate. Provider
  wiring remains blocked and no OpenShell maintainer response has been
  evaluated. See the [submission
  report](docs/concepts/OPENSHELL_V0_1_5_FOLLOW_UP_SUBMISSION_REPORT.md).

- **Accepted the OpenShell `v0.1.5` upstream gap refresh and follow-up draft.**
  Focused maintainer/security review verifies source fidelity, selected Docker
  projection claims, improvement credit, collaborative tone, privacy,
  non-duplication, no-fork posture, and the separate external-action boundary.
  The exact accepted body is committed by hash and may be posted only through
  one separately governed action on existing Discussion #2661. See the
  [review](docs/concepts/OPENSHELL_V0_1_5_UPSTREAM_GAP_REFRESH_REVIEW.md).

- **Refreshed the OpenShell upstream gap record and discussion draft for stable
  `v0.1.5`.** The proposal now credits durable request identity, desired-state
  operations, lifecycle ownership, endpoint status, deletion outcomes, and new
  workload/fence vocabulary while retaining exact selected-driver,
  reconciliation, observation, capability, and cleanup blockers. The original
  Discussion #2661 body remains unchanged; one separate follow-up comment
  draft is prepared but neither reviewed nor posted. See the
  [phase report](docs/concepts/OPENSHELL_V0_1_5_UPSTREAM_GAP_REFRESH_REPORT.md).

- **Accepted the OpenShell `v0.1.5` execution-evidence matrix.** Focused
  maintainer/security review confirms the exact stable and selected Docker
  findings, conservative fact classifications, fail-closed mappings, privacy
  boundary, blocked provider verdict, and no-fork posture. Schema vocabulary
  remains insufficient where the Docker production projection is empty, and
  launch admission remains distinct from terminal reconciliation. The next
  phase may refresh upstream communication material only; transport, smoke,
  provider wiring, and execution remain blocked. See the
  [review](docs/concepts/OPENSHELL_V0_1_5_EXECUTION_EVIDENCE_MATRIX_REVIEW.md).

- **Completed the OpenShell `v0.1.5` execution-evidence matrix.** The stable
  release materially strengthens request identity, lifecycle ownership,
  desired-state operations, endpoint status, and delete-target identity. The
  selected Docker driver does not project required workload/fence evidence,
  and exact exec reconciliation, observation completeness, owner-loss
  resolution, and terminal cleanup remain blocked. Focused matrix review is
  next; no transport or smoke is authorized. See the
  [matrix](docs/implementation-plans/openshell-v0-1-5-execution-evidence-sufficiency-matrix.md).

- **Accepted the trusted-host local Cargo execution-provider suitability
  re-evaluation.** Focused maintainer/security review confirms that stable
  OpenShell `v0.1.5` materially closes or narrows former request-identity,
  workload/fence-evidence, desired-state-operation, and deletion gaps without
  closing exact exec reconciliation, pending-driver owner loss, complete
  operation observations, terminal cleanup, or selected-platform proof. The
  refreshed `v0.1.5` evidence matrix is next; provider wiring and a fork remain
  unjustified. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_EXECUTION_PROVIDER_SUITABILITY_REEVALUATION_REVIEW.md).

- **Re-evaluated trusted-host local Cargo execution-provider suitability.**
  Stable OpenShell `v0.1.5` materially improves request identity, observed
  workload/fence evidence, capability negotiation, desired-state operations,
  and deletion outcomes. Native execution remains unsuitable, and OpenShell
  wiring remains blocked on exact exec reconciliation, pending-driver owner
  loss, complete operation observations, terminal cleanup proof, and a live
  selected-platform proof. A refreshed exact `v0.1.5` evidence matrix is next;
  a fork remains unjustified. See the
  [decision](docs/implementation-plans/trusted-host-local-cargo-execution-provider-suitability-reevaluation.md).

- **Accepted the local Cargo composition observation-binding blocker fix.**
  Focused review verifies that the private coordinator cannot accept provider
  observations, exact absence produces only `DeniedBeforeStart` with
  `ObservationUnavailable`, deterministic fingerprints are input-sensitive,
  and the future Core SPI remains non-authorizing. Provider suitability
  re-evaluation is next; provider wiring remains blocked. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_BINDING_BLOCKER_FIX_REVIEW.md).

- **Fixed the local Cargo composition observation-binding blocker.** The
  private pre-start coordinator no longer accepts provider observations that
  it cannot commit. It routes explicit absence to the Core assessment SPI,
  preserves deterministic pre-start denial, and now tests unchanged replay and
  changed-request fingerprint sensitivity. Focused blocker-fix review is next.
  See the [fix report](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_BINDING_BLOCKER_FIX_REPORT.md).

- **Reviewed the private local Cargo observation/execution composition with one
  blocker.** Immutable execution, observer request/evidence, requirements,
  attempt, Core-owned assessment, pre-start denial, process-free posture, and
  privacy are sound. The optional provider-observation input is not included
  in the composition commitment or returned outcome, so exact provider claims
  are not yet identity-bound. A narrow blocker fix is required before provider
  suitability work. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_EXECUTION_COMPOSITION_REVIEW.md).

- **Implemented the private local Cargo observation/execution composition
  contract.** The process-free coordinator validates exact immutable execution
  and observation bindings, validates the observer evidence bundle, delegates
  security assessment to Core, and returns `DeniedBeforeStart` when execution-
  provider observations are absent. It exposes no runner or process capability
  and adds no runtime, persistence, event, schema, CLI, provider, or write
  behavior. Focused maintainer/security review is next. See the
  [implementation report](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_EXECUTION_COMPOSITION_REPORT.md).

- **Accepted same-call local Cargo observation and execution composition
  planning.** Review confirms that same-call adjacency is not custody and the
  native observer cannot unlock Cargo execution. The accepted first
  implementation is a private injected contract that uses Core-owned security
  assessment and proves deterministic pre-start denial without entering a
  runner. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_EXECUTION_COMPOSITION_PLAN_REVIEW.md).

- **Planned same-call local Cargo observation and execution composition.** The
  plan defines one private local-host coordinator and exact bindings across
  immutable run, observer, roots, executables, environments, live-security
  assessment, invocation, result, attestation, and reporting. It preserves the
  key security conclusion: successful native preflight observation is not
  admission-to-terminal custody and cannot start Cargo. Focused
  maintainer/security review is next. See the [planning
  report](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_OBSERVATION_EXECUTION_COMPOSITION_PLAN_REPORT.md).

- **Accepted the fixed local Cargo source and opt-in smoke.** Focused
  maintainer/security review confirms closed typed selection, fixed probe
  arguments, cleared environment, bounded process behavior, repository and
  executable drift detection, conservative fact posture, process-free
  ordinary tests, and the isolated Apple Silicon smoke. The review preserves
  the central non-claim: pre/post commitments are useful preflight evidence,
  not same-call custody or execution authority. Same-call composition
  planning is next. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_INPUT_OBSERVER_SOURCE_REVIEW.md).

- **Implemented the fixed local Cargo source and opt-in smoke.** The private
  local-host source accepts only canonical closed roots and the exact Cargo,
  rustc, rustdoc, cargo-clippy, and clippy-driver executable set. It performs
  four fixed probes with absolute executables, a cleared environment, bounded
  output, timeout/process-group termination, strict parsers, and pre/post
  identity checks. Ordinary tests remain process-free, and one ignored
  `aarch64-apple-darwin` smoke passes when explicitly selected. No fact is
  promoted to `Observed`, and no runtime composition or admission is added.
  Focused review is next. See the [implementation
  report](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_INPUT_OBSERVER_SOURCE_REPORT.md).

- **Accepted private local Cargo trusted-host observer contracts.** Focused
  maintainer/security review confirms exact request, producer, repository,
  revision, posture, and in-memory evidence binding; injected source closure;
  deterministic references; and non-leaking failures. The current definition
  remains a commitment envelope, so the concrete source must add typed closed
  probe inputs rather than interpreting hashes or ambient state. See the
  [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_INPUT_OBSERVER_CONTRACT_REVIEW.md).

- **Implemented private local Cargo trusted-host observer contracts.** The
  unpublished local-host crate now contains a selection-bound definition,
  private observer and injected source interfaces, exact in-memory evidence
  entries and bundle validation, and deterministic process-free tests. No
  concrete filesystem or process source exists, and no fact can claim
  `Observed` before same-call execution continuity is implemented. Focused
  review is next. See the [implementation
  report](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_INPUT_OBSERVER_CONTRACT_REPORT.md).

- **Accepted local Cargo trusted-host observer provider plan.** Focused
  maintainer/security review accepts `workflow-local-host` ownership, exact
  selection and ordering binding, conservative no-`Observed` preflight
  ceilings, deterministic in-memory evidence resolution, fixed probe and
  privacy rules, one initial platform, and continued OpenShell deferral. The
  private injected contract slice is next. See the [focused
  review](docs/concepts/TRUSTED_HOST_LOCAL_CARGO_INPUT_OBSERVER_PROVIDER_PLAN_REVIEW.md).

- **Closed local Cargo trusted-host observer provider planning.** The plan
  selects one native read-only `workflow-local-host` producer, maps all nine
  host obligations and repository-root observation to exact evidence needs
  and conservative posture ceilings, and preserves an intentionally
  non-authorizing result when preflight cannot prove execution continuity.
  OpenShell remains a later optional containment provider and its accepted
  upstream gaps still block wiring. Focused plan review is next. See the
  [implementation
  plan](docs/implementation-plans/trusted-host-local-cargo-input-observer-provider-plan.md).

- **Accepted fixture-backed in-memory trusted-host input observer proof.**
  Focused maintainer/security review confirms that the helper accepts only
  explicit fixture-only producers, derives exact authoritative bindings from
  the request, reuses the accepted Core constructor and validator, produces
  deterministic results, rejects incomplete, stale, or substituted inputs,
  and remains process-free and non-authorizing. See the [focused
  review](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_FIXTURE_PROOF_REVIEW.md).

- **Closed fixture-backed in-memory trusted-host input observer proof.** An
  explicit synthetic fixture source now constructs a complete
  exact-request-bound observation result through the accepted Core constructor
  and validator. Repeated construction is deterministic; non-fixture,
  incomplete, stale, or substituted input fails closed. No live host or
  process access exists. Focused proof review is next. See the [implementation
  report](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_FIXTURE_PROOF_REPORT.md).

- **Accepted trusted-host input observer freshness-authority fix.** Focused
  maintainer/security review confirms that request and result bind one exact
  ordering-authority commitment, every compared revision is defined in that
  shared domain, authority substitution and stale observation fail closed,
  canonical commitments include the authority, and privacy remains intact.
  The Core model is accepted with no remaining blocker. See the [focused
  review](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_FRESHNESS_AUTHORITY_FIX_REVIEW.md).

- **Closed trusted-host input observer freshness-authority blocker fix.** The
  request and result now bind one exact ordering-authority commitment, and all
  static-discovery completion and observation revisions are explicitly defined
  in that shared domain. Request and result commitments include the authority;
  omission and substitution fail closed. Focused review is next. See the
  [freshness-authority fix
  report](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_FRESHNESS_AUTHORITY_FIX_REPORT.md).

- **Closed trusted-host input observer Core model blocker-fix review with one
  remaining blocker.** Six original findings are closed: producer identity and
  version, homogeneous per-fact provenance, closed non-proof reasons,
  non-observed false-proof rejection, producer/method coherence, and nested
  wire privacy. Freshness is still not proven because the implementation
  compares a static-discovery revision to a producer-local revision without
  binding a shared ordering authority. A narrow freshness-authority fix is
  next. See the [blocker-fix
  review](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_CORE_MODEL_BLOCKER_FIX_REVIEW.md).

- **Closed trusted-host input observer Core model blocker fix.** The request
  now binds the exact expected producer identity/version and a static-discovery
  completion revision. Results bind homogeneous per-fact provenance and reject
  stale observations. Non-proven facts require closed reasons and cannot retain
  a proven binding axis; producer, posture, and method combinations fail closed.
  Every nested enum reachable through the wire boundary now rejects unknown
  values without echoing caller input. Focused blocker-fix review is next. See
  the [blocker-fix
  report](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_CORE_MODEL_BLOCKER_FIX_REPORT.md).

- **Closed trusted-host input observer Core model review with blocker
  findings.** The review accepted the model-only scope, closed nine-obligation
  set, repository-root composition, deterministic commitments, and
  non-authorizing boundary. It found seven focused gaps in producer binding,
  per-fact provenance, non-proof reasons, fact coherence, producer/method
  coherence, nested deserialization privacy, and freshness relative to static
  discovery. A narrow blocker fix is next. See the [focused
  review](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_CORE_MODEL_REVIEW.md).

- **Closed provider-neutral trusted-host input observer Core model
  implementation.** Core now validates exact observation requests, producer
  claims, all nine payload-free host-input facts, and one reused read-only
  repository-root observation. Canonical request/result commitments bind every
  semantic field with pinned vectors; malformed, incomplete, substituted, or
  incoherent values fail closed. The model remains process-free and
  non-authorizing. Focused maintainer/security review is next. See the
  [implementation
  report](docs/concepts/TRUSTED_HOST_INPUT_OBSERVER_CORE_MODEL_REPORT.md).

- **Accepted provider-neutral trusted-host input observer planning blocker
  fix.** Focused re-review verified exact reuse of the existing repository-root
  observation, static repository commitment binding, read-only and
  non-invocation-scoped posture, coherence failures, planned regressions, and
  unchanged non-authorizing scope. The Core model may begin. See the [focused
  blocker-fix
  review](docs/concepts/PROVIDER_NEUTRAL_TRUSTED_HOST_INPUT_OBSERVER_PLAN_BLOCKER_FIX_REVIEW.md).

- **Closed provider-neutral trusted-host input observer planning blocker fix.**
  The plan now composes exactly one accepted repository-root observation,
  binds it to the static repository commitment, requires read-only and
  non-invocation-scoped posture, fails closed on substitution or incoherence,
  and adds focused planned regressions without inventing a parallel root model.
  Focused re-review is next. See the [fix-forward
  plan](docs/implementation-plans/provider-neutral-trusted-host-input-observer-plan.md).

- **Closed provider-neutral trusted-host input observer plan review with one
  blocker.** The review accepted the closed nine-obligation taxonomy,
  discovery/observation/assessment/admission separation, exact operation
  binding, provenance, freshness, privacy, and provider-neutral OpenShell
  boundary. It found one narrow gap: the result does not explicitly compose an
  independently observed repository-root binding, even though the static proof
  cannot prove Git/object identity. A documentation-only blocker fix is next.
  See the [focused
  review](docs/concepts/PROVIDER_NEUTRAL_TRUSTED_HOST_INPUT_OBSERVER_PLAN_REVIEW.md).

- **Closed provider-neutral trusted-host input observer planning.** The plan
  defines a non-authorizing request/result contract for all nine host
  obligations left unavailable by static discovery, including exact immutable
  binding, producer provenance, freshness, object continuity, payload-free
  privacy, fail-closed ambiguity, and strict separation from admission and
  provider selection. The first recommended implementation remains model-only
  after focused maintainer/security review. See the [implementation
  plan](docs/implementation-plans/provider-neutral-trusted-host-input-observer-plan.md).

- **Accepted static Workflow OS workspace discovery proof.** Focused
  maintainer/security review verified the isolated metadata snapshot, minimal
  workspace-inheritance and explicit-binary subset, deterministic reviewable
  counts, complete unavailable host-obligation posture, payload-free result,
  and non-authorizing boundary. External package roles and independent Git
  object binding remain honestly unresolved. See the [focused
  review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_WORKSPACE_PROOF_REVIEW.md).

- **Closed static Workflow OS workspace discovery proof.** A test-only proof
  copies the root manifest, lockfile, and four member manifests into an
  isolated snapshot, supplies explicit repository and selection commitments,
  runs the accepted process-free parser twice, and proves deterministic
  payload-free results. The current snapshot reports 1 repository input, 6
  metadata inputs, 208 external dependency packages, and 215 total inputs;
  all nine host obligations remain unavailable and external package metadata
  keeps the result honestly incomplete. Review is next. See the
  [implementation
  report](docs/concepts/TRUSTED_HOST_BUILD_INPUT_WORKSPACE_PROOF_REPORT.md).

- **Accepted fixture-parser blocker fix.** Focused maintainer/security review
  verified root containment for every accepted path-bearing Cargo field, one
  operation-wide feature budget, canonical commitment of dependency
  optional/default/feature semantics, and fail-closed optional metadata
  symlink handling. No blocker remains for the static Workflow OS workspace
  proof. Host observation, execution, providers, persistence, schemas, and
  writes remain deferred. See the [focused
  review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_FIXTURE_PARSER_BLOCKER_FIX_REVIEW.md).

- **Closed fixture-parser blocker fix.** Every accepted explicit target,
  build-script, dependency, member, and exclusion path is now normalized under
  the fixture root; one checked feature-expression budget spans the operation;
  dependency optional/default/feature semantics and canonical set-like feature
  expressions are committed; and broken optional metadata symlinks fail
  closed. Focused adversarial tests pass. Live workspace proof remains blocked
  pending focused re-review. See the [blocker-fix
  report](docs/concepts/TRUSTED_HOST_BUILD_INPUT_FIXTURE_PARSER_BLOCKER_FIX_REPORT.md).

- **Closed fixture-parser maintainer/security review with blocker findings.**
  The review accepted the parser dependency, non-authorizing architecture,
  external-package incompleteness, privacy boundary, and broad fail-closed
  Cargo subset. It found four narrow blockers in path containment, aggregate
  feature bounds, feature-semantic commitment/canonicalization, and optional
  metadata symlink handling. Live workspace proof remains blocked. See the
  [focused review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_FIXTURE_PARSER_REVIEW.md).

- **Closed fixture-only trusted-host structured metadata parser and graph
  resolver implementation.** Core now parses the accepted exact subset of
  root/member manifests, lockfile, optional toolchain metadata, and empty
  Cargo configuration beneath an explicit fixture root; rejects symlinks,
  root escapes, nested repositories, unsupported selection/configuration, and
  hard-bound violations; resolves a deterministic locked graph; and commits
  its semantic nodes and edges without running Cargo or build code. External
  locked packages remain explicitly incomplete because fixture metadata cannot
  prove their build-script or procedural-macro behavior. Live workspace proof,
  host observation, runtime admission, persistence, schemas, providers, and
  writes remain unimplemented. See the [implementation
  report](docs/concepts/TRUSTED_HOST_BUILD_INPUT_FIXTURE_PARSER_REPORT.md).

- **Accepted trusted-host static build-input discovery Core model blocker
  fix.** Focused maintainer/security re-review accepted the fixed-width
  canonical framing, pinned vectors, strict nested wire boundary, non-leaking
  errors, compatibility posture, and model-only authority boundary. Fixture-only
  parser implementation may begin; broader workspace and runtime work remains
  deferred. See the [blocker-fix
  review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_DISCOVERY_MODEL_BLOCKER_FIX_REVIEW.md).

- **Closed trusted-host static build-input discovery Core model blocker fix.**
  Canonical label and value lengths now use checked fixed-width `u64`
  big-endian framing, request and result vectors are pinned, and private strict
  wire decoding rejects unknown top-level and nested fields without echoing
  their names or values. The model remains non-authorizing and performs no
  discovery. Focused re-review remains required. See the [blocker-fix
  report](docs/concepts/TRUSTED_HOST_BUILD_INPUT_DISCOVERY_MODEL_BLOCKER_FIX_REPORT.md).

- **Closed trusted-host static build-input discovery Core model review.** The
  model preserves the intended non-authorizing boundary, exact request/result
  binding, static/live completeness separation, complete host obligations,
  bounded privacy posture, and one-entry concurrency proof. Review found two
  narrow blockers: canonical field lengths use architecture-width `usize`, and
  the new request/result wire definitions accept unknown fields. Parser and
  workspace discovery remain blocked pending fix and focused re-review. See
  the [focused
  review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_DISCOVERY_MODEL_REVIEW.md).

- **Closed trusted-host static build-input discovery Core model
  implementation.** Core now binds exact repository, selection, source-set,
  policy, and contract-version commitments; distinguishes static completeness
  from live-input completeness; requires all unresolved host obligations; and
  derives bounded payload-free canonical result commitments. It reads no files,
  parses no manifests, starts no process, selects no provider, and grants no
  authority. See the [implementation
  report](docs/concepts/TRUSTED_HOST_BUILD_INPUT_DISCOVERY_MODEL_REPORT.md).

- **Closed deterministic trusted-host build-input discovery proof plan
  review.** The focused review accepts the strict separation between static
  graph completeness and complete live build-input closure, exact snapshot and
  selection binding, closed unsupported host obligations, payload-free
  canonicalization, and phased proof strategy. Model-only implementation may
  begin; parser semantics, filesystem/object binding, workspace discovery, host
  observation, provider suitability, and live execution remain separately
  blocked. See the [focused
  review](docs/concepts/TRUSTED_HOST_BUILD_INPUT_DISCOVERY_PROOF_PLAN_REVIEW.md).

- **Accepted trusted-host TOML parser dependency decision.** The fixture-only
  discovery parser will use exact `toml` `0.8.23` with default features disabled
  and only structured parsing enabled. The selection preserves the workspace's
  Rust `1.78` floor, uses an Apache-2.0-compatible license, keeps recursion
  limits active, and requires lockfile, transitive dependency, license, and
  advisory review when the dependency is added. No parser, filesystem
  discovery, process execution, runtime integration, schema, CLI, provider,
  write, or authority behavior is implemented by this decision. See the
  [dependency decision](docs/implementation-plans/trusted-host-build-input-toml-parser-dependency-decision.md).

- **Closed deterministic trusted-host build-input discovery proof planning.**
  The plan defines a fixture-backed and Workflow OS workspace-backed static
  metadata proof, exact repository and selection commitments, bounded
  payload-free graph facts, explicit build-script and procedural-macro
  classification, failure-closed ambiguity, and unavailable host toolchain,
  sysroot, linker, dynamic-library, environment, and runtime obligations. It
  authorizes no Cargo or build-code execution, provider work, handler, runtime
  integration, persistence, schema, write, or release change. See the
  [planning document](docs/implementation-plans/trusted-host-build-input-discovery-proof-plan.md).

- **Closed provider-neutral trusted-host live-execution security contract
  model blocker-fix review.** The focused review accepts the closed versioned
  profile as a complete commitment to the current hard-coded assessment
  semantics, confirms role-unique root commitments, unambiguous fingerprint
  reconstruction, and crate-private assessment orchestration, and finds no
  remaining blocker in the model slice. The next phase is deterministic input
  discovery planning, not provider selection or live execution. See the
  [blocker-fix
  review](docs/concepts/TRUSTED_HOST_LIVE_EXECUTION_SECURITY_CONTRACT_MODEL_BLOCKER_FIX_REVIEW.md).

- **Closed provider-neutral trusted-host live-execution security contract
  model blocker fix.** The accepted contract now carries a closed versioned
  strict profile whose semantics cover every evaluated security control and
  whose identity participates in a fixed-vector canonical fingerprint. Root
  observations reject commitment reuse across typed roles, requirements serde
  omits and recomputes the derived fingerprint, unknown profiles fail without
  echoing values, and assessment orchestration is crate-private. No live
  process, discovery, provider composition, registration, persistence, schema,
  write, or release surface was added. See the [blocker-fix
  report](docs/concepts/TRUSTED_HOST_LIVE_EXECUTION_SECURITY_CONTRACT_MODEL_BLOCKER_FIX_REPORT.md).

- **Closed provider-neutral trusted-host live-execution security contract core
  model review with blocker fixes required.** The model remains provider
  neutral, payload free, deterministic, and non-authorizing, but its Core-owned
  requirements value omits most decision-relevant security requirements and
  therefore does not fingerprint the full accepted contract. Root observations
  also permit one commitment to alias incompatible typed roles, and the pure
  assessment function was exported publicly before an approved composition
  consumer exists. The next phase is a narrow blocker fix only. See the
  [focused review](docs/concepts/TRUSTED_HOST_LIVE_EXECUTION_SECURITY_CONTRACT_MODEL_REVIEW.md).

- **Closed provider-neutral trusted-host live-execution security contract core
  model implementation.** Core now has separate validated requirements and
  payload-free observations, exact run/command/attempt/request/provider-selection
  commitments, bounded build-input and root facts, explicit
  not-started/started/may-have-started posture, process-tree and transient-write
  observations, and a pure non-authorizing assessment. Invalid nested serde,
  substituted bindings, policy drift, incomplete observation, missing probes,
  and incoherent terminality fail closed. No live process, discovery, provider,
  registration, persistence, schema, write, or release surface was added. See
  the [implementation report](docs/concepts/TRUSTED_HOST_LIVE_EXECUTION_SECURITY_CONTRACT_MODEL_REPORT.md).

- **Closed provider-neutral trusted-host live-execution security contract model
  plan review.** The focused review accepts the model-only direction with
  mandatory constraints: explicit attempt-start posture, exact provider
  selection binding without provider coupling, no fabricated runtime-image
  identity, domain-separated canonical fingerprints, hard collection/count
  bounds, and zero-event observations that are valid only with complete
  telemetry. The model remains non-authorizing and every live-process blocker
  remains open. See the [focused review](docs/concepts/TRUSTED_HOST_LIVE_EXECUTION_SECURITY_CONTRACT_MODEL_PLAN_REVIEW.md).

- **Closed provider-neutral trusted-host live-execution security contract model
  planning.** The model plan separates requirements, observations, and a pure
  assessment; reuses existing hosted policy, control, reference, observation,
  cleanup, attestation, and receipt vocabulary; and adds only the missing
  build-input, root-binding, process-tree, transient-write, and ambiguity
  facts. It explicitly grants no execution authority and keeps all runner,
  provider, discovery, composition, and registration work deferred. See the
  [model
  plan](docs/implementation-plans/trusted-host-live-execution-security-contract-model-plan.md).

- **Closed trusted-host Cargo clippy live-execution security plan review.** The
  focused review accepts the plan with mandatory implementation constraints
  and authorizes planning for a provider-neutral, non-authorizing core model
  only. It requires separate requirement and observation facts, explicit
  unavailable/degraded/uncertain states, exact request and attempt binding,
  failure-closed state combinations, bounded references, and redaction-safe
  serde and Debug. All real-process blockers remain open. See the [focused
  review](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_LIVE_EXECUTION_SECURITY_PLAN_REVIEW.md).

- **Closed trusted-host Cargo clippy live-execution security planning.** The
  plan rejects a standard host-process runner and defines the mandatory
  provider-neutral boundary for complete build-time input attestation, stable
  root objects, process-tree lifecycle, filesystem and zero-egress
  containment, transient-write posture, ambiguity handling, and independent
  effective-control evidence. OpenShell remains a candidate rather than a
  selected dependency. The next phase is focused maintainer/security review;
  no real process or execution authority is implemented. See the [security
  boundary
  plan](docs/implementation-plans/trusted-host-cargo-clippy-live-execution-security-plan.md).

- **Closed trusted-host Cargo clippy profile blocker-fix review.** Focused
  maintainer/security review accepts the crate-private injected-runner proof.
  Every root is revalidated as an unlinked directory at its stored canonical
  path before and after runner entry; role, overlap, inventory, executor-denial,
  and registration regressions are complete. Canonical-path identity is not
  inode pinning or operating-system containment, and all live-execution
  limitations remain blockers to a standard runner or smoke test. See the
  [focused review](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_PROFILE_BLOCKER_FIX_REVIEW.md).

- **Closed trusted-host Cargo clippy profile blocker fix.** The private handler
  now re-establishes current canonical identity for repository, toolchain,
  dependency-cache, build-output, and temporary roots before and after
  injected-runner entry. Focused tests cover every root substitution, both
  nested-overlap directions, empty and duplicate inventories, direct executor
  denial, and absence from default registration. The profile remains non-live
  and injected-runner-only. See the [blocker-fix
  report](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_PROFILE_BLOCKER_FIX_REPORT.md).

- **Closed trusted-host Cargo clippy profile implementation review with
  blockers.** The review confirms the exact closed command, offline sanitized
  environment, typed writable-root roles, protected input commitments,
  payload-free results, and absence of live/public execution authority. It
  found that current-identity validation does not re-canonicalize or reject
  root substitution after handler construction and that mandatory focused
  regressions are incomplete. One narrow blocker fix is required before any
  live-smoke planning. See the [focused
  review](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_PROFILE_REVIEW.md).

- **Closed injected-runner-only Cargo clippy profile implementation.** The
  exact profile is represented through public non-executing vocabulary and a
  crate-private authoritative handler with only an injected runner. It binds
  explicit source, toolchain, platform-tool, dependency, cache, build, and
  temporary inputs; synthesizes an offline eight-variable environment; and
  returns the existing payload-free result. The public generic resolver fails
  closed for this profile, and no standard process, live smoke, runtime
  composition, default registration, CLI/schema/SDK surface, provider access,
  or hosted behavior was added. See the [implementation
  report](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_PROFILE_REPORT.md).

- **Closed trusted-host Cargo clippy profile plan accepted with mandatory
  implementation constraints.** The focused review accepts only an
  injected-runner proof. Because the process-runner trait is public, the first
  slice must not expose a production clippy resolver or select the standard
  host runner. Build-time code and platform-tool identity can be modeled in
  injected tests, but incomplete enumeration, absent OS containment, uncertain
  process-group termination, transient restored writes, and missing live
  sandbox attestation remain blockers for real execution. See the [focused
  review](docs/concepts/TRUSTED_HOST_CARGO_CLIPPY_PROFILE_PLAN_REVIEW.md).

- **Closed trusted-host Cargo clippy profile planned.** The plan selects one
  exact command and a staged injected-runner-first implementation. It treats
  Cargo build/cache/temp writes, build-time code execution, immutable
  repository/toolchain/dependency identity, authority, offline posture,
  protected-state integrity, process termination, bounded results, reports,
  artifacts, and replay as explicit governed boundaries. It does not mistake
  fixed command identity for filesystem/network/process containment and does
  not authorize live execution before focused security review.

- **Dedicated draft-pull-request live sandbox proof accepted.** Focused
  maintainer/security review confirmed the exact sandbox target and refs, one
  persistent managed draft, least-privilege access posture, full-helper
  governance entry, independent lookup-before-create reconciliation,
  non-retry ambiguity handling, and privacy boundaries. The proof has no
  blocker. Access rotation, deterministic live ambiguity proof, and eventual
  cleanup remain separately governed follow-ups. No mutation broadening is
  authorized. See the [focused review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_LIVE_SANDBOX_PROOF_REVIEW.md).

- **Dedicated draft-pull-request live sandbox proof completed.** A new
  repository-scoped credential limited to `rcs2153/workflow-os-sandbox` with
  contents read and pull requests write was stored in a dedicated operating-
  system credential entry and supplied only to the ignored test process. The
  unchanged full-helper smoke passed against pinned `main` and
  `workflow-os-sandbox-proof-v1` SHAs, created exactly one managed draft pull
  request, and then independently reconciled it without a second create. The
  persistent draft is
  [`rcs2153/workflow-os-sandbox#1`](https://github.com/rcs2153/workflow-os-sandbox/pull/1).
  No merge, close, cleanup, default write, hidden credential discovery, or
  additional mutation family was added. See the [live proof
  report](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_LIVE_SANDBOX_PROOF_REPORT.md).

- **Executor capability-gated GitHub read-only composition accepted.** The
  focused maintainer/security review found no blocker in the crate-private
  SQLite-backed operation. Immutable operation selection, policy and approval
  ordering, current authority, durable source continuity, one-time claim and
  post-claim cursor enforcement, write-ahead events, at-most-once provider
  entry, telemetry, payload-free receipt posture, and privacy match the
  accepted plan. Crash ambiguity and process-level contention remain explicit
  non-blocking limits; no public adoption or second provider operation is
  authorized by this acceptance. See the [focused review](docs/concepts/EXECUTOR_CAPABILITY_GITHUB_READ_ONLY_COMPOSITION_REVIEW.md).

- **Executor capability-gated GitHub read-only composition implemented.** One
  crate-private SQLite-backed executor operation now derives the exact
  repository-metadata operation from immutable step and skill content,
  re-evaluates policy, resolves current scoped authority, reconciles durable
  source continuity, consumes a cursor-bound continuation claim, revalidates
  the cursor, writes invocation events before provider entry, invokes the
  injected adapter at most once, and returns bounded telemetry plus a trusted
  payload-free receipt. Concurrent exact consumers produce one provider call.
  No receipt evidence kind is fabricated. See the [implementation
  report](docs/concepts/EXECUTOR_CAPABILITY_GITHUB_READ_ONLY_COMPOSITION_REPORT.md).

- **Executor capability-gated GitHub read composition plan accepted with
  mandatory constraints.** Existing skill-invocation events may represent the
  first private read only when it is the exact current step attempt. Core must
  derive a private operation binding from immutable step and skill content,
  build policy posture internally, use a cursor-bound at-most-once claim and
  write-ahead invocation, preserve explicit ambiguous restart posture, and
  return receipt plus telemetry without fabricating a receipt evidence kind.
  See the [focused plan review](docs/concepts/EXECUTOR_CAPABILITY_GITHUB_READ_ONLY_COMPOSITION_PLAN_REVIEW.md).

- **Post-continuity queue reconciliation complete.** The next runtime slice is
  one private executor composition of the existing capability-gated GitHub
  repository-metadata read. The generic `SkillHandler` was not selected as the
  authority boundary because mapped string input cannot prove the complete
  run, bundle, step, cursor, harness, source, and capability context. No code or
  runtime behavior changed during selection. See the [queue reconciliation
  report](docs/concepts/EXECUTOR_CAPABILITY_GITHUB_READ_ONLY_QUEUE_RECONCILIATION_REPORT.md).

- **Core-owned durable capability-source continuity accepted.** The private
  local vertical slice derives first-versus-prior observation from managed
  SQLite state, binds source registration and exact repository-query
  commitments, advances generation and watermark atomically, and rejects
  rollback, substitution, missing generation, and conflicting concurrent
  observation before the injected GitHub client can run. The production-
  compiled operation input no longer accepts caller-authored continuity. The
  focused maintainer/security review accepts the boundary with non-blocking
  process-contention and SQLite-sidecar privacy-test follow-ups. No public or
  executor-facing adoption, second provider operation, provider mutation,
  workflow configuration, CLI behavior, hosted identity, reusable authority,
  or automatic capability grant is authorized. See the [queue selection
  report](docs/concepts/CAPABILITY_SOURCE_CONTINUITY_QUEUE_SELECTION_REPORT.md),
  [plan](docs/implementation-plans/capability-source-continuity-plan.md),
  [plan review](docs/concepts/CAPABILITY_SOURCE_CONTINUITY_PLAN_REVIEW.md),
  [implementation report](docs/concepts/CAPABILITY_SOURCE_CONTINUITY_REPORT.md),
  and [focused review](docs/concepts/CAPABILITY_SOURCE_CONTINUITY_REVIEW.md).

- **Scoped capability authority composed into one opt-in GitHub read-only
   adapter path.** Deliver one Core-owned, injected, no-write vertical slice
   that freshly reads the complete current-authority fact set, resolves the
   exact repository-read capability for the workflow/run/step/actor/resource
   binding, invokes the existing `GitHubReadOnlyAdapter` only when authorized,
   and issues a local unsigned evidence-only authority receipt only after a
   successful read outcome. Missing, stale, revoked, ambiguous, insufficient,
   or prerequisite-bearing authority must fail before the adapter client call;
   a serialized projection or receipt must never authorize later use. Begin
   with the focused integration contract and security review inside the same
   governed vertical-slice milestone, then implement only the accepted
   boundary. Use injected fixture clients for required tests; no live GitHub
   access is required. Do not add provider writes, ambient tool exposure,
   workflow schema or runtime configuration, CLI behavior, hosted identity,
   nested harness execution, automatic approvals, or another capability
   family. The selection and acceptance boundary are recorded in the [Scoped
   Capability Read-Only Integration Queue Selection
   Report](docs/concepts/SCOPED_CAPABILITY_READ_ONLY_INTEGRATION_QUEUE_SELECTION_REPORT.md).
   The exact repository-metadata operation, authoritative source-query
   boundary, deterministic failure ordering, and additive receipt-compatibility
   posture are now defined in the [Scoped Capability GitHub Read-Only
   Integration
   Plan](docs/implementation-plans/scoped-capability-github-read-only-integration-plan.md).
   Focused maintainer and security review found five planning blockers in the
   [Scoped Capability GitHub Read-Only Integration Plan
   Review](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_PLAN_REVIEW.md):
   truthful policy-precheck provenance, canonical repository identity, a
   dedicated non-context query/fact set, a separate capability-use receipt,
   and explicit read-success/receipt-failure posture. Those bounded plan fixes
   are incorporated and accepted in the [Scoped Capability GitHub Read-Only
   Integration Plan Blocker Fix
   Review](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_PLAN_BLOCKER_FIX_REVIEW.md).
   The complete crate-private, no-write repository-metadata vertical slice is
   now implemented and recorded in the [Scoped Capability GitHub Read-Only
   Integration
   Report](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_REPORT.md).
   It composes fresh source-backed authority, exact step projection, the
   existing injected adapter, explicit failure postures, and a separate
   payload-free capability-use receipt. Existing direct adapter APIs remain
   unchanged and are not automatically capability-gated. The focused
   implementation review is recorded in the [Scoped Capability GitHub
   Read-Only Integration
   Review](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_REVIEW.md).
   It accepted the call, policy, scope, failure, receipt, and privacy
   boundaries but found that the operation builds an ad hoc selected-record
   hash instead of a validated exact-query source snapshot and cannot detect
   rollback without a prior trusted generation or watermark. The bounded
   source-snapshot and rollback fix is now implemented and recorded in the
   [Scoped Capability GitHub Read-Only Integration Blocker Fix
   Report](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_BLOCKER_FIX_REPORT.md).
   Its focused review is accepted with no remaining blocker for the private,
   opt-in, read-only slice in the [Scoped Capability GitHub Read-Only
   Integration Blocker Fix
   Review](docs/concepts/SCOPED_CAPABILITY_GITHUB_READ_ONLY_INTEGRATION_BLOCKER_FIX_REVIEW.md).
   Any future executor-facing or public adoption must make continuity
   Core-owned and durable rather than caller-selectable. The repository-
   metadata vertical slice is otherwise closed. Do not add another operation
   or provider mutation by implication; reconcile the Active Delivery Queue
   before selecting more capability work.

The first-use CLI and integration-check item added during the prior queue
reconciliation was stale: both defects were already fixed and accepted in PR
#344. Current-main verification under Node 20 and Node 24 is recorded in the
[First-Use CLI And Integration Check Verification
Report](docs/concepts/FIRST_USE_CLI_INTEGRATION_CHECK_VERIFICATION_REPORT.md).
The capability integration item above is closed. Its accepted source-
continuity limitation is now the selected executable phase through governed
queue maintenance rather than by reviving historical `next phase` language
from the lane evidence below.

#### Earlier Completed Queue Evidence

- **First-use CLI and integration-check hardening verified complete.** PR #344
  removed duplicate missing-manifest rendering and added bounded, actionable
  child-process error handling. Current main retains the exact diagnostic-count
  regression, the integration-helper failure/overflow regressions, and a
  successful complete integration check under Node 20.19.5 and Node 24.18.0.
  The queue item was closed without unnecessary implementation changes; see the
  [verification report](docs/concepts/FIRST_USE_CLI_INTEGRATION_CHECK_VERIFICATION_REPORT.md).

- **Trusted-host Cargo format workflow composition accepted.** The prior queue
   entry incorrectly pointed to a required-context review already accepted and
   merged in PR #374. The bounded two-step no-write trusted-host workflow is
   implemented and accepted after focused review fixed outcome-domain and
   causal-history validation blockers in
   [Trusted-Host Two-Step No-Write Workflow Review](docs/concepts/TRUSTED_HOST_TWO_STEP_NO_WRITE_WORKFLOW_REVIEW.md).
   The focused maintainer/security review of the
   [Trusted-Host Cargo Format Check Profile Plan](docs/implementation-plans/trusted-host-cargo-fmt-profile-plan.md)
   is accepted after correcting toolchain-identity, ambient-configuration,
   source-integrity, and toolchain-side-effect blockers in
   [Trusted-Host Cargo Format Check Profile Plan Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_PROFILE_PLAN_REVIEW.md).
   The exact one-step implementation is complete. It adds the closed profile,
   complete Cargo/cargo-fmt/rustfmt executable-chain binding, protected
   repository final-state commitments, terminal report/artifact composition,
   and exact replay without rerunning the formatter. Deterministic mutation
   tests and an opt-in smoke against the real bundled stable formatter chain
   pass. Focused implementation/security review found three blockers: the
   complete bounded toolchain input inventory is not committed before and
   after execution, the Core-owned protected-tree exclusion policy is not part
   of the resolved execution identity, and the mandatory Cargo-specific
   failure, timeout, toolchain-mutation, root-boundary, and privacy regression
   matrix is incomplete. The narrow blocker fix now commits an exact
   Core-owned toolchain input inventory and protected-tree exclusion policy,
   rejects repository/toolchain overlap in either direction, and completes the
   required Core and foreground failure/privacy regressions. Focused review
   accepts the blocker fix with no remaining blocker. The profile may now move
   to a separately scoped composition plan; it is not automatically part of
   the accepted two-step workflow. See
   [Trusted-Host Cargo Format Check Profile Implementation Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_PROFILE_IMPLEMENTATION_REVIEW.md).
   The fix record is in
   [Trusted-Host Cargo Format Check Profile Blocker Fix Report](docs/concepts/TRUSTED_HOST_CARGO_FMT_PROFILE_BLOCKER_FIX_REPORT.md).
   The acceptance record is in
   [Trusted-Host Cargo Format Check Profile Blocker Fix Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_PROFILE_BLOCKER_FIX_REVIEW.md).
   The accepted profile uses the already modeled `cargo fmt --all --check`
   command with complete formatter-chain identity and persistent-mutation
   detection without claiming sandbox prevention. The
   [Trusted-Host Cargo Format Workflow Composition Plan](docs/implementation-plans/trusted-host-cargo-fmt-workflow-composition-plan.md)
   now defines one additive exact three-step workflow that preserves the
   accepted project-validation and docs-check prefix, appends Cargo format,
   retains the existing two-step v3 path unchanged, and uses a distinct v4
   report/artifact commitment. Focused plan review accepts the plan after
   correcting two blockers: every attempted step must bind its durable
   trusted-host dispatch executor commitment, and pre-result integrity failure
   must be reported from the exact failed-invocation history without a
   fabricated local-check result or unpersisted cause. The implementation is
   complete. It adds the exact closed three-profile registry, immutable
   three-contract bundle, Core-derived three-step progression, bounded
   three-operation host loop, causal-history validation, restart-safe exact
   replay, and a distinct create-only v4 terminal report artifact. The report
   verifies each durable dispatch commitment against immutable step input;
   pre-result identity failure records no fake local-check result and discloses
   later checks as not attempted. Full workspace validation and the opt-in real
   bundled-toolchain Cargo format smoke pass. Focused implementation/security
   review found blockers: resumed admission did not validate complete
   attempted-step dispatch history, failed terminal history is under-
   constrained, pre-result failed invocation identity is not linked to the
   authorized attempt, and required corruption/security regressions are
   missing. The narrow blocker fix is implemented. It validates exactly one
   causally and cryptographically matching dispatch for every attempted step,
   constrains failed terminal history to accepted-result or exact pre-result
   truth, binds pre-result failure to the deterministic invocation request,
   cites schedule events in v4 reports, and adds direct corruption,
   substitution, artifact-conflict, and privacy regressions. Focused
   maintainer/security re-review found one remaining correctness blocker and
   two proof gaps: pre-result failure is incorrectly limited to the final
   workflow step rather than the last scheduled step, and direct duplicate-
   dispatch and composed-timeout regressions are still missing. The additional
   narrow blocker fix is implemented: history validation now uses the durable
   scheduled prefix, early pre-result failures remain reportable without fake
   result truth, duplicate dispatch commitments fail closed, and composed
   Cargo timeout produces a bounded v4 artifact. Final focused re-review
   accepts the fix with no remaining blocker, closing this exact composition
   lane. Clippy, tests, arbitrary commands, providers,
   external writes, public surfaces, hosted expansion, and topology broadening
   remain out of scope. See
   [Trusted-Host Cargo Format Workflow Composition Implementation Report](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_IMPLEMENTATION_REPORT.md)
   and
   [Trusted-Host Cargo Format Workflow Composition Implementation Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_IMPLEMENTATION_REVIEW.md),
   plus the
   [Trusted-Host Cargo Format Workflow Composition Blocker Fix Report](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_BLOCKER_FIX_REPORT.md)
   and
   [Trusted-Host Cargo Format Workflow Composition Blocker Fix Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_BLOCKER_FIX_REVIEW.md).
   The final narrow fix record is in
   [Trusted-Host Cargo Format Workflow Composition Final Blocker Fix Report](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_FINAL_BLOCKER_FIX_REPORT.md).
   The final acceptance record is in
   [Trusted-Host Cargo Format Workflow Composition Final Blocker Fix Review](docs/concepts/TRUSTED_HOST_CARGO_FMT_WORKFLOW_COMPOSITION_FINAL_BLOCKER_FIX_REVIEW.md).

   Historical accepted evidence:

   **Bounded two-step no-write trusted-host workflow.**
   The private trusted-host terminal WorkReport artifact blocker fix is
   accepted and merged. The same closed runtime now advances from independent
   one-step profiles to one exact sequential workflow:
   `workflow-os` project validation followed by docs check, then one terminal
   report and private artifact. The [Trusted-Host Two-Step No-Write Workflow
   Plan](docs/implementation-plans/trusted-host-two-step-no-write-workflow-plan.md)
   requires Core-owned runnable-step and profile selection, atomic first-step
   result/invocation/next-step progression, restart-safe exact replay, and one
   honest terminal report over the complete durable history. Focused
   maintainer/security review accepts the plan after a private v3 report-
   commitment correction in [Trusted-Host Two-Step No-Write Workflow Plan
   Review](docs/concepts/TRUSTED_HOST_TWO_STEP_NO_WRITE_WORKFLOW_PLAN_REVIEW.md).
   The implementation adds Core-owned runnable-step/profile selection, atomic
   first-step result/invocation/next-step progression, restart-safe exact
   replay, and one private v3 terminal report/artifact over complete durable
   history. Focused maintainer/security review found and fixed an
   outcome-domain blocker and a causal-history validation blocker before
   accepting the phase. Do not add a third profile, arbitrary commands,
   providers, external writes, public CLI output, schemas, examples, hosted
   expansion, parallelism, or nested harnesses.

   The completed private artifact history is preserved below. The private
   artifact path composes the accepted v2 report, existing no-provider gates,
   and SQLite store, reconciles only exact duplicates, and returns nonzero host
   posture for generation or persistence failure without rewriting workflow
   terminal truth.

   Historical accepted evidence:

   **Private trusted-host terminal WorkReport artifact path.**
   The second closed no-write profile is implemented and focused-review
   accepted. The next executable composition slice is now implemented from the
   [Trusted-Host Terminal WorkReport Composition
   Plan](docs/implementation-plans/trusted-host-terminal-work-report-composition-plan.md).
   Core preserves the actual same-call local-check result in one payload-free
   event committed atomically with invocation and run terminalization,
   rehydrates the exact run and immutable bundle, and only then constructs a
   validated report with deterministic private identity. Report failure does
   not rewrite workflow pass/fail semantics, and exact replay neither reruns
   the process nor appends events. The implementation report is recorded in
   [Trusted-Host Terminal WorkReport Composition Report](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_COMPOSITION_REPORT.md).
   Focused maintainer/security review found one blocker: composition validated
   identities but did not enforce result-status compatibility with the
   invocation/run terminal kinds or the strict result-to-invocation-to-run
   event order promised by the plan. The narrow fix is implemented with
   fail-closed status and ordering checks plus mismatch tests, as documented in
   [Trusted-Host Terminal WorkReport Composition Blocker Fix Report](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_COMPOSITION_BLOCKER_FIX_REPORT.md).
   Focused blocker-fix review now accepts the integrity correction in
   [Trusted-Host Terminal WorkReport Composition Blocker Fix
   Review](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_COMPOSITION_BLOCKER_FIX_REVIEW.md).
   Planning is complete in the [Trusted-Host Terminal WorkReport Artifact
   Plan](docs/implementation-plans/trusted-host-terminal-work-report-artifact-plan.md).
   The plan reuses existing artifact models, gates, and SQLite storage; requires
   a storage-neutral v2 private report before persistence; preserves terminal
   truth across artifact failure; reconciles only exact duplicate artifacts;
   and promotes full corrupt-history entry-point fixtures from follow-up to
   implementation prerequisite. Focused maintainer/security review accepts the
   plan in [Trusted-Host Terminal WorkReport Artifact Plan
   Review](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_ARTIFACT_PLAN_REVIEW.md).
   The private artifact path is now implemented. Core composes the accepted v2
   report, constructs a validated artifact, invokes the existing no-provider
   integrity gate, writes through the existing SQLite store, and reconciles
   only fully equal duplicates. The unpublished host emits fixed persistence
   posture without report contents or identifiers. Focused entry-point tests
   prove passing and failed terminal artifacts, process-free exact replay,
   recovery after terminal commit with no artifact, event-history immutability,
   and fail-closed rejection of contradictory result, invocation, run,
   cancellation, and event-order histories before any replacement artifact is
   written. The implementation is documented in [Trusted-Host Terminal
   WorkReport Artifact Implementation Report](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_ARTIFACT_IMPLEMENTATION_REPORT.md).
   Focused maintainer/security review found one blocker in [Trusted-Host
   Terminal WorkReport Artifact Implementation Review](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_ARTIFACT_IMPLEMENTATION_REVIEW.md):
   generation and persistence failure postures were rendered as fixed failure
   text but still returned through the host success path, and the corruption
   fixtures permitted that zero-exit behavior. The narrow blocker fix is now
   implemented in [Trusted-Host Terminal WorkReport Artifact Blocker Fix
   Report](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_ARTIFACT_BLOCKER_FIX_REPORT.md).
   Both artifact failure postures now return bounded non-success host results;
   corrupt-history fixtures require non-success; and focused real-SQLite tests
   prove valid conflicting and unreadable duplicates fail closed without
   overwrite, repair, event mutation, or identifier disclosure. Perform one
   focused maintainer/security review of this correction before accepting the
   private artifact path. That review now accepts the correction in
   [Trusted-Host Terminal WorkReport Artifact Blocker Fix
   Review](docs/concepts/TRUSTED_HOST_TERMINAL_WORK_REPORT_ARTIFACT_BLOCKER_FIX_REVIEW.md):
   both failure postures exit nonzero, durable terminal truth remains
   unchanged, conflicting and unreadable duplicates remain untouched, and all
   focused and workspace validation passes.
   That completed phase added no released CLI output, another profile,
   arbitrary command, scheduler, nested harness, automatic approval, provider,
   external write, schema, example, or hosted expansion.

Queue maintenance rule: every merged roadmap phase must update this list and
the status date in the same PR. Completed work moves into the lane evidence or
milestone table; dependency-blocked work stays explicit and does not masquerade
as the next executable phase.

### Current Lane Evidence

This section records the active architectural lanes and their accepted proof
history. It is reference material, not a second delivery queue.

1. **P0 authoritative agent continuation context and rehydration.** External
   dogfood testing found that long-running model sessions, context compaction,
   and parallel subagents can continue from a stale conversational summary
   instead of re-reading current Workflow OS state. Model context is working
   memory, not governance authority. Before additional provider mutation proof,
   nested harness execution, or broader autonomous dogfooding, Workflow OS must
   make current kernel state the mandatory source of every material next
   action. The accepted direction is a payload-free governed continuation brief
   for agent orientation plus a private, non-reusable, same-call Core boundary
   that freshly rehydrates the run, immutable bundle, event cursor, approval
   proof, proportional-governance assessment, current authority, required
   context, checks, evidence, and SideEffect posture before one exact operation
   can proceed. Subagent launch and result acceptance must use typed handoffs;
   natural-language summaries alone cannot establish governed continuation.
   Correctness must not depend on a provider exposing a compaction event.

   **Open P0 comprehensive context rehydration gap.** A live
   delegated-maintainer session demonstrated that post-compaction agent context
   can elevate a stale conversational fragment over richer current local
   evidence. Conversation replay is one symptom, not the architecture. Workflow
   OS must reconstruct the maximum relevant, authorized, provenance-preserving
   context available from validated declarations, immutable run inputs,
   append-only events, authority and approval records, required context,
   evidence, checks, SideEffects, WorkReports, Git/worktree observations,
   allowlisted operating documents, and current external-resource observations.
   It must resolve which source is authoritative for each fact domain before a
   material continuation is presented.

   The P0 introduces three non-authorizing products. A complete bounded
   `ContinuationContextInventory` accounts for every eligible source with its
   authority domain, provenance, scope, revision, freshness, integrity,
   sensitivity, access, conflict, and selection or omission posture. A
   purpose-bound `ContinuationContextBundle` materializes only the context
   required and permitted for the current workflow, phase, actor, handoff, and
   proposed action. A derived `ContinuationUnderstandingProjection` reconstructs
   the bounded meaning of the work: accepted intent, decisions and rationale
   references, progress, remaining obligations, blockers, uncertainty,
   validation/reporting commitments, and lawful next options. Every material
   understanding claim cites inventory provenance and remains authoritative,
   supported, advisory, conflicting, unknown, or withheld rather than being
   completed by model inference. Maximum context means maximum relevant and
   authorized context with explicit omissions, not maximum raw bytes or indiscriminate
   repository, transcript, tool-output, or provider-payload loading.
   Inventory completeness is kernel-internal; any agent-, operator-, CLI-,
   report-, or child-visible inventory is a separately capability-filtered and
   redacted projection that must not reveal protected source existence or
   repository topology.

   Source precedence is domain-specific. Current YAML governs declarations for
   future validation and run creation; the canonical immutable run bundle
   governs inputs for an active run. The event ledger and authoritative stores
   govern dynamic run posture. Policy, approval, capability, evidence, checks,
   SideEffects, WorkReports, Git observations, operating documents, provider
   observations, user requests, and agent summaries retain their existing
   bounded authority and must not be collapsed into one latest-text rule.
   Conflicts, stale facts, unavailable required sources, access denial, and
   unsupported collectors remain typed, inspectable posture rather than being
   silently resolved by the agent.

   Full semantic continuity also requires typed durable capture of the accepted
   effect of attributable user or delegated-maintainer direction before
   conversation can disappear. These accepted-intent records preserve objective,
   amendment, priority, pause, stop, or resume meaning without copying raw
   transcripts, hidden reasoning, or granting execution authority. Generated
   agent summaries remain advisory inputs that may contribute only supported or
   explicitly advisory claims.

   Inventory completeness must be proven against a purpose-bound source-coverage
   contract. Required, optional, unsupported, denied, failed, empty, and omitted
   collector classes must be explicit; a host cannot claim completeness merely
   because it registered only the collectors it implemented.

   This work must compose existing immutable-run, governed-context,
   required-context, current-authority, typed-handoff, proportional-governance,
   evidence, report, and continuation primitives. It must not create a second
   state database, event ledger, permission model, policy engine, or reusable
   authority token. The serialized inventory and bundle orient agents and
   operators; material execution still requires fresh same-call Core resolution
   and one exact existing consumer boundary.

   Sequence a focused architecture/security reconciliation, a pure model-only
   inventory and selection layer, in-memory conformance tests, explicit local
   collectors, existing governed-context and required-context composition, one
   read-only preview, one existing same-call consumer integration, and an
   induced total-conversation-loss dogfood proof. A replacement agent with no
   transcript must reach the same kernel disposition and reconstruct the same
   bounded objective, accepted decisions, progress, remaining obligations,
   blockers, uncertainty, validation/reporting commitments, and lawful next
   action as an agent with full conversational memory from the same authoritative
   sources. It must not repeat completed work, revive superseded direction, or
   silently infer missing understanding. Payload-free
   directive receipts, replay handling, and durable stop/pause suspension remain
   a subordinate host-hardening slice after the context boundary is accepted.

   When a trusted host exposes a compaction, context-replacement, executor-
   replacement, or session-resume signal, Workflow OS must immediately
   invalidate the prior orientation and rebuild the inventory, source-coverage
   result, bundle, and understanding projection before material continuation.
   The replacement executor must acknowledge delivery of the exact projection
   commitment; that receipt proves delivery, not comprehension or authority.
   Host signaling is not the correctness dependency: unconditional rehydration
   at every material boundary remains mandatory for silent or unsupported host
   compaction.

   After the pure canonical inventory, source-coverage, bundle, and understanding
   models are accepted, evaluate Salsa only as a possible internal incremental
   derivation engine. Canonical outputs must first be defined by a straightforward
   deterministic implementation. A later bounded prototype may prove equivalent
   outputs, precise invalidation, irrelevant-input stability, and empty-cache
   reconstruction. Salsa is not selected or authorized here; any Salsa database
   must remain a discardable cache and can never own durable state, authority,
   policy, approvals, evidence, SideEffects, audit posture, or execution. No
   dependency or Rust toolchain change is authorized without a separate
   evidence-backed architecture decision.

   This P0 preempts claims of compaction-safe delegated continuation,
   cross-agent continuation, nested harness execution, and broader autonomous
   provider mutation that depend on reliable rehydration. It does not invalidate
   accepted kernel work or block bounded read-only, validation, release-
   admission, and maintenance phases that do not make those autonomy claims.
   Full design and acceptance criteria are incorporated into the existing
   [Authoritative Agent Continuation Context And Rehydration
   Plan](docs/implementation-plans/authoritative-agent-continuation-context-rehydration-plan.md),
   not a parallel context or authorization system.

   Read-only low-risk refresh may remain quiet, while stale, ambiguous,
   approval-sensitive, or mutation-capable paths fail closed. Planning is
   documented in [Authoritative Agent Continuation Context And Rehydration
   Plan](docs/implementation-plans/authoritative-agent-continuation-context-rehydration-plan.md).
   Focused maintainer/security review is accepted in [Authoritative Agent
   Continuation Context And Rehydration Plan
   Review](docs/concepts/AUTHORITATIVE_AGENT_CONTINUATION_CONTEXT_REHYDRATION_PLAN_REVIEW.md).
   The first comprehensive-context implementation increment is now complete as
   a Core-private, model-only decision layer. It defines closed source classes,
   source-specific authority domains, purpose-bound collector coverage,
   accepted-intent records, private inventory entries, bounded bundles,
   provenance-backed understanding claims, explicit gaps, deterministic
   commitments, sensitivity ceilings, and a non-authorizing readiness posture.
   Required sources are admitted before optional context so budget pressure
   cannot silently displace required understanding. Equal-authority conflicts,
   unavailable required collectors, stale or unauthorized required sources,
   missing required claims, sensitivity denial, integrity failure, and required
   budget exhaustion block. Optional budget omission remains disclosed without
   blocking. The complete inventory and semantic values are not exported from
   the crate; a separately reviewed redacted projection is still required before
   any CLI, schema, report, hook, or child-harness exposure. See the [model
   report](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_MODEL_REPORT.md).
   Focused maintainer/security review is accepted after fixing exact
   source-class/authority-domain binding, complete closed-class collector
   accounting, purpose-bound coverage, active-run immutable-objective
   precedence, run/workflow scope shape, and transitive bundle/understanding
   commitments. See the [model
   review](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_MODEL_REVIEW.md).
   Purpose-specific trusted collector-expectation profile planning is now
   documented in [Continuation Context Coverage Profile
   Plan](docs/implementation-plans/continuation-context-coverage-profile-plan.md).
   Focused maintainer/security review accepts the trusted pre-run and run-bound
   matrices for one private model increment, with an explicit downstream
   blocker: collector expectation ownership closes only one caller-downgrade
   path. Core must also own the required semantic-claim profile and source
   necessity posture before an operational consumer may claim authoritative
   post-compaction understanding. See the [coverage-profile plan
   review](docs/concepts/CONTINUATION_CONTEXT_COVERAGE_PROFILE_PLAN_REVIEW.md).
   The private expectation-profile implementation is complete. Core now
   derives one closed profile identity from continuation purpose and validated
   pre-run or run-bound scope, owns every source-class expectation, rejects
   caller substitutions before outcome evaluation, and binds the profile,
   scope posture, expectations, and outcomes into the coverage commitment. It
   also rejects outcome labels that contradict Core-owned expectation posture.
   Thirty-one focused continuation-context tests pass. See the [coverage
   profile implementation
   report](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_COVERAGE_PROFILE_REPORT.md).
   Focused implementation/security review accepts the increment after one
   fix-forward correction rejected outcome labels that contradicted the
   Core-owned expectation matrix. See the [coverage profile implementation
   review](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_COVERAGE_PROFILE_REVIEW.md).
   Caller-carried required claims and per-source necessity remain an explicit
   blocker to any operational authoritative-understanding claim. The
   [Core-owned semantic-obligation profile
   plan](docs/implementation-plans/continuation-context-semantic-obligation-profile-plan.md)
   is now accepted after focused architecture/security review in the
   [semantic-obligation profile plan
   review](docs/concepts/CONTINUATION_CONTEXT_SEMANTIC_OBLIGATION_PROFILE_PLAN_REVIEW.md).
   The plan separates collector coverage from semantic completeness, replaces
   caller-selected required claims and source necessity with twelve private
   purpose/scope profiles, distinguishes required values from typed required
   accounting, and adds Core-owned singleton versus set-valued resolution so
   legitimate multi-item work is not misclassified as conflict. The private
   model-only implementation is now complete. Core derives all 23 claim
   obligations and all 18 source obligations from purpose and validated scope,
   commits the permitted authority domains and highest-authority resolution
   rule, accepts only typed authoritative empty accounting, preserves
   deterministic set-valued claims with per-value provenance, and blocks
   missing, withheld, conflicting, advisory-only, or incompletely accounted
   required understanding. Caller-controlled `required_claims` and
   `required_for_purpose` fields are removed. Forty focused tests pass.
   See the [semantic-obligation profile implementation
   report](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_SEMANTIC_OBLIGATION_PROFILE_REPORT.md).
   Focused implementation/security review accepts the increment after one
   fix-forward correction ensured complete authoritative empty accounting
   takes precedence over advisory-only prose without allowing advisory context
   to satisfy required values or missing accounting. See the [semantic-
   obligation profile implementation
   review](docs/concepts/AUTHORITATIVE_CONTINUATION_CONTEXT_SEMANTIC_OBLIGATION_PROFILE_REVIEW.md).
   Trusted local collector planning is now complete in the [Continuation
   Context Trusted Local Collectors
   Plan](docs/implementation-plans/continuation-context-trusted-local-collectors-plan.md).
   The plan keeps collector registration, source-class and authority-domain
   mapping, coverage and semantic obligations, stable-anchor verification, and
   canonical composition inside Core. Collectors return bounded typed
   observations and cannot decide readiness or authority. It sequences a
   private collector model, store-backed collectors, bounded local observers,
   the separately reviewed accepted-intent boundary, and aggregate composition.
   Planning itself authorized no collector implementation. See the [planning
   report](docs/concepts/CONTINUATION_CONTEXT_TRUSTED_LOCAL_COLLECTORS_PLAN_REPORT.md).
   Focused architecture/security review now accepts the plan after two
   corrections. Every independently mutable authoritative collector requires a
   source-specific revision fence or exact snapshot proof; the run cursor alone
   is insufficient. Collection is strictly non-consuming, so required context,
   capabilities, approval authority, and idempotency state remain untouched
   until a later fresh same-call material boundary. See the [plan
   review](docs/concepts/CONTINUATION_CONTEXT_TRUSTED_LOCAL_COLLECTORS_PLAN_REVIEW.md).
   The private Phase A collector model and reference conformance layer are now
   implemented. Core owns a closed 18-kind collector registry, exact
   source-class and authority-domain mapping, purpose/scope/actor-bound requests,
   complete source-revision anchors, nine distinct result postures, redacted
   observation forms, and deterministic conversion into the accepted pure
   decision input. Collector kind, request, source revision, and aggregate
   anchor substitution fail closed. Accepted-intent collection remains
   unsupported. Focused review found and fixed one negative-knowledge boundary:
   an `Empty` collector result must now carry the exact complete Core-owned typed
   accounting set for its purpose, scope posture, and source class. Fifteen
   focused tests pass. See the [Phase A implementation
   report](docs/concepts/CONTINUATION_CONTEXT_TRUSTED_COLLECTOR_MODEL_REPORT.md).
   The private Phase B store-backed collector layer is now implemented over
   existing stable local read interfaces. Nine source classes produce bounded
   revision-fenced observations; capability, required-context, and evidence
   remain typed `Unsupported` rather than overstating incomplete store
   contracts. Collection is non-consuming, drift rejects the full observation
   set, and no runtime consumer or public surface is added. See the [Phase B
   implementation
   report](docs/concepts/CONTINUATION_CONTEXT_STORE_BACKED_COLLECTORS_REPORT.md).
   Focused maintainer/security review accepts Phase B after adding direct
   durable-snapshot drift and backend-restart stability proofs. See the [Phase
   B review](docs/concepts/CONTINUATION_CONTEXT_STORE_BACKED_COLLECTORS_REVIEW.md).
   Bounded local observers and the first accepted-intent capture contract are
   now implemented and focused-review accepted. Aggregate non-consuming
   composition is next.
   Focused implementation/security review is accepted after the typed-empty
   accounting fix; see the [Phase A review](docs/concepts/CONTINUATION_CONTEXT_TRUSTED_COLLECTOR_MODEL_REVIEW.md).
   Aggregate composition and runtime consumers remain later.
   Production collector registration, production accepted-intent persistence,
   host directive ingestion, CLI preview, runtime integration, compaction
   adapters, delivery receipts, Salsa, and replacement-executor proof remain
   unimplemented.

   **Compact recovery checkpoint product requirement and evaluation boundary.**
   Two controlled evaluations report that supplying the same summary plus a
   compact current kernel checkpoint preserved the recovery decision while
   reducing evidence reconstruction. The first, at revision `000a31a` (the
   direct parent of current accepted WorkReport integrity work), reduced gross
   model input/output tokens from 108,770 to 72,407 across four matched cases
   and eliminated two evidence lookups: 36,363 tokens, or 33.43%. A follow-up
   under actual Codex compaction reported 167,470 versus 83,857 gross tokens
   across three paired scenarios while both arms made all nine decisions
   correctly: 83,613 tokens, or 49.93%. This is promising small-scale evidence
   for a narrower product claim: a compact authoritative current-state
   checkpoint can eliminate a much larger evidence-reconstruction turn when
   conversational memory is stale. It is not yet evidence that Workflow OS
   reduces production token cost by a fixed percentage. The evidence remains
   limited in model, task, and host coverage and concerns gross rather than
   billed tokens. The repository does not yet contain either complete raw
   evaluation package or independently auditable selection and exclusion
   records.

   Compact checkpoint generation is therefore a named P0 product requirement,
   but public efficiency claims remain blocked pending a versioned evaluation
   artifact and broader experiment. The required evaluation must preserve
   prompts, fixtures, exact model and settings, every raw outcome, token
   accounting, pair-selection and exclusion rules, and rerun instructions. It
   must compare summary-only, summary plus on-demand evidence lookup, and
   automatically injected checkpoint conditions across real long-running coding
   tasks and actual compaction events. Pre-registered cut points include before
   approval, after approval, after a SideEffect, and after terminal commit.
   Measures include recovery correctness, duplicate SideEffects, false
   authority, stale-intent use, recovery turns, gross and billed tokens,
   latency, and end-to-end completion. See the [Compact Recovery Checkpoint
   Evaluation Plan](docs/implementation-plans/compact-recovery-checkpoint-evaluation-plan.md).
   This evidence requirement does not reorder the Active Delivery Queue above,
   authorize runtime integration, or select Salsa. WorkReport body-commitment
   replay enforcement was absorbed by accepted continuity Gate 2; durable
   validator-assurance projection and narrow minimum-assurance enforcement are
   the next runtime slices under the active reconciliation plan.
   The review added a durable cursor-bound single-consumption requirement and
   narrowed the first allowed operation to one local
   `invoke_current_step_skill` `BeforeSkillInvocation` consumer. That opt-in
   immutable-run slice is now implemented and focused-review accepted: Core
   rehydrates the exact run, projects a non-authoritative brief, claims the
   exact bundle/cursor/step/action/governance binding through the durable
   idempotency store, rereads the cursor, and only then enters the existing
   hook-plus-skill call. Concurrent consumers produce one first writer;
   duplicate, stale, terminal, and unbundled posture fail before handler
   invocation. The follow-on read-only Core and CLI preview is now implemented
   and focused-review accepted as `workflow-os next-action <run-id>` with JSON
   support. It reconstructs one exact bounded brief from the durable run and
   immutable bundle without claiming idempotency, consuming authority,
   appending events, invoking handlers, or changing state. It fails closed when
   required hook or SideEffect context cannot be reconstructed. Typed
   child-handoff runtime behavior remains deferred. Steps requiring independent
   current-authority or required-context sources remain blocked from public or
   operational use until those sources are configured into a later trusted
   continuation boundary. The crate-private source-backed composition is now
   implemented. Its final focused blocker fix now adds direct executor-level
   negative-path, ordering, fresh-reassessment, duplicate-claim,
   post-claim-stale-cursor, and exact binding-substitution coverage. The
   security boundary is now accepted after final focused maintainer/security
   review. It is specified in [Authoritative
   Continuation Registered Current-Authority Consumer
   Plan](docs/implementation-plans/authoritative-continuation-registered-current-authority-consumer-plan.md).
   It binds fresh registered-source assessment and required-context
   consumption into the existing cursor-bound claim before one local skill
   consumer. The real approval-resume path preserves the original execution
   actor and immutable bundle. The blocker tests prove blocked and stale
   sources create no claim or handler call, every exact binding substitution
   fails closed, duplicate and post-claim stale-cursor outcomes block the
   handler after fresh authority resolution, the durable claim precedes
   handler entry, event ordering is preserved, and later use freshly
   reassesses the registered source. It does not
   create public or operational source configuration;
   provider mutation and nested harness broadening remain blocked after the
   internal proof until that trusted configuration boundary is separately
   planned and accepted.
   This P0 interrupts further roadmap broadening; it does not authorize model
   memory, reusable context leases, agent self-approval, nested agents,
   provider writes, or hosted execution. See the [implementation
   report](docs/concepts/AUTHORITATIVE_AGENT_CONTINUATION_VERTICAL_SLICE_REPORT.md)
   and [focused security
   review](docs/concepts/AUTHORITATIVE_AGENT_CONTINUATION_VERTICAL_SLICE_REVIEW.md),
   plus the [preview report](docs/concepts/AUTHORITATIVE_AGENT_CONTINUATION_PREVIEW_REPORT.md)
   and [preview review](docs/concepts/AUTHORITATIVE_AGENT_CONTINUATION_PREVIEW_REVIEW.md).
   The remaining false-stall boundary is now specified in the P0
   [Authorized Execution Continuity
   Plan](docs/implementation-plans/authorized-execution-continuity-plan.md).
   Authorized external work must survive agent turn endings as an explicit
   execution window and executor-yield posture. Genuine waits require typed
   conditions, and only the kernel may classify a run as runnable, waiting,
   blocked, or terminal. Approval gates with unmet evidence or checks must not
   be actionable. Standing delegated authority must be scoped capability, not
   inferred model self-approval, and every material action must still use fresh
   source-backed one-time continuation. A host supervisor may schedule from
   authoritative resume directives; Core does not claim to create model turns
   itself. Workflow state, authority state, and continuation disposition are
   separate authoritative dimensions: an open execution window is not an
   approval wait, an executor turn ending is a recorded yield rather than
   completion, and a final assistant response cannot make a non-terminal run
   terminal. When lawful work remains, the future supervisor must immediately
   redispatch or resume the executor; when work genuinely cannot continue, the
   kernel must persist the exact typed wait or blocked condition so no manual
   conversational restart is required. Sequence the core decision model,
   focused security review, and one
   local injected-supervisor vertical slice before provider or nested-runtime
   broadening.
   The first model-only slice is implemented in [Authorized Execution
   Continuity Core Model
   Report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_CORE_MODEL_REPORT.md).
   It adds explicitly non-authoritative gate-presentability assessments,
   subject/scope/authority-bound execution windows, exact typed wait
   conditions, executor-yield posture that does not fabricate a wait at an
   ordinary turn boundary, and conservative attempt outcomes that always
   require fresh retry authorization. Serialized yields require owning-window
   reconciliation and cannot authorize execution. The focused phase review is
   accepted in [Authorized Execution Continuity Core Model
   Review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_CORE_MODEL_REVIEW.md).
   Runtime events, atomic backend operations, host scheduling, delegated
   approval, and automatic resume remain unimplemented. The next P0 slice is
   specified in the [Authorized Execution Continuity Atomic State
   Plan](docs/implementation-plans/authorized-execution-continuity-atomic-state-plan.md).
   It requires atomic yield/wait registration, one-winner directive
   consumption with durable attempt start, and atomic outcome reconciliation.
   A started attempt without a durable outcome is ambiguous and never silently
   retryable. Backend support must be explicit and earned through executable
   conformance; the local filesystem backend remains unsupported. The first
   implementation is the capability contract plus an in-memory reference
   conformance suite, not runtime scheduling or backend schema exposure. The
   plan is accepted after focused review in [Authorized Execution Continuity
   Atomic State Plan
   Review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_ATOMIC_STATE_PLAN_REVIEW.md).
   That first implementation slice is now complete. It adds a separately
   versioned continuity support contract, private authoritative
   window/yield/wait/directive/attempt records, private one-use authority,
   wake, and attempt capabilities, domain-separated replay commitments,
   explicit unsupported declarations for filesystem, SQLite, and PostgreSQL,
   and a test-only in-memory reference store exercising one-winner,
   exact-replay, wake, crash, ambiguity, and trusted-time behavior. No durable
   backend advertises support, and no runtime event, executor, scheduler,
   approval automation, CLI, schema, or provider behavior is added. See the
   [implementation report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_ATOMIC_STATE_REPORT.md)
   and accepted [phase
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_ATOMIC_STATE_REVIEW.md).
   The next P0 slice is the SQLite continuity backend plus a reusable
   backend-parametric conformance harness. Its detailed plan is now documented
   in [SQLite Authorized Execution Continuity Backend
   Plan](docs/implementation-plans/sqlite-authorized-execution-continuity-backend-plan.md).
   The plan requires explicit atomic SQLite schema upgrade, database-wide
   trusted-time epoch/watermark quarantine, exact replay across restart, and
   the same named conformance scenarios against reference and SQLite stores
   before support is advertised. Planning does not implement backend support.
   Focused security review found planning blockers in restore detection,
   committed security-rejection replay, exact V2 schema integrity, and
   commit-ambiguity reconciliation. See the [plan
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_REVIEW.md).
   The plan now narrows arbitrary restore support, defines replayable committed
   security rejection, supplies an exact V2 schema specification, and defines
   fresh-connection commit reconciliation. See the [blocker-fix
   report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_REPORT.md).
   The first re-review still found blockers in persisted operation commitments,
   composite relational ownership, burnable ambiguity authority, and restore-
   scoped support. See the [blocker-fix
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_REVIEW.md).
   The second correction now adds persisted operation/rejection commitments,
   composite same-window foreign keys, consume-by-value ambiguity authority,
   private read-only reconciliation, and enforceable local-live-state
   eligibility. See the [second blocker-fix
   report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_2_REPORT.md).
   Focused security re-review verified that the composite/cyclic DDL is
   implementable but found remaining blockers in canonical replay material,
   receipt-aware reconciliation, operation/attempt ownership, deterministic
   error precedence, wait identity, and trusted-time cross-state integrity. See
   the [second blocker-fix
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_2_REVIEW.md).
   The third correction now adds self-contained canonical replay envelopes,
   receipt-aware reconciliation, deferred consume-operation ownership,
   deterministic error precedence, reference-equivalent wait identity, and a
   trusted-time posture/eligibility cross-constraint. See the [third blocker-
   fix report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_3_REPORT.md).
   Focused security re-review accepted those semantic corrections but found
   four remaining durable-proof blockers: successful trusted-time provenance,
   receipt commit-time binding, successful consume ownership, and relational
   existence of every successful operation target. See the [third blocker-fix
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_3_REVIEW.md).
   The fourth correction now persists historical trusted-time provenance,
   equates receipt commit time with the committed observation, requires
   attempts to reference successful consumes, and gives every committed
   success a mutually constrained typed domain target. See the [fourth blocker-
   fix report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_4_REPORT.md).
   Focused security re-review accepted the corrected commitment and receipt
   model but demonstrated one remaining cross-link defect: a successful
   operation can point to the wrong existing target of the correct category.
   See the [fourth blocker-fix
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_4_REVIEW.md).
   The fifth correction replaces category-only target linkage with explicit
   canonical request and success-target identities whose equality and domain
   existence are enforced by DDL. See the [fifth blocker-fix
   report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_5_REPORT.md).
   The fifth security re-review reproduced a commit-valid consume/attempt
   cross-link because the two directions do not yet enforce one identical
   composite pair. It also found that SQLite's null-valued `CHECK` semantics
   permit missing success targets and that rejected-operation request target
   identifiers lack schema bounds. See the [fifth blocker-fix
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_5_REVIEW.md).
   The sixth correction now binds every success target to the exact request
   window, requires applicable success targets explicitly, bounds nullable
   target identifiers, and binds a consume operation and attempt as one exact
   composite pair. See the [sixth blocker-fix
   report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_BLOCKER_FIX_6_REPORT.md).
   Final independent review accepted the corrected plan after all valid
   operation shapes committed and all pair-swap, cross-window, cross-run,
   null-target, missing-target, rejected-ownership, and oversized-identifier
   probes failed closed. See the [plan acceptance
   review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_PLAN_ACCEPTANCE_REVIEW.md).
   The shared semantic V2 amendment is now implemented as an additive Core
   contract and in test-only reference semantics. The existing exhaustive V1
   contract enum and provider API remain source compatible. V2 adds committed security rejection,
   epoch-bound trusted time, consume-by-value authority, capability-free
   reconciliation, exact wait identity, private live-instance eligibility,
   and kernel-owned `resume_now`, `await_condition`, `blocked`, and `terminal`
   continuation classification. Existing production backends remain
   V1/unsupported. Focused maintainer and security review found blockers in
   historical security-rejection replay, terminal continuation
   classification, authoritative-record identity validation, and V1 wire
   compatibility. See [Authorized Execution Continuity Semantic V2
   Review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_SEMANTIC_V2_REVIEW.md).
   The focused semantic V2 blocker fix is now implemented. It validates legal
   current successors of historical expiry rejections, classifies validated
   persisted terminal windows before live execution eligibility, verifies
   authoritative map-key and embedded-record identity bindings, and restores
   V1 ordering and unknown-field wire compatibility while retaining strict V2
   wire validation. See the [blocker-fix
   report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_SEMANTIC_V2_BLOCKER_FIX_REPORT.md).
   Focused blocker-fix review accepted the historical replay, terminal-state,
   reviewed embedded-identity, and V1/V2 compatibility corrections but found
   one remaining authoritative ownership defect: exact replay accepts a
   committed yield after the owning window's `active_yield` is detached from
   that generation. See the [blocker-fix
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_SEMANTIC_V2_BLOCKER_FIX_REVIEW.md).
   The focused owner-to-target integrity correction is now implemented. Exact
   replay validates the owning window's `active_yield` relationship at the
   committed revision for yield and wait operations, requires cleared yield
   ownership for consume, outcome, and recovery operations, and still accepts
   lawful later window revisions. The five-operation corruption matrix and
   lawful-successor replay regressions are documented in the [owner-target
   blocker-fix report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_SEMANTIC_V2_OWNER_TARGET_BLOCKER_FIX_REPORT.md).
   Focused maintainer/security review accepts the correction and its
   five-family corruption matrix. See the [owner-target blocker-fix
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_SEMANTIC_V2_OWNER_TARGET_BLOCKER_FIX_REVIEW.md).
   The bounded SQLite semantic V2 continuity backend implementation and
   validation are complete. Schema V2, the explicit V1-to-V2 upgrade, all five
   atomic operation families, trusted-time state, replay/reconciliation,
   scoped support declarations, and focused durable tests are present. The
   focused backend review remains pending and must resolve whether the current
   shared adapter plus split reference/SQLite scenarios satisfies the accepted
   requirement for one complete same-named backend-parametric scenario matrix.
   See the implementation [SQLite
   Authorized Execution Continuity Backend
   Report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_REPORT.md).
   The advertised V2 support must be withdrawn or the conformance proof gap
   fixed if focused review does not accept the current evidence.
   Focused maintainer/security review found that the backend has not yet earned
   its advertised support declaration. The shared module currently defines an
   adapter trait rather than the complete reusable named scenario matrix;
   commit-fault coverage exercises only register-yield; and the restart test
   rebuilds from a normalized snapshot rather than proving subprocess
   crash/WAL recovery on the same database. See the [SQLite Authorized
   Execution Continuity Backend
   Review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_REVIEW.md).
   The bounded conformance blocker fix is now implemented. One complete named
   scenario matrix runs unchanged against the reference and SQLite adapters;
   before-, during-, and after-commit faults cover all five operation families;
   and separate processes prove same-path WAL crash/reopen, reconciliation,
   exact replay, and every durable attempt posture. See the [SQLite Authorized
   Execution Continuity Backend Blocker Fix
   Report](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_BLOCKER_FIX_REPORT.md).
   Focused blocker-fix review accepts the complete shared matrix,
   all-five-operation fault proof, and same-path subprocess restart evidence.
   See the [SQLite Authorized Execution Continuity Backend Blocker Fix
   Review](docs/concepts/SQLITE_AUTHORIZED_EXECUTION_CONTINUITY_BACKEND_BLOCKER_FIX_REVIEW.md).
   SQLite is now the first accepted scoped semantic V2 continuity backend; it
   is not selected by default or production-certified, and filesystem and
   PostgreSQL remain unsupported for this contract.
   The next P0 phase, atomic continuity runtime event/state projection, is now
   specified in the [Authorized Execution Continuity Event And State
   Projection Plan](docs/implementation-plans/authorized-execution-continuity-event-state-projection-plan.md).
   It requires each accepted continuity mutation, bounded runtime event,
   deterministic run-snapshot projection, operation receipt, and exact binding
   to commit or roll back together. Runtime events disclose committed facts but
   do not grant authority. Focused review found planning blockers in global
   event/snapshot atomicity, pre/post-operation cursor semantics, committed
   security-rejection projection, runtime transition rules, transaction-scoped
   semantic reuse, and projection commitment/schema versioning. The corrected
   plan now defines monotonic snapshot writes, exact per-operation input/result
   cursors, applied and committed-rejection events, a closed runtime transition
   matrix, transaction-scoped semantic reuse, a canonical projection
   commitment, and SQLite adapter schema V3. See the [blocker-fix
   report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_PLAN_BLOCKER_FIX_REPORT.md).
   Focused re-review accepts the corrected plan in the [blocker-fix
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_PLAN_BLOCKER_FIX_REVIEW.md).
   Atomic projection is now implemented for the accepted SQLite semantic V2
   backend. All five continuity operations reuse one transaction boundary for
   continuity mutation, operation receipt, one closed bounded runtime event,
   deterministic snapshot advancement, and relational projection binding.
   Exact replay reuses the committed binding without another event, generic
   SQLite event append derives its snapshot atomically, stale caller-authored
   snapshots fail closed, and explicit schema V3 migration refuses historical
   V2 continuity operations that cannot be projected honestly. See the
   [implementation report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_REPORT.md).
   Focused maintainer/security review found blockers in complete projected
   reconciliation and reusable projected-operation fault/conformance proof.
   See the [implementation
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_REVIEW.md).
   The bounded blocker fix is now implemented. Fresh-connection reconciliation
   verifies and returns the complete operation/event/snapshot binding;
   before/during/after faults cover all five projected operation families;
   generic event contention and unsupported-backend zero-write behavior are
   explicit. See the [blocker-fix
   report](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_BLOCKER_FIX_REPORT.md).
   Focused blocker-fix re-review accepts the fresh-connection reconciliation,
   all-five-family fault proof, cursor contention, and unsupported-backend
   zero-write guarantees. See the [blocker-fix
   review](docs/concepts/AUTHORIZED_EXECUTION_CONTINUITY_EVENT_STATE_PROJECTION_BLOCKER_FIX_REVIEW.md).
   Operational window opening and one local injected trusted-host supervisor
   vertical slice are now the next separate P0 runtime boundary. The boundary
   is specified in the [Operational Execution Window And Trusted-Host
   Supervisor Plan](docs/implementation-plans/operational-execution-window-trusted-host-supervisor-plan.md).
   The plan requires Core to commit an exact window and first started attempt
   before a one-shot injected host may invoke work; the host cannot construct
   authority, approve gates, fabricate completion, or create model turns. See
   the [planning report](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_TRUSTED_HOST_SUPERVISOR_PLAN_REPORT.md).
   Focused maintainer/security review accepts the plan after incorporating
   corrections that prohibit caller-authored opening authority, preserve the
   accepted closed five-operation continuity contract, and bind the first
   window to exactly `invoke_current_step_skill`. See the [plan
   review](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_TRUSTED_HOST_SUPERVISOR_PLAN_REVIEW.md).
   The next implementation phase is the separately versioned operational
   opening capability only; that opening-only phase is now implemented for
   explicit local SQLite state. Core derives opening authorization inside one
   registered current-authority same-call use, atomically creates an
   `executing` window and first `started` attempt, projects one bounded runtime
   event/snapshot, and supports exact replay and fresh-connection
   reconciliation. The accepted five-operation continuity contract remains
   closed, pre-opening continuity state is not assigned invented authority,
   and filesystem/PostgreSQL support remains unavailable. See the [opening
   implementation report](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_OPENING_REPORT.md).
   Focused maintainer/security review found blocker-level gaps in request-
   commitment completeness, expected snapshot binding, serialized projection
   integrity, concurrent-opener/cursor-contention proof, and commit-fault
   proof. See the [opening review](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_OPENING_REVIEW.md).
   The bounded opening blocker fix is now implemented. Request commitment V2
   binds the receipt, actor, immutable run bundle, expected event cursor and
   snapshot, authority and Core-governance commitments, expiry, attempt budget,
   trusted-time observation/provenance/epoch, and exact operation binding.
   Opening projection V2 uses validated deserialization and recomputes its
   canonical commitment. Concurrent opener, generic-event cursor contention,
   and before/during/after commit-fault tests prove one-winner and
   reconciliation-only recovery without returning authority on ambiguity. See
   the [blocker-fix
   report](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_OPENING_BLOCKER_FIX_REPORT.md).
   Focused maintainer/security re-review accepts the repaired opening boundary
   with non-blocking test-harness and future snapshot-wire follow-ups. The
   complete request and snapshot binding, validated event reconstruction,
   one-winner contention behavior, and no-capability ambiguity posture are
   sufficient for the next private slice. See the [blocker-fix
   review](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_OPENING_BLOCKER_FIX_REVIEW.md).
   The one-shot injected local trusted-host supervisor from the accepted plan
   is now implemented as a private Core boundary. It consumes only an opening
   or resumed attempt capability, validates the exact
   `invoke_current_step_skill` binding, calls one injected executor once,
   records one bounded outcome or turn-boundary yield through the accepted
   projected continuity operations, and returns the current Core-derived
   disposition. The focused local proof opens the first attempt, records a
   turn-boundary yield, derives `ResumeNow`, consumes one directive, invokes an
   existing local `SkillHandler`, records success, and proves that supervisor
   success does not complete the workflow run. Focused maintainer/security
   review found blockers in one-use dispatch authority, complete immutable
   invocation and executor binding, ambiguous result-persistence
   reconciliation, and the closed result/fault regression matrix. The bounded
   blocker fix now consumes attempt authority by value, validates current
   dispatchability before executor entry, binds every invocation field and an
   explicit executor identity before authority issuance, reconciles ambiguous
   projected writes through a fresh connection, and covers the closed result,
   replay, substitution, yield, and fault matrix. See the
   [supervisor review](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_TRUSTED_HOST_SUPERVISOR_REVIEW.md).
   See also the [supervisor blocker-fix
   report](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_TRUSTED_HOST_SUPERVISOR_BLOCKER_FIX_REPORT.md).
   Focused maintainer/security re-review accepts the repaired private one-shot
   boundary with non-blocking follow-ups. Owned capability transfer, fresh
   durable dispatchability validation, complete invocation/executor binding,
   exact reconciliation, and the closed regression matrix are sufficient for
   one conforming injected caller. The review also makes the next boundary
   explicit: dispatchability is currently a read, not an atomic reservation.
   See the [supervisor blocker-fix
   review](docs/concepts/OPERATIONAL_EXECUTION_WINDOW_TRUSTED_HOST_SUPERVISOR_BLOCKER_FIX_REVIEW.md).
   The next P0 phase is a bounded atomic dispatch-reservation slice before any
   repeated supervisor loop. Its planning boundary is documented in the
   [Atomic Dispatch Reservation
   Plan](docs/implementation-plans/atomic-dispatch-reservation-plan.md) and
   [planning report](docs/concepts/ATOMIC_DISPATCH_RESERVATION_PLAN_REPORT.md).
   The plan requires one atomic winner, never reconstructs authority from
   durable replay or ambiguous commit reconciliation, and keeps the result,
   yield, and recovery operation set closed. Its [focused maintainer/security
   review](docs/concepts/ATOMIC_DISPATCH_RESERVATION_PLAN_REVIEW.md) found one
   planning blocker: dispatch admission needed an exact append-only event and
   atomic projection contract before implementation. The bounded fix now
   defines the payload-free admission event, atomic snapshot binding,
   reservation-bound outcome/yield/recovery inputs, and module-private
   capability construction. The [focused fix
   review](docs/concepts/ATOMIC_DISPATCH_RESERVATION_PLAN_BLOCKER_FIX_REVIEW.md)
   accepted the plan. The private SQLite one-winner implementation is now
   complete and documented in the [Atomic Dispatch Reservation Implementation
   Report](docs/concepts/ATOMIC_DISPATCH_RESERVATION_IMPLEMENTATION_REPORT.md).
   One immediate transaction admits exactly one caller, appends and projects
   one payload-free admission event, returns non-reconstructable in-memory
   authority only after an unambiguous commit, binds outcome/yield/recovery
   writes to that admission, and withholds authority on replay or ambiguous
   commit reconciliation. The focused maintainer/security
   [implementation review](docs/concepts/ATOMIC_DISPATCH_RESERVATION_IMPLEMENTATION_REVIEW.md)
   found and fixed one blocker: replay and downstream use now cross-check the
   relational reservation, durable admission event, point-in-time projection,
   and current rehydrated run snapshot. The private one-shot slice is accepted.
   The next P0 phase is bounded trusted-host redispatch-loop planning over the
   accepted execution-window, directive, supervisor, and reservation
   boundaries. That planning phase is documented in the [Bounded Trusted-Host
   Redispatch Loop
   Plan](docs/implementation-plans/bounded-trusted-host-redispatch-loop-plan.md)
   and [planning
   report](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_PLAN_REPORT.md).
   The plan keeps Core authoritative for every iteration: only a freshly
   derived `ResumeNow` may consume a fresh directive, commit a one-winner
   dispatch reservation, and invoke one injected executor. Typed wait,
   blocked, terminal, ambiguous, corrupt, and security-rejected posture stop
   the loop without fabricated progress. The durable execution-window attempt
   limit is the finite bound; no caller-selected host budget may masquerade as
   workflow completion or wait.
   The focused maintainer/security
   [plan review](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_PLAN_REVIEW.md)
   found two blockers. The focused planning fix removes caller-selected budget
   exhaustion as a normal stop: the durable execution-window attempt limit is
   now the finite bound, and the helper may not return normally while Core
   still says `ResumeNow`. The fix also makes exact `SkillInput` and executor
   binding immutable loop inputs and limits the injected provider to fresh
   non-authorizing operation identities. The correction is documented in the
   [blocker-fix
   report](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_PLAN_BLOCKER_FIX_REPORT.md).
   The focused
   [blocker-fix review](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts both corrections. The private local SQLite bounded redispatch loop
   is now implemented in the [implementation
   report](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_IMPLEMENTATION_REPORT.md).
   It composes the accepted one-shot supervisor in one private helper, derives
   every continuation posture freshly, consumes a distinct directive and
   atomic dispatch reservation for each resumed attempt, reuses the exact
   immutable invocation, and cannot return normally while Core still derives
   `ResumeNow`. Exhausted attempt authority fails closed rather than becoming
   completion, wait, or approval. The focused maintainer/security
   [implementation review](docs/concepts/BOUNDED_TRUSTED_HOST_REDISPATCH_LOOP_IMPLEMENTATION_REVIEW.md)
   accepts the private slice with non-blocking composition-level race and
   fault-injection follow-ups. The smallest fresh-process and restart boundary
   is now documented in the [Trusted-Host Operational Entry Boundary
   Plan](docs/implementation-plans/trusted-host-operational-entry-boundary-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_OPERATIONAL_ENTRY_BOUNDARY_PLAN_REPORT.md).
   It rehydrates authoritative SQLite state, obtains fresh one-use authority
   only from accepted opening or directive-consumption operations, validates
   exact injected invocation and executor bindings, and surfaces typed wait,
   blocked, or terminal posture without capability reconstruction. The next
   focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_OPERATIONAL_ENTRY_BOUNDARY_PLAN_REVIEW.md)
   accepts the corrected plan with non-blocking follow-ups. The entry helper
   must reuse `open_with_registered_current_authority` and may not construct
   opening authorization itself. The private local SQLite entry helper is now
   implemented in the [implementation
   report](docs/concepts/TRUSTED_HOST_OPERATIONAL_ENTRY_BOUNDARY_IMPLEMENTATION_REPORT.md).
   It classifies fresh and restarted entry from authoritative state, reuses
   same-call current-authority opening, consumes one fresh resume directive,
   and returns bounded wait, blocked, or terminal posture without capability
   reconstruction. The focused maintainer/security [implementation
   review](docs/concepts/TRUSTED_HOST_OPERATIONAL_ENTRY_BOUNDARY_IMPLEMENTATION_REVIEW.md)
   accepts the private helper with non-blocking follow-ups. The next P0 phase
   is documented in the [Private Trusted-Host Caller And Typed-Wait Boundary
   Plan](docs/implementation-plans/trusted-host-private-caller-typed-wait-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_PRIVATE_CALLER_TYPED_WAIT_PLAN_REPORT.md).
   The plan identifies one prerequisite before caller integration: durable
   waits must bind the exact dependency source, not only a wake-trigger class,
   and the supervisor must support validated non-empty wait registration.
   The focused maintainer/security [plan
   review](docs/concepts/TRUSTED_HOST_PRIVATE_CALLER_TYPED_WAIT_PLAN_REVIEW.md)
   accepts the corrected sequence. Executor declarations are untrusted
   liveness requests, not authority, and `TimeWindow` is the first wake source
   because it can be verified against the accepted trusted-time boundary
   without caller-authored satisfaction. Exact durable wait-dependency binding
   and the private `TimeWindow` verifier are now implemented. SQLite schema v6
   stores the exact deadline, trusted-time source, provenance commitment, epoch,
   and their domain-separated dependency commitment; legacy unbound deadline
   waits fail closed. Core obtains the trusted-time observation and constructs
   the private wake capability inside the same verifier boundary. The focused
   maintainer/security [implementation
   review](docs/concepts/TRUSTED_HOST_TIME_WINDOW_WAIT_BINDING_REVIEW.md) found
   two blockers: the exact deadline was checked against an observation made
   before, rather than by, the atomic transition, and wrapper preflight rejected
   an exact retry before operation replay could recover an ambiguous successful
   commit. The focused [blocker
   fix](docs/concepts/TRUSTED_HOST_TIME_WINDOW_WAIT_BINDING_BLOCKER_FIX_REPORT.md)
   now uses the transaction's single trusted-time observation for deadline
   enforcement and admits exact operation replay before current-state
   eligibility checks. The focused [blocker-fix
   review](docs/concepts/TRUSTED_HOST_TIME_WINDOW_WAIT_BINDING_BLOCKER_FIX_REVIEW.md)
   accepted both corrections. The first private trusted-host caller is now
   implemented for one already-registered exact `TimeWindow` wait. It derives
   current revision, cursor, generation, and window binding from authoritative
   SQLite state, invokes the accepted verifier, recovers exact replay across a
   reopened backend, and returns only bounded transition status plus current
   continuation posture. It does not schedule, poll, register executor-authored
   typed waits, invoke the executor, or expose a public surface. A focused
   maintainer/security review accepted the caller with non-blocking test
   follow-ups. The private typed-wait registration slice is now implemented:
   the exact authorized executor may return zero or one bounded `TimeWindow`
   declaration; Core derives the exact trusted-time dependency binding and the
   existing SQLite continuity transaction atomically registers the yield and
   wait. Invalid versions and deadlines outside the authorized window fail
   without a partial yield or wait. The focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_TIME_WINDOW_WAIT_REGISTRATION_REVIEW.md)
   accepts the registration boundary with non-blocking direct race and elapsed
   deadline test follow-ups. The smallest opaque, non-authoritative wait
   handoff is defined in the [Trusted Host Opaque Wait Handoff
   Plan](docs/implementation-plans/trusted-host-opaque-wait-handoff-plan.md).
   Its focused maintainer/security [review](docs/concepts/TRUSTED_HOST_OPAQUE_WAIT_HANDOFF_PLAN_REVIEW.md)
   accepted the plan with explicit coherent-read, type-separation, cursor-
   commitment, and privacy constraints. The crate-private handoff model and
   coherent SQLite observation path are now implemented in the [phase
   report](docs/concepts/TRUSTED_HOST_OPAQUE_WAIT_HANDOFF_REPORT.md). The
   handoff is a deterministic inert projection derived inside one explicit
   read transaction. It exposes only bounded `TimeWindow` posture and
   `RequestFreshClassification`; it grants no authority and cannot satisfy a
   wait, reserve dispatch, or invoke an executor. Focused restart, redaction,
   blocked-posture, and concurrent old-or-new snapshot tests pass. The focused
   implementation [review](docs/concepts/TRUSTED_HOST_OPAQUE_WAIT_HANDOFF_REVIEW.md)
   required blocker fixes before reinvocation planning. Those fixes are now
   implemented in the [blocker-fix
   report](docs/concepts/TRUSTED_HOST_OPAQUE_WAIT_HANDOFF_BLOCKER_FIX_REPORT.md):
   observation uses an existing read-only SQLite connection, missing storage
   remains absent, and the focused state-movement, non-handoff, and corruption
   matrix passes. The focused [blocker-fix
   review](docs/concepts/TRUSTED_HOST_OPAQUE_WAIT_HANDOFF_BLOCKER_FIX_REVIEW.md)
   accepts the corrected boundary. Explicit reinvocation from fresh
   authoritative classification is now specified in the [Trusted-Host
   Explicit Reinvocation Vertical Slice
   Plan](docs/implementation-plans/trusted-host-explicit-reinvocation-vertical-slice-plan.md).
   The first slice composes the inert handoff, exact source-specific
   `TimeWindow` transition, and accepted operational entry helper without
   turning the handoff into authority. Focused maintainer/security review is
   accepted with in-review corrections in the [Trusted-Host Explicit
   Reinvocation Vertical Slice Plan
   Review](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_VERTICAL_SLICE_PLAN_REVIEW.md).
   The transition replay must durably bind a payload-free handoff commitment,
   the existing-window entry path must not accept irrelevant opening inputs,
   and security rejections return no disposition oracle. That crate-private
   local SQLite implementation slice is now complete in the [implementation
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_VERTICAL_SLICE_REPORT.md).
   One explicit helper validates the current inert handoff, applies the exact
   source-specific transition, and re-enters only through the accepted
   existing-window supervisor path. Handoff-bound replay is domain-separated
   from legacy direct wake, survives backend reopen, and rejects substituted
   handoff commitments without another executor entry. Provider,
   sandbox, nested-harness, public-config, CLI, SDK, and hosted integration
   remain blocked. The focused maintainer/security [implementation
   review](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_VERTICAL_SLICE_REVIEW.md)
   accepts the private composition with non-blocking follow-ups. Full-path
   concurrent-caller and transition-to-entry crash proofs are required before
   scheduler implementation. The next phase is planning the smallest private
   trusted-host scheduling boundary around this accepted explicit operation.
   That boundary is now defined in the [Private Trusted-Host Scheduling
   Boundary
   Plan](docs/implementation-plans/trusted-host-private-scheduling-boundary-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_BOUNDARY_PLAN_REPORT.md).
   The plan uses an inert Core-derived scheduling ticket and one injected
   deadline waiter: a host wake requests fresh source-specific verification
   and never proves deadline satisfaction or carries authority. Before any
   scheduling implementation, the explicit reinvocation composition must gain
   reviewed full-path concurrent-caller and transition-to-entry crash-recovery
   proofs. Focused maintainer/security [plan
   review](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_BOUNDARY_PLAN_REVIEW.md)
   found planning blockers before implementation: ordinary early or spurious
   timer wakes cannot flow directly into the accepted transition because an
   unelapsed deadline is currently a durable security rejection, and the first
   host clock representation is unresolved. The next phase is a focused
   planning blocker fix defining a Core-owned non-mutating readiness assessment
   and a private absolute UTC scheduling hint. Scheduling implementation
   remains blocked until that fix and the two reinvocation proofs are reviewed.
   The planning blockers are now corrected in the [blocker-fix
   report](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_BOUNDARY_PLAN_BLOCKER_FIX_REPORT.md):
   `NotYetEligible` is a non-mutating early-wake result, the first ticket uses
   the current durable absolute UTC deadline only as an inert hint, and the
   atomic transition retains the only satisfaction proof. The next phase is
   focused maintainer/security re-review of the corrected plan. That
   [re-review](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_BOUNDARY_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts the corrections with no remaining planning blocker. The next P0
   implementation is limited to the two prerequisite explicit-reinvocation
   proofs: full-composition concurrent callers and transition-to-entry crash
   recovery. Those proofs are now implemented in the [prerequisite proofs
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_PREREQUISITE_PROOFS_REPORT.md).
   The concurrent composition admits one executor entry, leaves the losing
   caller with one of the bounded fail-closed race rejections and terminal
   durable posture, and the injected post-transition crash recovers after
   SQLite reopen through exact replay without reconstructing authority or
   duplicating entry. Focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_PREREQUISITE_PROOFS_REVIEW.md)
   accepts the crash-recovery and authority proof but identifies one proof
   blocker before scheduling: the concurrent test requires an error loser even
   though the existing entry contract can lawfully return a terminal
   zero-entry loser after the winner completes. The next phase is a focused
   test-and-report blocker fix that bounds all lawful loser outcomes while
   preserving exactly one aggregate executor entry. That focused fix is now
   implemented in the [blocker-fix
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_PREREQUISITE_PROOFS_BLOCKER_FIX_REPORT.md):
   successful outcomes must be terminal and account for exactly one aggregate
   entry, while the loser may be a bounded fail-closed error or a terminal
   zero-entry observation. Scheduling models and behavior remain deferred
   until focused review accepts the fix. That focused
   [review](docs/concepts/TRUSTED_HOST_EXPLICIT_REINVOCATION_PREREQUISITE_PROOFS_BLOCKER_FIX_REVIEW.md)
   now accepts the corrected proof with no remaining blocker. The next phase
   was the first private scheduling implementation slice. That slice is now
   implemented in the [phase
   report](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_OBSERVATION_REPORT.md):
   one coherent Core-owned observation derives an inert absolute-UTC ticket,
   and a read-only source-specific assessment returns `Eligible` or
   `NotYetEligible` without mutation or authority. The next phase is focused
   maintainer/security review. That focused
   [review](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULING_OBSERVATION_REVIEW.md)
   accepts the slice with no blocker. One private injected deadline-wait
   interface and one schedule-once helper are now implemented in the [phase
   report](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULE_ONCE_HELPER_REPORT.md).
   The helper observes one current inert ticket, waits once without Core
   polling, reassesses readiness once, and either returns cancellation,
   returns refreshed `NotYetEligible` posture without mutation, or invokes the
   accepted explicit reinvocation exactly once. Focused restart and concurrent
   callback proofs preserve fresh rehydration and at-most-once executor entry.
   Focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_PRIVATE_SCHEDULE_ONCE_HELPER_REVIEW.md)
   accepts this private schedule-once composition with no blocker. The next
   phase is planning for the smallest private repeated scheduling boundary
   needed to resume lawful local work without an agent turn. That planning is
   now documented in the [Private Trusted-Host Repeated Scheduling
   Plan](docs/implementation-plans/trusted-host-private-repeated-scheduling-plan.md).
   It proposes one finite crate-private driver that composes schedule-once per
   wake, derives every next wait from fresh Core state, uses fresh operation
   identities, and stops explicitly on cancellation, shutdown, unsupported
   waits, blocked or terminal posture, failure, or budget exhaustion. The next
   focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_PRIVATE_REPEATED_SCHEDULING_PLAN_REVIEW.md)
   accepts the plan with no blocker. The crate-private bounded repeated
   scheduling driver is now implemented in the [phase
   report](docs/concepts/TRUSTED_HOST_PRIVATE_REPEATED_SCHEDULING_REPORT.md).
   It composes the accepted schedule-once helper for at most eight host wakes,
   obtains fresh operation and receipt identity for every attempted wake,
   rehydrates every subsequent wait from Core, and stops explicitly on
   cancellation, blocked or terminal posture, unsupported waits, host failure,
   or budget exhaustion. It retains no scheduling authority or skill payload.
   Focused maintainer/security
   [review](docs/concepts/TRUSTED_HOST_PRIVATE_REPEATED_SCHEDULING_REVIEW.md)
   accepts the private repeated driver with non-blocking follow-ups for direct
   competing-driver, restart, duplicate-identity, and deterministic-time
   proofs. The next phase is planning for one private production trusted-host
   timer integration that remains authority-free and exclusively calls the
   accepted repeated driver. That planning is now documented in the [Private
   Trusted-Host Production Timer Integration
   Plan](docs/implementation-plans/trusted-host-private-production-timer-integration-plan.md).
   It proposes one synchronous crate-private `Condvar` deadline waiter,
   explicit cancellation, no persistent host job, injected fresh identities,
   and direct restart/concurrency proofs. The next phase is focused
   maintainer/security review of that plan. That focused
   [review](docs/concepts/TRUSTED_HOST_PRIVATE_PRODUCTION_TIMER_PLAN_REVIEW.md)
   accepts the plan with no blocker. The crate-private synchronous local timer,
   explicit cancellation, thin repeated-driver wrapper, and focused
   duplicate-identity, restart, concurrency, clock, cancellation, and privacy
   proofs are now implemented in
   [this phase](docs/concepts/TRUSTED_HOST_PRIVATE_PRODUCTION_TIMER_REPORT.md).
   The focused
   [maintainer/security review](docs/concepts/TRUSTED_HOST_PRIVATE_PRODUCTION_TIMER_REVIEW.md)
   accepts that implementation with no blocker. The next trusted-host phase is
   planning one explicit local production caller without widening the timer or
   scheduler surface. That planning is now documented in the [Explicit Local
   Trusted-Host Production Caller
   Plan](docs/implementation-plans/trusted-host-explicit-local-production-caller-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PRODUCTION_CALLER_PLAN_REPORT.md).
   It defines one synchronous process-owned private caller, explicit
   cancellation, bounded non-authorizing identity generation, fixed finite
   wake-budget selection, restart reconstruction, and bounded operator stop
   posture. No caller is implemented. The next phase is focused
   maintainer/security review of that plan. That focused
   [review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PRODUCTION_CALLER_PLAN_REVIEW.md)
   found planning blockers in synchronous cancellation ownership, the exact
   production entropy source, finite wake-budget selection, ambiguous
   reconstruction advice, and current-authority wording. The next phase is one
   documentation-only planning blocker fix followed by focused re-review. That
   [blocker fix](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PRODUCTION_CALLER_PLAN_BLOCKER_FIX_REPORT.md)
   now defines the owner-created private cancellation pair, direct
   `getrandom` identity source, all-or-nothing bounded identity sets, fixed
   two-wake budget, existing repeated-scheduling outcome without resume advice,
   and corrected current-authority language. No runtime code is added. The next
   phase is focused maintainer/security re-review of the corrected plan. That
   focused [re-review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PRODUCTION_CALLER_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts all five corrections with no remaining planning blocker. The next
   phase was one crate-private synchronous caller and production identity-source
   implementation exactly within the corrected plan. That implementation now
   exists with direct Rust-1.78-compatible `getrandom` 0.2.17 identity material,
   all-or-nothing typed identity sets, owner-reachable cancellation, the fixed
   two-wake budget, and
   the existing bounded outcome. No adoption site or public/automatic scheduling
   surface was added. The focused
   [implementation/security review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PRODUCTION_CALLER_REVIEW.md)
   accepts the caller with no blocker and records non-blocking caller-level
   coverage and workspace dependency/MSRV follow-ups. The next phase is
   planning one explicit internal adoption site. That planning is now
   documented in the [Trusted-Host Explicit Local Caller Adoption
   Plan](docs/implementation-plans/trusted-host-explicit-local-caller-adoption-plan.md)
   and its [planning
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_CALLER_ADOPTION_PLAN_REPORT.md).
   It selects one additive crate-private operational-entry composition: an
   already-authorized synchronous owner enters once and routes only an
   authoritative `AwaitCondition` result into the accepted production caller
   with the same exact bindings. The focused
   [maintainer/security review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_CALLER_ADOPTION_PLAN_REVIEW.md)
   accepts the plan with no blocker and confirms that an awaiting initial
   result cannot discard a successful skill output because yielded attempts
   carry no `SkillOutput`. That additive crate-private composition is now
   implemented in the [Trusted-Host Explicit Local Caller Adoption
   Report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_CALLER_ADOPTION_REPORT.md).
   It enters the accepted operational boundary once, routes only an
   authoritative `AwaitCondition` into the accepted synchronous production
   caller, and returns every other bounded entry posture unchanged. A
   no-wait `ResumeNow` yield remains inside operational entry rather than being
   misclassified as scheduled waiting. The focused
   [implementation/security review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_CALLER_ADOPTION_REVIEW.md)
   accepts the composition with non-blocking follow-ups. The private function
   still has no process owner and is not automatic runtime continuation. The
   next phase is planning the smallest explicit process-owned local owner
   boundary that can invoke this exact composition without adding run
   discovery, startup scanning, detached work, or public configuration. That
   planning is now documented in the [Trusted-Host Explicit Local Process
   Owner Plan](docs/implementation-plans/trusted-host-explicit-local-process-owner-plan.md)
   and its [planning
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_PLAN_REPORT.md).
   It selects one crate-private, one-shot, synchronous owner that creates the
   existing cancellation pair, returns the handle to process control, consumes
   one exact preselected operation, and delegates once to the accepted private
   composition. It does not discover work or own a durable job. The focused
   [maintainer/security review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_PLAN_REVIEW.md)
   found planning blockers: the reused timer handle does not prevent initial
   executor admission when canceled before `run`, cannot interrupt an active
   attempt, and therefore cannot yet be described as a general process-shutdown
   control. The next phase is one documentation-only blocker fix followed by
   focused re-review; implementation remains blocked. That
   [blocker fix](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_PLAN_BLOCKER_FIX_REPORT.md)
   now defines an atomic process-local cancellation-versus-entry linearization
   point, a truthful pre-entry-canceled owner outcome, and the
   non-interruptible active-attempt boundary. It no longer describes timer
   cancellation as general process shutdown. The focused
   [blocker-fix re-review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts the corrected plan with no remaining blocker. The next phase is
   now implemented in the [Trusted-Host Explicit Local Process Owner
   Report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_REPORT.md).
   The private one-shot owner creates the existing cancellation pair, returns
   its handle to process control, atomically linearizes pre-entry cancellation
   against operational entry, and delegates admitted work once to the accepted
   explicit local composition. Direct tests prove zero-write pre-entry
   cancellation, active-attempt non-interruption followed by timer-wait
   cancellation, and at-most-one executor admission across competing owners.
   The focused [implementation/security
   review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_REVIEW.md)
   accepts the private owner with non-blocking test-hardening follow-ups. The
   next phase is planning one exact application adoption site. That plan must
   require direct simultaneous cancellation-versus-entry stress coverage and
   complete bounded losing-owner assertions before operational adoption;
   signal orchestration, discovery, detached work, and public runtime surfaces
   remain deferred. That planning is now documented in the
   [Trusted-Host Explicit Local Process Owner Adoption
   Plan](docs/implementation-plans/trusted-host-explicit-local-process-owner-adoption-plan.md)
   and its [planning
   report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_ADOPTION_PLAN_REPORT.md).
   Repository inspection found an application-topology blocker: the CLI uses
   the filesystem-backed local executor, the hosted worker is PostgreSQL, and
   Core is not an application lifecycle. No current process owns the complete
   SQLite trusted-host binding and cooperative cancellation handle. The owner
   therefore remains private and uncalled. The next phase is to implement and
   review the two private-owner test-hardening follow-ups, then plan an
   explicit local host application topology and internal visibility boundary.
   No state bridge, hidden CLI command, or backend mismatch is authorized.
   The test-hardening implementation is now complete in the
   [Trusted-Host Explicit Local Process Owner Test Hardening
   Report](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_TEST_HARDENING_REPORT.md).
   It adds a repeated simultaneous cancellation-versus-entry race and complete
   competing-owner winner/loser classification with direct non-leakage
   assertions, without changing production behavior. The focused
   [maintainer/security review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_TEST_HARDENING_REVIEW.md)
   found a blocker: repeated independent execution observed the additional
   losing-owner error `trusted_host_redispatch.directive_missing`, causing the
   supposedly complete classification test to fail intermittently. The next
   phase is a focused blocker fix that must determine whether this code is a
   lawful bounded loser outcome or evidence of a redispatch invariant gap,
   make the closed outcome set deterministic, and repeat stress validation.
   That focused [blocker
   fix](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_TEST_HARDENING_BLOCKER_FIX_REPORT.md)
   now proves `directive_missing` is the lawful snapshot-after-consumption
   loser posture, adds it to the closed accepted set, and repeats the complete
   contention scenario 32 times per ordinary test invocation. Production
   behavior is unchanged. The focused [blocker-fix
   re-review](docs/concepts/TRUSTED_HOST_EXPLICIT_LOCAL_PROCESS_OWNER_TEST_HARDENING_BLOCKER_FIX_REVIEW.md)
   accepts the closed loser classification after 640 repeated contention
   scenarios and the independent cancellation race pass. The blocker is
   resolved. The next phase is explicit local host application topology and
   Core-to-application visibility planning. That topology is now documented
   in the [Trusted-Host Local Application Topology
   Plan](docs/implementation-plans/trusted-host-local-application-topology-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_TOPOLOGY_PLAN_REPORT.md).
   It selects an unpublished local-host package plus a narrow non-default,
   unstable Core SPI built around opaque one-shot sessions. The first proposed
   implementation is the Core SPI model and visibility slice only. No
   application package, executable, command, session source, or operational
   adoption is implemented. The focused [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_TOPOLOGY_PLAN_REVIEW.md)
   accepts the plan with no blocker for the Core SPI model and visibility
   slice. It clarifies that an unpublished library is a composition boundary,
   not yet a process owner. The non-default Core SPI model and visibility
   slice is now implemented behind `trusted-host-application-spi`, including
   opaque one-shot session and cancellation vocabulary, fixed bounded
   outcomes, redacted Debug, compile-fail clone/serde coverage, and direct
   private-owner wrapping tests. Production code has no session-preparation
   constructor, application package, or operational caller. The focused
   [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SPI_MODEL_REVIEW.md)
   found one blocker: the public session currently returns the complete
   `WorkflowOsError`, while the accepted cross-crate boundary permits only a
   stable payload-free error code. The bounded-failure blocker fix is now
   implemented: the private runner may retain rich Core errors internally,
   while the public session projects every error kind into a fixed,
   non-serializable application failure with stable codes and no message,
   diagnostics, source, or payload. The focused [blocker-fix
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SPI_BOUNDED_FAILURE_FIX_REVIEW.md)
   accepts that correction with no remaining blocker for the `run` failure
   boundary. Before a production preparation helper can issue the public
   cancellation handle, its remaining broad `WorkflowOsError` return must be
   projected to bounded application vocabulary. The next phase is
   session-preparation helper planning, including that pre-adoption condition,
   before any preparation implementation or application composition work.
   That [plan](docs/implementation-plans/trusted-host-local-application-session-preparation-plan.md)
   and [planning
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_PLAN_REPORT.md)
   now define read-only preparation, exact current binding validation, opaque
   session-and-handle issuance, Core-owned identity generation, authoritative
   revalidation at session consumption, and bounded cancellation failure as
   one direct-tested Core boundary. At that planning milestone, no helper,
   application package, caller, or operational behavior was implemented. The focused [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_PLAN_REVIEW.md)
   accepts the plan with binding clarifications. The prepared-pair wrapper
   remains private, fresh and existing-window posture must use explicit
   private variants, preparation proves only read-only current coherence, and
   consumed `run` remains the authoritative revalidation and authority-use
   edge. That Core-only implementation slice is now complete. It projects
   cancellation errors into bounded application failure vocabulary, adds
   explicit private fresh/existing preparation variants, performs read-only
   current-state validation, binds one opaque session-and-handle pair to a
   deterministic preparation commitment, creates redispatch identity inside
   Core, and revalidates authoritative state when the session is consumed.
   Existing-window tests prove zero-write preparation and drop, cancellation
   before entry, one executor entry, and fail-closed state drift. Fresh-opening
   use remains unavailable to an application because no accepted production
   current-authority source constructs that context. See the [implementation
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_REPORT.md).
   The focused [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_REVIEW.md)
   found a blocker before local-host composition. Existing-window preparation
   previously issued a pair before comparing the persisted window actor and
   immutable bundle with the locator or comparing the persisted operation
   binding with the current invocation/executor commitment. The focused
   blocker fix now reuses the exact existing-window binding validator before
   pair issuance. Direct actor, bundle, and invocation substitution tests
   prove fail-closed zero-write behavior, and a private test-only current-
   authority fixture proves fresh preparation is read-only and one consumed
   session opens and enters exactly once. See the [blocker-fix
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_BLOCKER_FIX_REPORT.md).
   The focused blocker-fix [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_BLOCKER_FIX_REVIEW.md)
   accepts the production pre-issuance correction but finds the fresh-path
   proof incomplete. The authority-backed fixture proves read-only preparation
   and one consumed run, but it does not directly prove fresh drop,
   pre-run cancellation, or fresh-context substitution behavior required by
   the prior review. That focused blocker fix is now implemented in the [Fresh
   Preparation Proof Blocker Fix
   Report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_FRESH_PROOF_BLOCKER_FIX_REPORT.md).
   Direct authority-backed tests now prove zero-write fresh drop and pre-run
   cancellation plus fail-closed backend, actor, bundle,
   invocation/executor, opening-shape, and trusted-time substitution behavior.
   The direct tests exposed and closed two pre-issuance semantic gaps for an
   unusable opening request shape and incompatible trusted-time context;
   authority consumption remains atomic at consumed execution. The focused
   [fresh-proof blocker-fix review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_SESSION_PREPARATION_FRESH_PROOF_BLOCKER_FIX_REVIEW.md)
   accepts the direct proof and read-only preflight. The next phase is
   the [local-host caller composition
   plan](docs/implementation-plans/trusted-host-local-application-caller-composition-plan.md)
   around an injected prepared pair. That plan selects an unpublished,
   library-only `workflow-local-host` package, feature-gated visibility for
   the unconstructible prepared pair, one synchronous foreground wrapper, and
   scoped cooperative-cancellation custody. The bounded library and
   visibility slice are now implemented in the [phase
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_CALLER_COMPOSITION_REPORT.md).
   The package can consume one Core-issued pair and expose scoped cooperative
   cancellation, but no production preparation source, embedding caller,
   discovery, scheduling, or operational adoption exists. The focused [maintainer/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_CALLER_COMPOSITION_PLAN_REVIEW.md)
   accepts the plan after clarifying Cargo feature unification. The next
   implementation review is next and must assess authority opacity, one-shot
   ownership, cancellation cloning, feature isolation, privacy, and test
   quality before any production source or caller is planned. That review is
   now accepted with non-blocking follow-ups. The next bounded phase is the
   [trusted-host local application preparation source
   plan](docs/implementation-plans/trusted-host-local-application-preparation-source-plan.md).
   It defines one opaque, Core-issued, one-shot source that can consume the
   existing private preparation input and hand only the prepared pair or a
   bounded failure to `workflow-local-host`. The first implementation remains
   non-operational: it adds no public resolver, production issuer call site,
   embedding application, discovery, scheduling, CLI, or provider behavior.
   The focused [plan review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_PREPARATION_SOURCE_PLAN_REVIEW.md)
   blocks that standalone implementation because a source with only a
   test-only issuer would be an unused production abstraction and would not
   close the runtime-composition gap. The subsequent [planning blocker
   fix](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_PREPARATION_SOURCE_PLAN_BLOCKER_FIX_REPORT.md)
   confirms that no current process owns the required SQLite run-admission
   moment: CLI is filesystem-backed, hosted is PostgreSQL-backed, Core is not
   an application lifecycle, and the local-host package consumes only an
   already-prepared pair. The standalone source plan is therefore superseded.
   The next phase is trusted-host local application admission planning. It must
   select the exact Core transition that yields one runnable operation and the
   foreground local-host process that consumes it, then scope one end-to-end
   admission-to-operation slice. A source may be introduced only inside that
   accepted path, not as independent vocabulary or a test-only issuer.
   The focused [blocker-fix
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_PREPARATION_SOURCE_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts this correction. It confirms that implementation remains blocked
   until the local-host application admission plan identifies the real process
   entry, SQLite lifecycle, Core admission transition, executor/input
   provenance, and exact cross-crate handoff.
   That admission boundary is now defined in the [Trusted-Host Local
   Application Admission
   Plan](docs/implementation-plans/trusted-host-local-application-admission-plan.md)
   and its [planning
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_PLAN_REPORT.md).
   The plan selects an unpublished foreground `workflow-local-host` entry,
   one SQLite backend lifecycle, a Core-owned admission transition, and the
   existing closed no-write docs-check profile for the first end-to-end slice.
   Core must derive current run, step, immutable input, policy, approval,
   authority, executor, and `SkillInput` bindings before returning only the
   opaque prepared pair. The focused maintainer/security review is next; no
   operational admission path is implemented yet. That focused [plan
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_PLAN_REVIEW.md)
   finds three planning blockers: the real foreground process entry is still
   undecided, the authoritative provenance of the complete registered
   current-authority inventories is unspecified, and lawful prepared,
   waiting, terminal, blocked, and failure admission outcomes need an explicit
   shape. The next phase is a documentation-only planning blocker fix followed
   by re-review. That [blocker
   fix](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_PLAN_BLOCKER_FIX_REPORT.md)
   now selects an unpublished `workflow-local-host` binary, permits only a
   Core-proven complete empty current-authority inventory for an exact
   obligation-free docs-check contract, and defines typed prepared, waiting,
   terminal, blocked, denied, and failure outcomes. The focused blocker-fix
   review is next. Rust implementation remains blocked until it accepts these
   boundaries. The focused [blocker-fix
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_PLAN_BLOCKER_FIX_REVIEW.md)
   accepts the corrected boundary with one mandatory implementation condition:
   the closed docs-check profile must explicitly declare zero current-authority
   facts rather than relying on absent fields. The next phase is the complete
   unpublished binary-to-Core-admission-to-local-host-operation Rust vertical
   slice. Implementation inspection found a canonical-model blocker before any
   runtime wiring: `RequiredContextContractBinding` rejects an empty requirement
   set, and required-context consumption rejects an empty projection set. Core
   therefore cannot currently represent or consume the exact explicit
   zero-obligation contract required by the accepted admission review. The
   [implementation blocker report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_IMPLEMENTATION_BLOCKER_REPORT.md)
   records why fabricating an optional requirement, treating absence as proof,
   or bypassing registered current authority would violate the accepted
   boundary. The next phase is a narrowly scoped explicit zero-required-context
   contract model and consumption-semantics plan. That [plan](docs/implementation-plans/explicit-zero-required-context-contract-plan.md)
   and its [planning report](docs/concepts/EXPLICIT_ZERO_REQUIRED_CONTEXT_CONTRACT_PLAN_REPORT.md)
   now define an explicit hash-bound posture, compatibility-conscious serde,
   zero-projection consumption, private closed docs-check issuance, and exact
   empty-inventory resolution. The focused [maintainer/security
   review](docs/concepts/EXPLICIT_ZERO_REQUIRED_CONTEXT_CONTRACT_PLAN_REVIEW.md)
   accepts the plan with one mandatory compatibility condition: existing
   non-empty contract hashes and serialized output must remain byte-for-byte
   unchanged, while explicit zero uses a separate marker and hash domain. The
   prerequisite-only implementation is now complete. It preserves the legacy
   non-empty hash and wire shape, adds a private canonical docs-check issuer,
   accepts exactly zero projections only for explicit-zero contracts, and lets
   the private registered authority source commit and resolve complete empty
   grant, availability, and context-reference inventories for the exact
   execution binding. The [implementation
   report](docs/concepts/EXPLICIT_ZERO_REQUIRED_CONTEXT_CONTRACT_IMPLEMENTATION_REPORT.md)
   records the boundary and focused tests. The focused [implementation
   review](docs/concepts/EXPLICIT_ZERO_REQUIRED_CONTEXT_CONTRACT_IMPLEMENTATION_REVIEW.md)
   accepts the prerequisite with non-blocking follow-ups. The trusted-host
   local application admission vertical slice is now implemented. One
   unpublished `workflow-local-host` foreground binary opens a single SQLite
   backend, supplies explicit selection and lifecycle input, and asks Core to
   admit the exact one-step `dg/trusted-host-docs-check` operation. Core owns
   project validation, immutable run-bundle creation or exact rehydration,
   policy and approval posture, exact step/profile/actor binding, explicit-zero
   current-authority proof, executor commitment, and opaque one-shot session
   preparation. The local-host package consumes the pair synchronously and
   emits only bounded posture strings. SQLite schema v7 adds atomic create-only
   immutable-run-bundle storage so the admitted run does not split truth across
   backends. Production-shaped tests invoke the actual unpublished binary,
   prove durable bundle/event state and idempotent replay, and use no provider,
   network, mock handler, released CLI, or filesystem state bridge. An
   operational terminal outcome deliberately leaves the workflow run
   `Running`; application return does not fabricate workflow completion. See
   the [implementation
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_IMPLEMENTATION_REPORT.md).
   The focused [implementation/security
   review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_IMPLEMENTATION_REVIEW.md)
   accepts the unpublished docs-check slice with non-blocking follow-ups.
   Bounded application-boundary negative-path proof hardening is now
   implemented for the existing slice. The real unpublished foreground binary
   now proves approval wait, unsupported-topology rejection, actor and
   correlation replay rejection, resolved-executable substitution rejection,
   incompatible SQLite rejection, bounded non-leaking failures, and unchanged
   exact replay. The focused security review found that the first resolved
   process commitment used lossy path text and did not bind same-path
   executable replacement. The governed blocker fix now commits exact encoded
   path bytes plus a streaming executable content identity and revalidates that
   identity before request construction. The focused blocker-fix review accepts
   the substantive identity binding and identified one missing regression. The
   governed follow-up now proves that executable identity becoming unavailable
   after resolution fails before runner invocation and without leakage. The
   blocker is closed. Policy-denial and pre-entry cancellation remain
   lower-level proofs because the foreground binary exposes no injection seam
   for either posture. See the [hardening
   report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_NEGATIVE_PATH_HARDENING_REPORT.md).
   Broader profiles and runtime surfaces remain separately scoped rather than
   authorized by this acceptance. See the [review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_NEGATIVE_PATH_HARDENING_REVIEW.md),
   [blocker-fix report](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_NEGATIVE_PATH_HARDENING_BLOCKER_FIX_REPORT.md),
   and [blocker-fix review](docs/concepts/TRUSTED_HOST_LOCAL_APPLICATION_ADMISSION_NEGATIVE_PATH_HARDENING_BLOCKER_FIX_REVIEW.md).
   The next bounded phase is now specified in the [Trusted-Host Workflow
   Completion Reconciliation
   Plan](docs/implementation-plans/trusted-host-workflow-completion-reconciliation-plan.md).
   It keeps the foreground host non-authoritative and plans one private
   Core-owned atomic reconciliation from the exact terminal continuity
   attempt to the matching invocation-result and workflow-terminal events for
   the existing one-step docs-check profile. The plan preserves the
   uncollapsed in-memory `SkillOutput` until Core has freshly verified the
   run, immutable bundle, cursor, window, attempt, invocation, and executor.
   Retryable, yielded, ambiguous, stale, mismatched, or incomplete posture
   remains non-terminal. Focused maintainer/security review found two planning
   blockers: the proposed post-outcome transaction could not recover a
   successful in-memory result after the continuity outcome committed, and the
   exact invocation lifecycle identity and event ordering were unspecified.
   The documentation-only blocker fix now assigns invocation request to the
   opening transaction, invocation start to dispatch, and invocation plus run
   terminal events to the attempt-outcome transaction. Core owns invocation
   identity, derives attempt identity from the exact continuity attempt, and
   requires complete-sequence replay. Focused re-review accepts the corrected
   plan with one mandatory implementation condition: required-output
   validation must select success or fixed terminal failure before any
   terminal write set is applied. The bounded private Core and SQLite
   implementation is now complete for the existing one-step docs-check
   profile. Opening atomically appends the invocation request before the
   operational opening event; dispatch atomically appends admission before
   invocation start; and a terminal outcome atomically appends the continuity
   projection, invocation terminal event, and matching run terminal event.
   Required-output validation selects success or fixed terminal failure before
   any terminal write set is applied. Exact terminal replay adds no events,
   while changed actor, correlation, or resolved executable identity fails
   closed before replay is accepted. The foreground host remains
   non-authoritative and receives only bounded posture output. Focused
   maintainer/security review found and fixed two terminal-transaction
   blockers before accepting the slice. Current-authority security rejection
   now projects no invocation or workflow terminal event, and terminal replay
   commitment now binds the complete lifecycle context plus the exact bounded
   terminal outcome. The accepted implementation remains limited to the
   private one-step docs-check profile. See the [planning
   report](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_PLAN_REPORT.md),
   [plan review](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_PLAN_REVIEW.md),
   [blocker-fix report](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_PLAN_BLOCKER_FIX_REPORT.md),
   [blocker-fix review](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_PLAN_BLOCKER_FIX_REVIEW.md),
   [implementation report](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_IMPLEMENTATION_REPORT.md),
   and [implementation review](docs/concepts/TRUSTED_HOST_WORKFLOW_COMPLETION_RECONCILIATION_IMPLEMENTATION_REVIEW.md).
   General scheduling, public configuration, provider
   mutation, OpenShell, nested harnesses, automatic approval, CLI, SDK, and
   schema exposure remain blocked.
2. **Bounded second provider mutation vertical slice.** The integrated Core
   helper for draft GitHub pull request creation from an already-pushed branch
   is implemented and accepted. The slice separates Git transport
   from provider metadata creation, treats head/base SHAs as governed
   observations of mutable refs rather than an atomic freeze, and requires
   fresh proportional-governance assessment, current scoped authority,
   proof-enforced approval,
   durable SideEffect lifecycle, lookup-first idempotency, reconciliation,
   evidence, and report-ready citations. It exposes an injected provider call
   boundary. The follow-on GitHub HTTP transport is now implemented as an
   explicit compile-time sandbox-repository path; no automatic executor path,
   CLI behavior, or broader write family was added. That transport boundary is
   defined in [GitHub Draft Pull Request HTTP Sandbox Transport
   Plan](docs/implementation-plans/github-draft-pull-request-http-sandbox-transport-plan.md)
   and its [planning
   report](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_HTTP_SANDBOX_TRANSPORT_PLAN_REPORT.md).
   The focused maintainer/security review is complete and accepts the plan
   after fix-forward hardening in [GitHub Draft Pull Request HTTP Sandbox
   Transport Plan
   Review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_HTTP_SANDBOX_TRANSPORT_PLAN_REVIEW.md).
   The concrete provider mapping, private HTTP transport, scripted proof, and
   ignored allowlisted full-helper smoke are implemented in [GitHub Draft Pull
   Request HTTP Sandbox Transport
   Report](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_HTTP_SANDBOX_TRANSPORT_REPORT.md).
   The focused implementation and security review accepts the bounded transport
   with non-blocking follow-ups in [GitHub Draft Pull Request HTTP Sandbox
   Transport Review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_HTTP_SANDBOX_TRANSPORT_REVIEW.md).
   The next proof is dedicated provisioning and execution of the ignored live
   sandbox smoke; it must not broaden targets or mutation families. The first
   governed execution attempt failed closed before any provider call with
   `github_draft_pull_request.approval.proof_marker_mismatch`. The ignored
   smoke built its durable approval proof from the ordinary content fixture
   while presenting distinct live-sandbox content. GitHub retained no open
   pull request. The focused test-fixture blocker fix now derives the approval
   decision proof from the exact live content, preserves all production
   behavior, and adds a direct substitution regression; all 11 focused
   ordinary tests pass. The rerun reached the real pre-observation boundary
   and failed closed because the installed repository-scoped credential can
   access `rcs2153/workflow-os` but not the dedicated
   `rcs2153/workflow-os-sandbox` repository. No provider write was attempted
   and the sandbox still has zero open pull requests. The remaining proof
   prerequisite is a separate least-privilege sandbox credential with contents
   read and pull requests write; the live smoke must then be rerun unchanged.
   The fixture failure, correction, and remaining operational prerequisite are
   recorded in the [blocker
   report](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_LIVE_SANDBOX_SMOKE_BLOCKER_REPORT.md),
   [fix report](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_LIVE_SANDBOX_SMOKE_FIX_REPORT.md),
   and focused [fix
   review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_LIVE_SANDBOX_SMOKE_FIX_REVIEW.md).
   See also
   [GitHub Draft Pull Request Provider
   Mutation Plan](docs/implementation-plans/github-draft-pull-request-provider-mutation-plan.md),
   [Plan Review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_PROVIDER_MUTATION_PLAN_REVIEW.md),
   and [Implementation Review](docs/concepts/GITHUB_DRAFT_PULL_REQUEST_PROVIDER_MUTATION_REVIEW.md).

### Recently Delivered And Active Milestones

These records summarize milestones that are complete, dependency-tracked, or
being closed. Use **Active Delivery Queue** above for execution order.

1. **Ownership, escalation, approval routing, and bounded notifications.** The
   deterministic Core route model and resolver are implemented. Focused review
   found an escalation-subject blocker; the accepted fix now requires an exact
   run-matched `EscalationRecord`, exact immutable escalation contact, and a
   payload-free escalation reference before escalation-contact routing can
   succeed. Ordinary maintainer routing intersects immutable workflow metadata
   with exact-project `ApprovalDecide` authority and returns an explicit routed
   or unresolved posture without mutation. Project-scoped route persistence
   planning is documented in [Project-Scoped Approval Route Persistence
   Plan](docs/implementation-plans/project-scoped-approval-route-persistence-plan.md).
   It requires durable source authentication from event history and immutable
   run bundles, a complete approval-subject commitment, create-only
   reconciliation, conflict-safe PostgreSQL storage, and an independent current
   authority check at every future read or decision. Maintainer review accepted
   the plan after three planning blockers were fixed. The create-only Core
   record, complete source and authority commitments, specialized store
   contract, and in-memory conformance fixture are implemented. The focused
   [model/store review](docs/concepts/PROJECT_SCOPED_APPROVAL_ROUTE_PERSISTENCE_MODEL_STORE_REVIEW.md)
   is accepted after fix-forward hardening of complete authority-registry,
   coherent immutable-bundle, aggregate approval-subject, and typed lookup
   boundaries. Canonical deployment-authority integration, schema-v2 migration,
   one PostgreSQL route adapter, authenticated internal composition, and
   recovery proof are now defined as one bounded vertical slice in
   [Project Approval Route Authority And PostgreSQL Integration
   Plan](docs/implementation-plans/project-approval-route-authority-postgresql-integration-plan.md).
   The plan is accepted after fix-forward review resolved authority-revision
   provenance, pre-serve rollback protection, and Core/hosted composer
   ownership. The bounded implementation now derives one canonical hosted
   authority snapshot, activates a durable PostgreSQL authority high watermark
   before serving, migrates the managed schema to v2, composes routes from
   durable facts, and persists immutable project-scoped route records with
   transactional mutable-fact rechecks. The phase-level maintainer and security
   review accepts this boundary. Live PostgreSQL conformance and recovery CI
   passed, and the bounded authority/persistence integration is merged.
   A principal-filtered collaborative hosted approval inbox remains later.
   External notification delivery, directories, RBAC, and administration
   remain deferred. See [Project-Scoped Approval Routing And Bounded
   Notification Plan](docs/implementation-plans/project-scoped-approval-routing-notification-plan.md).
2. **Draft GitHub pull request sandbox transport proof.** Plan one concrete,
   opt-in GitHub HTTP wiring and environment-gated live smoke behind the
   accepted injected-provider path. Planning is complete in [GitHub Draft Pull
   Request HTTP Sandbox Transport
   Plan](docs/implementation-plans/github-draft-pull-request-http-sandbox-transport-plan.md).
   Focused maintainer/security review is complete. The next phase is one
   integrated implementation milestone. The helper can create or reconcile one managed
   draft after exact pre-create observations and accepted governance gates
   pass. The plan requires a fixed GitHub.com host and API version, caller-
   supplied least-privilege access, bounded response parsing, no redirects or
   retries, conservative may-have-started ambiguity, same-repository branches,
   and one ignored compile-time-allowlisted dedicated-repository smoke. Git
   transport, cross-repository pull requests, non-draft PRs, merges, automatic cleanup,
   Jira writes, default executor writes, hidden auth, and automatic broad write
   enablement remain unauthorized.
3. **Collaborative identity lifecycle Core model.** Project-scoped routing and
   hosted authority integration are accepted, and the first identity boundary
   is implemented as a model-only Core surface following the [Collaborative Identity Lifecycle
   Plan](docs/implementation-plans/collaborative-identity-lifecycle-plan.md)
   and its [implementation
   report](docs/concepts/COLLABORATIVE_IDENTITY_CORE_MODEL_REPORT.md).
   Core now models provider registration, opaque local principal binding,
   principal lifecycle, immutable exact-project grants, additive revocation,
   ambiguous-binding rejection, and a validated point-in-time projection claim.
   The focused maintainer/security review found that the original public API
   overstated caller-assembled facts as trusted current authority. The blocker
   fix demotes that API to an explicitly non-authorizing claim with no trusted
   conversion or runtime consumer. A genuinely authoritative projection remains
   blocked on a Core-owned source, complete fact-set proof, and trusted time.
   OIDC
   protocol handling, PostgreSQL identity storage, hosted authentication
   cutover, principal inboxes, SCIM, groups, administration, hostile-tenant
   isolation, provider writes, and production identity claims remain deferred
   until separately reviewed phases. Authoritative source planning is complete
   in the [Authoritative Collaborative Identity Source Boundary
   Plan](docs/implementation-plans/authoritative-collaborative-identity-source-boundary-plan.md)
   and its [accepted review](docs/concepts/AUTHORITATIVE_COLLABORATIVE_IDENTITY_SOURCE_BOUNDARY_PLAN_REVIEW.md).
   The PostgreSQL persistent fact store and Core-owned exact-query source are
   implemented and accepted after focused review; the approval-decision
   consumer remains unimplemented and must be planned next. See the [core model review](docs/concepts/COLLABORATIVE_IDENTITY_CORE_MODEL_REVIEW.md)
   and [blocker fix report](docs/concepts/COLLABORATIVE_IDENTITY_CORE_MODEL_BLOCKER_FIX_REPORT.md).

### Blocked Or Dependency-Tracked

- **OpenShell provider wiring:** blocked on trustworthy upstream execution and
  cleanup attestation surfaces plus a live sandbox smoke proof. The optional
  provider boundary remains preferred; a fork is not justified.
- **Broad provider writes:** remain blocked. Selection of one draft-PR candidate
  does not authorize another mutation family or default write behavior. Further
  mutation broadening also waits for the P0 authoritative continuation boundary
  so compacted or delegated agent context cannot select a stale write action.
- **Nested harness and broad subagent execution:** remain blocked on a runtime
  typed-handoff path and authoritative continuation rehydration. Static agent
  instructions and natural-language delegation summaries are not sufficient
  governance proof.
- **Production hosted operation:** blocked on production identity and authority,
  credential isolation, separate service identities, TLS/network controls,
  capacity, HA, and recovery objectives.
- **Enterprise stewardship:** blocked on collaborative identity, tenant-aware
  ownership, approval routing, and administrative policy boundaries.

### Later Strategic Capabilities

- [Durable authority continuation and proof-carrying work](docs/implementation-plans/durable-authority-continuation-profile-plan.md):
  extend the existing kernel through a non-bearer continuation profile,
  current-authority resolution and independently verifiable work provenance.
  Finish current continuity proofs first; architecture decision, canonical
  envelope, bounded identity/transport profiles, cross-host proof, terminal
  verifier, domain pilots and open-profile engagement then follow in order.
  This is a strategic continuation, not a product rename, implemented
  standard, cross-domain federation or current production claim.
- [Local Governed Comparative Evaluation](docs/implementation-plans/local-governed-comparative-evaluation-plan.md):
  compare models and harnesses on identical real work under the same policy,
  using isolated runs and locally retained evidence of task correctness,
  authority handling, recovery and operational cost. Define the contract with
  or adjacent to the Authority Continuation Architecture Decision; begin the
  local paired-run milestone only after checkpoint/envelope and candidate
  identity commitments stabilize. Consequential comparisons additionally need
  the accepted sandbox and reconciliation boundary. Reuse cross-harness evidence
  and measure future task-cell and distributed enforcement guarantees; Reasoning
  Lineage is optional enrichment. This is planned capability, not an active
  P0 reorder, launch gate, or grant of execution authority.
- Composable Harness Contracts and typed governed handoffs.
- Nested harness execution patterns after contract and authority boundaries.
- Reasoning Lineage / Claim Graph after evidence, reports, and harness contracts.
- Enterprise hosted readiness, including tenant isolation, retention, quotas,
  credential lifecycle, SLOs, HA, and disaster recovery.

The historical [Next Roadmap Sprint Plan](docs/implementation-plans/next-roadmap-sprint-plan.md)
records an earlier hook-disclosure and local-check sprint. It is retained as phase
evidence but is no longer the source of current sequencing. Use the
[Active Delivery Queue](#active-delivery-queue) above.

Roadmap delivery now follows the
[Roadmap Vertical-Slice Acceleration Plan](docs/implementation-plans/roadmap-vertical-slice-acceleration-plan.md).
After the currently active governed phase closes, runnable end-to-end
capabilities are the default unit of delivery. Closely related model, adapter,
persistence, runtime-consumer, test, documentation, and review work should be
completed inside one governed milestone rather than automatically becoming
separate micro-phases. Narrow standalone planning or focused review remains
required where unresolved authority, approval, immutable-input, idempotency,
external-effect, migration, concurrency, credential, tenant-isolation, or
recovery risk makes broader implementation unsafe.

Fresh-pull product evaluation on current `main` confirms that conservative
scaffolding, concise first-run posture, recommendation-to-authoring, and
approval/audit boundaries now form a coherent preview experience. The
evaluation also found two bounded credibility defects: integration checks could
surface an opaque child-process result under Node 24, and `validate` rendered a
missing-manifest diagnostic twice. Both are fixed and documented in the
[Fresh-Pull Evaluator UX And Tooling Fix Report](docs/concepts/FRESH_PULL_EVALUATOR_UX_AND_TOOLING_FIX_REPORT.md).
This correction does not change current phase sequencing. The evaluator's
recommendation to reduce low-risk ceremony aligns with the existing
proportional-governance and quiet-success lane.

## Detailed Delivery History And Lane State

The numbered records below preserve implementation sequencing, accepted
boundaries, blockers, reports, and reviews. They are historical evidence, not a
second active queue. Use **Roadmap At A Glance** for current prioritization.

1. **Complete governed sandbox proof: implemented.** The accepted path exercised
   explicit target/auth, provider outcome, SideEffect transition, durable event
   proof, and bounded phase disclosure on draft PR #318.
2. **Bind live authority to proof-enforced approval: accepted.**
   The opt-in live-sandbox composition now validates the terminal run,
   approval-presentation proof and decision, and persisted approval/SideEffect
   linkage before deriving `LinkedAndApproved`; missing, stale, mismatched, or
   unlinked authority blocks before provider invocation. The focused review
   found that the supplied run also had to be bound exactly to the executor's
   durable event state. The follow-up now rehydrates through the executor,
   requires exact run equality, and uses durable state for every authority
   check before provider invocation. Re-review found that durable rehydration
   now uses the backend's read-only path rather than the snapshot-projecting
   executor helper, so authority validation does not mutate runtime state. The
   final focused re-review accepted the complete boundary. See the
   [blocker-fix report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_APPROVAL_AUTHORITY_LINKAGE_BLOCKER_FIX_REPORT.md)
   and [focused review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_APPROVAL_AUTHORITY_LINKAGE_BLOCKER_FIX_REVIEW.md).
3. **Define proportional governance before broadening defaults: P0 decision-axis
   correction accepted.** Follow the
   [Proportional Governance And Quiet Success Plan](docs/implementation-plans/proportional-governance-quiet-success-plan.md)
   and the
   [Proportional Governance Read-Only Projection Plan](docs/implementation-plans/proportional-governance-read-only-projection-plan.md).
   The accepted core selector deterministically maps
   profile, policy, authority, evidence/check, sensitivity, SideEffect, prior
   decision, and runtime-escalation posture to quiet capture, visible
   non-blocking disclosure, blocking approval, or denial. No executor or CLI
   behavior consumes this model yet. The additive projection now exposes an
   accepted result as assessed-not-enforced and not-persisted machine-readable
   posture without changing runtime behavior. Focused review found that derived
   enum deserialization could echo an unknown caller-supplied value before the
   projection's fixed non-leaking validation error ran. A projection-specific
   safe wire parser and unknown-value regression matrix fix that boundary, and
   focused re-review accepts the result. Initial core-model review blockers covering
   validated decision deserialization and profile-minimum semantics are fixed
   and accepted.
   External dogfood feedback correctly identified that `VisibleDisclosure`
   conflated operator presentation with execution strictness, and that callers
   must manually manufacture already-classified decision inputs. The corrected
   model now selects proceed/approval/denial independently from quiet/visible
   disclosure, and the read-only projection derives blocking action only from
   execution disposition. Focused review found that the public requirement
   constructor can still produce approval or denial paired with quiet
   disclosure. The blocker fix now normalizes blocking and denied decisions to
   visible disclosure and rejects contradictory serialized accepted decisions.
   Focused re-review accepts the correction. See the
   [blocker-fix review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_AXIS_BLOCKER_FIX_REVIEW.md).
   The first model-only workload-assessment slice is now implemented. Initial
   review found architecture-width fingerprint framing and false
   workflow-declaration reason provenance. The focused blocker fix now uses
   fixed-width framing with a known v1 vector and a distinct
   workload-assessment selector source/reason; focused re-review accepts both
   corrections. It
   derives review-only recommendations from bounded action, authority,
   evidence/check, sensitivity, and SideEffect facts, composes them with all
   explicit minima through the accepted selector, reports unresolved fact
   categories, and binds the result to a versioned payload-free fingerprint
   over the immutable definition root and every decision-relevant input. It is
   assessed, in-memory, not persisted, and not runtime-enforced. Follow the
   [Proportional Governance Decision Axes And Workload Inference Plan](docs/implementation-plans/proportional-governance-decision-axis-and-inference-plan.md).
   The first deterministic declaration-derivation slice is now implemented.
   Focused review found that workflow-level retry and escalation policy
   definitions were omitted from the relevant-definition root. The narrow fix
   now includes those references and proves their invalidation behavior; focused
   re-review accepts the complete derivation boundary. A pure core helper
   resolves one validated workflow step, skill, and referenced policy set into
   bounded assessment input, keeps
   unproven authority/check/reversibility facts explicit, and binds the result
   to the relevant definition hashes so unrelated policy changes do not churn
   the root. It does not scan repositories, change schemas, configure workflows,
   persist decisions, or enforce runtime behavior. The next bounded phase is one
   explicit read-only onboarding recommendation path. That path is now
   implemented in `workflow-os first-run --verbose` and preview JSON: each
   validated workflow step receives a review-only assessment with separate
   execution and disclosure axes, explicit unknown facts and completeness,
   algorithm identity, and a payload-free input fingerprint. The concise human
   first-run summary remains quiet, and every projected result is labeled
   assessed-not-enforced and not persisted. Focused review accepts the boundary
   with non-blocking future coverage for multi-workflow ordering and any later
   cached reassessment path. No YAML configuration, inferred
   authority, runtime enforcement, UI server, or provider mutation is added;
   runtime enforcement remains unauthorized. External feedback correctly
   identifies the remaining build-cache-style gap: relevant changes must
   invalidate an accepted runtime assessment rather than relying on callers to
   remember reassessment. Follow the
   [Runtime Proportional-Governance Reassessment Plan](docs/implementation-plans/runtime-proportional-governance-reassessment-plan.md).
   The first pure helper is now implemented. It derives ordered assessments
   directly from validated stored immutable-run-bundle definitions plus
   exactly one explicit runtime-fact record per workflow step, rejects missing,
   duplicate, extra, or mismatched facts, and emits a versioned fixed-width
   framed aggregate fingerprint. Focused review found that live runtime
   escalation was omitted from the fact boundary. The blocker fix now composes
   explicit runtime escalation monotonically with static declarations and
   proves relevant-definition invalidation plus unreferenced-definition
   stability. Focused re-review accepts the blocker fix. The durable
   assessment-binding model and additive event vocabulary are now implemented.
   The validated payload-free binding records algorithm, immutable bundle
   identity/root, aggregate fingerprint, bounded step count, strictest posture,
   and completeness. An idempotent `GovernanceAssessmentBound` event can retain
   that binding in a run snapshot before validation and projects only bounded
   posture into audit output. The event records an already-established binding;
   it does not make volatile assessment facts durable by itself. One explicit
   opt-in executor path now derives the assessment from the stored immutable
   bundle, validates an optional expected aggregate fingerprint, persists the
   exact binding create-only before `RunCreated`, and emits the binding event
   before run validation and start. Existing executor APIs and defaults remain
   unchanged, and this first integration records rather than enforces the
   assessment disposition. Exact retry and approval-resume reassessment are now
   implemented for that opt-in path: the executor re-reads the stored immutable
   bundle, recomputes from current typed facts, and requires exact durable
   binding equality before rehydration or approval mutation. Fact freshness,
   schemas, CLI behavior, UI, and default enforcement remain later reviewed phases. Initial
   review found that a set derived from one valid bundle could be paired with a
   different valid bundle when workflow/run IDs matched across stores. The
   blocker fix now retains the exact immutable bundle binding in the assessment
   set and requires exact equality during binding construction. Focused
   re-review accepts the fix. The explicit opt-in executor integration is now
   accepted with non-blocking persistence-test follow-ups. Retry/resume
   reassessment hardening is implemented and focused review accepts the complete
   opt-in local path with non-blocking follow-ups for persisted corruption
   coverage and the caller-supplied expected-fingerprint contract. Registered
   current runtime-fact source resolution and bounded freshness validation are
   now implemented and accepted as a Core-owned same-call model/helper boundary.
   The helper binds exact facts to the immutable run bundle, validates the
   stricter source/Core age limit, and returns a payload-free accepted snapshot
   with the assessment. One explicit opt-in local executor path now consumes
   that boundary. It persists or validates the exact immutable bundle, resolves
   current facts once, durably records the resulting assessment binding before
   run events, and returns the accepted payload-free source snapshot. Exact
   retries resolve a new snapshot and must reproduce the durable assessment
   before rehydration; changed facts fail closed without duplicate execution or
   new events. The source snapshot itself is not persisted or reusable
   authority, approval resume does not consume the source yet, and no default
   enforcement, schemas, CLI, provider, OpenShell, SideEffect, or write behavior
   is added. Follow the
   [executor consumer plan](docs/implementation-plans/proportional-governance-runtime-fact-source-executor-consumer-plan.md)
   and [review](docs/concepts/PROPORTIONAL_GOVERNANCE_RUNTIME_FACT_SOURCE_EXECUTOR_CONSUMER_REVIEW.md).
   The accepted initial source observation is now durably committed inside
   assessment-binding V3. The payload-free record binds the trusted source
   registration, exact immutable bundle, initial snapshot, canonical fact set,
   freshness inputs, and resulting assessment aggregate before run events.
   Exact retry still resolves current facts and may accept a new snapshot only
   when the same registered source and bundle reproduce the durable governance
   assessment; it never replaces the initial provenance commitment. Corrupt
   commitment state, changed registration, or changed assessment fails before
   new events or duplicate execution. Approval-resume source consumption,
   reusable authority, raw fact persistence, default enforcement, schemas,
   providers, OpenShell, SideEffects, and writes remain unimplemented. Follow
   the [snapshot commitment plan](docs/implementation-plans/proportional-governance-runtime-fact-snapshot-commitment-plan.md)
   and [review](docs/concepts/PROPORTIONAL_GOVERNANCE_RUNTIME_FACT_SNAPSHOT_COMMITMENT_REVIEW.md).
   The stored durable binding is the mandatory reassessment expectation today;
   a caller fingerprint remains optional additional confirmation.
   Approval-resume source consumption is implemented and accepted in the
   [approval-resume runtime-fact source consumer plan](docs/implementation-plans/proportional-governance-approval-resume-runtime-fact-source-consumer-plan.md)
   with its
   [maintainer plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_RESUME_RUNTIME_FACT_SOURCE_CONSUMER_PLAN_REVIEW.md).
   See the focused
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_RESUME_RUNTIME_FACT_SOURCE_CONSUMER_REPORT.md)
   and [maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_RESUME_RUNTIME_FACT_SOURCE_CONSUMER_REVIEW.md).
   The implementation remains explicit, local, and opt-in. Granted
   decisions resolve fresh facts from the registered source, validate the exact
   approved resume context, immutable bundle, registration, and durable V3
   assessment before any approval/resume mutation, and preserve the initial
   source commitment as provenance. Denial remains available without source
   invocation. Default enforcement, reusable
   authority, raw fact persistence, schemas, CLI/UI behavior, providers,
   OpenShell, SideEffects, writes, hosted expansion, and report citation remain
   deferred.
   The proof-enforced approval-resume composition is implemented and accepted
   in the
   [runtime-fact source presentation-proof plan](docs/implementation-plans/proportional-governance-approval-resume-runtime-fact-source-presentation-proof-plan.md)
   with its [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_RESUME_RUNTIME_FACT_SOURCE_PRESENTATION_PROOF_REPORT.md)
   and [maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_RESUME_RUNTIME_FACT_SOURCE_PRESENTATION_PROOF_REVIEW.md).
   One explicit local wrapper validates durable approval-presentation proof
   before source access, then reuses the accepted fresh registered-source
   reassessment and mutation boundary. Denial requires presentation proof but
   remains source-free. Default approval behavior,
   automatic approvals, raw fact persistence, schemas, CLI/UI behavior,
   providers, OpenShell, SideEffects, writes, hosted expansion, and release
   posture remain unchanged and unimplemented by this phase. The next focused
   boundary should plan a bounded decision-time source-authority citation so
   reports can explain which fresh facts authorized resume without persisting
   raw facts.
   That boundary is now accepted in the
   [Decision-Time Authority Receipt Plan](docs/implementation-plans/proportional-governance-decision-time-authority-receipt-plan.md)
   and [focused plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_PLAN_REVIEW.md).
   The dedicated, payload-free, point-in-time, evidence-only receipt and opaque
   successful-outcome construction proof are now implemented and accepted in
   the [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_REPORT.md)
   and [focused maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_REVIEW.md).
   One additive wrapper may emit a trusted receipt only after the exact
   proof-enforced fresh-fact approval-resume path succeeds. Denial emits no
   receipt, serialized claims remain explicitly unverified, and the receipt is
   evidence rather than reusable authority.
   Dedicated WorkReport receipt-ID citation vocabulary is now implemented and
   accepted in the
   [citation plan](docs/implementation-plans/proportional-governance-decision-time-authority-receipt-work-report-citation-plan.md),
   [report](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_CITATION_REPORT.md),
   and [review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_CITATION_REVIEW.md).
   Pure trusted-receipt citation derivation is implemented and accepted in the
   [derivation plan](docs/implementation-plans/proportional-governance-decision-time-authority-receipt-work-report-citation-derivation-plan.md),
   [report](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_CITATION_DERIVATION_REPORT.md),
   and [review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_CITATION_DERIVATION_REVIEW.md).
   The helper validates a trusted in-memory receipt, copies only its stable ID,
   and applies existing citation privacy gates. It does not accept serialized
   unverified claims. Trusted receipt composition into terminal WorkReports is
   now implemented and accepted in
   the [WorkReport composition plan](docs/implementation-plans/proportional-governance-decision-time-authority-receipt-work-report-composition-plan.md),
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_COMPOSITION_REPORT.md),
   and [implementation review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_WORK_REPORT_COMPOSITION_REVIEW.md).
   The additive generator accepts the trusted receipt, validates its exact run
   and granted approval-event context, derives the citation inside the same
   call, and places it in decisions and approvals. Existing generators remain
   unchanged, so a caller cannot promote an arbitrary public citation to
   trusted provenance. The first explicit executor-result propagation boundary
   is now implemented and accepted in the
   [executor report propagation plan](docs/implementation-plans/proportional-governance-decision-time-authority-receipt-executor-report-propagation-plan.md)
   with its [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_EXECUTOR_REPORT_PROPAGATION_REPORT.md)
   and [focused implementation review](docs/concepts/PROPORTIONAL_GOVERNANCE_DECISION_TIME_AUTHORITY_RECEIPT_EXECUTOR_REPORT_PROPAGATION_REVIEW.md).
   It consumes only the trusted receipt-bearing approval result already emitted
   by the proof-enforced fresh-fact path, composes one in-memory report, and
   retains the complete decision, receipt, and report posture without changing
   approval semantics or generic executor/report defaults. The next durability
   boundary is planned in the
   [authority-receipt artifact-integrity plan](docs/implementation-plans/proportional-governance-authority-receipt-artifact-integrity-plan.md),
   with its [planning report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_INTEGRITY_PLAN_REPORT.md)
   and [focused plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_INTEGRITY_PLAN_REVIEW.md).
   The plan preserves the trusted receipt as write-only store input, keeps
   persisted reads explicitly unauthenticated and non-authorizing, and stages
   report-artifact referential integrity only after the receipt record/store
   boundary is reviewed. The persisted receipt-record model and
   transport-neutral store contract are now implemented and accepted in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_RECORD_STORE_MODEL_REPORT.md)
   and [focused maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_RECORD_STORE_MODEL_REVIEW.md).
   Create-only local filesystem persistence with exact duplicate reconciliation
   is now implemented and accepted in the
   [local-store report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_LOCAL_STORE_REPORT.md)
   and [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_LOCAL_STORE_REVIEW.md).
   The store publishes atomically under encoded stable identities, treats exact
   duplicates as idempotent, fails closed on corrupt or conflicting records,
   and returns only explicitly non-authorizing persisted claims. The explicit
   validation-only report-artifact referential-integrity helper is now
   implemented and accepted in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_INTEGRITY_REPORT.md)
   and [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_INTEGRITY_REVIEW.md).
   It resolves de-duplicated receipt citations through an explicit store,
   requires matching workflow/run identity, and fails closed on missing,
   corrupt, or mismatched persisted records. The explicit executor-adjacent
   receipt-persist and artifact-write composition boundary is accepted in the
   [artifact-write composition plan](docs/implementation-plans/proportional-governance-authority-receipt-artifact-write-composition-plan.md),
   with its [planning report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_WRITE_COMPOSITION_PLAN_REPORT.md)
   and [focused plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_WRITE_COMPOSITION_PLAN_REVIEW.md).
   The helper is now implemented and accepted in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_WRITE_COMPOSITION_REPORT.md)
   and [focused maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_ARTIFACT_WRITE_COMPOSITION_REVIEW.md).
   It consumes the trusted Core-owned receipt-bearing report
   result, constructs the artifact before writes, persists or exactly
   reconciles the receipt, validates receipt integrity, runs existing selected
   artifact gates, and writes or exactly reconciles the artifact. Completed
   workflow and approval truth must survive every later persistence failure;
   persisted receipts remain truthful evidence and never reusable authority.
   Automatic persistence, default executor composition,
   schemas, CLI/UI behavior, provider execution, OpenShell, SideEffects, writes,
   hosted expansion, and default changes remain later phases.
   The first complete explicit approval-resume closure is now implemented and
   accepted in the
   [approval-artifact composition plan](docs/implementation-plans/proportional-governance-authority-receipt-approval-artifact-composition-plan.md),
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_APPROVAL_ARTIFACT_COMPOSITION_REPORT.md),
   and [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_AUTHORITY_RECEIPT_APPROVAL_ARTIFACT_COMPOSITION_REVIEW.md).
   One Core-owned call now performs proof-enforced fresh-fact approval resume,
   trusted authority-receipt derivation, terminal receipt-citing WorkReport
   generation, receipt persistence, referential-integrity and selected
   artifact gates, and report-artifact persistence. Pre-decision failures
   return before approval mutation; later report or persistence failures retain
   the truthful terminal decision in the bounded result. The API remains
   explicit, local, opt-in, and store-injected. It does not change executor or
   CLI defaults, make persistence automatic for existing paths, invoke a
   provider, execute a SideEffect, or authorize another mutation family.
   The first real product consumer is now planned in the
   [Selected Local Project Consumer Plan](docs/implementation-plans/proportional-governance-selected-local-project-consumer-plan.md),
   with its [planning report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_PLAN_REPORT.md)
   and [focused plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_PLAN_REVIEW.md).
   The selected path is the existing project-declared authoritative local
   project-validation route, not a generic executor default. Implementation
   began with a Core-owned fact-source bridge and test-only equivalence matrix;
   the selected-consumer API followed as a separately reviewed phase, while
   CLI adoption remains later. The CLI must not supply authority-bearing facts or source
   registration, and the existing accepted path remains available until exact
   success, failure, approval, retry, and privacy equivalence is proven. The
   private Core-owned bridge and test-only equivalence matrix are now
   implemented and accepted in the
   [bridge report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROFILE_FACT_SOURCE_BRIDGE_REPORT.md)
   and [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROFILE_FACT_SOURCE_BRIDGE_REVIEW.md).
   It executes the canonical check once, derives the selected check fact inside
   Core, uses a fixed source registration, and fails closed if the complete
   source-backed assessment differs from the existing authoritative
   reassessment. The additive selected-consumer composition API is now
   implemented in
   [its implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_REPORT.md).
   Its [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_REVIEW.md)
   found one blocker: selected-consumer evaluation time remained caller-authored.
   The focused blocker fix now removes evaluation time from both public selected
   request types and obtains a fresh timestamp inside Core for initial routing
   and each decision call. The
   [blocker-fix review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_BLOCKER_FIX_REVIEW.md)
   accepts the fix, so the composition is ready to merge and CLI adoption may
   be planned separately. The implementation owns the fixed Core fact source, requires
   approval-presentation proof before rechecking, invalidates changed relevant
   definitions, preserves distinct aggregate and workflow approval gates, and
   reuses trusted receipt and report-artifact closure. Existing executor and
   CLI paths remain unchanged; CLI adoption remains separate.
   CLI adoption is now documented in the
   [Selected Local Project Consumer CLI Adoption Plan](docs/implementation-plans/proportional-governance-selected-local-project-consumer-cli-adoption-plan.md)
   and its
   [planning report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_CLI_ADOPTION_PLAN_REPORT.md).
   The inventory found one required Core prerequisite: the selected fresh-run
   route must gain a report-composition adapter that reuses the same route and
   canonical check result before CLI cutover. The existing manifest-controlled
   `run` and `approve` command surface, output, activation, two-gate approval
   behavior, durable ordering, and artifact obligation remain the compatibility
   contract. The
   [focused plan review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_CLI_ADOPTION_PLAN_REVIEW.md)
   accepts the plan after requiring exact check-reference and approval-gate-kind
   projection, workflow-derived artifact and proof-marker gate parity, and
   truthful denial artifacts without a decision-time check rerun. The next
   implementation is the selected fresh-run report adapter only. A separate
   selected approval adoption envelope must be implemented and reviewed before
   CLI cutover. The selected fresh-run report adapter is now implemented in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROJECT_VALIDATION_REPORT_ADAPTER_REPORT.md).
   It composes terminal WorkReports from the exact same-call check reference,
   defers report generation while approval is pending, and does not rerun
   workflow skills. Its
   [focused review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROJECT_VALIDATION_REPORT_ADAPTER_REVIEW.md)
   found one blocker in existing-terminal reassessment: the adapter reruns the
   canonical check while replaying the original runtime-fact snapshot
   evaluation time as the new observation time. The blocker fix must select a
   fresh Core-owned reassessment time, compare stable semantic commitments to
   the durable original binding, preserve the original run binding, and fail
   closed on drift. That fix is now implemented in the
   [blocker-fix report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROJECT_VALIDATION_REPORT_ADAPTER_BLOCKER_FIX_REPORT.md):
   terminal reassessment uses a fresh Core-owned time, validates source/fact/
   assessment commitments semantically, returns only transient reassessment
   time alongside the original durable binding, and fails closed without event
   or skill replay when current facts drift. The selected approval adoption
   envelope and CLI cutover remain blocked pending focused blocker-fix review.
   The focused
   [blocker-fix review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_PROJECT_VALIDATION_REPORT_ADAPTER_BLOCKER_FIX_REVIEW.md)
   now accepts the provenance fix with no remaining blocker. The selected
   approval adoption envelope is now implemented in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_APPROVAL_ADOPTION_ENVELOPE_REPORT.md).
   It derives approval-gate kind from durable state, reruns the canonical check
   only for grants, cites the exact Core-produced check result, keeps
   non-terminal aggregate receipts transient, produces check-free truthful
   denial artifacts, and applies workflow-derived artifact gates at terminal
   closure. The focused
   [maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_APPROVAL_ADOPTION_ENVELOPE_REVIEW.md)
   accepts the envelope with no blocker. Combined selected CLI `run` and
   `approve` adoption is now implemented in the
   [implementation report](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_CLI_ADOPTION_REPORT.md).
   The declared run path uses the selected source-backed report adapter, and
   both aggregate and authored approval gates use one Core approval envelope.
   Existing commands, activation, output, event ordering, retry posture,
   ordinary workflow behavior, and artifact obligations remain the public
   compatibility boundary. The
   [focused maintainer review](docs/concepts/PROPORTIONAL_GOVERNANCE_SELECTED_LOCAL_PROJECT_CONSUMER_CLI_ADOPTION_REVIEW.md)
   accepts the cutover with no blocker and only test-depth follow-ups. No
   provider execution, write capability, hosted behavior, or generic runtime
   default is enabled. The post-cutover
   [Legacy Core API Compatibility Review](docs/concepts/PROPORTIONAL_GOVERNANCE_LEGACY_CORE_API_COMPATIBILITY_REVIEW.md)
   found that the older public explicit-fact route family accepted
   caller-authored authority and other route-driving facts without requiring
   the selected validated project activation. The bounded
   [Legacy Core API Retirement Report](docs/concepts/PROPORTIONAL_GOVERNANCE_LEGACY_CORE_API_RETIREMENT_REPORT.md)
   removes that caller-fact route, report, and approval family from the public
   preview surface. Core retains the common private enforcement machinery;
   Core-owned and selected project-validation consumers remain public and
   covered. Ordinary undeclared execution and CLI behavior are unchanged.
   Inference may recommend or escalate but may never weaken explicit workflow,
   policy, profile, authority, evidence/check, SideEffect, or steward minima.
   Product configuration should therefore be constraint-first rather than
   classifier-first: onboarding should derive roughly 90 percent of ordinary
   posture from validated repository, workflow, capability, authority,
   evidence/check, sensitivity, and SideEffect facts, while users and future
   stewards declare only unresolved constraints, minimums, and overrides.
   Pure inference is not sufficient for enforcement and cannot replace explicit
   authority or policy. Relevant definition or runtime-fact changes must
   invalidate the prior assessment and trigger deterministic reassessment.
   Operator presentation remains an independent concern: a local UI may show
   quiet-capture decisions live without changing their execution disposition,
   while a policy-required visible disclosure remains a durable obligation even
   when work does not pause. The first selected-path durable proof is now
   implemented in the
   [Visible-Disclosure Surface-Acceptance Proof Report](docs/concepts/PROPORTIONAL_GOVERNANCE_VISIBLE_DISCLOSURE_SURFACE_ACCEPTANCE_PROOF_REPORT.md):
   one payload-free event records that the injected local surface accepted the
   exact request before validation and skill execution, generic audit remains
   bounded, terminal reports cite the durable event, and CLI success is emitted
   only after persistence. It explicitly does not claim external delivery,
   human observation, acknowledgement, or exactly-once surface invocation. The
   focused review accepts the phase with no blocker. The lane must still prove
   broader onboarding, invalidation, and presentation boundaries before broadening
   proportional-governance defaults or treating additional provider mutations
   such as PR creation or Jira issue creation as automatic extensions of the
   GitHub comment sandbox.
4. **Approval/resume resolved-context TOCTOU: P0 fixed and accepted.** External
   dogfood review identified, and current-main inspection confirmed, that a
   granted approval can append decision/resume events before current workflow,
   skill, policy, and request-side execution context is proven to match the
   context that paused. Follow the
   [Approval Resume Resolved-Context Integrity Plan](docs/implementation-plans/approval-resume-resolved-context-integrity-plan.md).
   New approvals now carry a versioned payload-free commitment over the
   resolved workflow, skills, referenced policies, request-side checkpoint and
   hook posture, SideEffect input counts, and report-artifact policy posture.
   Every grant path rebuilds and compares that context before any grant-side
   mutation. Legacy missing commitments and changed context fail closed while
   denial remains available. Focused review found and fixed one path-leaking
   reconstruction-error boundary; the implementation is accepted with
   non-blocking follow-ups before its commitment becomes a run-bundle integrity
   root.
5. **Harden immutable run inputs before mutation expansion: explicit executor binding accepted.** Current runs bind
   workflow identity, version, schema version, and spec content hash and reject
   mismatched durable state. External dogfood review correctly identified that
   this is not yet a self-contained immutable run bundle. After the read-only
   projection review, plan the exact validated workflow, policy, skill,
   governance, and configuration references required for later inspection and
   safe replay. The boundary is defined in the
   [Immutable Run Bundle Boundary Plan](docs/implementation-plans/immutable-run-bundle-boundary-plan.md):
   a payload-free manifest plus content-addressed canonical validated workflow,
   skill, and policy records and explicit execution/handler posture. Do not
   claim executable replay or handler attestation before those later boundaries
   are implemented and reviewed. The core manifest model is accepted in
   [Immutable Run Bundle Core Model Review](docs/concepts/IMMUTABLE_RUN_BUNDLE_CORE_MODEL_REVIEW.md);
   The canonical workflow, skill, and policy definition-record model is
   implemented in [Immutable Run Bundle Definition Record Model Report](docs/concepts/IMMUTABLE_RUN_BUNDLE_DEFINITION_RECORD_MODEL_REPORT.md)
   and accepted with non-blocking follow-ups in
   [Immutable Run Bundle Definition Record Model Review](docs/concepts/IMMUTABLE_RUN_BUNDLE_DEFINITION_RECORD_MODEL_REVIEW.md).
   The pure in-memory bundle builder is implemented in
   [Immutable Run Bundle Builder Report](docs/concepts/IMMUTABLE_RUN_BUNDLE_BUILDER_REPORT.md).
   It revalidates a loaded project, selects one workflow plus its resolved
   skills and referenced policies, sources hashes from `LoadedSpec`, and
   returns canonical records with a matching manifest without persistence or
   runtime mutation. The builder is accepted with non-blocking follow-ups in
   [Immutable Run Bundle Builder Review](docs/concepts/IMMUTABLE_RUN_BUNDLE_BUILDER_REVIEW.md).
   The create-only local immutable store is now implemented. Canonical records
   are addressed by their canonical-record hashes and may be reused
   idempotently; one create-only manifest address per run prevents silent
   rebinding. A private store envelope commits the exact canonical-record hashes
   selected for the accepted source-hash manifest references. Complete reads
   validate both identities and fail closed on missing, corrupt, mismatched, or
   ambiguous storage. The manifest envelope is the commit marker, so a failed
   publication cannot create a partially bundled run; harmless unreferenced
   immutable records may remain. Focused maintainer review accepts this storage
   boundary with non-blocking follow-ups. The first explicit opt-in executor
   path is now implemented: it prepares and validates the run, publishes or
   verifies the complete immutable bundle before `RunCreated`, and binds the
   bundle ID, bundle version, and integrity root into durable run identity.
   Exact retries rehydrate the bound run without duplicate execution;
   rebinding, legacy unbundled use through the bundle-required path, and bundle
   persistence failure fail closed. Existing executor APIs and legacy run
   readability remain unchanged. Focused review found and fixed a changed-retry
   posture acceptance bug, then accepted the binding with non-blocking
   follow-ups. Default bundle creation, executable replay, handler/check
   attestation, CLI/schema exposure, scoped authority, and new provider
   mutation families remain unimplemented.
6. **Define scoped runtime authority and capability projection.** After the
   resolved-context and immutable-run boundaries are accepted, follow the
   [Scoped Runtime Authority And Capability Projection Plan](docs/implementation-plans/scoped-runtime-authority-capability-projection-plan.md).
   The first model-only capability-grant and availability slice is implemented
   in [Capability Grant And Availability Core Model Report](docs/concepts/CAPABILITY_GRANT_AVAILABILITY_CORE_MODEL_REPORT.md).
   Its maintainer review found a source-of-truth blocker: the availability
   record can currently assert authority outcomes without carrying or
   validating authority proof. The required blocker fix is documented in
   [Capability Grant And Availability Core Model Review](docs/concepts/CAPABILITY_GRANT_AVAILABILITY_CORE_MODEL_REVIEW.md)
   and fixed in [Capability Grant And Availability Core Model Blocker Fix Report](docs/concepts/CAPABILITY_GRANT_AVAILABILITY_CORE_MODEL_BLOCKER_FIX_REPORT.md).
   The fix restricts availability records to inventory/connectivity facts and
   is accepted in [Capability Grant And Availability Core Model Blocker Fix Review](docs/concepts/CAPABILITY_GRANT_AVAILABILITY_CORE_MODEL_BLOCKER_FIX_REVIEW.md).
   The pure capability resolution helper is implemented in
   [Capability Resolution Helper Report](docs/concepts/CAPABILITY_RESOLUTION_HELPER_REPORT.md)
   and reviewed in
   [Capability Resolution Helper Review](docs/concepts/CAPABILITY_RESOLUTION_HELPER_REVIEW.md).
   The review found one wire-invariant blocker, fixed in
   [Capability Resolution Helper Blocker Fix Report](docs/concepts/CAPABILITY_RESOLUTION_HELPER_BLOCKER_FIX_REPORT.md).
   The fix is accepted in
   [Capability Resolution Helper Blocker Fix Review](docs/concepts/CAPABILITY_RESOLUTION_HELPER_BLOCKER_FIX_REVIEW.md).
   The helper resolves explicit availability,
   grants, actor, resource, workflow, run, step, harness, sensitivity,
   prerequisite, and evaluation-time posture without runtime mutation.
   Availability alone never authorizes, and referenced policy, approval,
   evidence, or check prerequisites remain independent evaluation obligations.
   The bounded capability request model and pure review-only projection are now
   implemented in
   [Capability Request Review Projection Report](docs/concepts/CAPABILITY_REQUEST_REVIEW_PROJECTION_REPORT.md).
   Requests always carry explicit `not_granted` authority posture, reject
   already-authorized resolutions, and cannot activate connectors, expose
   tools, resume runs, or invoke providers. Review projections retain the
   ordered source resolution reasons and fail closed unless their deterministic
   review actions match those reasons. They remain non-authoritative snapshots;
   any future grant issuance or runtime use must resolve current authority from
   fresh explicit inputs rather than trusting a request or projection.
   Focused review found two semantic-binding blockers: request scope was not
   bound to resolution context, and projection posture did not prove its reasons
   were legal. The blocker fix now carries validated actor, capability,
   resource, workflow, run, step, harness, and sensitivity context in every
   resolution; requests require exact context equality; and resolutions plus
   projections share canonical posture/reason validation. Freshness and
   time-of-use re-resolution remain later runtime obligations. Focused
   re-review accepts the fix with non-blocking follow-ups. Pure step-scoped
   capability projection is now implemented in
   [Step-Scoped Capability Projection Report](docs/concepts/STEP_SCOPED_CAPABILITY_PROJECTION_REPORT.md).
   It filters fresh, exact-context capability resolutions into a deterministic
   payload-free set of authorized references for one actor, workflow, run,
   step, and optional harness. Each serialized entry retains its validated
   authorized source resolution, so grant or context substitution fails closed.
   This remains a non-executing model/helper boundary: it does not load tools,
   invoke providers, persist authority, or make a projection sufficient for
   time-of-use authorization.
   Focused review accepts this phase with non-blocking runtime freshness and
   immutable-source follow-ups in
   [Step-Scoped Capability Projection Review](docs/concepts/STEP_SCOPED_CAPABILITY_PROJECTION_REVIEW.md).
   Governed context-access planning is documented in the
   [Governed Context Access Projection Plan](docs/implementation-plans/governed-context-access-projection-plan.md).
   Focused plan review found and corrected three blockers: access-level
   capability mapping was open, serialized gaps were not bound to the complete
   candidate set, and the first stable-target set was deferred to
   implementation. The corrected plan fixes exact capability and resource
   mapping, retains the complete evaluated candidate set for wire
   recomputation, and limits the first model to existing typed Core IDs.
   [Focused review](docs/concepts/GOVERNED_CONTEXT_ACCESS_PROJECTION_PLAN_REVIEW.md)
   accepts the plan. The model-only implementation is now complete in
   [Governed Context Access Projection Report](docs/concepts/GOVERNED_CONTEXT_ACCESS_PROJECTION_REPORT.md).
   It projects only authorized stable references and fixed bounded metadata for
   one exact actor, workflow, run, step, and optional harness. The serialized
   model retains the complete evaluated candidate set and recomputes exact
   entries and bounded gaps. Knowing, citing, or projecting a reference still
   does not authorize target dereference. No source or target payload access,
   runtime consumption, persistence, events, receipts, schemas, SDKs, CLI
   behavior, providers, sandbox integration, SideEffect execution, or writes
   are implemented. Focused review found and corrected two blockers:
   standalone entries could retain unavailable targets, and default enum
   deserialization could echo rejected wire values. The corrected phase is
   accepted with non-blocking follow-ups in
   [Governed Context Access Projection Review](docs/concepts/GOVERNED_CONTEXT_ACCESS_PROJECTION_REVIEW.md).
   Candidate completeness is enforced relative to the supplied candidate set,
   not asserted as global repository or store discovery. Required-context
   contract consumption planning is complete in the
   [Required Context Contract Consumption Plan](docs/implementation-plans/required-context-contract-consumption-plan.md)
   and accepted in its
   [focused plan review](docs/concepts/REQUIRED_CONTEXT_CONTRACT_CONSUMPTION_PLAN_REVIEW.md).
   The plan requires exact typed target and access-level matching, immutable
   contract binding, required-gap blocking, optional-gap disclosure, and
   rejection of undeclared projected context. Existing name-only harness
   context declarations are not silently reinterpreted as enforceable
   authority. The core model and pure helper are now implemented in the
   [Required Context Contract Consumption Report](docs/concepts/REQUIRED_CONTEXT_CONTRACT_CONSUMPTION_REPORT.md).
   The implementation binds canonical typed requirements to a versioned harness
   contract content hash, consumes only exact same-context projections, blocks
   required gaps, retains optional gaps, and rejects ambient extra context. It
   remains payload-free and does not grant authority, dereference targets,
   integrate with the executor, persist results, emit events, expose schemas or
   CLI behavior, invoke providers or sandboxes, or enable writes. Focused review
   found one blocker: projections were mutually consistent but were not bound to
   an independently declared execution context. The
   [blocker-fix report](docs/concepts/REQUIRED_CONTEXT_CONTRACT_CONSUMPTION_BLOCKER_FIX_REPORT.md)
   documents the correction: consumption now retains an explicit actor,
   workflow, run, step, harness, and evaluation time and requires every
   projection to match it. Focused re-review accepts the correction in
   [Required Context Contract Consumption Blocker Fix Review](docs/concepts/REQUIRED_CONTEXT_CONTRACT_CONSUMPTION_BLOCKER_FIX_REVIEW.md).
   Immutable-run binding and time-of-use re-resolution are now planned in
   [Required Context Immutable-Run Binding And Time-Of-Use Plan](docs/implementation-plans/required-context-immutable-run-time-of-use-plan.md).
   The plan keeps the current consumption result explicitly non-authoritative
   for dereference, binds the exact contract and execution scope to a validated
   stored bundle root, and requires fresh same-call capability resolution and
   projection reconstruction before future use. Focused plan review accepts
   the boundary in
   [Required Context Immutable-Run And Time-Of-Use Plan Review](docs/concepts/REQUIRED_CONTEXT_IMMUTABLE_RUN_TIME_OF_USE_PLAN_REVIEW.md).
   The required-context immutable execution-binding core model is now
   implemented in the
   [Required Context Immutable Execution Binding Report](docs/concepts/REQUIRED_CONTEXT_IMMUTABLE_EXECUTION_BINDING_REPORT.md).
   It derives workflow and run identity from a validated stored bundle, proves
   the exact step exists in the canonical frozen workflow, commits actor,
   harness contract identity/version/hash, sensitivity, and binding time, and
   detects serialized substitution without retaining payloads. It is not
   authority, a dereference lease, time-of-use resolution, executor
   integration, persistence, an event, a provider call, sandbox execution, or
   a write. Focused maintainer review accepts the phase with non-blocking
   known-vector and future-consumer provenance follow-ups in
   [Required Context Immutable Execution Binding Review](docs/concepts/REQUIRED_CONTEXT_IMMUTABLE_EXECUTION_BINDING_REVIEW.md).
   The next bounded phase is current authority fact-set planning. It must
   define the complete validated grant, revocation, expiry, availability,
   policy, approval, evidence, check, sensitivity, and SideEffect inputs before
   an authoritative same-call time-of-use result can be implemented. That
   planning boundary is now documented in the
   [Required Context Current Authority Fact-Set Plan](docs/implementation-plans/required-context-current-authority-fact-set-plan.md).
   Focused review accepts the plan with implementation guardrails in
   [Required Context Current Authority Fact-Set Plan Review](docs/concepts/REQUIRED_CONTEXT_CURRENT_AUTHORITY_FACT_SET_PLAN_REVIEW.md).
   The first recommended implementation is the fact-set core model only. It
   must not expose authorization or let arbitrary wire values confer trusted
   completeness; an authoritative time-of-use result remains deferred. The
   model-only implementation is now complete in the
   [Required Context Current Authority Fact-Set Report](docs/concepts/REQUIRED_CONTEXT_CURRENT_AUTHORITY_FACT_SET_REPORT.md).
   It derives the complete query set from the exact contract, commits supplied
   source, grant, and availability inventories, and rejects duplicate,
   out-of-query, incomplete, or tampered records. Claimed completeness remains
   non-authoritative until a future Core-owned source proves it. Focused
   maintainer review accepts the phase after adding the required fixed v1 hash
   vector and framing regression in
   [Required Context Current Authority Fact-Set Review](docs/concepts/REQUIRED_CONTEXT_CURRENT_AUTHORITY_FACT_SET_REVIEW.md).
   The next bounded phase is a Core-owned in-memory current-authority source
   model for tests only. It must own a complete bounded inventory and answer
   the exact derived query without making arbitrary caller slices
   authoritative. That boundary is now specified in the
   [Current Authority In-Memory Source Plan](docs/implementation-plans/current-authority-in-memory-source-plan.md)
   and its
   [planning report](docs/concepts/CURRENT_AUTHORITY_IN_MEMORY_SOURCE_PLAN_REPORT.md).
   Focused review accepts the corrected private source boundary in
   [Current Authority In-Memory Source Plan Review](docs/concepts/CURRENT_AUTHORITY_IN_MEMORY_SOURCE_PLAN_REVIEW.md).
   The first implementation is now complete in the
   [Current Authority In-Memory Source Report](docs/concepts/CURRENT_AUTHORITY_IN_MEMORY_SOURCE_REPORT.md).
   It remains private, test-only, synchronous, and incapable of returning
   readiness or dereference authority. Focused implementation review accepts
   the source trust, completeness, selection, determinism, privacy, and
   non-authority boundaries in the
   [Current Authority In-Memory Source Review](docs/concepts/CURRENT_AUTHORITY_IN_MEMORY_SOURCE_REVIEW.md).
   Pure same-call time-of-use resolver planning is complete in the
   [Current Authority Same-Call Time-Of-Use Resolver Plan](docs/implementation-plans/current-authority-same-call-time-of-use-resolver-plan.md)
   and its
   [planning report](docs/concepts/CURRENT_AUTHORITY_SAME_CALL_TIME_OF_USE_RESOLVER_PLAN_REPORT.md).
   The plan preserves the accepted trust boundary: the public caller-owned
   fact-set commitment cannot confer readiness. The first implementation stays
   private and test-only, owns complete grant, availability, and context
   reference inventories, and composes capability resolution, context
   projection, and required-context consumption in one non-reusable call.
   Unresolved policy, approval, evidence, or check prerequisites never project
   authority: required obligations block, while optional obligations remain
   explicit non-blocking gaps. Focused review accepts that boundary in the
   [Current Authority Same-Call Time-Of-Use Resolver Plan Review](docs/concepts/CURRENT_AUTHORITY_SAME_CALL_TIME_OF_USE_RESOLVER_PLAN_REVIEW.md).
   The private test-only implementation is now complete and documented in the
   [Current Authority Same-Call Time-Of-Use Resolver Report](docs/concepts/CURRENT_AUTHORITY_SAME_CALL_TIME_OF_USE_RESOLVER_REPORT.md).
   It queries complete private authority and reference inventories, invokes
   existing capability resolution, rebuilds projections, and reruns
   required-context consumption in one non-reusable call. The next bounded
   phase was accepted in the
   [Current Authority Same-Call Time-Of-Use Resolver Review](docs/concepts/CURRENT_AUTHORITY_SAME_CALL_TIME_OF_USE_RESOLVER_REVIEW.md).
   The next bounded phase is production current-authority source boundary
   planning only. That boundary is now specified in the
   [Production Current-Authority Source Boundary Plan](docs/implementation-plans/production-current-authority-source-boundary-plan.md)
   and its
   [planning report](docs/concepts/PRODUCTION_CURRENT_AUTHORITY_SOURCE_BOUNDARY_PLAN_REPORT.md).
   The plan requires Core-owned source registration, exact-query completeness,
   one coherent snapshot or high-watermark, explicit freshness, fail-closed
   concurrency, and stable non-leaking failures. Focused review accepts the
   plan after clarifying that an opaque watermark proves identity/change, not
   monotonic ordering, and that Core-owned freshness policy must cap any
   source validity claim. The first model-only boundary is now implemented in
   the
   [Production Current-Authority Source Boundary Model Report](docs/concepts/PRODUCTION_CURRENT_AUTHORITY_SOURCE_BOUNDARY_MODEL_REPORT.md).
   It defines bounded source identity and registration commitments, exact
   immutable request commitments, coherent payload-free snapshots, opaque
   watermark identity, optional source-defined generation, completeness,
   consistency, stricter-of-source-and-Core freshness, and stable failure
   posture. Public model construction does not authenticate a source or confer
   readiness. Focused review accepts the model in the
   [Production Current-Authority Source Boundary Model Review](docs/concepts/PRODUCTION_CURRENT_AUTHORITY_SOURCE_BOUNDARY_MODEL_REVIEW.md).
   The private registered-source interface proof with one in-memory aggregate
   source is now implemented in the
   [Registered Current-Authority Source Interface Proof Report](docs/concepts/REGISTERED_CURRENT_AUTHORITY_SOURCE_INTERFACE_PROOF_REPORT.md).
   A Core-owned private constructor binds registration to one canonical
   complete grant, availability, and governed-context-reference inventory.
   One exact immutable binding and contract request returns either one
   coherent payload-free snapshot commitment or one bounded source failure.
   The interface remains private and cannot confer readiness or dereference
   targets. Focused source-interface review accepts the proof in the
   [Registered Current-Authority Source Interface Proof Review](docs/concepts/REGISTERED_CURRENT_AUTHORITY_SOURCE_INTERFACE_PROOF_REVIEW.md).
   Private registered-source and same-call resolver composition is now
   implemented in the
   [Registered Current-Authority Source Resolver Composition Report](docs/concepts/REGISTERED_CURRENT_AUTHORITY_SOURCE_RESOLVER_COMPOSITION_REPORT.md).
   One Core-owned call now keeps the selected source records and coherent
   source snapshot together, constructs the exact fact set, reruns capability
   resolution, rebuilds step-scoped context projections, and consumes the
   exact required-context contract. Source failure short-circuits resolution;
   unresolved prerequisites and required context gaps block. The result is
   private, payload-free, and not a reusable authorization handle. Focused
   maintainer review accepts the source-backed assessment semantics in the
   [Registered Current-Authority Source Resolver Composition Review](docs/concepts/REGISTERED_CURRENT_AUTHORITY_SOURCE_RESOLVER_COMPOSITION_REVIEW.md).
   One-time-use and replay posture is now specified in the
   [Current-Authority One-Time-Use And Replay Posture Plan](docs/implementation-plans/current-authority-one-time-use-replay-posture-plan.md)
   and its
   [planning report](docs/concepts/CURRENT_AUTHORITY_ONE_TIME_USE_REPLAY_POSTURE_PLAN_REPORT.md).
   The plan rejects reusable TTL-based authority tokens. It requires a private
   Core-owned resolve-and-use call, a non-cloneable and non-serializable
   borrowed use capability, fresh source resolution for every use, retry,
   approval resume, and worker restart, and explicit future persistence before
   any claim of durable replay prevention. Focused maintainer review accepts
   the plan in the
   [Current-Authority One-Time-Use And Replay Posture Plan Review](docs/concepts/CURRENT_AUTHORITY_ONE_TIME_USE_REPLAY_POSTURE_PLAN_REVIEW.md).
   The private same-call use boundary is now implemented with one Core-owned
   bounded `FnOnce` consumer and no generic repeatable authority methods. It
   reruns registered-source resolution for every call, invokes the consumer
   only for `Ready`, keeps blocked and source-failure paths non-invoking, and
   preserves explicit failed and ambiguous consumer outcomes. This proves
   same-call non-reuse only; it does not claim durable replay prevention or
   consumer idempotency. Focused maintainer review accepts the boundary with a
   non-blocking requirement that any later real consumer remain one concrete
   Core-owned operation rather than a broadened generic callback. Direct
   negative-path and fixed-vector hardening is now implemented and accepted.
   Use-boundary tests prove that expired or revoked grants, unresolved
   prerequisites, coherent changed contract/binding pairs, and mismatched
   contracts block before consumer invocation. A stable bounded outcome vector
   covers success, blocked, stale-source, and ambiguous completion without
   exposing payloads. See the
   [hardening report](docs/concepts/CURRENT_AUTHORITY_USE_BOUNDARY_HARDENING_REPORT.md)
   and [review](docs/concepts/CURRENT_AUTHORITY_USE_BOUNDARY_HARDENING_REVIEW.md).
   Planning for the first concrete Core-owned read-only consumer is now
   documented in the
   [Current-Authority WorkReport Artifact Metadata Read Plan](docs/implementation-plans/current-authority-work-report-artifact-metadata-read-plan.md).
   The selected first consumer is a private exact-target read of bounded
   `WorkReport` artifact metadata through an explicit caller-supplied store.
   It must resolve current authority and consume the exact required-context
   contract in the same call before the store is reachable, return no report
   body, and expose no generic authority callback. The planning record is in
   the
   [Current-Authority WorkReport Artifact Metadata Read Plan Report](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_ARTIFACT_METADATA_READ_PLAN_REPORT.md).
   The plan is accepted in the
   [Current-Authority WorkReport Artifact Metadata Read Plan Review](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_ARTIFACT_METADATA_READ_PLAN_REVIEW.md);
   the private implementation is now complete in the
   [Current-Authority WorkReport Artifact Metadata Read Report](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_ARTIFACT_METADATA_READ_REPORT.md).
   One Core-owned call validates the exact required bounded-metadata target,
   freshly resolves registered current authority, touches an explicit
   `WorkReportArtifactStore` only after readiness, reads at most one exact
   artifact, and returns only report ID, run ID, terminal status, and
   sensitivity. Blocked and source-failure paths perform zero store reads;
   report bodies, generic authority callbacks, and public APIs do not escape.
   Focused implementation review accepts the phase in the
   [Current-Authority WorkReport Artifact Metadata Read Review](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_ARTIFACT_METADATA_READ_REVIEW.md).
   The operation remains private; no broader authority consumer is authorized.
   Production time-of-use readiness, executor integration, persistence
   changes, providers, OpenShell, sandbox execution, SideEffects, and writes
   remain deferred. Return sequencing to the active proportional-governance
   and quiet-success lane.
   The first private proportional-governance runtime composition is now
   implemented in the
   [Current-Authority Proportional-Governance Runtime Composition Report](docs/concepts/CURRENT_AUTHORITY_PROPORTIONAL_GOVERNANCE_RUNTIME_COMPOSITION_REPORT.md).
   One closed single-step Core route rejects caller-preclassified authority,
   binds the exact actor/workflow/run/step/harness contract, freshly resolves
   registered current authority, and injects `Sufficient` only inside the
   same-call executor consumer. Blocked and stale authority never reach the
   governance route. The CLI compatibility path still supplies a hardcoded
   authority fact and is not yet switched because no reviewed production
   local current-authority source/configuration boundary exists. Focused
   review accepts the private bridge in the
   [Current-Authority Proportional-Governance Runtime Composition Review](docs/concepts/CURRENT_AUTHORITY_PROPORTIONAL_GOVERNANCE_RUNTIME_COMPOSITION_REVIEW.md).
   The first production local source for the closed project-validation profile
   is now implemented in the
   [Local Project Authority Source Runtime Composition Report](docs/concepts/LOCAL_PROJECT_AUTHORITY_SOURCE_RUNTIME_COMPOSITION_REPORT.md).
   Project-declared execution no longer trusts a CLI-preclassified authority
   fact. Core verifies the validated declaration captured in the immutable run
   bundle and derives sufficient authority for fresh execution and approval
   reassessment. Focused review accepts the phase in the
   [Local Project Authority Source Runtime Composition Review](docs/concepts/LOCAL_PROJECT_AUTHORITY_SOURCE_RUNTIME_COMPOSITION_REVIEW.md).
   The standalone runtime `--authoritative-governance` compatibility flag is
   now retired for `run` and `approve`. Those commands derive authoritative
   execution only from the validated project declaration and immutable run
   activation. The same named `init-repo-governance` scaffold option remains
   available because it writes that declaration rather than asserting
   per-command authority. See the
   [Authoritative Runtime Flag Retirement Report](docs/concepts/AUTHORITATIVE_RUNTIME_FLAG_RETIREMENT_REPORT.md)
   and
   [Review](docs/concepts/AUTHORITATIVE_RUNTIME_FLAG_RETIREMENT_REVIEW.md).
   The first local unsigned authority-receipt model is now implemented in the
   [Local Unsigned Authority Receipt Report](docs/concepts/LOCAL_UNSIGNED_AUTHORITY_RECEIPT_REPORT.md)
   and
   [Review](docs/concepts/LOCAL_UNSIGNED_AUTHORITY_RECEIPT_REVIEW.md).
   The first internal Core-owned read-only receipt producer is now implemented
   and accepted in the
   [Current-Authority WorkReport Metadata Receipt Production Report](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_METADATA_RECEIPT_PRODUCTION_REPORT.md)
   and
   [Review](docs/concepts/CURRENT_AUTHORITY_WORK_REPORT_METADATA_RECEIPT_PRODUCTION_REVIEW.md).
   It is opt-in and issues a trusted receipt only after the existing exact
   WorkReport artifact bounded-metadata read succeeds. The receipt binds the
   immutable execution context, exact requirement and grant, fresh source
   commitments, operation kind, and a payload-free operation-outcome
   commitment. Not-found, blocked, stale, source-failure, store-failure, and
   inconsistent paths issue no receipt. The prior non-receipt read remains
   unchanged. Serialized input still becomes an explicitly unverified claim
   with no conversion into trusted evidence. Receipts remain point-in-time,
   local unsigned, payload-free, and explicitly non-authorizing. No public or
   executor producer, persistence, events, provider behavior, OpenShell
   integration, sandbox execution, SideEffect execution, or writes are
   authorized.
   The authority foundation provides validated scoped grants, lifecycle and delegation posture,
   prerequisite references, sensitivity/redaction bounds, and explicit
   availability vocabulary without runtime consumption. Continue with the
   step-scoped tool/context
   projection, and receipt enforcement in small reviewed phases before broader
   mutation families. This lane must reuse policy, approval, SideEffect,
   EvidenceReference, proportional-governance, and Composable Harness
   foundations; it must not turn Workflow OS into an agent platform, memory
   system, hosted control plane, or generic MCP gateway.
7. **Prove real checks before broader expansion.** External dogfood feedback
   correctly distinguishes mock or caller-asserted success from independent
   engineering evidence. The next cross-cutting phase is independent check
   attestation, planned in the
   [Independent Local Check Attestation Plan](docs/implementation-plans/independent-local-check-attestation-plan.md):
   bind check identity, invocation, structured result,
   provenance, freshness, and immutable run context without storing raw command
   output or treating a mock handler as proof. Governed context-access planning
   remains next inside the separate authority lane. The first check-attestation
   core model is implemented as explicitly unverified requirement, source,
   assurance, freshness, and payload-free binding vocabulary. The planning
   phase is accepted in
   [Independent Local Check Attestation Plan Review](docs/concepts/INDEPENDENT_LOCAL_CHECK_ATTESTATION_PLAN_REVIEW.md).
   A separately reviewed verifier remains required before any record can claim
   accepted independent proof. Focused model review found deterministic-binding
   blockers. The focused fix now removes caller-chosen attestation identity from
   proof identity and binds the complete requirement fingerprint; focused fix
   review accepts both corrections. Pure verifier planning is documented in the
   [Independent Local Check Attestation Verifier Plan](docs/implementation-plans/independent-local-check-attestation-verifier-plan.md).
   Focused review found that current immutable bundles do not freeze the local
   check command contract or trusted handler implementation identity. The
   planning blocker fix now defines a separate content-addressed pre-execution
   binding for the canonical command contract, Core-derived registered-handler
   selection metadata and honest posture, and effective execution policy. Focused
   re-review accepts that correction. The immutable local-check execution
   binding core model is now implemented and phase-level review accepts it with
   non-blocking provenance follow-ups. It provides canonical command and effective
   policy commitments, typed handler selection metadata, honest
   registered-unattested posture, safe serde/Debug behavior, and focused tests.
   The pure verifier is implemented and accepted after its stored-bundle
   integrity blocker was fixed. The first explicit runtime-composition slice is
   now documented in the
   [DocsCheck Attestation Runtime Composition Plan](docs/implementation-plans/docs-check-attestation-runtime-composition-plan.md).
   Focused review found planning blockers in observation-time ownership and
   typed no-proof eligibility semantics. The planning fix now assigns all time
   sampling to a helper-owned injected clock and requires typed requirement
   eligibility before verifier invocation. Focused re-review accepts the
   corrected plan. One explicit crate-internal in-memory `DocsCheck`
   attestation composition helper is now implemented and documented in the
   [DocsCheck Attestation Runtime Composition Report](docs/concepts/DOCS_CHECK_ATTESTATION_RUNTIME_COMPOSITION_REPORT.md).
   It freezes exact stored-run, command, handler, policy, and invocation context
   before process execution; derives result, observation, candidate, and proof
   inside Core; and returns honest no-proof outcomes for ineligible statuses.
   Phase-level review found an immutable attribution blocker: step and skill
   identity were caller-selected rather than resolved from the stored canonical
   records. The focused fix now removes caller-supplied skill identity and
   derives it from the selected stored workflow step and exact skill record.
   Focused re-review accepts the fix; explicit consumer integration planning is
   now documented in the
   [DocsCheck Attestation Consumer Integration Plan](docs/implementation-plans/docs-check-attestation-consumer-integration-plan.md).
   The first proposed consumer is a crate-private same-call gate wrapper that
   preserves the structured result, reevaluates freshness, and cannot import or
   cache accepted proof. Focused plan review found blockers in freshness
   disposition and proof reuse. The focused correction now treats expiry as
   typed not-satisfaction, invalid time as error, and exposes only a proof
   commitment after same-call consumption. Focused re-review accepts the
   correction. The crate-private same-call gate is now implemented and
   documented in the
   [DocsCheck Attestation Consumer Integration Report](docs/concepts/DOCS_CHECK_ATTESTATION_CONSUMER_INTEGRATION_REPORT.md).
   It preserves the structured result, returns typed satisfied/not-satisfied
   disposition, reevaluates maximum-age freshness at consumption, and exposes
   only a bounded proof fingerprint after satisfaction. Phase-level review
   accepts the gate with non-blocking follow-ups in the
   [DocsCheck Attestation Consumer Integration Review](docs/concepts/DOCS_CHECK_ATTESTATION_CONSUMER_INTEGRATION_REVIEW.md).
   One explicit proportional-governance reassessment mapping is now planned in
   the
   [DocsCheck Attestation Proportional-Governance Integration Plan](docs/implementation-plans/docs-check-attestation-proportional-governance-integration-plan.md).
   It maps satisfied proof, deterministic check failure, and stale required
   proof into a bounded evidence/check contribution. Focused plan review found
   that one leaf check cannot safely replace the aggregate workload fact
   without proving complete obligation coverage. A focused planning blocker
   fix now stops the first implementation at a requirement-scoped contribution
   and keeps aggregate reassessment blocked until an authoritative exact
   obligation set and fail-closed aggregator exist. Focused re-review accepts
   that correction and requires a dedicated
   private leaf-posture type. The requirement-scoped contribution wrapper is
   now implemented and documented in the
   [DocsCheck Attestation Governance Contribution Report](docs/concepts/DOCS_CHECK_ATTESTATION_GOVERNANCE_CONTRIBUTION_REPORT.md).
   It binds leaf posture to exact immutable bundle, step, and requirement
   identity without producing aggregate satisfaction. Phase-level review
   accepts the implementation with non-blocking wrapper-level test-depth
   follow-ups in the
   [DocsCheck Attestation Governance Contribution Review](docs/concepts/DOCS_CHECK_ATTESTATION_GOVERNANCE_CONTRIBUTION_REVIEW.md).
   Authoritative obligation-set and complete-coverage aggregation planning is
   now documented in the
   [Evidence And Check Obligation-Set Aggregation Plan](docs/implementation-plans/evidence-check-obligation-set-aggregation-plan.md).
   It separates safe onboarding recommendations from authoritative canonical
   declarations, defines exact fail-closed coverage, and keeps the first model
   implementation private and unwired. Focused plan review found blockers: an
   explicitly supplied set cannot produce authoritative-looking aggregate
   posture, and v1 must be narrowed to the accepted local-check attestation
   family. The focused correction now separates non-authoritative structural
   coverage from future authoritative aggregate posture, narrows v1, and
   defines empty-set, optional-failure, and private leaf-adaptation semantics.
   Focused re-review accepts the correction. The private local-check candidate
   model and pure structural evaluator are now implemented and documented in
   the
   [Local Check Governance Structural Coverage Report](docs/concepts/LOCAL_CHECK_GOVERNANCE_STRUCTURAL_COVERAGE_REPORT.md).
   The model proves exact structural coverage only relative to an explicitly
   supplied unresolved candidate set; it exposes no aggregate workload
   conversion or runtime authority. Phase-level maintainer review found a
   construction-time cross-bundle relabeling blocker at the private leaf
   adapter boundary. The focused fix now derives exact obligation identity from
   candidate bundle/step binding plus the requirement fingerprint and adds a
   direct relabeling regression; it is documented in the
   [Local Check Governance Structural Coverage Blocker Fix Report](docs/concepts/LOCAL_CHECK_GOVERNANCE_STRUCTURAL_COVERAGE_BLOCKER_FIX_REPORT.md).
   Focused re-review accepts the fix in the
   [Local Check Governance Structural Coverage Blocker Fix Review](docs/concepts/LOCAL_CHECK_GOVERNANCE_STRUCTURAL_COVERAGE_BLOCKER_FIX_REVIEW.md).
   Canonical local-check declaration and immutable-bundle derivation planning
   is now documented in the
   [Canonical Local-Check Declaration And Immutable-Bundle Derivation Plan](docs/implementation-plans/canonical-local-check-declaration-immutable-bundle-derivation-plan.md).
   It selects a typed workflow-step declaration as the first authoritative
   source, resolves it against an explicit allowlisted command-contract
   inventory, and freezes one canonical declaration-set record per step before
   runtime. Existing skill criteria, policy effects, profile disclosure,
   repository metadata, and inference remain non-authoritative until they gain
   separately reviewed typed constraints. Typed step-scoped declaration
   vocabulary and schema-facing validation are now implemented and documented
   in the
   [Local Check Requirement Declaration Model Report](docs/concepts/LOCAL_CHECK_REQUIREMENT_DECLARATION_MODEL_REPORT.md).
   The default-empty step field preserves existing specs; validated
   declarations require kernel-observed assurance, a passed-only accepted
   result, explicit freshness, exact immutable-run binding, disabled network,
   and classified non-source-writing SideEffect posture. Command-contract
   resolution and immutable-bundle derivation remain unimplemented. The
   [Local Check Requirement Declaration Model Review](docs/concepts/LOCAL_CHECK_REQUIREMENT_DECLARATION_MODEL_REVIEW.md)
   accepts the corrected model. The canonical declaration-set record and pure
   resolver are now implemented. They resolve exact step declarations against
   an explicit validated command-contract inventory, enforce declaration
   maxima, bind canonical command and independent-attestation fingerprints,
   sort by deterministic obligation identity, emit authoritative empty records,
   and fail closed on serialized fingerprint mismatch. Phase-level review
   accepted that model boundary. Immutable-bundle construction and create-only
   storage now publish and validate one typed declaration-set reference and
   content-addressed record per workflow step, including authoritative empty
   sets. The enriched builder is explicit; legacy bundles remain readable with
   an omitted declaration-set collection and cannot claim authoritative
   local-check coverage. Declaration-set references participate in the bundle
   root, while unreferenced command inventory does not cause bundle churn.
   Maintainer review accepts this publication boundary with no blockers; see
   the
   [Canonical Local-Check Declaration Immutable-Bundle Publication Review](docs/concepts/CANONICAL_LOCAL_CHECK_DECLARATION_IMMUTABLE_BUNDLE_PUBLICATION_REVIEW.md).
   A private authoritative adapter now derives structural-coverage obligation
   candidates only from validated `StoredImmutableRunBundle` declaration
   records. It distinguishes canonical stored provenance from caller-supplied
   unresolved candidates, accepts canonical empty step records, and rejects
   legacy, incomplete, duplicate, mismatched, or unknown-step sources with
   stable non-leaking errors. See the
   [Canonical Local-Check Declaration Structural-Coverage Adapter Report](docs/concepts/CANONICAL_LOCAL_CHECK_DECLARATION_STRUCTURAL_COVERAGE_ADAPTER_REPORT.md).
   Maintainer review initially found one ambiguous skill-to-step binding
   blocker. The focused fix now rejects duplicate step bindings before
   deduplication, and governed re-review accepts the private adapter. See the
   [Canonical Local-Check Declaration Structural-Coverage Adapter Review](docs/concepts/CANONICAL_LOCAL_CHECK_DECLARATION_STRUCTURAL_COVERAGE_ADAPTER_REVIEW.md).
   The private authoritative aggregate-fact model and pure conversion helper
   defined in the
   [Authoritative Local-Check Aggregate Posture Conversion Plan](docs/implementation-plans/authoritative-local-check-aggregate-posture-conversion-plan.md).
   Focused planning review accepts that boundary in the
   [Authoritative Local-Check Aggregate Posture Conversion Plan Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_AGGREGATE_POSTURE_CONVERSION_PLAN_REVIEW.md).
   It is now implemented and documented in the
   [Authoritative Local-Check Aggregate Posture Conversion Report](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_AGGREGATE_POSTURE_CONVERSION_REPORT.md).
   It maps only complete canonical stored-bundle structural coverage into the
   existing evidence/check posture vocabulary while retaining exact counts and
   provenance-bearing candidate, coverage, and fact commitments. It does not
   invoke proportional governance, enforce quiet success, run checks, or
   change executor behavior.
   Phase-level review found one focused blocker: direct regression proof that
   every decision-relevant fingerprint input invalidates aggregate-fact
   identity was missing. The focused blocker fix now proves valid semantic
   variants and each current hash input independently; re-review accepts the
   fix. See the
   [Authoritative Local-Check Aggregate Posture Conversion Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_AGGREGATE_POSTURE_CONVERSION_REVIEW.md)
   and
   [Authoritative Local-Check Aggregate Posture Conversion Blocker Fix Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_AGGREGATE_POSTURE_CONVERSION_BLOCKER_FIX_REVIEW.md).
   Later runtime composition must bind the fact fingerprint rather than trust a
   caller-selected posture enum.
   The smallest payload-free visible-disclosure prerequisite is now
   implemented model-only in the
   [Governance Disclosure Delivery Model Report](docs/concepts/GOVERNANCE_DISCLOSURE_DELIVERY_MODEL_REPORT.md).
   It binds one complete authoritative `Proceed + Visible` assessment to one
   explicit injected-local surface and returns a validated surface-acceptance
   receipt that explicitly does not claim human observation, understanding,
   acknowledgement, or approval. Focused review accepts the model with the
   constraint that executor integration must derive the receipt from the
   explicitly injected surface call rather than accept a caller-supplied
   receipt as authority; see
   [Governance Disclosure Delivery Model Review](docs/concepts/GOVERNANCE_DISCLOSURE_DELIVERY_MODEL_REVIEW.md).
   The first explicit injected-local visible `Proceed` executor path is now
   implemented in the
   [Visible Proceed Executor Integration Report](docs/concepts/VISIBLE_PROCEED_EXECUTOR_INTEGRATION_REPORT.md).
   It reuses the authoritative immutable-bundle and same-call `DocsCheck`
   reassessment boundary, requires a complete source-bound aggregate
   `Proceed + Visible` result, constructs the exact payload-free disclosure
   request in Core, invokes the injected surface before `RunCreated` and skill
   execution, and constructs the receipt from the surface's bounded acceptance
   timestamp. Delivery failure, invalid acceptance time, quiet posture,
   approval-required posture, denial, and fresh-run reuse fail closed before
   skill execution. The receipt remains in memory and claims only surface
   acceptance. Persistence, events, audit projection, approval/denial routing,
   CLI/UI behavior, providers, OpenShell, SideEffect execution, and writes
   remain unimplemented. Focused review accepts the route with non-blocking
   trusted-clock and future persistence constraints; see
   [Visible Proceed Executor Integration Review](docs/concepts/VISIBLE_PROCEED_EXECUTOR_INTEGRATION_REVIEW.md).
   The aggregate approval model prerequisite is implemented in the
   [Proportional Governance Approval Binding Report](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_BINDING_REPORT.md).
   The existing `ApprovalRequest` is step and skill scoped, so it cannot
   truthfully represent the aggregate gate by itself. The new payload-free
   subject commitment binds only a complete, source-bound
   `RequireApproval + Visible` assessment and creates no synthetic step. It
   does not request, decide, persist, present, or resume an approval.
   Focused review accepts the model while requiring same-call Core
   construction before it can participate in runtime authority; see
   [Proportional Governance Approval Binding Review](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_BINDING_REVIEW.md).
   The first approval-required executor integration is now implemented in the
   [Proportional Governance Approval Executor Integration Report](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_EXECUTOR_INTEGRATION_REPORT.md).
   The additive fresh-run path constructs the aggregate approval subject
   inside Core from the same-call source-bound `DocsCheck` assessment, pauses
   before any workflow step is scheduled, and reuses the existing durable
   approval request, presentation-proof, decision, and resume lifecycle.
   Grant and denial both require fresh exact reassessment and matching
   presentation proof before decision events. Aggregate approval does not
   authorize SideEffects and does not satisfy later step-level approvals.
   Existing executor and step-approval defaults remain unchanged. CLI/schema
   exposure, automatic approval, providers, OpenShell, SideEffect execution,
   and writes remain unimplemented. Focused phase review accepts the route
   with two non-blocking hardening follow-ups; see
   [Proportional Governance Approval Executor Integration Review](docs/concepts/PROPORTIONAL_GOVERNANCE_APPROVAL_EXECUTOR_INTEGRATION_REVIEW.md).
   The authoritative `Denied + Visible` route is now implemented in the
   [Proportional Governance Denial Executor Integration Report](docs/concepts/PROPORTIONAL_GOVERNANCE_DENIAL_EXECUTOR_INTEGRATION_REPORT.md).
   The additive fresh-run route persists the exact source-bound assessment,
   appends ordinary run-start events, and terminates with the stable
   `executor.authoritative_local_check.governance_denied` code and
   `PolicyDenied` failure class before any step, skill, approval, provider, or
   SideEffect activity. Existing event vocabulary remains truthful: the
   durable assessment binding carries denial provenance and `RunFailed`
   records the terminal result. The combined
   [Authoritative Proportional Governance Routing Review](docs/concepts/AUTHORITATIVE_PROPORTIONAL_GOVERNANCE_ROUTING_REVIEW.md)
   accepts quiet proceed, visible proceed, approval-required, and denied
   routes together for their explicit local `DocsCheck` slices. The next
   runtime composition gap is one narrow dispatcher in which the derived
   assessment selects the accepted route. Today callers still choose among
   separate exact-route APIs; a wrong choice fails closed and cannot downgrade
   governance, but it is not yet the desired product boundary. The bounded
   implementation sequence is defined in the
   [Authoritative Proportional-Governance Route Dispatcher Plan](docs/implementation-plans/authoritative-proportional-governance-route-dispatcher-plan.md).
   The focused
   [Authoritative Proportional-Governance Route Dispatcher Plan Review](docs/concepts/AUTHORITATIVE_PROPORTIONAL_GOVERNANCE_ROUTE_DISPATCHER_PLAN_REVIEW.md)
   accepts that plan without blockers. The next implementation phase is the
   additive fresh-run local `DocsCheck` dispatcher. That dispatcher is now
   implemented in the
   [Authoritative Proportional-Governance Route Dispatcher Report](docs/concepts/AUTHORITATIVE_PROPORTIONAL_GOVERNANCE_ROUTE_DISPATCHER_REPORT.md):
   one complete source-bound assessment selects quiet proceed, visible
   proceed, approval-required, or denied behavior without a caller route enum
   or a second check execution. The focused
   [Authoritative Proportional-Governance Route Dispatcher Review](docs/concepts/AUTHORITATIVE_PROPORTIONAL_GOVERNANCE_ROUTE_DISPATCHER_REVIEW.md)
   accepts the implementation without blockers. The next phase should plan
   one narrow explicit consumer before any broad default or operator-facing
   integration. That consumer is now planned in the
   [Authoritative Governance Report Consumer Plan](docs/implementation-plans/authoritative-governance-report-consumer-plan.md).
   The recommended first slice is now implemented as one additive, in-memory,
   fresh-run-only dispatcher-plus-report helper. It preserves route-specific
   results, generates a WorkReport only for terminal outcomes, treats
   approval-pending posture as report-deferred, and constructs one validated
   payload-free local check result reference from the actual same-call
   `DocsCheck` result and explicit caller metadata. The
   [Authoritative Governance Report Consumer Report](docs/concepts/AUTHORITATIVE_GOVERNANCE_REPORT_CONSUMER_REPORT.md)
   records the implementation boundary and validation. CLI/UI exposure,
   default executor integration, report artifacts, persistence, providers,
   OpenShell, SideEffect execution, writes, and hosted behavior remain out of
   scope. Fresh-pull evaluation confirms that the next product pressure is
   lower ceremony for low-risk work, but direct CLI exposure is not yet an
   honest generic boundary: the accepted authoritative consumer requires the
   Workflow OS repository-specific `DocsCheckLocalHandler`, and approval resume
   cannot yet complete the deferred report path. The
   [Authoritative Quiet-Success CLI Preview Plan](docs/implementation-plans/authoritative-quiet-success-cli-preview-plan.md)
   defines the future opt-in operator contract and defers implementation until
   authoritative approval-resume report completion and one generic explicit
   check-profile source are implemented and reviewed. Ordinary `run` behavior
   remains unchanged. Focused review accepts that sequencing and recommends
   authoritative approval-resume report completion planning as the next
   runtime phase; see the
   [Authoritative Quiet-Success CLI Preview Plan Review](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_CLI_PREVIEW_PLAN_REVIEW.md).
   That completion path is now planned in the
   [Authoritative Approval-Resume Report Completion Plan](docs/implementation-plans/authoritative-approval-resume-report-completion-plan.md).
   The plan preserves the accepted decision-time canonical check
   reassessment, carries its exact fresh bounded result through approval
   mutation, and uses that result for terminal WorkReport citation. The
   request-time check remains historical approval-request context; it is not
   reused as current terminal authorization evidence. The first local,
   in-memory completion slice is now implemented: one additive proof-enforced
   approval decision helper retains the exact fresh reassessment result,
   derives its bounded local-check reference, and generates a terminal report
   for grant or denial without a second report-only check. Non-terminal
   continuation remains report-deferred, and post-decision report failures do
   not rewrite workflow status or event history. See the
   [Authoritative Approval-Resume Report Completion Report](docs/concepts/AUTHORITATIVE_APPROVAL_RESUME_REPORT_COMPLETION_REPORT.md).
   Focused planning review accepts the evidence-freshness,
   mutation-ordering, failure-separation, privacy, and compatibility boundary;
   see the
   [Authoritative Approval-Resume Report Completion Plan Review](docs/concepts/AUTHORITATIVE_APPROVAL_RESUME_REPORT_COMPLETION_PLAN_REVIEW.md).
   Focused implementation review accepts the phase without blockers; see the
   [Authoritative Approval-Resume Report Completion Review](docs/concepts/AUTHORITATIVE_APPROVAL_RESUME_REPORT_COMPLETION_REVIEW.md).
   The next runtime prerequisite is one generic explicit local-check profile
   source before any CLI exposure. That boundary is now planned in the
   [Generic Explicit Local-Check Profile Source Plan](docs/implementation-plans/generic-explicit-local-check-profile-source-plan.md).
   The recommended first profile validates the selected Workflow OS project
   through one fixed, allowlisted, source-read-only, network-disabled command
   contract. It binds the same contract, stable handler identity, and
   immutable declaration inventory without accepting shell strings, inferring
   repository commands, or enabling default registration. Focused planning
   review identified and corrected one runtime compatibility gap: the
   implementation must also add a closed profile-to-authoritative-composition
   bridge because the accepted path is currently typed to
   `DocsCheckLocalHandler`. See the
   [Generic Explicit Local-Check Profile Source Plan Review](docs/concepts/GENERIC_EXPLICIT_LOCAL_CHECK_PROFILE_SOURCE_PLAN_REVIEW.md).
   That Core-only profile source and closed bridge are now implemented. The
   resolved profile binds one fixed `workflow-os validate` contract, stable
   handler identity, collision-rejecting registry installation, and immutable
   declaration inventory. It can enter the existing authoritative quiet,
   visible, approval, denial, and report routes without opening an arbitrary
   handler authority surface. The report-bearing path cites the exact
   same-call result and does not execute a second check. See the
   [Generic Explicit Local-Check Profile Source Report](docs/concepts/GENERIC_EXPLICIT_LOCAL_CHECK_PROFILE_SOURCE_REPORT.md).
   Focused implementation review found one blocker: the public handler
   constructor must reject any supplied contract that differs from the
   complete canonical `workflow-os validate` contract before CLI exposure.
   See the
   [Generic Explicit Local-Check Profile Source Review](docs/concepts/GENERIC_EXPLICIT_LOCAL_CHECK_PROFILE_SOURCE_REVIEW.md).
   The narrow canonical-contract blocker is now fixed: public handler
   construction requires full equality with the built-in contract and fails
   before execution on any drift. See the
   [Generic Explicit Local-Check Profile Canonical Contract Blocker Fix Report](docs/concepts/GENERIC_EXPLICIT_LOCAL_CHECK_PROFILE_CANONICAL_CONTRACT_BLOCKER_FIX_REPORT.md).
   Focused blocker-fix review accepts the phase without remaining blockers;
   see the
   [Generic Explicit Local-Check Profile Canonical Contract Blocker Fix Review](docs/concepts/GENERIC_EXPLICIT_LOCAL_CHECK_PROFILE_CANONICAL_CONTRACT_BLOCKER_FIX_REVIEW.md).
   Focused prerequisite re-review then found one cross-prerequisite composition
   blocker: fresh-run report generation accepts the resolved explicit profile,
   while proof-enforced approval-resume report completion still accepts only
   `DocsCheckLocalHandler`. See the
   [Authoritative Quiet-Success CLI Preview Prerequisite Re-Review](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_CLI_PREVIEW_PREREQUISITE_REREVIEW.md).
   The next phase is one narrow explicit-profile authoritative approval-resume
   report-completion bridge. That bridge is now implemented: a resolved
   project-validation profile can perform proof-enforced decision-time
   reassessment and terminal report citation through the same closed handler
   authority. See the
   [Explicit-Profile Authoritative Approval-Resume Report Completion Plan](docs/implementation-plans/explicit-profile-authoritative-approval-resume-report-completion-plan.md)
   and
   [Implementation Report](docs/concepts/EXPLICIT_PROFILE_AUTHORITATIVE_APPROVAL_RESUME_REPORT_COMPLETION_REPORT.md).
   Focused review accepts the bridge without blockers; see the
   [Explicit-Profile Authoritative Approval-Resume Report Completion Review](docs/concepts/EXPLICIT_PROFILE_AUTHORITATIVE_APPROVAL_RESUME_REPORT_COMPLETION_REVIEW.md).
   The explicit authoritative quiet-success CLI preview is now implemented as
   additive `run --authoritative-governance` and
   `approve --authoritative-governance` paths. The preview uses the closed
   project-validation profile, delegates route selection to Core, renders
   bounded quiet/visible/approval/denial posture, persists complete approval
   presentation proof, keeps aggregate governance and authored workflow
   approvals as separate gates, and produces an in-memory terminal WorkReport.
   Ordinary command behavior remains unchanged. See the
   [Implementation Report](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_CLI_PREVIEW_REPORT.md).
   Phase-level review accepts the preview with non-blocking follow-ups after
   fixing the approval renderer to emit the persisted presentation record
   rather than a duplicate string copy. See the
   [Authoritative Quiet-Success CLI Preview Review](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_CLI_PREVIEW_REVIEW.md).
   Defaults, report persistence, artifacts, schemas, providers, OpenShell,
   SideEffect execution, and writes remain out of scope.
   The next bounded product phase was defined in the
   [Profile-Controlled Authoritative Governance Activation Plan](docs/implementation-plans/profile-controlled-authoritative-governance-activation-plan.md).
   It is now implemented: one typed, optional
   project declaration that binds the existing `observe_and_report` minimum to
   the closed `workflow_os_project_validation` profile activates the existing
   authoritative path without a per-command flag. Rust, JSON Schema,
   TypeScript SDK, immutable-run binding, `run`/`approve` resolution, and
   first-run disclosure are synchronized. The complete project manifest
   content identity is committed into the immutable activation posture, so
   changed or removed manifest input fails closed before approval resume. See
   the
   [Implementation Report](docs/concepts/PROFILE_CONTROLLED_AUTHORITATIVE_GOVERNANCE_ACTIVATION_REPORT.md).
   Projects without the declaration retain ordinary behavior; incomplete,
   unsupported, conflicting, or changed declarations fail closed. The plan
   and implementation avoid another model-only chain and do not authorize scaffold
   defaults, inferred activation, arbitrary commands, providers, OpenShell,
   writes, artifacts, hosted controls, or broader profile families.
   Phase-level review accepts the implementation with non-blocking follow-ups
   after fixing two compatibility blockers found by the full validation and
   review passes: undeclared runs retain legacy immutable hashes, and
   undeclared invalid projects retain their ordinary validation path. See the
   [Profile-Controlled Authoritative Governance Activation Review](docs/concepts/PROFILE_CONTROLLED_AUTHORITATIVE_GOVERNANCE_ACTIVATION_REVIEW.md).
   The first quiet-success operator UX hardening slice is now implemented and
   accepted.
   Completed `QuietProceed` runs with a successfully generated in-memory report
   emit concise human output with a durable inspect command; `run --verbose`
   retains bounded route, disclosure, report, and local-check reference detail,
   and preview JSON remains unchanged. Failed runs, report failures, visible
   disclosures, approvals, and denials remain explicit. See the
   [Quiet-Success Operator UX Hardening Report](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_OPERATOR_UX_HARDENING_REPORT.md)
   and
   [Review](docs/concepts/AUTHORITATIVE_QUIET_SUCCESS_OPERATOR_UX_HARDENING_REVIEW.md).
   The next runtime composition phase was defined in the
   [Authoritative WorkReport Artifact Persistence Plan](docs/implementation-plans/authoritative-work-report-artifact-persistence-plan.md).
   It is now implemented. Explicit and project-controlled authoritative
   terminal paths persist their validated `WorkReport` through the existing
   SideEffect, high-assurance disclosure, and approval proof-marker artifact
   gates. Pending approvals defer the artifact obligation; successful
   approval resume completes it. Exact terminal retries revalidate the
   immutable bundle, rerun the closed local check, reproduce the durable
   governance binding, and accept only an exactly equal existing artifact.
   Conflicting duplicates fail closed, concurrent equal duplicates reconcile
   to one record, and `inspect` exposes metadata without report body content.
   Ordinary undeclared runs remain unchanged. See the
   [Implementation Report](docs/concepts/AUTHORITATIVE_WORK_REPORT_ARTIFACT_PERSISTENCE_REPORT.md).
   Phase-level review initially found two publication blockers: the durable
   approval presentation excluded the exact artifact that approval completion
   could persist, and the new JSON fields did not match the planned names. See
   the
   [Initial Review](docs/concepts/AUTHORITATIVE_WORK_REPORT_ARTIFACT_PERSISTENCE_REVIEW.md).
   The focused
   [Blocker Fix](docs/concepts/AUTHORITATIVE_WORK_REPORT_ARTIFACT_PERSISTENCE_BLOCKER_FIX_REPORT.md)
   makes the persisted and rendered approval scope truthful, retains the
   prohibition on arbitrary artifacts and broader persistence, aligns the
   JSON contract, and adds visible and denied-route regressions. The
   [Blocker-Fix Review](docs/concepts/AUTHORITATIVE_WORK_REPORT_ARTIFACT_PERSISTENCE_BLOCKER_FIX_REVIEW.md)
   accepts the complete phase without remaining blockers.
   The phase does not authorize provider expansion, OpenShell integration, new
   SideEffect families, hosted storage, report export, or automatic artifacts
   for all runs.
   The first explicit onboarding activation is now implemented in the
   [Authoritative Governance Scaffold Opt-In Plan](docs/implementation-plans/authoritative-governance-scaffold-opt-in-plan.md).
   `workflow-os init-repo-governance --authoritative-governance` writes the
   already-supported closed `observe_and_report` and
   `workflow_os_project_validation` declaration. Default scaffolds remain
   undeclared, dry-run remains non-writing, and scaffolding executes no check
   or workflow. The option does not infer authority, accept arbitrary
   commands, call providers, integrate OpenShell, execute SideEffects, or
   authorize external writes. See the
   [Implementation Report](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_OPT_IN_REPORT.md).
   Phase review found and fixed one setup-integrity blocker: unknown scaffold
   options are now rejected so a misspelled activation flag cannot silently
   leave the project undeclared. The
   [Review](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_OPT_IN_REVIEW.md)
   accepts the phase and recommends a disposable external-repository
   evaluation before any broader default. That
   [external-repository evaluation](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_EXTERNAL_REPOSITORY_EVALUATION.md)
   preserved default compatibility and existing agent guidance, but found a
   runtime blocker: the explicit scaffold wrote the project-level profile
   selection without adding the exact workflow-step project-validation check
   declaration required by the authoritative CLI consumer. The generated
   project validated and reported enforced posture, then failed closed with
   `cli.authoritative_governance.check_profile_missing` before run creation.
   The focused fix now adds the canonical requirement only to explicit
   authoritative scaffolds. The default workflow remains unchanged, and the
   repeated disposable evaluation reaches separate governance and workflow
   approvals, completes, and persists one WorkReport artifact. Default
   activation remains unchanged. The focused
   [blocker-fix review](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_RUNTIME_CONTRACT_BLOCKER_FIX_REVIEW.md)
   accepts the complete scaffold-to-runtime contract with no remaining
   blockers. Broader activation is documented in the
   [Authoritative Governance Scaffold Default Activation Plan](docs/implementation-plans/authoritative-governance-scaffold-default-activation-plan.md)
   and assessed in its
   [planning review](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_DEFAULT_ACTIVATION_PLAN_REVIEW.md).
   Focused code inspection corrected the initial readiness verdict: the CLI
   still predicts visible disclosure before the same-call check result exists
   and can classify non-selected workflow steps' evidence/check posture as
   satisfied. Default activation is therefore deferred. The next bounded
   implementation is the
   [Core-Owned Authoritative Runtime-Fact Derivation Plan](docs/implementation-plans/core-owned-authoritative-runtime-fact-derivation-plan.md),
   accepted in its
   [planning review](docs/concepts/CORE_OWNED_AUTHORITATIVE_RUNTIME_FACT_DERIVATION_PLAN_REVIEW.md).
   The phase is implemented and accepted in the
   [implementation report](docs/concepts/CORE_OWNED_AUTHORITATIVE_RUNTIME_FACT_DERIVATION_REPORT.md)
   and
   [review](docs/concepts/CORE_OWNED_AUTHORITATIVE_RUNTIME_FACT_DERIVATION_REVIEW.md).
   The closed fact-free request constrains the profile to its proven one-step
   shape, constructs unresolved facts inside Core, derives authority and check
   posture from canonical sources, and lets Core conditionally consume
   visible-delivery capability after the actual assessment selects the route.
   The CLI no longer constructs runtime facts or predicts disclosure. It does not
   authorize multi-step authoritative governance, a scaffold default change,
   inferred commands, automatic approval, providers, OpenShell, SideEffect
   execution, writes, hosted behavior, schemas, examples, or release changes.
   The prerequisite review cleared the bounded onboarding default. New
   `init-repo-governance` scaffolds now carry the exact closed
   `observe_and_report` declaration and canonical
   `workflow_os_project_validation` requirement by default. The positive flag
   remains compatible, `--no-authoritative-governance` explicitly selects the
   legacy undeclared scaffold, and contradictory posture flags fail before
   writes. Existing repositories are not migrated. See the
   [Default Activation Report](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_DEFAULT_ACTIVATION_REPORT.md)
   and
   [Review](docs/concepts/AUTHORITATIVE_GOVERNANCE_SCAFFOLD_DEFAULT_ACTIVATION_REVIEW.md).
   Exact same-call composition is now implemented and accepted in the
   [Authoritative Local-Check Same-Call Composition Plan](docs/implementation-plans/authoritative-local-check-same-call-composition-plan.md).
   The private Core-owned helper preflights an explicit batch against
   canonical stored declarations before any process starts, derives
   required/optional posture from those declarations, executes accepted
   `DocsCheck` inputs in canonical order through the existing contribution
   path, preserves bounded results, evaluates exact coverage, and returns the
   provenance-bearing aggregate fact. Exact requirement and command-contract
   identity are checked against canonical records during full-batch preflight.
   It does not invoke proportional governance or change executor behavior.
   Phase-level review accepts the authority, preflight, coverage, failure, and
   privacy boundaries in the
   [Authoritative Local-Check Same-Call Composition Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_SAME_CALL_COMPOSITION_REVIEW.md).
   Private aggregate-fact reassessment binding is now planned in the
   [Authoritative Local-Check Reassessment Binding Plan](docs/implementation-plans/authoritative-local-check-reassessment-binding-plan.md).
   The planned same-call wrapper invokes authoritative check composition,
   rejects caller-selected evidence/check posture for the selected step, and
   binds the complete local-check fact identity to the selected and aggregate
   reassessment identities. Phase-level review found two focused planning
   blockers: complete deterministic wrapper preflight must precede process
   execution, and the outcome must not expose an unbound assessment set as
   reusable authority. See the
   [Authoritative Local-Check Reassessment Binding Plan Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_REASSESSMENT_BINDING_PLAN_REVIEW.md).
   The focused correction now requires full wrapper preflight before process
   use and replaces the separable assessment-set/fingerprint shape with one
   private bound-assessment value. See the
   [Authoritative Local-Check Reassessment Binding Plan Blocker Fix Report](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_REASSESSMENT_BINDING_PLAN_BLOCKER_FIX_REPORT.md).
   Focused re-review accepts both corrected boundaries in the
   [Authoritative Local-Check Reassessment Binding Plan Blocker Fix Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_REASSESSMENT_BINDING_PLAN_BLOCKER_FIX_REVIEW.md).
   The private binding implementation is now complete. It performs pure
   immutable-bundle and runtime-fact preflight before local process use,
   composes the authoritative check fact in the same call, injects only the
   selected evidence/check axis, and returns one private fact-bound assessment
   with a versioned identity. See the
   [Authoritative Local-Check Reassessment Binding Report](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_REASSESSMENT_BINDING_REPORT.md).
   Phase-level review accepts the complete preflight, same-call authority,
   binding-identity, monotonicity, privacy, and private-surface boundaries in
   the
   [Authoritative Local-Check Reassessment Binding Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_REASSESSMENT_BINDING_REVIEW.md).
   The first opt-in executor consumer is implemented and accepted after its
   atomic fresh-run claim blocker was fixed and re-reviewed. See the
   [Authoritative Local-Check Executor Consumer Plan](docs/implementation-plans/authoritative-local-check-executor-consumer-plan.md).
   The additive path selects one fresh-run-only, explicit `DocsCheck` step,
   derives check identities from the immutable bundle, executes the accepted
   same-call reassessment, and consumes the private bound assessment without
   detaching its authoritative fact. It retains a backward-readable source
   commitment in the durable governance binding,
   and executes the existing sequential workflow only for a complete aggregate
   quiet `Proceed` result. Visible disclosure, approval-required, denied,
   incomplete, failed-check, or existing-run contexts fail before
   `RunCreated`. The binding event and audit projection disclose bounded source
   kind and presence without raw IDs or fingerprints. See the
   [implementation report](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_EXECUTOR_CONSUMER_REPORT.md).
   Phase review found that concurrent callers can both pass the initial
   empty-state check and that the second caller can accept the first caller's
   identical immutable bundle before re-executing the local check. The next
   focused fix makes create-only manifest publication the authoritative claim
   and rejects every losing claimant before process use. See the
   [implementation review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_EXECUTOR_CONSUMER_REVIEW.md).
   The correction and focused regression are documented in the
   [blocker-fix report](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_EXECUTOR_CONSUMER_BLOCKER_FIX_REPORT.md).
   Focused re-review accepts create-only immutable-manifest publication as the
   authoritative fresh-run claim in the
   [blocker-fix review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_EXECUTOR_CONSUMER_BLOCKER_FIX_REVIEW.md).
   The next runtime-composition boundary is now defined in the
   [Authoritative Proportional-Governance Executor Routing Plan](docs/implementation-plans/authoritative-proportional-governance-executor-routing-plan.md).
   It preserves the accepted quiet path and separates visible delivery,
   proof-enforced approval, and denial into explicit routes. The first proposed
   implementation is a payload-free visible-disclosure delivery prerequisite
   followed by one explicit visible `Proceed` executor slice. Focused review
   accepts the plan with non-blocking constraints on surface-acceptance receipt
   semantics, aggregate approval binding, and denial lifecycle. Planning does
   not authorize runtime behavior yet. See the
   [plan review](docs/concepts/AUTHORITATIVE_PROPORTIONAL_GOVERNANCE_EXECUTOR_ROUTING_PLAN_REVIEW.md).
   The plan requires a
   model-prerequisite split if the source commitment cannot remain a small
   backward-compatible extension; it does not authorize a forgeable or
   posture-only shortcut. Phase-level review found and corrected one planning
   blocker: the complete multi-step assessment set, not only the selected
   checked step, must resolve to complete quiet `Proceed` before execution.
   The corrected plan is accepted in the
   [Authoritative Local-Check Executor Consumer Plan Review](docs/concepts/AUTHORITATIVE_LOCAL_CHECK_EXECUTOR_CONSUMER_PLAN_REVIEW.md).
   Executor checkpoint integration remains separately governed. The lane keeps
   automatic checks, executor defaults, new standalone stores or event kinds,
   evidence, reports, schemas, CLI behavior, providers, SideEffects, and writes
   out of scope. The consumer extends only the existing durable
   governance binding and its existing event projection with a
   backward-compatible authoritative-source commitment; it must split that
   model prerequisite rather than persist detached posture if compatibility
   cannot be preserved.
   Dogfooding this handoff found and fixed a runner blocker: the generic
   approval non-scope prohibited schema changes even for the dedicated
   `dg/spec-field-operationalization` workflow. Phase-aware non-scope now keeps
   schema work forbidden everywhere except the exact approved spec-field scope;
   see the
   [Governed Spec-Field Phase Schema-Scope Blocker Fix Report](docs/concepts/GOVERNED_SPEC_FIELD_PHASE_SCHEMA_SCOPE_BLOCKER_FIX_REPORT.md).
   Implementation inspection found a prerequisite verifier blocker: exact
   workflow and run identity are not yet derived from and compared to the
   validated stored manifest. The focused fix now enforces both manifest
   identities and adds consistent-relabelling regression coverage. Review that
   fix before resuming runtime composition. Focused review accepted the fix and
   the explicit helper resumed under that corrected identity boundary.
   The pure crate-private verifier is now implemented with Core-owned observation
   authority, deterministic mismatch and freshness enforcement, a read-only
   accepted record, stable non-leaking errors, and focused tests. It does not
   treat a publicly recomputable fingerprint as authenticity proof. Phase-level
   review found one blocker: verification received only a bundle-root binding
   rather than the validated stored manifest and canonical records. The focused
   fix now requires `StoredImmutableRunBundle`, derives the trusted binding from
   its validated manifest, and rejects independently valid but mismatched stored
   bundles. Focused re-review accepts the correction. The explicit opt-in
   `DocsCheck` runtime-composition helper and its first fresh-run executor
   consumer now exist and are accepted for complete quiet `Proceed`.
   Automatic/default runtime integration, visible-disclosure continuation,
   proportional approval routing, denial routing, retry, resume, and additional
   check families remain unimplemented. Do not add speculative execution
   providers or broader mutation families first.
8. **Select an existing open-source durable store before collaborative state.**
   Workflow OS should not invent a database or continue treating Git and local
   files as the eventual collaboration backend. Before multi-user workflow
   ownership, shared catalog state, enterprise stewardship, or hosted runtime
   work begins, run an ADR-backed evaluation of existing open-source databases
   against kernel invariants. The evaluation must cover append-only ordered
   events, create-only and idempotent records, immutable run bundles,
   transactional approval/authority/SideEffect boundaries, concurrent workers,
   optimistic conflict detection, deterministic reads, schema migration and
   recovery, local development, self-hosting, operational maturity, backup and
   restore, inspectability, and a credible path from one user to collaborating
   teams. It must distinguish the embedded local-store need from the shared
   collaborative-store need and decide whether one database can responsibly
   serve both or whether compatible adapters are required. Candidate selection
   must prefer a mature maintained open-source database behind existing state,
   event, catalog, evidence, report, and artifact store interfaces; core domain
   semantics must not depend on vendor-specific behavior. This phase selects
   and proves the storage boundary only. It does not authorize hosted SaaS,
   automatic migration of user state, enterprise administration, provider
   mutations, or a bespoke Workflow OS database.
   The accepted
   [Open-Source Durable Store Selection Plan](docs/implementation-plans/open-source-durable-store-selection-plan.md)
   and
   [ADR 0012](docs/adr/0012-compatible-sqlite-postgresql-durable-state-adapters.md)
   select compatible SQLite embedded and PostgreSQL shared adapters behind one
   Core-owned semantic contract. The planning phase adds no database
   dependency. Focused review in the
   [Open-Source Durable Store Selection Plan Review](docs/concepts/OPEN_SOURCE_DURABLE_STORE_SELECTION_PLAN_REVIEW.md)
   corrects the external-effect atomicity boundary and excludes current
   CockroachDB releases from the open-source candidate set. The first
   database-free semantic contract and executable local-backend conformance
   harness are now implemented in the
   [Durable State Semantic Contract Report](docs/concepts/DURABLE_STATE_SEMANTIC_CONTRACT_REPORT.md).
   The filesystem backend passes applicable ordered-event, identity,
   idempotency, lock, and health scenarios while explicitly declaring all
   cross-record transactions, compare-and-set revisions, expiring fenced
   leases, managed migrations, verified backup/restore, and shared-worker
   concurrency unsupported. The
   [Durable State Semantic Contract Review](docs/concepts/DURABLE_STATE_SEMANTIC_CONTRACT_REVIEW.md)
   accepts the phase after adding bounded negative-scenario IDs and executable
   immutable-identity mismatch proof. The first opt-in SQLite embedded adapter
   is implemented in the
   [SQLite Embedded Durable State Adapter Report](docs/concepts/SQLITE_EMBEDDED_DURABLE_STATE_ADAPTER_REPORT.md).
   It provides managed schema version one, canonical validated record
   envelopes, WAL/full-synchronous local durability, existing store behavior,
   and expanded reopen, contention, schema, corruption, and non-leakage tests.
   Focused review in the
   [SQLite Embedded Durable State Adapter Review](docs/concepts/SQLITE_EMBEDDED_DURABLE_STATE_ADAPTER_REVIEW.md)
   accepts the adapter after adding authoritative read-time relational identity
   enforcement.
   It is not selected automatically and does not claim cross-record atomicity,
   managed migration, verified backup/restore, shared-worker concurrency, or
   collaborative state. Explicit filesystem-to-SQLite migration is now planned
   in the
   [Filesystem-To-SQLite State Migration Plan](docs/implementation-plans/filesystem-to-sqlite-state-migration-plan.md).
   The plan separates read-only inventory, canonical import, projection rebuild,
   destination verification, and explicit activation. The first recommended
   implementation is a read-only inventory and compatibility model only; no
   destination write, CLI migration, automatic selection, or source mutation is
   authorized. Focused review in the
   [Filesystem-To-SQLite State Migration Plan Review](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_PLAN_REVIEW.md)
   accepts this boundary. The first read-only inventory and compatibility model
   is implemented in the
   [Filesystem-To-SQLite State Migration Inventory Report](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_INVENTORY_REPORT.md).
   It inventories every known filesystem family, classifies canonical,
   projection, ephemeral, and companion state, rejects ambiguous or corrupt
   source shapes, and derives a path-independent payload-free fingerprint
   without modifying source state or creating a destination. It is accepted
   with non-blocking follow-ups in the
   [Filesystem-To-SQLite State Migration Inventory Review](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_INVENTORY_REVIEW.md).
   The model-only migration plan and unreachable staging destination are
   implemented in the
   [Filesystem-To-SQLite State Migration Plan Model Report](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_PLAN_MODEL_REPORT.md).
   The plan binds a validated migration identity to the accepted source
   fingerprint, a logical SQLite destination identity and adapter schema,
   canonical family ordering and dispositions, exact-plan resume posture, and
   typed verification obligations. It does not create or write a database,
   import state, expose CLI behavior, or activate a backend. Focused maintainer
   review found one blocker in the
   [Filesystem-To-SQLite State Migration Plan Model Review](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_PLAN_MODEL_REVIEW.md):
   deserialization can currently weaken the required local-filesystem writer
   quiescence posture without invalidating the plan. The focused correction is
   implemented in the
   [Filesystem-To-SQLite State Migration Plan Model Blocker Fix Report](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_PLAN_MODEL_BLOCKER_FIX_REPORT.md).
   Focused re-review accepts the correction in the
   [Filesystem-To-SQLite State Migration Plan Model Blocker Fix Review](docs/concepts/FILESYSTEM_TO_SQLITE_STATE_MIGRATION_PLAN_MODEL_BLOCKER_FIX_REVIEW.md).
   The cross-process writer-quiescence and importer transaction boundary is
   now defined in the
   [Filesystem-To-SQLite Writer Quiescence And Import Transaction Plan](docs/implementation-plans/filesystem-to-sqlite-writer-quiescence-import-transaction-plan.md).
   It requires a cooperating root-wide writer guard, explicit authority and
   writer-protocol compatibility, stable source fingerprints, one atomic
   staging import transaction, deterministic interruption behavior, and
   separate verification and activation. The plan adds no runtime behavior or
   destination write. Focused review in the
   [Filesystem-To-SQLite Writer Quiescence And Import Transaction Plan Review](docs/concepts/FILESYSTEM_TO_SQLITE_WRITER_QUIESCENCE_IMPORT_TRANSACTION_PLAN_REVIEW.md)
   accepts the boundary after adding an immutable migration-attempt fingerprint
   that binds writer, guard, importer-transaction, and adapter-schema versions.
   The first model-only writer-guard capability and compatibility slice is now
   implemented in the
   [Filesystem-To-SQLite Writer Guard Capability Model Report](docs/concepts/FILESYSTEM_TO_SQLITE_WRITER_GUARD_CAPABILITY_MODEL_REPORT.md).
   It represents typed writer, guard, and importer-transaction protocol
   versions; shared-writer and exclusive-migration modes; bounded future
   acquisition outcomes; exact compatibility posture; and an immutable
   migration-attempt fingerprint. It does not acquire a filesystem lock,
   inspect or stop processes, create SQLite, import records, verify a
   destination, activate a backend, or expose CLI behavior. Review this
   model-only boundary before implementing the cooperating writer guard across
   every filesystem mutation path. Focused review in the
   [Filesystem-To-SQLite Writer Guard Capability Model Review](docs/concepts/FILESYSTEM_TO_SQLITE_WRITER_GUARD_CAPABILITY_MODEL_REVIEW.md)
   accepts the phase. The local filesystem cooperating writer guard is now
   implemented in the
   [Filesystem-To-SQLite Local Writer Guard Report](docs/concepts/FILESYSTEM_TO_SQLITE_LOCAL_WRITER_GUARD_REPORT.md).
   Ordinary `LocalStateBackend` mutations and canonical immutable run-bundle
   writes under the state root acquire a shared cross-process advisory guard;
   migration callers can acquire an exclusive read-only inspection guard.
   A path-independent versioned protocol marker, stable non-leaking
   contention errors, separate-process exclusion, and release on process death
   are covered. This remains cooperating-writers-only local filesystem
   protection. It does not stop older or hostile writers, guarantee
   network-filesystem behavior, create SQLite, import state, verify or activate
   a destination, or expose migration CLI behavior. Focused maintainer review
   in the
   [Filesystem-To-SQLite Local Writer Guard Review](docs/concepts/FILESYSTEM_TO_SQLITE_LOCAL_WRITER_GUARD_REVIEW.md)
   finds no unguarded public mutation path in source, but requires direct
   contention proof for every remaining public state and canonical companion
   writer before acceptance. That narrow coverage fix is now implemented and
   documented in the
   [Filesystem-To-SQLite Local Writer Guard Blocker Fix Report](docs/concepts/FILESYSTEM_TO_SQLITE_LOCAL_WRITER_GUARD_BLOCKER_FIX_REPORT.md).
   It adds direct contention and no-mutation proof for every public canonical
   writer named by the review without redesigning the guard or beginning
   import. Focused review in the
   [Filesystem-To-SQLite Local Writer Guard Blocker Fix Review](docs/concepts/FILESYSTEM_TO_SQLITE_LOCAL_WRITER_GUARD_BLOCKER_FIX_REVIEW.md)
   accepts the fix with no blocker. Proceed to the accelerated Operational
   Embedded Durable State build. That complete local vertical slice is now
   implemented in the
   [Operational Embedded Durable State Report](docs/concepts/OPERATIONAL_EMBEDDED_DURABLE_STATE_REPORT.md)
   and accepted in the
   [Operational Embedded Durable State Review](docs/concepts/OPERATIONAL_EMBEDDED_DURABLE_STATE_REVIEW.md).
   An explicit guarded helper and bounded CLI import compatible filesystem
   state into unreachable SQLite staging, rebuild projections in one
   transaction, verify counts, canonical content, run rehydration, identity,
   and WorkReport-to-SideEffect references, and persist a payload-free receipt
   while retaining the source. A separate exact-receipt command marks only the
   destination ready. Neither command selects SQLite for runtime use, removes
   the source, performs automatic migration, adds shared workers, or claims
   production readiness.
   PostgreSQL remains later.
9. **Review expansion readiness again: complete.** The
   [Expansion Readiness Review](docs/concepts/EXPANSION_READINESS_REVIEW.md)
   finds the governance, immutable-input, authority, durable-state, hosted
   no-write, evidence, and report foundations sufficient to plan one optional
   OpenShell no-write execution-provider vertical slice. The provider-neutral
   contract must first bind effective loaded policy revision/digest,
   enforcement and degradation posture, runtime image identity, lifecycle and
   cleanup outcome, denied-action/log/artifact references, and reconciliation
   state. Requested policy identity alone is not execution attestation.
   OpenShell remains optional and upstream-tracked; a fork is not justified.
   The focused
   [OpenShell Optional No-Write Execution Provider Vertical Slice Plan](docs/implementation-plans/openshell-optional-no-write-execution-provider-plan.md)
   is now documented for review. It requires a pinned upstream boundary,
   effective-policy and control attestation, OCSF/artifact evidence, cleanup,
   restart, and reconciliation proof in one integrated implementation
   milestone. The focused
   [Plan Review](docs/concepts/OPENSHELL_OPTIONAL_NO_WRITE_EXECUTION_PROVIDER_PLAN_REVIEW.md)
   accepts the plan with no blocker. The first implementation slice adds a
   provider-neutral effective-policy/control/cleanup attestation, makes the
   hosted worker consume an explicitly injected provider, and implements an
   optional OpenShell no-write lifecycle provider behind an injected client
   boundary. Scripted-client tests cover hard-control validation, policy
   revision drift, denied-egress proof, cleanup ambiguity, and pre-invocation
   SideEffect rejection. A version-pinned OpenShell v0.0.101 CLI compatibility
   transport now verifies the exact binary version, constructs fixed
   no-provider sandbox-create arguments, bounds subprocess time/output, and
   strictly parses reviewed create/get/effective-policy JSON fixtures. The
   compatibility spike also proved that this CLI release does not expose the
   driver-observed immutable image identity, complete OCSF observations, or
   machine-readable cleanup confirmation required by `OpenShellNoWriteClient`;
   the transport is therefore not wired as an execution provider and fails
   closed at that boundary. An upstream/API attestation solution and live
   sandbox smoke proof remain required before the integrated milestone is
   accepted. The focused compatibility review is documented in the
   [OpenShell Pinned CLI Compatibility Transport Review](docs/concepts/OPENSHELL_PINNED_CLI_COMPATIBILITY_TRANSPORT_REVIEW.md).
   Its first bounded hardening slice now binds an expected executable digest,
   verifies it before and after each subprocess, rejects successful stderr,
   enforces detailed policy revision/source coherence, and rejects observable
   state drift through a before/policy/after reconciliation result. The
   [OpenShell CLI Compatibility Hardening Report](docs/concepts/OPENSHELL_CLI_COMPATIBILITY_HARDENING_REPORT.md)
   keeps this result explicitly non-atomic and non-attesting. The focused
   [Hardening Review](docs/concepts/OPENSHELL_CLI_COMPATIBILITY_HARDENING_REVIEW.md)
   found one additional blocker: failures observed after subprocess start
   could be mislabeled `NotStarted`. The bounded
   [Attempt-Posture Blocker Fix](docs/concepts/OPENSHELL_CLI_ATTEMPT_POSTURE_BLOCKER_FIX_REPORT.md)
   now preserves `NotStarted` only for failures proven to occur before the
   governed operation and reports post-invocation uncertainty as
   `MayHaveStarted`. The focused
   [Blocker-Fix Review](docs/concepts/OPENSHELL_CLI_ATTEMPT_POSTURE_BLOCKER_FIX_REVIEW.md)
   accepts the correction with non-blocking test-strengthening follow-ups. The
   smallest
   [OpenShell Upstream API Attestation Contract Plan](docs/implementation-plans/openshell-upstream-api-attestation-contract-plan.md)
   now defines the required authoritative facts, evidence-sufficiency matrix,
   retry/reconciliation posture, and strict fork threshold. The focused
   [Plan Review](docs/concepts/OPENSHELL_UPSTREAM_API_ATTESTATION_CONTRACT_PLAN_REVIEW.md)
   accepts that boundary. The
   [OpenShell v0.0.101 Evidence-Sufficiency Matrix](docs/implementation-plans/openshell-v0-0-101-evidence-sufficiency-matrix.md)
   now maps every required fact to the exact pinned upstream schema and
   enforcing or observing component. The pin provides authoritative sandbox
   identity and effective-policy revision/load facts, but provider wiring
   remains blocked: restart-safe invocation identity, driver-observed image
   identity, durable operation outcome, complete interval-bound observations,
   exact cleanup proof, and typed capability negotiation are unavailable.
   The focused
   [Matrix Review](docs/concepts/OPENSHELL_V0_0_101_EVIDENCE_SUFFICIENCY_MATRIX_REVIEW.md)
   accepts the classifications and blockers. A focused upstream API proposal
   is now documented in the
   [OpenShell Upstream Attestation API Proposal](docs/implementation-plans/openshell-upstream-attestation-api-proposal.md).
   It proposes general idempotent creation, canonical policy and applied-state
   snapshots, driver-observed image identity, durable operations, complete
   observation manifests, exact cleanup receipts, and typed capabilities.
   Focused review in the
   [OpenShell Upstream Attestation API Proposal Review](docs/concepts/OPENSHELL_UPSTREAM_ATTESTATION_API_PROPOSAL_REVIEW.md)
   accepts the provider-neutral architecture, staged compatibility posture,
   privacy boundary, and no-fork decision. One bounded
   [OpenShell Trustworthy Sandbox Attestation Discussion Draft](docs/implementation-plans/openshell-upstream-attestation-discussion-draft.md)
   is now accepted by focused maintainer
   [review](docs/concepts/OPENSHELL_UPSTREAM_ATTESTATION_DISCUSSION_DRAFT_REVIEW.md)
   for exactly one separately governed submission to OpenShell's Design
   Discussion category. The review rechecked the official source references,
   contribution posture, venue, generality, tone, privacy boundary, and
   no-fork decision. The accepted body was submitted exactly once as
   [OpenShell Discussion #2661](https://github.com/NVIDIA/OpenShell/discussions/2661),
   with the stable URL and immutable content commitments recorded in the
   [Submission Report](docs/concepts/OPENSHELL_UPSTREAM_ATTESTATION_DISCUSSION_SUBMISSION_REPORT.md).
   No issue, pull request, provider wiring, or runtime execution is authorized
   while awaiting upstream feedback. A
   [current-upstream re-verification](docs/concepts/OPENSHELL_CURRENT_UPSTREAM_ATTESTATION_REVERIFICATION_REVIEW.md)
   compared official `main` commit
   `4cb77a900ebd6b789d2b68daaba4830866833b1c` with the exact `v0.0.101` release
   tree. Their public protobuf and attestation-relevant observability contracts
   are identical; the four unrelated tree differences do not close any
   blocker. Provider wiring, Rust changes, and live execution remain blocked.
   A live smoke proof also remains required. Another provider mutation,
   automatic sandboxing default, production credential flow, or hosted
   production claim remains blocked.

## Milestone Status

The next infrastructure milestones are deliberately larger vertical builds:

1. **Operational embedded durable state:** complete the cooperating writer
   guard, atomic filesystem-to-SQLite import, verification, explicit activation,
   recovery posture, and bounded operator entry point as one integrated build.
2. **Shared PostgreSQL state:** implement the shared adapter, transactional
   mutation families, revisions, fenced leases, concurrent-worker conformance,
   migration/recovery posture, and one shared consumer path as one milestone.
3. **Single-tenant hosted alpha:** add a narrow authenticated remote API,
   PostgreSQL state, stateless workers, one reviewed execution/credential
   boundary, observability, and recovery runbook without claiming
   multi-tenancy.
4. **Collaborative team beta:** add identity, projects, shared catalog
   versioning, approval routing, ownership/escalation, notifications, and
   tenant-aware governance.
5. **Enterprise hosted readiness:** add verified tenant isolation, high
   availability, disaster recovery, retention, credential lifecycle, quotas,
   SLOs, and enterprise stewardship.

These builds consolidate delivery ceremony; they do not relax fail-closed
governance or authorize a capability before its complete acceptance criteria
pass.

| Milestone | Status | Current boundary |
| --- | --- | --- |
| Local deterministic kernel | Implemented | Local-first, sequential, durable event state |
| Governed multi-step workflows | Implemented | Sequential execution; no general parallel or branching runtime |
| Evidence, reports, approvals, and policy gates | Implemented selected runtime paths | Authoritative local project validation can route, approve or deny, reassess, and persist a gated WorkReport artifact; broader profiles remain bounded |
| Existing-repository onboarding | Implemented preview | New default scaffolds activate the closed project-validation profile; existing repositories are not migrated automatically and workflow recommendations remain review-only |
| SideEffect governance | Implemented foundations | Lifecycle, persistence, discovery, approval linkage, and artifact gates exist |
| Scoped authority and capability projection | Implemented selected foundations and private consumers | Grants, availability, resolution, request review, step/context projection, same-call current-authority resolution, and selected receipt production exist; no general public authority token or broad executor default exists |
| First provider-write sandbox | Implemented and accepted | GitHub PR comments only, explicit live-sandbox path, no default writes or second mutation family |
| Broader write-capable adapters | Not started | Requires acceptance of the first complete provider-write proof |
| Operational embedded durable state | Implemented local opt-in vertical slice | Guarded atomic filesystem-to-SQLite staging import, canonical/projection verification, exact-receipt activation, retained source, and bounded CLI exist; automatic selection, source cleanup, shared state, and production-readiness claims do not |
| Shared PostgreSQL state | Accepted | [Plan](docs/implementation-plans/shared-postgresql-state-plan.md), [report](docs/concepts/SHARED_POSTGRESQL_STATE_REPORT.md), and [review](docs/concepts/SHARED_POSTGRESQL_STATE_REVIEW.md) cover the explicit adapter, transaction families, revisions, fenced leases, shared consumer, projection rebuild, concurrent CI conformance, and recovery rehearsal; hosted operation, automatic selection, production TLS/pooling/HA, and production-readiness claims remain excluded |
| Single-tenant hosted alpha | Implemented and reviewed for one no-write evaluation trust domain | [Plan](docs/implementation-plans/single-tenant-hosted-alpha-plan.md), foundation [report](docs/concepts/SINGLE_TENANT_HOSTED_ALPHA_REPORT.md) and [review](docs/concepts/SINGLE_TENANT_HOSTED_ALPHA_REVIEW.md), runtime-composition [report](docs/concepts/SINGLE_TENANT_HOSTED_ALPHA_RUNTIME_COMPOSITION_REPORT.md) and [review](docs/concepts/SINGLE_TENANT_HOSTED_ALPHA_RUNTIME_COMPOSITION_REVIEW.md), dispatch/result [report](docs/concepts/SINGLE_TENANT_HOSTED_DISPATCH_RESULT_PROJECTION_REPORT.md) and [review](docs/concepts/SINGLE_TENANT_HOSTED_DISPATCH_RESULT_PROJECTION_REVIEW.md), provider-outcome [report](docs/concepts/SINGLE_TENANT_HOSTED_PROVIDER_OUTCOME_PROJECTION_REPORT.md) and [review](docs/concepts/SINGLE_TENANT_HOSTED_PROVIDER_OUTCOME_PROJECTION_REVIEW.md), deployment/recovery [report](docs/concepts/SINGLE_TENANT_HOSTED_DEPLOYMENT_RECOVERY_PROOF_REPORT.md) and [review](docs/concepts/SINGLE_TENANT_HOSTED_DEPLOYMENT_RECOVERY_PROOF_REVIEW.md), [runtime guide](docs/runtime/single-tenant-hosted-alpha.md), and focused [threat model](docs/security/single-tenant-hosted-alpha-threat-model.md) cover one authenticated trust domain, shared state, proof-enforced run/approval/cancellation paths, durable attempts, stateless fenced workers, an explicit no-write execution provider, Core-owned atomic dispatch and terminal report projection, failure/reconciliation projection, live PostgreSQL recovery proof, and a deployed API/worker restart rehearsal; no multi-tenancy, enterprise identity, access-material resolver, OpenShell integration, broader writes, HA/PITR, or production-readiness claim |
| Collaborative workflow/catalog state | Implemented locally; live CI acceptance pending | One organization, fixed registered projects, pre-provisioned principals, exact PostgreSQL resource bindings, immutable project catalog versions, bounded audit decisions, and separate alpha compatibility exist; no hostile-tenant, enterprise identity, notification, or hosted-SaaS claim |
| Composable Harness Contracts | Future | Model and runtime work follows stable governance and typed handoffs |
| Reasoning Lineage / Claim Graph | Future | Must not interrupt provider-write correctness or preview readiness |
| Hosted/distributed production backend | Future | Deferred until local contracts and operational boundaries stabilize |

Recent external dogfood feedback is reconciled against the current repository
in [External Dogfood Feedback Reconciliation](docs/concepts/EXTERNAL_DOGFOOD_FEEDBACK_RECONCILIATION.md).
The review confirms that agent-instruction preservation, safe metadata-aware
onboarding, concise/verbose first-run output, mock-demo separation, independent
proportional-governance decision axes, deterministic workload derivation, input
fingerprint invalidation, and immutable run binding are already implemented for
their accepted boundaries. Exact retry and approval-resume reassessment,
one canonical authoritative local-check consumer, all four source-bound
proportional-governance routes, authoritative terminal WorkReport artifact
persistence, and selected actor-bound time-of-use authority are now implemented
and reviewed. These remain explicit selected paths, not broad defaults or
enterprise RBAC. The next load-bearing boundary is the narrow local-host caller
composition authorized by the accepted trusted-host preparation review,
followed by carefully reviewed expansion of proof-bearing consumers and
integrity-safe report/export behavior. No new provider mutation family should
precede these concrete authority and proof boundaries.

## Current Product Boundary

Workflow OS currently does not provide default provider mutations, broad
write-capable adapters, hidden credential loading, automatic provider retries or
recovery, hosted/distributed execution, production nested harness execution,
reasoning lineage, agent swarms, recursive agents, or Level 3/4 autonomy by
default. Historical implementation detail and accepted/deferred boundaries remain
documented in the capability sections below.

Future demo workflow concepts are captured in [Workflow OS Demo Workflow Portfolio](docs/concepts/WORKFLOW_OS_DEMO_WORKFLOW_PORTFOLIO.md). They are candidate examples and benchmark narratives only; they do not implement schemas, runtime behavior, writes, hosted behavior, recursive agents, agent swarms, or release posture changes.

The repo-local `dg/*` workflows are Workflow OS's internal dogfood benchmark workflows for building Workflow OS itself. They are not downstream plug-and-play assets. The generalized user path is `workflow-os init-repo-governance`, `workflow-os first-run`, review-only recommendations, and explicit user-authored or promoted workflows.

Current-product contract hardening is implemented in [Current Product Contract Hardening Report](docs/concepts/CURRENT_PRODUCT_CONTRACT_HARDENING_REPORT.md), following [Current Product Contract Hardening Plan](docs/implementation-plans/current-product-contract-hardening-plan.md), and accepted in [Current Product Contract Hardening Review](docs/concepts/CURRENT_PRODUCT_CONTRACT_HARDENING_REVIEW.md). Recent external testing confirmed that the local governance kernel is credible, but the next preview-readiness risk was user-facing contract clarity: CLI version/build identity, docs truth, scaffold-file documentation, first-run operator UX, and the bridge from review-only recommendations to governed workflow authoring. The hardening pass patched stale current-product docs, added explicit CLI version documentation, verified existing regression coverage for version, scaffold preservation, first-run summary, safe metadata, and recommendation authoring surfaces, and kept the current boundary intact. It does not authorize provider writes, automatic workflow generation, automatic local check execution, schemas, examples, hosted behavior, reasoning lineage, recursive agents, agent swarms, Level 3/4 autonomy, or release posture changes.

Dogfood approval-presentation hardening is now the active self-governance lane. The repo-local runner persists bounded approval-presentation proof during material `phase-start` runs, and dogfood approval enforcement is implemented in [Dogfood Runner Approval-Presentation Enforcement Plan](docs/implementation-plans/dogfood-runner-approval-presentation-enforcement-plan.md) and [Dogfood Runner Approval-Presentation Enforcement Implementation Report](docs/concepts/DOGFOOD_RUNNER_APPROVAL_PRESENTATION_ENFORCEMENT_IMPLEMENTATION_REPORT.md). Material dogfood phase-start output now prints a proof-enforced approval command that passes the persisted `presentation_id` and a bounded max-age freshness policy into the existing opt-in enforcement path; freshness hardening is documented in [Dogfood Approval-Presentation Freshness Enforcement Report](docs/concepts/DOGFOOD_APPROVAL_PRESENTATION_FRESHNESS_ENFORCEMENT_REPORT.md). Bounded approval proof marker inspect/projection is implemented and accepted in [Approval Event Proof Marker Inspect Projection Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_INSPECT_PROJECTION_REVIEW.md). WorkReport and audit citation behavior for proof markers is planned in [Approval Proof Marker WorkReport And Audit Citation Plan](docs/implementation-plans/approval-proof-marker-workreport-audit-citation-plan.md), the first pure in-memory citation derivation helper is implemented in [Approval Proof Marker Citation Helper Report](docs/concepts/APPROVAL_PROOF_MARKER_CITATION_HELPER_REPORT.md) and accepted in [Approval Proof Marker Citation Helper Review](docs/concepts/APPROVAL_PROOF_MARKER_CITATION_HELPER_REVIEW.md), terminal report opt-in integration is implemented in [Terminal Report Approval Proof Marker Citation Integration Report](docs/concepts/TERMINAL_REPORT_APPROVAL_PROOF_MARKER_CITATION_INTEGRATION_REPORT.md) and accepted in [Terminal Report Approval Proof Marker Citation Integration Review](docs/concepts/TERMINAL_REPORT_APPROVAL_PROOF_MARKER_CITATION_INTEGRATION_REVIEW.md), executor report input propagation is implemented in [Executor Proof Marker Citation Report Input Propagation Report](docs/concepts/EXECUTOR_PROOF_MARKER_CITATION_REPORT_INPUT_PROPAGATION_REPORT.md) and accepted in [Executor Proof Marker Citation Report Input Propagation Review](docs/concepts/EXECUTOR_PROOF_MARKER_CITATION_REPORT_INPUT_PROPAGATION_REVIEW.md), audit projection persistence planning is documented in [Approval Proof Marker Audit Projection Persistence Plan](docs/implementation-plans/approval-proof-marker-audit-projection-persistence-plan.md) and accepted in [Approval Proof Marker Audit Projection Persistence Plan Review](docs/concepts/APPROVAL_PROOF_MARKER_AUDIT_PROJECTION_PERSISTENCE_PLAN_REVIEW.md), the first pure in-memory audit projection posture helper is implemented in [Approval Proof Marker Audit Projection Helper Report](docs/concepts/APPROVAL_PROOF_MARKER_AUDIT_PROJECTION_HELPER_REPORT.md) and accepted in [Approval Proof Marker Audit Projection Helper Review](docs/concepts/APPROVAL_PROOF_MARKER_AUDIT_PROJECTION_HELPER_REVIEW.md), durable local audit projection persistence is implemented as an explicit helper in [Approval Proof Marker Durable Audit Projection Persistence Helper Report](docs/concepts/APPROVAL_PROOF_MARKER_DURABLE_AUDIT_PROJECTION_PERSISTENCE_HELPER_REPORT.md) and accepted in [Approval Proof Marker Durable Audit Projection Persistence Helper Review](docs/concepts/APPROVAL_PROOF_MARKER_DURABLE_AUDIT_PROJECTION_PERSISTENCE_HELPER_REVIEW.md), following [Approval Proof Marker Durable Audit Projection Persistence Plan](docs/implementation-plans/approval-proof-marker-durable-audit-projection-persistence-plan.md) and accepted planning in [Approval Proof Marker Durable Audit Projection Persistence Plan Review](docs/concepts/APPROVAL_PROOF_MARKER_DURABLE_AUDIT_PROJECTION_PERSISTENCE_PLAN_REVIEW.md), and the first pure in-memory report artifact proof-marker gate helper is implemented in [Report Artifact Approval Proof Marker Gate Helper Report](docs/concepts/REPORT_ARTIFACT_APPROVAL_PROOF_MARKER_GATE_HELPER_REPORT.md), following [Report Artifact Approval Proof Marker Gate Plan](docs/implementation-plans/report-artifact-approval-proof-marker-gate-plan.md), and accepted in [Report Artifact Approval Proof Marker Gate Helper Review](docs/concepts/REPORT_ARTIFACT_APPROVAL_PROOF_MARKER_GATE_HELPER_REVIEW.md). Store-backed report artifact proof-marker gate integration planning is documented in [Report Artifact Approval Proof Marker Store-Backed Gate Integration Plan](docs/implementation-plans/report-artifact-approval-proof-marker-store-backed-gate-integration-plan.md), and the first explicit store-backed validation helper is implemented in [Report Artifact Approval Proof Marker Store-Backed Gate Helper Report](docs/concepts/REPORT_ARTIFACT_APPROVAL_PROOF_MARKER_STORE_BACKED_GATE_HELPER_REPORT.md) and accepted in [Report Artifact Approval Proof Marker Store-Backed Gate Helper Review](docs/concepts/REPORT_ARTIFACT_APPROVAL_PROOF_MARKER_STORE_BACKED_GATE_HELPER_REVIEW.md). Helper-level artifact-write composition with the store-backed proof-marker gate is implemented in [Report Artifact Proof-Marker Write Composition Helper Report](docs/concepts/REPORT_ARTIFACT_PROOF_MARKER_WRITE_COMPOSITION_HELPER_REPORT.md), following [Report Artifact Proof-Marker Write Composition Plan](docs/implementation-plans/report-artifact-proof-marker-write-composition-plan.md), and accepted in [Report Artifact Proof-Marker Write Composition Helper Review](docs/concepts/REPORT_ARTIFACT_PROOF_MARKER_WRITE_COMPOSITION_HELPER_REVIEW.md). Executor artifact path proof-marker gate integration is implemented in [Executor Artifact Proof-Marker Gate Integration Report](docs/concepts/EXECUTOR_ARTIFACT_PROOF_MARKER_GATE_INTEGRATION_REPORT.md), following [Executor Artifact Proof-Marker Gate Integration Plan](docs/implementation-plans/executor-artifact-proof-marker-gate-integration-plan.md). Default public approval behavior, automatic approvals, executor default proof-marker citation behavior, automatic artifact writing, automatic projection persistence, public approval cards, CLI behavior, schemas, examples, writes, hosted behavior, and release posture changes remain unimplemented.

A new P0 enforcement defect remains open in the dogfood helper: after a
material `phase-start` emitted and persisted a proof-enforced approval
presentation, the generic `dogfood:benchmark approve` route still granted the
same approval without producing the approval proof-use event marker. The
kernel must make the proof-enforced route authoritative for that approval
instead of relying on the executor to select the stronger command. A matching
presentation record without a proof-use marker must remain disclosed as weaker
posture, not described as proof-enforced.

Dogfood approval-presentation denial proof planning is documented in [Dogfood Approval-Presentation Denial Proof Plan](docs/implementation-plans/dogfood-approval-presentation-denial-proof-plan.md), and the focused repo-local implementation is documented in [Dogfood Approval-Presentation Denial Proof Implementation Report](docs/concepts/DOGFOOD_APPROVAL_PRESENTATION_DENIAL_PROOF_IMPLEMENTATION_REPORT.md). Default public approval behavior remains unchanged.

Workflow-declared proof-marker artifact requirements are planned in [Workflow-Declared Proof-Marker Artifact Requirements Plan](docs/implementation-plans/workflow-declared-proof-marker-artifact-requirements-plan.md), the first internal model/policy-mapping slice is implemented in [Workflow-Declared Proof-Marker Artifact Requirement Model Report](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_REQUIREMENT_MODEL_REPORT.md), and accepted in [Workflow-Declared Proof-Marker Artifact Requirement Model Review](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_REQUIREMENT_MODEL_REVIEW.md). Schema/parser/SDK vocabulary is implemented in [Workflow-Declared Proof-Marker Artifact Requirement Schema Report](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_REQUIREMENT_SCHEMA_REPORT.md), following [Workflow-Declared Proof-Marker Artifact Requirement Schema Plan](docs/implementation-plans/workflow-declared-proof-marker-artifact-requirement-schema-plan.md), and accepted in [Workflow-Declared Proof-Marker Artifact Requirement Schema Review](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_REQUIREMENT_SCHEMA_REVIEW.md). The pure runtime derivation helper is implemented in [Workflow-Declared Proof-Marker Artifact Runtime Derivation Helper Report](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_RUNTIME_DERIVATION_HELPER_REPORT.md), following [Workflow-Declared Proof-Marker Artifact Runtime Derivation Plan](docs/implementation-plans/workflow-declared-proof-marker-artifact-runtime-derivation-plan.md), accepted in [Workflow-Declared Proof-Marker Artifact Runtime Derivation Helper Review](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_RUNTIME_DERIVATION_HELPER_REVIEW.md), and explicit executor artifact-path integration is implemented in [Workflow-Declared Proof-Marker Artifact Executor Integration Report](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_EXECUTOR_INTEGRATION_REPORT.md), following [Workflow-Declared Proof-Marker Artifact Executor Integration Plan](docs/implementation-plans/workflow-declared-proof-marker-artifact-executor-integration-plan.md), and accepted in [Workflow-Declared Proof-Marker Artifact Executor Integration Review](docs/concepts/WORKFLOW_DECLARED_PROOF_MARKER_ARTIFACT_EXECUTOR_INTEGRATION_REVIEW.md). Executor-adjacent approval proof-marker projection persistence is implemented in [Executor-Adjacent Approval Proof-Marker Projection Persistence Helper Report](docs/concepts/EXECUTOR_ADJACENT_APPROVAL_PROOF_MARKER_PROJECTION_PERSISTENCE_HELPER_REPORT.md), following [Executor-Adjacent Approval Proof-Marker Projection Persistence Plan](docs/implementation-plans/executor-adjacent-approval-proof-marker-projection-persistence-plan.md), and accepted in [Executor-Adjacent Approval Proof-Marker Projection Persistence Helper Review](docs/concepts/EXECUTOR_ADJACENT_APPROVAL_PROOF_MARKER_PROJECTION_PERSISTENCE_HELPER_REVIEW.md). Explicit projected proof-marker artifact-path composition is implemented in [Explicit Projected Proof-Marker Artifact Composition Report](docs/concepts/EXPLICIT_PROJECTED_PROOF_MARKER_ARTIFACT_COMPOSITION_REPORT.md), following [Explicit Artifact-Path Composition Plan](docs/implementation-plans/explicit-artifact-path-composition-plan.md), and accepted in [Explicit Projected Proof-Marker Artifact Composition Review](docs/concepts/EXPLICIT_PROJECTED_PROOF_MARKER_ARTIFACT_COMPOSITION_REVIEW.md). Approval-resume artifact/projection composition is implemented in [Approval-Resume Artifact Projection Composition Report](docs/concepts/APPROVAL_RESUME_ARTIFACT_PROJECTION_COMPOSITION_REPORT.md), following [Approval-Resume Artifact Projection Composition Plan](docs/implementation-plans/approval-resume-artifact-projection-composition-plan.md), and accepted in [Approval-Resume Artifact Projection Composition Review](docs/concepts/APPROVAL_RESUME_ARTIFACT_PROJECTION_COMPOSITION_REVIEW.md). The helper is an explicit, local, caller-supplied-store boundary for persisting bounded approval proof-marker posture from supplied workflow run approval decision events before terminal report artifact gates need durable projection coverage. The schema now knows `report_artifact_requirements.approval_proof_markers`; `not_required` passes default validation, while `projection_required` and `marker_required` fail default semantic validation except in the explicit artifact/proof-marker-gate executor path that derives and enforces them. Default executor enforcement, automatic artifact writing, automatic projection persistence, CLI behavior, examples, provider writes, hosted behavior, reasoning lineage, and release posture changes remain unimplemented.

P0 existing-repo onboarding fixes are planned in [Existing Repo Governance Onboarding Plan](docs/implementation-plans/existing-repo-governance-onboarding-plan.md). The first scaffold slice, `workflow-os init-repo-governance`, is implemented and reviewed. The first-run ledger/report posture slice, `workflow-os first-run`, is implemented in [First-Run Governed Ledger/Report Plan](docs/implementation-plans/first-run-governed-ledger-report-plan.md). It connects, maps, documents, discloses gaps, validates bounded report sections/disclosures, and recommends first workflows/checkpoints before mature custom workflows exist. It emits a report-ready context rather than fabricating a terminal WorkReport, and it does not authorize arbitrary command execution, write-capable adapters, hosted behavior, recursive agents, agent swarms, or Level 3/4 autonomy. Corrected existing-repo onboarding retesting identified follow-up P0 UX fixes, implemented in [Onboarding Retest P0 Fixes Report](docs/concepts/ONBOARDING_RETEST_P0_FIXES_REPORT.md), to make `first-run` part of the scaffolded next-step path, make generated agent instructions portable to downstream repos, improve missing-manifest guidance, and clarify optional schema doctor posture. Additional real-repository onboarding testing identified the next P0 UX lane in [Real-Repo Onboarding UX Plan](docs/implementation-plans/real-repo-onboarding-ux-plan.md) and [Real-Repo Onboarding UX Plan Report](docs/concepts/REAL_REPO_ONBOARDING_UX_PLAN_REPORT.md): preserve existing agent guidance by default, make `first-run` safe-repo-metadata-aware, produce more concrete review-only recommendations, and clearly separate real first-run posture from the optional mock approval/audit demo. The first implementation slice now preserves existing `AGENTS.md` content by default in `init-repo-governance` and `init-agent-harness`, updates managed Workflow OS blocks in place, keeps explicit `--force` replacement, and emits bounded dry-run/preservation messages without echoing existing file content. The second implementation slice adds bounded `package.json`/TypeScript first-run metadata detection and review-only recommendations, documented in [Safe Repo Metadata First-Run Recommendations Report](docs/concepts/SAFE_REPO_METADATA_FIRST_RUN_RECOMMENDATIONS_REPORT.md); it reports script keys, package-manager posture, TypeScript markers, conventional source/test directories, GitHub workflow counts, and common repo-document presence without executing commands, reading source contents, copying script bodies, or auto-generating workflows. The third implementation slice adds a concise human `what_matters_now` summary and labels the generated mock workflow command as an optional approval/audit demo, documented in [First-Run Summary And Demo Separation Report](docs/concepts/FIRST_RUN_SUMMARY_DEMO_SEPARATION_REPORT.md). The fourth implementation slice adds `workflow-os first-run --verbose`, keeping default human output concise while preserving the full bounded posture matrix for users who want audit detail. The fifth implementation slice adds bounded Rust, Python, Go, and GitHub Actions metadata labels plus concrete review-only first-run recommendations, documented in [Broader Ecosystem First-Run Metadata Report](docs/concepts/BROADER_ECOSYSTEM_FIRST_RUN_METADATA_REPORT.md) and accepted with non-blocking follow-ups in [Broader Ecosystem First-Run Metadata Review](docs/concepts/BROADER_ECOSYSTEM_FIRST_RUN_METADATA_REVIEW.md); it reports manifest/lockfile/count labels only and still does not read manifest bodies, execute commands, inspect source contents, call providers, generate workflows, or register workflows. The sixth implementation slice adds bounded recommendation next-action hints to default, verbose, and preview JSON first-run output, documented in [First-Run Recommendation Next-Action Report](docs/concepts/FIRST_RUN_RECOMMENDATION_NEXT_ACTION_REPORT.md) and accepted with non-blocking follow-ups in [First-Run Recommendation Next-Action Review](docs/concepts/FIRST_RUN_RECOMMENDATION_NEXT_ACTION_REVIEW.md); it makes recommendations easier to review and author explicitly without automatic workflow generation, command execution, provider calls, schemas, examples, writes, hosted behavior, recursive agents, agent swarms, Level 3/4 autonomy, or release posture changes. The follow-on bounded detail surface is implemented as `workflow-os first-run --recommendation <id>` in [First-Run Recommendation Detail Implementation Report](docs/concepts/FIRST_RUN_RECOMMENDATION_DETAIL_IMPLEMENTATION_REPORT.md), following [First-Run Recommendation Detail Plan](docs/implementation-plans/first-run-recommendation-detail-plan.md), and accepted in [First-Run Recommendation Detail Implementation Review](docs/concepts/FIRST_RUN_RECOMMENDATION_DETAIL_IMPLEMENTATION_REVIEW.md); it lets operators inspect why an individual recommendation exists while keeping recommendations review-only and non-mutating. Governed workflow authoring is now planned in [Governed Workflow Authoring Plan](docs/implementation-plans/governed-workflow-authoring-plan.md), and the first helper-only slice is implemented in [Governed Workflow Draft Proposal Implementation Report](docs/concepts/GOVERNED_WORKFLOW_DRAFT_PROPOSAL_IMPLEMENTATION_REPORT.md) and accepted in [Governed Workflow Draft Proposal Implementation Review](docs/concepts/GOVERNED_WORKFLOW_DRAFT_PROPOSAL_IMPLEMENTATION_REVIEW.md): recommendation-to-draft authoring now exposes inactive proposal obligations through recommendation detail output. The dry-run CLI boundary is implemented in [Governed Workflow Authoring CLI Dry-Run Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_CLI_DRY_RUN_IMPLEMENTATION_REPORT.md) and accepted in [Governed Workflow Authoring CLI Dry-Run Implementation Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_CLI_DRY_RUN_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow --from-recommendation <id> --dry-run` previews inactive authoring obligations before any future workflow generation, file writing, registration, command execution, provider calls, schemas, examples, hosted behavior, or writes are considered. The explicit inactive file-output boundary is implemented in [Governed Workflow Authoring File Output Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_FILE_OUTPUT_IMPLEMENTATION_REPORT.md), following [Governed Workflow Authoring File Output Plan](docs/implementation-plans/governed-workflow-authoring-file-output-plan.md): `workflow-os author workflow --from-recommendation <id> --output workflows/drafts/<name>.workflow.yml` writes one review-only draft under `workflows/drafts/`, checks path safety and duplicate workflow ids, refuses overwrites, and still avoids workflow registration, promotion, command execution, provider calls, runtime state, schemas, examples, hosted behavior, write-capable adapters, and release posture changes.

Governed workflow authoring promotion and steward review is planned in [Governed Workflow Authoring Promotion And Steward Review Plan](docs/implementation-plans/governed-workflow-authoring-promotion-plan.md). Promotion is the boundary where an inactive draft becomes an active workflow spec, and it must require deterministic preflight, owner/escalation completion, policy/evidence/check/report posture, conflict checks, and explicit steward or delegated maintainer approval. The first preflight-only implementation is documented in [Governed Workflow Authoring Promotion Preflight Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_PROMOTION_PREFLIGHT_IMPLEMENTATION_REPORT.md) and accepted in [Governed Workflow Authoring Promotion Preflight Implementation Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_PROMOTION_PREFLIGHT_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow preflight --draft workflows/drafts/<name>.workflow.yml` inspects one inactive draft, reports bounded blocker/warning codes, checks active workflow id conflicts, and validates the draft as a candidate without moving files, registering workflows, activating drafts, creating runtime state, executing commands, calling providers, adding schemas, adding examples, enabling writes, or changing release posture. The steward-review boundary is planned in [Governed Workflow Authoring Steward Review Plan](docs/implementation-plans/governed-workflow-authoring-steward-review-plan.md) and documented in [Governed Workflow Authoring Steward Review Plan Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_STEWARD_REVIEW_PLAN_REPORT.md); the first pure in-memory steward-review helper is implemented in [Governed Workflow Authoring Steward Review Helper Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_STEWARD_REVIEW_HELPER_REPORT.md) and accepted in [Governed Workflow Authoring Steward Review Helper Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_STEWARD_REVIEW_HELPER_REVIEW.md). The bounded CLI preview surface is implemented in [Governed Workflow Authoring Steward Review CLI Preview Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_STEWARD_REVIEW_CLI_PREVIEW_IMPLEMENTATION_REPORT.md), following [Governed Workflow Authoring Steward Review CLI Preview Plan](docs/implementation-plans/governed-workflow-authoring-steward-review-cli-preview-plan.md), and accepted in [Governed Workflow Authoring Steward Review CLI Preview Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_STEWARD_REVIEW_CLI_PREVIEW_REVIEW.md): `workflow-os author workflow steward-review --draft ...` derives fresh preflight context, calls the existing in-memory helper, and prints a bounded review card and decision result. The first active promotion implementation is documented in [Governed Workflow Authoring Active Promotion Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_ACTIVE_PROMOTION_IMPLEMENTATION_REPORT.md), following [Governed Workflow Authoring Active Promotion Plan](docs/implementation-plans/governed-workflow-authoring-active-promotion-plan.md), and accepted in [Governed Workflow Authoring Active Promotion Implementation Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_ACTIVE_PROMOTION_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow promote --draft ...` derives fresh preflight context, validates the candidate in active-placement context before writing, requires explicit reviewer/reason input, refuses active-path overwrites, writes exactly one active workflow file, preserves the draft, and reloads validation after the write. Draft cleanup and supersession semantics are planned in [Governed Workflow Authoring Draft Cleanup And Supersession Plan](docs/implementation-plans/governed-workflow-authoring-draft-cleanup-plan.md) and documented in [Governed Workflow Authoring Draft Cleanup Plan Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_DRAFT_CLEANUP_PLAN_REPORT.md); the first non-mutating draft-status inspection command is implemented in [Governed Workflow Authoring Draft Status Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_DRAFT_STATUS_IMPLEMENTATION_REPORT.md) and accepted in [Governed Workflow Authoring Draft Status Implementation Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_DRAFT_STATUS_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow draft-status --draft ...` reports active candidate, promoted-preserved, or superseded-by-active status without moving, editing, deleting, archiving, promoting, registering, creating runtime state, executing commands, calling providers, adding schemas, adding examples, enabling writes, or changing release posture. The first explicit archive command is implemented in [Governed Workflow Authoring Draft Archive Command Implementation Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_DRAFT_ARCHIVE_COMMAND_IMPLEMENTATION_REPORT.md), following [Governed Workflow Authoring Draft Archive Command Plan](docs/implementation-plans/governed-workflow-authoring-draft-archive-command-plan.md), and accepted in [Governed Workflow Authoring Draft Archive Command Implementation Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_DRAFT_ARCHIVE_COMMAND_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow archive-draft --draft ... --reviewer ... --reason ...` supports dry-run preview and moves exactly one eligible promoted/superseded draft into `workflows/drafts/archive/` while refusing active candidates and archive overwrite. Workflow authoring catalog and persisted stewardship are planned in [Governed Workflow Authoring Catalog And Stewardship Plan](docs/implementation-plans/governed-workflow-authoring-catalog-stewardship-plan.md), documented in [Governed Workflow Authoring Catalog And Stewardship Plan Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_CATALOG_STEWARDSHIP_PLAN_REPORT.md), implemented as core model only in [Governed Workflow Authoring Catalog And Stewardship Core Model Report](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_CATALOG_STEWARDSHIP_CORE_MODEL_REPORT.md), and accepted in [Governed Workflow Authoring Catalog And Stewardship Core Model Review](docs/concepts/GOVERNED_WORKFLOW_AUTHORING_CATALOG_STEWARDSHIP_CORE_MODEL_REVIEW.md). Local catalog persistence and promotion/archive integration are planned in [Workflow Catalog Persistence And Stewardship Integration Plan](docs/implementation-plans/workflow-catalog-persistence-plan.md). The first local workflow catalog store helper is implemented in [Workflow Catalog Store Helper Report](docs/concepts/WORKFLOW_CATALOG_STORE_HELPER_REPORT.md) and accepted in [Workflow Catalog Store Helper Review](docs/concepts/WORKFLOW_CATALOG_STORE_HELPER_REVIEW.md): it writes and reads validated catalog, stewardship, and archive records under caller-supplied `.workflow-os/catalog/`-style roots with encoded file names, duplicate rejection, deterministic listing, health summaries, and non-leaking errors. Workflow catalog indexing and conflict helper planning is documented in [Workflow Catalog Indexing And Conflict Helper Plan](docs/implementation-plans/workflow-catalog-indexing-conflict-plan.md). The pure in-memory indexing/conflict helper is implemented in [Workflow Catalog Indexing Conflict Helper Report](docs/concepts/WORKFLOW_CATALOG_INDEXING_CONFLICT_HELPER_REPORT.md): it builds deterministic catalog inventory and bounded conflict disclosures from explicit active workflow, draft, archived draft, catalog, stewardship, and archive inputs. Maintainer review in [Workflow Catalog Indexing Conflict Helper Review](docs/concepts/WORKFLOW_CATALOG_INDEXING_CONFLICT_HELPER_REVIEW.md) found one blocker: serde deserialization can bypass constructor validation for exported helper summary and conflict types. The blocker fix is documented in [Workflow Catalog Indexing Conflict Helper Blocker Fix Report](docs/concepts/WORKFLOW_CATALOG_INDEXING_CONFLICT_HELPER_BLOCKER_FIX_REPORT.md) and accepted in [Workflow Catalog Indexing Conflict Helper Blocker Fix Review](docs/concepts/WORKFLOW_CATALOG_INDEXING_CONFLICT_HELPER_BLOCKER_FIX_REVIEW.md). Workflow catalog command integration is planned in [Workflow Catalog Command Integration Plan](docs/implementation-plans/workflow-catalog-command-integration-plan.md), and the first non-mutating status command is implemented in [Workflow Catalog Status Command Report](docs/concepts/WORKFLOW_CATALOG_STATUS_COMMAND_REPORT.md): `workflow-os author workflow catalog-status` consumes loader-visible active workflows, inactive drafts, archived drafts, and optional local catalog-store records through the reviewed index helper, then reports bounded inventory and conflict summaries without writing files or creating catalog roots. Opt-in promotion catalog record writing is implemented in [Promotion Catalog Write Implementation Report](docs/concepts/PROMOTION_CATALOG_WRITE_IMPLEMENTATION_REPORT.md). Persisted approvals, workflow catalog registration beyond loader-visible file placement, draft deletion, automatic archive cleanup, runtime state, schemas, examples, hosted behavior, writes, and release posture changes remain unimplemented; archive metadata catalog writes are implemented only as explicit local archive sidecars.

Workflow catalog persistence integration planning has been refreshed after the accepted status command review. Opt-in steward-review persistence is implemented in [Workflow Catalog Steward Review Persistence Report](docs/concepts/WORKFLOW_CATALOG_STEWARD_REVIEW_PERSISTENCE_REPORT.md) and accepted in [Workflow Catalog Steward Review Persistence Review](docs/concepts/WORKFLOW_CATALOG_STEWARD_REVIEW_PERSISTENCE_REVIEW.md): `workflow-os author workflow steward-review --persist-stewardship` writes one validated local catalog stewardship record for an explicit review decision while preserving the default preview-only behavior. Opt-in promotion catalog writes are implemented in [Promotion Catalog Write Implementation Report](docs/concepts/PROMOTION_CATALOG_WRITE_IMPLEMENTATION_REPORT.md), following [Promotion Catalog Write Plan](docs/implementation-plans/promotion-catalog-write-plan.md), and accepted in [Promotion Catalog Write Implementation Review](docs/concepts/PROMOTION_CATALOG_WRITE_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow promote --persist-catalog-record` writes one validated workflow catalog record after active promotion validation and may cite a verified persisted stewardship decision. Archive metadata writes are implemented in [Archive Metadata Write Implementation Report](docs/concepts/ARCHIVE_METADATA_WRITE_IMPLEMENTATION_REPORT.md), following [Archive Metadata Write Plan](docs/implementation-plans/archive-metadata-write-plan.md), and accepted in [Archive Metadata Write Implementation Review](docs/concepts/ARCHIVE_METADATA_WRITE_IMPLEMENTATION_REVIEW.md): `workflow-os author workflow archive-draft --persist-archive-record` writes one validated local archive sidecar for successful archive moves. Workflow catalog repair and recovery planning is documented in [Workflow Catalog Repair And Recovery Plan](docs/implementation-plans/workflow-catalog-repair-recovery-plan.md) and accepted in [Workflow Catalog Repair And Recovery Plan Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_RECOVERY_PLAN_REVIEW.md). The first non-mutating repair proposal helper is implemented in [Workflow Catalog Repair Proposal Helper Report](docs/concepts/WORKFLOW_CATALOG_REPAIR_PROPOSAL_HELPER_REPORT.md) and accepted in [Workflow Catalog Repair Proposal Helper Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_PROPOSAL_HELPER_REVIEW.md): it maps existing catalog-status conflicts into bounded review-required proposal records without reading files, writing records, applying repairs, or mutating runtime state. The read-only repair dry-run CLI surface is implemented in [Workflow Catalog Repair Dry-Run CLI Report](docs/concepts/WORKFLOW_CATALOG_REPAIR_DRY_RUN_CLI_REPORT.md) and accepted in [Workflow Catalog Repair Dry-Run CLI Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_DRY_RUN_CLI_REVIEW.md): `workflow-os author workflow catalog-repair --dry-run` loads the same bounded catalog-status inputs and prints review-required repair proposals without writing files, applying repairs, deleting records, overwriting records, registering workflows, creating runtime state, or calling providers. Repair proposal review and approval is planned in [Workflow Catalog Repair Proposal Review And Approval Plan](docs/implementation-plans/workflow-catalog-repair-proposal-review-approval-plan.md) and accepted in [Workflow Catalog Repair Proposal Review And Approval Plan Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_PROPOSAL_REVIEW_APPROVAL_PLAN_REVIEW.md). The in-memory repair proposal review model/helper is implemented in [Workflow Catalog Repair Proposal Review Helper Report](docs/concepts/WORKFLOW_CATALOG_REPAIR_PROPOSAL_REVIEW_HELPER_REPORT.md) and accepted in [Workflow Catalog Repair Proposal Review Helper Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_PROPOSAL_REVIEW_HELPER_REVIEW.md): it records bounded maintainer decisions against typed repair proposals, preserves proposal identity for stale-checking, cites stable approval/policy/evidence/validation/report references, and remains in-memory only. Repair review persistence is implemented at the core store-helper boundary in [Workflow Catalog Repair Review Store Helper Report](docs/concepts/WORKFLOW_CATALOG_REPAIR_REVIEW_STORE_HELPER_REPORT.md) and accepted in [Workflow Catalog Repair Review Store Helper Review](docs/concepts/WORKFLOW_CATALOG_REPAIR_REVIEW_STORE_HELPER_REVIEW.md): `LocalWorkflowCatalogStore` can write, read, and list validated repair review sidecars under `repair-reviews/` only when the review matches a fresh proposal identity. Explicit CLI repair review write behavior is implemented in [Workflow Catalog Repair Review CLI Write Implementation Report](docs/concepts/WORKFLOW_CATALOG_REPAIR_REVIEW_CLI_WRITE_IMPLEMENTATION_REPORT.md), following [Workflow Catalog Repair Review CLI Write Plan](docs/implementation-plans/workflow-catalog-repair-review-cli-write-plan.md): `workflow-os author workflow catalog-repair review --dry-run --persist-review ...` recomputes fresh proposals, selects exactly one proposal id, constructs a bounded review, and writes exactly one local repair review sidecar without applying repairs. Repair apply mode, automatic repair, deletion, overwrite, workflow runtime registration, schemas, examples, hosted behavior, provider calls, and release posture changes remain deferred.

First-run authoring command guidance is implemented in [First-Run Authoring Command Guidance Implementation Report](docs/concepts/FIRST_RUN_AUTHORING_COMMAND_GUIDANCE_IMPLEMENTATION_REPORT.md), following [First-Run Authoring Command Guidance Plan](docs/implementation-plans/first-run-authoring-command-guidance-plan.md). Default `workflow-os first-run` output now makes the existing non-mutating recommendation detail and authoring dry-run commands visible for one already-computed recommendation without automatically generating, writing, registering, promoting, running, approving, or validating workflows.

First-run detected-vs-scaffolded metadata clarity is implemented in [First-Run Metadata Provenance Clarity Report](docs/concepts/FIRST_RUN_METADATA_PROVENANCE_CLARITY_REPORT.md). Scaffold-only Workflow OS test directories are reported under `workflow_os_scaffold_dirs` instead of conventional repository `test_dirs`, so generated governance files are not mistaken for user repository test metadata.

P0 scaffold field operationalization is planned in [Scaffold Field Operationalization Plan](docs/implementation-plans/scaffold-field-operationalization-plan.md). The core product requirement is that rich scaffold/YAML fields must not become decorative metadata as automation increases. Every important scaffolded field should have an explicit posture: enforced, validated, disclosed, advisory, or deferred. The first implementation extends `workflow-os first-run` with a bounded governance field posture summary for ownership, escalation, profile, approvals, policy, evidence/checks, audit/observability, side-effect/capability posture, and advisory/deferred fields; it is documented in [First-Run Governance Field Posture Report](docs/concepts/FIRST_RUN_GOVERNANCE_FIELD_POSTURE_REPORT.md) and accepted with non-blocking follow-ups in [First-Run Governance Field Posture Review](docs/concepts/FIRST_RUN_GOVERNANCE_FIELD_POSTURE_REVIEW.md). The second implementation adds a deterministic warning-only ownership/escalation check to `workflow-os first-run`, documented in [Ownership And Escalation Check Report](docs/concepts/OWNERSHIP_ESCALATION_CHECK_REPORT.md) and accepted with non-blocking follow-ups in [Ownership And Escalation Check Review](docs/concepts/OWNERSHIP_ESCALATION_CHECK_REVIEW.md). The third implementation adds a warning-only first-run spec-field coverage check, documented in [Spec Field Coverage Check Report](docs/concepts/SPEC_FIELD_COVERAGE_CHECK_REPORT.md) and accepted with non-blocking follow-ups in [Spec Field Coverage Check Review](docs/concepts/SPEC_FIELD_COVERAGE_CHECK_REVIEW.md). Workflow discovery field coverage integration is implemented as bounded first-run recommendation output in [Workflow Discovery Field Coverage Integration Report](docs/concepts/WORKFLOW_DISCOVERY_FIELD_COVERAGE_INTEGRATION_REPORT.md), following [Workflow Discovery Field Coverage Integration Plan](docs/implementation-plans/workflow-discovery-field-coverage-integration-plan.md): recommendations now cite existing posture, ownership/escalation, and spec-field coverage codes while remaining review-only. This lane does not authorize schema changes, automatic command execution, automatic workflow generation, catalog storage, RBAC, escalation notifications, provider writes, hosted behavior, recursive agents, agent swarms, or Level 3/4 autonomy.

P0 policy effect enforcement is implemented in [Policy Effect Enforcement P0 Report](docs/concepts/POLICY_EFFECT_ENFORCEMENT_P0_REPORT.md), following [Policy Effect Enforcement P0 Plan](docs/implementation-plans/policy-effect-enforcement-p0-plan.md), and reviewed in [Policy Effect Enforcement P0 Review](docs/concepts/POLICY_EFFECT_ENFORCEMENT_P0_REVIEW.md). The core requirement is: declared policy effects must be enforced or rejected. Policy files must not become decorative governance strings. The first implementation adds a small typed v0 policy-effect vocabulary, rejects unsupported or misplaced effects fail-closed during validation, rejects unsupported policy-rule actor bindings, and feeds supported effects into the local executor/conservative policy boundary for approval, retry, escalation, and supported read-only adapter access. The review identified a blocker: standalone `max_attempts=N` validated as retry policy vocabulary but did not enable runtime retry. That blocker is fixed in [Policy Effect Enforcement P0 Blocker Fix Report](docs/concepts/POLICY_EFFECT_ENFORCEMENT_P0_BLOCKER_FIX_REPORT.md) and accepted in [Policy Effect Enforcement P0 Blocker Fix Review](docs/concepts/POLICY_EFFECT_ENFORCEMENT_P0_BLOCKER_FIX_REVIEW.md): standalone `max_attempts=N` now enables bounded retry and is covered by model and executor regression tests. This does not authorize a broad policy DSL, RBAC/IdP, hosted policy service, write-capable adapters, side-effect execution, schemas, recursive agents, agent swarms, or Level 3/4 autonomy.

High-assurance approval controls are planned in [High-Assurance Approval Controls Plan](docs/implementation-plans/high-assurance-approval-controls-plan.md), and the domain-neutral core model is implemented in [High-Assurance Approval Control Core Model Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_CONTROL_CORE_MODEL_REPORT.md). The core model review identified a nested required-reference deserialization blocker, fixed in [High-Assurance Approval Control Core Model Blocker Fix Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_CONTROL_CORE_MODEL_BLOCKER_FIX_REPORT.md) and accepted in [High-Assurance Approval Control Core Model Blocker Fix Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_CONTROL_CORE_MODEL_BLOCKER_FIX_REVIEW.md). Opt-in runtime enforcement is planned in [High-Assurance Approval Runtime Enforcement Plan](docs/implementation-plans/high-assurance-approval-runtime-enforcement-plan.md), the first pure validation helper is implemented in [High-Assurance Approval Runtime Validation Helper Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_RUNTIME_VALIDATION_HELPER_REPORT.md) and accepted with non-blocking follow-ups in [High-Assurance Approval Runtime Validation Helper Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_RUNTIME_VALIDATION_HELPER_REVIEW.md), and the first opt-in executor-integrated enforcement slice is implemented in [High-Assurance Approval Executor Enforcement Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_EXECUTOR_ENFORCEMENT_REPORT.md) and accepted with non-blocking follow-ups in [High-Assurance Approval Executor Enforcement Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_EXECUTOR_ENFORCEMENT_REVIEW.md). WorkReport disclosure planning is documented in [WorkReport High-Assurance Approval Disclosure Plan](docs/implementation-plans/work-report-high-assurance-approval-disclosure-plan.md), the first explicit report-only disclosure slice is implemented in [WorkReport High-Assurance Approval Disclosure Report](docs/concepts/WORK_REPORT_HIGH_ASSURANCE_APPROVAL_DISCLOSURE_REPORT.md), the first pure high-assurance approval disclosure discovery helper is implemented in [High-Assurance Approval Disclosure Discovery Plan](docs/implementation-plans/high-assurance-approval-disclosure-discovery-plan.md) and accepted with non-blocking follow-ups in [High-Assurance Approval Disclosure Discovery Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_DISCLOSURE_DISCOVERY_REVIEW.md), the first explicit in-memory executor/report disclosure bridge is implemented in [High-Assurance Approval Disclosure Executor/Report Integration Plan](docs/implementation-plans/high-assurance-approval-disclosure-executor-report-integration-plan.md), the explicit report artifact high-assurance disclosure gate is implemented in [Report Artifact High-Assurance Approval Disclosure Gate Plan](docs/implementation-plans/report-artifact-high-assurance-disclosure-gate-plan.md) and accepted with non-blocking follow-ups in [Report Artifact High-Assurance Disclosure Gate Review](docs/concepts/REPORT_ARTIFACT_HIGH_ASSURANCE_DISCLOSURE_GATE_REVIEW.md), and workflow-declared high-assurance artifact requirements are planned in [Workflow-Declared High-Assurance Artifact Requirement Plan](docs/implementation-plans/workflow-declared-high-assurance-artifact-requirement-plan.md). The first internal model/policy-mapping slice is implemented in [Workflow-Declared High-Assurance Artifact Requirement Model Report](docs/concepts/WORKFLOW_DECLARED_HIGH_ASSURANCE_ARTIFACT_REQUIREMENT_MODEL_REPORT.md), and the first workflow schema/parser/SDK/validation slice is implemented in [Workflow-Declared High-Assurance Artifact Requirement Schema Report](docs/concepts/WORKFLOW_DECLARED_HIGH_ASSURANCE_ARTIFACT_REQUIREMENT_SCHEMA_REPORT.md), following [Workflow-Declared High-Assurance Artifact Requirement Schema Plan](docs/implementation-plans/workflow-declared-high-assurance-artifact-requirement-schema-plan.md). The pure workflow-declared artifact gate derivation helper is implemented in [Workflow-Declared High-Assurance Artifact Requirement Runtime Derivation Report](docs/concepts/WORKFLOW_DECLARED_HIGH_ASSURANCE_ARTIFACT_REQUIREMENT_RUNTIME_DERIVATION_REPORT.md), following [Workflow-Declared High-Assurance Artifact Requirement Runtime Derivation Plan](docs/implementation-plans/workflow-declared-high-assurance-artifact-requirement-runtime-derivation-plan.md), and accepted in [Workflow-Declared High-Assurance Artifact Requirement Runtime Derivation Review](docs/concepts/WORKFLOW_DECLARED_HIGH_ASSURANCE_ARTIFACT_REQUIREMENT_RUNTIME_DERIVATION_REVIEW.md). Explicit executor artifact-path integration is implemented in [Workflow-Declared High-Assurance Artifact Requirement Executor Integration Plan](docs/implementation-plans/workflow-declared-high-assurance-artifact-requirement-executor-integration-plan.md). High-assurance approval-resume artifact/projection composition is implemented in [High-Assurance Approval-Resume Artifact Projection Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_RESUME_ARTIFACT_PROJECTION_REPORT.md), following [High-Assurance Approval-Resume Artifact Projection Plan](docs/implementation-plans/high-assurance-approval-resume-artifact-projection-plan.md), accepted with non-blocking follow-ups in [High-Assurance Approval-Resume Artifact Projection Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_RESUME_ARTIFACT_PROJECTION_REVIEW.md), hardened in [High-Assurance Approval-Resume Artifact Projection Hardening Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_RESUME_ARTIFACT_PROJECTION_HARDENING_REPORT.md), and accepted with non-blocking follow-ups in [High-Assurance Approval-Resume Artifact Projection Hardening Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_RESUME_ARTIFACT_PROJECTION_HARDENING_REVIEW.md). This is a safety-sensitive prerequisite before write-capable adapter work: sensitive or irreversible actions need explicit requester/approver posture, evidence and policy context, expiration/revocation semantics, auditability, and WorkReport disclosure. The current implementation provides model vocabulary, an explicit in-memory validation helper, an opt-in executor approval decision method, explicit report input/disclosure propagation, a pure disclosure derivation helper, an additive approval decision-with-disclosure executor API, an explicit opt-in report artifact disclosure gate, an internal artifact requirement-to-gate policy mapping model, a workflow schema field, a pure workflow-to-artifact-gate derivation helper, an explicit artifact-capable executor path that derives workflow-declared gate policy and composes it with caller policy by strictness, and an explicit high-assurance approval-resume artifact/projection helper that requires durable approval-presentation proof plus high-assurance validation before projection-backed artifact writing. The hardening follow-up now derives effective artifact policy before approval mutation and covers exact-helper denial, projection failure, same-actor rejection, and disclosure-conflict fail-closed behavior. Enforcement postures remain semantically rejected outside the explicit artifact-capable executor path; this does not implement automatic high-assurance approval enforcement, automatic report generation, automatic artifact writing from default executor paths, write-capable adapters, RBAC/IdP, quorum approval, hosted behavior, side-effect execution, CLI behavior, examples, or Level 3/4 autonomy.


Governance strictness profiles and enterprise stewardship are planned in [Governance Strictness Profiles And Stewardship Plan](docs/implementation-plans/governance-strictness-profiles-and-stewardship-plan.md). The first local disclosure model is implemented in [Governance Strictness Profile Disclosure Model Report](docs/concepts/GOVERNANCE_STRICTNESS_PROFILE_DISCLOSURE_MODEL_REPORT.md): `workflow-os first-run` now uses typed core vocabulary to disclose the current `observe_and_report` posture instead of raw strings. This is an important separation point: a single local user may choose non-blocking observe/report-only governance so the agent can execute quickly while Workflow OS standardizes evidence, skipped-check disclosure, side-effect disclosure, audit posture, and reports. Enterprise deployments need a steward/admin layer that decides which profiles are allowed, which gates require humans, which gates may be satisfied by agent-provided evidence, who owns workflows, who can approve workflow changes, and when escalation is required. The local preview does not implement admin controls, RBAC, IdP integration, hosted policy enforcement, enterprise notification/escalation, write-capable adapters, or Level 3/4 autonomy.

Cross-project architecture review notes are captured in [Metric Protocol Learnings For Workflow OS](docs/concepts/METRIC_PROTOCOL_LEARNINGS_FOR_WORKFLOW_OS.md). The review reinforces stable identity, content-addressed contracts, conformance suites, machine-readable agent safety disclosures, local-first/federation-ready store posture, and deferred signed provenance. It does not authorize a hosted registry, cryptographic signing, MCP server, write-capable adapters, or workflow schema changes.

**Later, optional metric proof composition.** Keep Metric Protocol as a
separate domain protocol, not a current Workflow OS dependency. The
[companion trust investigation and bounded pilot](docs/concepts/METRIC_PROTOCOL_LEARNINGS_FOR_WORKFLOW_OS.md#future-metric-proof-composition)
require verifier-derived registry precedence and independently anchored
organizational identity before evaluating a shared proof library or
integration. Once those checks and the applicable Workflow OS continuation,
reconciliation and proof boundaries pass, test one isolated metric operation:
Workflow OS governs it, Metric Protocol verifies the exact definition, an
execution runtime performs it, and a separate verifier reconstructs the
decision and observed effect. This is not in the Active Delivery Queue or a
prerequisite for the preview, v1, hosted reliability, lineage, or SDK work.

## Governance Without Brittle Orchestration

Workflow OS is not designed to enumerate every internal agent reasoning step, tool transition, or execution edge. Agent execution remains probabilistic, adaptive, and fast. Workflow OS governs the work around that execution.

The kernel should present required steps, gates, stops, approvals, evidence obligations, side-effect disclosure requirements, validation/check requirements, typed handoffs, and final report requirements. The executor, whether Codex, Claude Code, a human, deterministic code, or a future bounded harness, performs the work inside those boundaries.

The goal is not perceived control over agents. The goal is inspectability that improves outcomes: evidence-backed work, policy-tested decisions, auditable side effects, durable logs, final reports, and workflow recommendations based on repeated governed work.

Governance should preserve automation speed. Evidence should be gathered from existing run events, validation diagnostics, adapter telemetry, local checks, side-effect records, reports, and explicit citations without interrupting every agent action. The kernel should block only at meaningful governance boundaries: missing approval, denied policy, unsafe side effect, failed validation, missing required evidence, unsupported authority, or required report closure.

This is the basis for workflow evolution. Governed work records should help humans and teams see what happened, what evidence supported it, what risks remained, and which workflows should be created, changed, split, merged, or retired. Humans should monitor and approve workflow evolution; they should not be required to hand-author every useful workflow forever.

Non-goals:

- No attempt to replace agent execution frameworks by forcing every edge into a rigid graph.
- No claim that Workflow OS controls every internal agent thought, prompt, tool choice, or reasoning transition.
- No replacement of deterministic gates, validation, approvals, and audit records with model self-review.
- No automatic workflow generation, promotion, or registry mutation in v0.
- No write-capable adapters, hosted collaboration registry, recursive agents, agent swarms, or Level 3/4 autonomy as part of this roadmap framing.

## Foundation

- Establish governance, contribution, security, release, and quality-gate standards.
- Set up the Rust workspace and TypeScript SDK workspace.
- Prepare documentation structure for concepts, specs, runtime, CLI, SDK, operations, security, and release.

## v0 Kernel

- Model canonical workflow specs in Rust.
- Define schema versioning and content hashing.
- Build validation for workflow definitions.
- Define durable state interfaces.
- Define append-only meaningful runtime events.
- Define policy, audit, and observability primitives.
- Build local-first CLI commands only after their contracts are documented.

## v0 Local Kernel Preview Release Hygiene

- Keep the public posture clear: v0 is a local kernel preview, not a production distributed runtime.
- Keep README, changelog, release readiness, known limitations, and example docs aligned.
- Keep CI green across Rust, TypeScript, docs, dependency audits, examples, and schema/SDK contracts.
- Apply release versions consistently across crates, packages, changelog, and release notes.
- Track schema/TypeScript synchronization explicitly until generated contracts exist.
- `YAML-001`: replace `serde_yaml` or isolate YAML parsing behind a maintained, bounded parser strategy before any production-readiness or malicious-spec hardening claim.
- Keep CLI JSON output marked as preview until a stable machine-output contract is designed.

## Adapter Readiness Criteria

Write-capable and production adapters should not be built until release posture and local kernel contracts are settled. Phase 2 read-only adapters are the narrow exception: they exist to prove the adapter contract against real systems without writes.

Write-capable adapter readiness is planned in [Write-Capable Adapter Readiness Plan](docs/implementation-plans/write-adapter-readiness-plan.md).

The GitHub pull request comment lane is the first provider write candidate, but remains no-provider-write:

- preflight-only helper: [Write Adapter Preflight Helper Report](docs/concepts/WRITE_ADAPTER_PREFLIGHT_HELPER_REPORT.md);
- model-only request/response boundary: [First Provider Write Candidate Plan](docs/implementation-plans/first-provider-write-candidate-plan.md);
- preflight composition: [GitHub PR Comment Preflight Composition Plan](docs/implementation-plans/github-pr-comment-preflight-composition-plan.md);
- fixture-backed adapter validation: [GitHub PR Comment Fixture Adapter Helper Report](docs/concepts/GITHUB_PR_COMMENT_FIXTURE_ADAPTER_HELPER_REPORT.md);
- proposed `SideEffectRecord` composition: [GitHub PR Comment Proposed SideEffectRecord Composition Helper Report](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_RECORD_COMPOSITION_HELPER_REPORT.md);
- proposed record persistence: [GitHub PR Comment Proposed SideEffectRecord Persistence Helper Report](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_RECORD_PERSISTENCE_HELPER_REPORT.md);
- proposed side-effect event projection planning: [GitHub PR Comment Proposed SideEffect Event/Audit Projection Plan](docs/implementation-plans/github-pr-comment-side-effect-event-audit-projection-plan.md);
- proposed event construction: [GitHub PR Comment SideEffect Event Helper Report](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_EVENT_HELPER_REPORT.md);
- persisted-record-to-executor-input bridge planning: [GitHub PR Comment Proposed SideEffect Event Append Plan](docs/implementation-plans/github-pr-comment-side-effect-event-append-plan.md);
- first bridge helper: [GitHub PR Comment SideEffect Event Append Helper Report](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_EVENT_APPEND_HELPER_REPORT.md);
- bridge helper review: [GitHub PR Comment SideEffect Event Append Helper Review](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_EVENT_APPEND_HELPER_REVIEW.md);
- executor append proof: [GitHub PR Comment SideEffect Event Append Executor Proof Report](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_EVENT_APPEND_EXECUTOR_PROOF_REPORT.md);
- executor append proof review: [GitHub PR Comment SideEffect Event Append Executor Proof Review](docs/concepts/GITHUB_PR_COMMENT_SIDE_EFFECT_EVENT_APPEND_EXECUTOR_PROOF_REVIEW.md);
- report artifact citation plan: [GitHub PR Comment Report Artifact Citation Plan](docs/implementation-plans/github-pr-comment-report-artifact-citation-plan.md);
- report artifact citation helper: [GitHub PR Comment Report Artifact Citation Helper Report](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_CITATION_HELPER_REPORT.md);
- report artifact citation helper review: [GitHub PR Comment Report Artifact Citation Helper Review](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_CITATION_HELPER_REVIEW.md);
- helper-to-artifact-write composition plan: [GitHub PR Comment Report Artifact Write Composition Plan](docs/implementation-plans/github-pr-comment-report-artifact-write-composition-plan.md);
- artifact write composition helper: [GitHub PR Comment Report Artifact Write Composition Helper Report](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_WRITE_COMPOSITION_HELPER_REPORT.md);
- artifact write composition helper review: [GitHub PR Comment Report Artifact Write Composition Helper Review](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_WRITE_COMPOSITION_HELPER_REVIEW.md);
- artifact write composition hardening: [GitHub PR Comment Report Artifact Write Composition Hardening Report](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_WRITE_COMPOSITION_HARDENING_REPORT.md);
- artifact write composition hardening review: [GitHub PR Comment Report Artifact Write Composition Hardening Review](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_WRITE_COMPOSITION_HARDENING_REVIEW.md);
- broader executor-adjacent integration plan: [GitHub PR Comment Report Artifact Executor Integration Plan](docs/implementation-plans/github-pr-comment-report-artifact-executor-integration-plan.md);
- executor integration plan review: [GitHub PR Comment Report Artifact Executor Integration Plan Review](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_EXECUTOR_INTEGRATION_PLAN_REVIEW.md);
- explicit local executor-adjacent integration helper: [GitHub PR Comment Report Artifact Executor Integration Helper Report](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_EXECUTOR_INTEGRATION_HELPER_REPORT.md);
- explicit local executor-adjacent integration helper review: [GitHub PR Comment Report Artifact Executor Integration Helper Review](docs/concepts/GITHUB_PR_COMMENT_REPORT_ARTIFACT_EXECUTOR_INTEGRATION_HELPER_REVIEW.md);
- broader explicit artifact-write integration planning: [Report Artifact Write Integration Plan](docs/implementation-plans/report-artifact-write-integration-plan.md);
- broader explicit artifact-write integration helper: [Report Artifact Write Integration Helper Report](docs/concepts/REPORT_ARTIFACT_WRITE_INTEGRATION_HELPER_REPORT.md);
- broader explicit artifact-write integration helper review: [Report Artifact Write Integration Helper Review](docs/concepts/REPORT_ARTIFACT_WRITE_INTEGRATION_HELPER_REVIEW.md);
- executor artifact path generic helper integration planning: [Executor Report Artifact Write Integration Plan](docs/implementation-plans/executor-report-artifact-write-integration-plan.md);
- executor artifact path generic helper integration: [Executor Report Artifact Write Integration Report](docs/concepts/EXECUTOR_REPORT_ARTIFACT_WRITE_INTEGRATION_REPORT.md);
- executor artifact path generic helper integration review: [Executor Report Artifact Write Integration Review](docs/concepts/EXECUTOR_REPORT_ARTIFACT_WRITE_INTEGRATION_REVIEW.md);
- executor provider-candidate report artifact integration planning: [Executor Provider-Candidate Report Artifact Integration Plan](docs/implementation-plans/executor-provider-candidate-report-artifact-integration-plan.md);
- executor provider-candidate report artifact inputs: [Executor Provider-Candidate Report Artifact Integration Report](docs/concepts/EXECUTOR_PROVIDER_CANDIDATE_REPORT_ARTIFACT_INTEGRATION_REPORT.md);
- executor provider-candidate report artifact integration review: [Executor Provider-Candidate Report Artifact Integration Review](docs/concepts/EXECUTOR_PROVIDER_CANDIDATE_REPORT_ARTIFACT_INTEGRATION_REVIEW.md);
- provider write readiness planning: [GitHub PR Comment Provider Write Readiness Plan](docs/implementation-plans/github-pr-comment-provider-write-readiness-plan.md);
- broader runtime write-readiness checkpoint planning: [Runtime Write-Readiness Checkpoint Plan](docs/implementation-plans/runtime-write-readiness-checkpoint-plan.md);
- provider-write sandbox readiness helper: [Provider Write Sandbox Readiness Helper Report](docs/concepts/PROVIDER_WRITE_SANDBOX_READINESS_HELPER_REPORT.md);
- provider-write sandbox auth/source planning, review, and hardening: [Provider Write Sandbox Auth/Source Plan](docs/implementation-plans/provider-write-sandbox-auth-source-plan.md), [Provider Write Sandbox Auth/Source Plan Review](docs/concepts/PROVIDER_WRITE_SANDBOX_AUTH_SOURCE_PLAN_REVIEW.md), [Provider Write Sandbox Auth/Source Hardening Report](docs/concepts/PROVIDER_WRITE_SANDBOX_AUTH_SOURCE_HARDENING_REPORT.md), [Provider Write Sandbox Auth/Source Hardening Review](docs/concepts/PROVIDER_WRITE_SANDBOX_AUTH_SOURCE_HARDENING_REVIEW.md);
- GitHub PR comment live sandbox validation planning, review, explicit injected helper, and focused helper-specific test hardening: [GitHub PR Comment Live Sandbox Validation Plan](docs/implementation-plans/github-pr-comment-live-sandbox-validation-plan.md), [GitHub PR Comment Live Sandbox Validation Plan Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_PLAN_REPORT.md), [GitHub PR Comment Live Sandbox Validation Plan Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_PLAN_REVIEW.md), [GitHub PR Comment Live Sandbox Validation Helper Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_HELPER_REPORT.md), [GitHub PR Comment Live Sandbox Validation Helper Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_HELPER_REVIEW.md), [GitHub PR Comment Live Sandbox Validation Hardening Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_HARDENING_REPORT.md), [GitHub PR Comment Live Sandbox Validation Hardening Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_VALIDATION_HARDENING_REVIEW.md);
- live sandbox runtime composition planning, review, first helper implementation, helper review, event-proof composition planning, event-proof helper implementation, blocker-finding helper review, bounded identity blocker fix, and accepting blocker-fix review: [GitHub PR Comment Live Sandbox Runtime Composition Plan](docs/implementation-plans/github-pr-comment-live-sandbox-runtime-composition-plan.md), [GitHub PR Comment Live Sandbox Runtime Composition Plan Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_RUNTIME_COMPOSITION_PLAN_REPORT.md), [GitHub PR Comment Live Sandbox Runtime Composition Plan Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_RUNTIME_COMPOSITION_PLAN_REVIEW.md), [GitHub PR Comment Live Sandbox Runtime Composition Helper Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_RUNTIME_COMPOSITION_HELPER_REPORT.md), [GitHub PR Comment Live Sandbox Runtime Composition Helper Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_RUNTIME_COMPOSITION_HELPER_REVIEW.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Plan](docs/implementation-plans/github-pr-comment-live-sandbox-event-proof-composition-plan.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Plan Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_EVENT_PROOF_COMPOSITION_PLAN_REPORT.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Helper Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_EVENT_PROOF_COMPOSITION_HELPER_REPORT.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Helper Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_EVENT_PROOF_COMPOSITION_HELPER_REVIEW.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Blocker Fix Report](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_EVENT_PROOF_COMPOSITION_BLOCKER_FIX_REPORT.md), [GitHub PR Comment Live Sandbox Event-Proof Composition Blocker Fix Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_SANDBOX_EVENT_PROOF_COMPOSITION_BLOCKER_FIX_REVIEW.md);
- GitHub PR comment sandbox target proof helper and review: [GitHub PR Comment Sandbox Target Proof Helper Report](docs/concepts/GITHUB_PR_COMMENT_SANDBOX_TARGET_PROOF_HELPER_REPORT.md), [GitHub PR Comment Sandbox Target Proof Helper Review](docs/concepts/GITHUB_PR_COMMENT_SANDBOX_TARGET_PROOF_HELPER_REVIEW.md);
- SideEffect lifecycle transition planning: [SideEffect Lifecycle Transition Plan](docs/implementation-plans/side-effect-lifecycle-transition-plan.md);
- SideEffect lifecycle transition plan review: [SideEffect Lifecycle Transition Plan Review](docs/concepts/SIDE_EFFECT_LIFECYCLE_TRANSITION_PLAN_REVIEW.md);
- pure SideEffect lifecycle transition helper: [SideEffect Lifecycle Transition Helper Report](docs/concepts/SIDE_EFFECT_LIFECYCLE_TRANSITION_HELPER_REPORT.md);
- pure SideEffect lifecycle transition helper review: [SideEffect Lifecycle Transition Helper Review](docs/concepts/SIDE_EFFECT_LIFECYCLE_TRANSITION_HELPER_REVIEW.md);
- store-backed SideEffect lifecycle transition planning: [SideEffect Store-Backed Lifecycle Transition Plan](docs/implementation-plans/side-effect-store-backed-lifecycle-transition-plan.md);
- store-backed SideEffect lifecycle transition plan review: [SideEffect Store-Backed Lifecycle Transition Plan Review](docs/concepts/SIDE_EFFECT_STORE_BACKED_LIFECYCLE_TRANSITION_PLAN_REVIEW.md);
- store-backed SideEffect lifecycle transition helper: [SideEffect Store-Backed Lifecycle Transition Helper Report](docs/concepts/SIDE_EFFECT_STORE_BACKED_LIFECYCLE_TRANSITION_HELPER_REPORT.md);
- executor attempted/completed/failed SideEffect lifecycle event append planning: [Executor SideEffect Lifecycle Event Append Plan](docs/implementation-plans/executor-side-effect-lifecycle-event-append-plan.md);
- executor attempted/completed/failed SideEffect lifecycle event append helper: [Executor SideEffect Lifecycle Event Append Report](docs/concepts/EXECUTOR_SIDE_EFFECT_LIFECYCLE_EVENT_APPEND_REPORT.md);
- executor attempted/completed/failed SideEffect lifecycle event append review: [Executor SideEffect Lifecycle Event Append Review](docs/concepts/EXECUTOR_SIDE_EFFECT_LIFECYCLE_EVENT_APPEND_REVIEW.md);
- no-provider-call write-adapter orchestration helper: [Write-Adapter Orchestration Helper Report](docs/concepts/WRITE_ADAPTER_ORCHESTRATION_HELPER_REPORT.md);
- no-provider-call write-adapter orchestration helper review: [Write-Adapter Orchestration Helper Review](docs/concepts/WRITE_ADAPTER_ORCHESTRATION_HELPER_REVIEW.md);
- no-provider completed/failed outcome orchestration planning: [Write-Adapter No-Provider Outcome Orchestration Plan](docs/implementation-plans/write-adapter-no-provider-outcome-orchestration-plan.md);
- no-provider completed/failed outcome orchestration implementation: [Write-Adapter No-Provider Outcome Orchestration Report](docs/concepts/WRITE_ADAPTER_NO_PROVIDER_OUTCOME_ORCHESTRATION_REPORT.md);
- no-provider completed/failed outcome orchestration review: [Write-Adapter No-Provider Outcome Orchestration Review](docs/concepts/WRITE_ADAPTER_NO_PROVIDER_OUTCOME_ORCHESTRATION_REVIEW.md);
- live provider-call boundary planning: [GitHub PR Comment Live Provider Call Plan](docs/implementation-plans/github-pr-comment-live-provider-call-plan.md);
- live provider-call boundary plan review: [GitHub PR Comment Live Provider Call Plan Review](docs/concepts/GITHUB_PR_COMMENT_LIVE_PROVIDER_CALL_PLAN_REVIEW.md);
- provider-call trait/input model implementation: [GitHub PR Comment Provider-Call Trait/Input Model Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CALL_TRAIT_INPUT_MODEL_REPORT.md);
- provider-call trait/input model review: [GitHub PR Comment Provider-Call Trait/Input Model Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CALL_TRAIT_INPUT_MODEL_REVIEW.md);
- injected provider-call orchestration helper implementation: [GitHub PR Comment Provider-Call Orchestration Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CALL_ORCHESTRATION_HELPER_REPORT.md);
- injected provider-call orchestration helper review: [GitHub PR Comment Provider-Call Orchestration Helper Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CALL_ORCHESTRATION_HELPER_REVIEW.md);
- concrete provider client/auth loading planning: [GitHub PR Comment Provider Client and Auth Loading Plan](docs/implementation-plans/github-pr-comment-provider-client-auth-loading-plan.md);
- concrete provider client/auth loading plan review: [GitHub PR Comment Provider Client/Auth Loading Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CLIENT_AUTH_LOADING_PLAN_REVIEW.md);
- concrete injected-transport provider client implementation: [GitHub PR Comment Provider Client/Auth Loading Implementation Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CLIENT_AUTH_LOADING_IMPLEMENTATION_REPORT.md);
- concrete injected-transport provider client review: [GitHub PR Comment Provider Client/Auth Loading Implementation Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_CLIENT_AUTH_LOADING_IMPLEMENTATION_REVIEW.md);
- provider write reconciliation planning: [GitHub PR Comment Provider Write Reconciliation Plan](docs/implementation-plans/github-pr-comment-provider-write-reconciliation-plan.md);
- provider write reconciliation plan review: [GitHub PR Comment Provider Write Reconciliation Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_RECONCILIATION_PLAN_REVIEW.md);
- provider write reconciliation model/helper implementation: [GitHub PR Comment Provider Write Reconciliation Model Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_RECONCILIATION_MODEL_REPORT.md);
- provider write reconciliation model/helper review: [GitHub PR Comment Provider Write Reconciliation Model Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_RECONCILIATION_MODEL_REVIEW.md);
- executor-integrated live provider write planning: [Executor-Integrated Live Provider Write Plan](docs/implementation-plans/executor-integrated-live-provider-write-plan.md);
- executor-integrated live provider write plan review: [Executor-Integrated Live Provider Write Plan Review](docs/concepts/EXECUTOR_INTEGRATED_LIVE_PROVIDER_WRITE_PLAN_REVIEW.md);
- executor-integrated live provider write request/result/helper implementation: [Executor-Integrated Live Provider Write Implementation Report](docs/concepts/EXECUTOR_INTEGRATED_LIVE_PROVIDER_WRITE_IMPLEMENTATION_REPORT.md);
- executor-integrated live provider write implementation review and blocker fix: [Executor-Integrated Live Provider Write Implementation Review](docs/concepts/EXECUTOR_INTEGRATED_LIVE_PROVIDER_WRITE_IMPLEMENTATION_REVIEW.md), [Executor-Integrated Live Provider Write Blocker Fix Report](docs/concepts/EXECUTOR_INTEGRATED_LIVE_PROVIDER_WRITE_BLOCKER_FIX_REPORT.md), [Executor-Integrated Live Provider Write Blocker Fix Review](docs/concepts/EXECUTOR_INTEGRATED_LIVE_PROVIDER_WRITE_BLOCKER_FIX_REVIEW.md);
- provider write event append planning: [GitHub PR Comment Provider Write Event Append Plan](docs/implementation-plans/github-pr-comment-provider-write-event-append-plan.md);
- provider write event append helper implementation: [GitHub PR Comment Provider Write Event Append Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_EVENT_APPEND_HELPER_REPORT.md);
- provider reconciliation disclosure report composition planning, first in-memory WorkReport slice, and review: [GitHub PR Comment Provider Disclosure Report Composition Plan](docs/implementation-plans/github-pr-comment-provider-disclosure-report-composition-plan.md), [GitHub PR Comment Provider Disclosure Report Composition Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_DISCLOSURE_REPORT_COMPOSITION_REPORT.md), [GitHub PR Comment Provider Disclosure Report Composition Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_DISCLOSURE_REPORT_COMPOSITION_REVIEW.md);
- provider report artifact event-proof gate helper: [GitHub PR Comment Provider Report Artifact Event-Proof Gate Plan](docs/implementation-plans/github-pr-comment-provider-report-artifact-event-proof-gate-plan.md) and [GitHub PR Comment Provider Report Artifact Event-Proof Gate Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_REPORT_ARTIFACT_EVENT_PROOF_GATE_HELPER_REPORT.md);
- provider event-proof recovery planning, first local classifier, and review: [GitHub PR Comment Provider Event-Proof Recovery Plan](docs/implementation-plans/github-pr-comment-provider-event-proof-recovery-plan.md), [GitHub PR Comment Provider Event-Proof Recovery Plan Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_EVENT_PROOF_RECOVERY_PLAN_REPORT.md), [GitHub PR Comment Provider Event-Proof Recovery Model Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_EVENT_PROOF_RECOVERY_MODEL_REPORT.md), and [GitHub PR Comment Provider Event-Proof Recovery Model Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_EVENT_PROOF_RECOVERY_MODEL_REVIEW.md);
- provider lookup/query reconciliation planning, review, first model/helper implementation, concrete lookup HTTP client planning/implementation/review, lookup integration planning, first in-memory recovery integration helper, and helper review: [GitHub PR Comment Provider Lookup/Query Reconciliation Plan](docs/implementation-plans/github-pr-comment-provider-lookup-reconciliation-plan.md), [GitHub PR Comment Provider Lookup/Query Reconciliation Plan Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECONCILIATION_PLAN_REPORT.md), [GitHub PR Comment Provider Lookup/Query Reconciliation Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECONCILIATION_PLAN_REVIEW.md), [GitHub PR Comment Provider Lookup Reconciliation Model Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECONCILIATION_MODEL_REPORT.md), [GitHub PR Comment Provider Lookup HTTP Client Plan](docs/implementation-plans/github-pr-comment-provider-lookup-http-client-plan.md), [GitHub PR Comment Provider Lookup HTTP Client Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_HTTP_CLIENT_REVIEW.md), [GitHub PR Comment Provider Lookup Integration Plan](docs/implementation-plans/github-pr-comment-provider-lookup-integration-plan.md), [GitHub PR Comment Provider Lookup Recovery Integration Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECOVERY_INTEGRATION_HELPER_REPORT.md), and [GitHub PR Comment Provider Lookup Recovery Integration Helper Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECOVERY_INTEGRATION_HELPER_REVIEW.md);
- provider lookup operator recovery planning, review, first in-memory summary helper, helper review, local CLI planning, CLI plan review, first explicit local summary-input CLI implementation, and implementation review: [GitHub PR Comment Provider Lookup Operator Recovery Plan](docs/implementation-plans/github-pr-comment-provider-lookup-operator-recovery-plan.md), [GitHub PR Comment Provider Lookup Operator Recovery Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_PLAN_REVIEW.md), [GitHub PR Comment Provider Lookup Operator Recovery Summary Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_SUMMARY_HELPER_REPORT.md), [GitHub PR Comment Provider Lookup Operator Recovery Summary Helper Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_SUMMARY_HELPER_REVIEW.md), [GitHub PR Comment Provider Lookup Operator Recovery CLI Plan](docs/implementation-plans/github-pr-comment-provider-lookup-operator-recovery-cli-plan.md), [GitHub PR Comment Provider Lookup Operator Recovery CLI Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_CLI_PLAN_REVIEW.md), [GitHub PR Comment Provider Lookup Operator Recovery CLI Implementation Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_CLI_IMPLEMENTATION_REPORT.md), and [GitHub PR Comment Provider Lookup Operator Recovery CLI Implementation Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_CLI_IMPLEMENTATION_REVIEW.md);
- provider-call orchestration gate clarity hardening: [Provider Call Orchestration Gate Clarity Hardening Report](docs/concepts/PROVIDER_CALL_ORCHESTRATION_GATE_CLARITY_HARDENING_REPORT.md);
- provider-write runtime composition planning: [Provider-Write Runtime Composition Plan](docs/implementation-plans/provider-write-runtime-composition-plan.md);
- no-provider-call write-adapter orchestration planning: [Write-Adapter Orchestration Plan](docs/implementation-plans/write-adapter-orchestration-plan.md);
- no-provider-call write-adapter orchestration plan review: [Write-Adapter Orchestration Plan Review](docs/concepts/WRITE_ADAPTER_ORCHESTRATION_PLAN_REVIEW.md).

The explicit executor attempted/completed/failed SideEffect lifecycle event append helper is implemented and reviewed as a local opt-in path. It composes validated `SideEffectLifecycleTransitionResult` values into the executor event append boundary without provider writes, live GitHub comment creation, runtime side-effect execution, CLI mutation commands, schemas, examples, hosted behavior, reasoning lineage, recursive agents, agent swarms, Level 3/4 autonomy, or release posture changes. The smallest no-provider-call write-adapter orchestration helper is implemented and reviewed: it composes proposed record persistence, approval linkage, and store-backed attempted lifecycle transition without provider calls, event append, or artifact writes. Completed/failed no-provider outcome orchestration is implemented as an explicit local helper for fixture/dry-run/local outcome closure. Live provider-call boundary planning is documented, the provider-call trait/input model is implemented and reviewed, and the injected provider-call orchestration helper is implemented and reviewed as a narrow caller-supplied-provider path that can transition attempted records from classified provider success/failure responses. Concrete provider client/auth loading planning is documented and reviewed, and the first concrete GitHub PR comment provider client is implemented and reviewed with explicit caller-supplied auth and injected transport only. Provider write reconciliation planning is accepted, and the first model/helper-only reconciliation candidate is implemented and reviewed to classify remote-success/local-transition-failure and other ambiguous provider outcomes. Executor-integrated live provider write planning is accepted, the first explicit executor-adjacent request/result/helper slice is implemented, and the implementation-review blocker for post-provider local transition failure reconciliation is fixed and reviewed: the helper wraps local execution, invokes only a supplied provider after existing gates pass, returns an in-memory result with provider response/error and reconciliation posture, blocks retry for post-provider local transition ambiguity, and keeps default execution unchanged. Provider write event append planning is accepted, and the first explicit helper path is implemented: completed/failed SideEffect lifecycle workflow events can now be appended only for eligible reconciled provider outcomes while preserving default execution behavior. Provider reconciliation disclosure report composition is implemented and reviewed for the first in-memory WorkReport slice: explicit provider disclosure inputs can populate bounded Side Effects section posture while keeping event proof distinct from provider/local agreement. Strict report artifact event-proof gates are implemented as an explicit opt-in helper before artifact writes, with denied-posture matrix hardening documented and reviewed in [GitHub PR Comment Provider Report Artifact Event-Proof Gate Matrix Hardening Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_REPORT_ARTIFACT_EVENT_PROOF_GATE_MATRIX_HARDENING_REPORT.md) and [GitHub PR Comment Provider Report Artifact Event-Proof Gate Matrix Hardening Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_REPORT_ARTIFACT_EVENT_PROOF_GATE_MATRIX_HARDENING_REVIEW.md). Provider event-proof recovery classification is implemented as a local model/helper boundary that maps explicit disclosure posture and mismatch signals into bounded recovery posture, next-action vocabulary, retry blocking, artifact-write allowance, and operator-action posture. Provider lookup/query reconciliation is implemented and reviewed as an explicit injected-client model/helper that classifies bounded remote observations as observed, absent, ambiguous, unauthorized, unavailable, rate-limited, invalid, or untrusted while keeping report artifact writes blocked without durable workflow event proof. Concrete injected lookup HTTP client planning is documented in [GitHub PR Comment Provider Lookup HTTP Client Plan](docs/implementation-plans/github-pr-comment-provider-lookup-http-client-plan.md), the first explicit injected-transport lookup HTTP client is implemented in [GitHub PR Comment Provider Lookup HTTP Client Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_HTTP_CLIENT_REPORT.md), and the phase is accepted in [GitHub PR Comment Provider Lookup HTTP Client Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_HTTP_CLIENT_REVIEW.md). Provider lookup integration planning is documented in [GitHub PR Comment Provider Lookup Integration Plan](docs/implementation-plans/github-pr-comment-provider-lookup-integration-plan.md), and the first explicit in-memory recovery integration helper is implemented in [GitHub PR Comment Provider Lookup Recovery Integration Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECOVERY_INTEGRATION_HELPER_REPORT.md): it composes caller-supplied lookup reconciliation input, an injected lookup client, and explicit event-proof recovery context into bounded lookup/recovery posture without provider writes, automatic lookup, hidden auth, retries, repair, event append, side-effect record mutation, artifact writes, CLI output, schemas, examples, hosted behavior, approval-presentation enforcement, or release posture changes. Provider lookup operator recovery planning is accepted, and the first in-memory operator recovery summary helper is implemented in [GitHub PR Comment Provider Lookup Operator Recovery Summary Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_SUMMARY_HELPER_REPORT.md) and accepted in [GitHub PR Comment Provider Lookup Operator Recovery Summary Helper Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_SUMMARY_HELPER_REVIEW.md): it projects an already validated lookup/recovery integration result into bounded operator posture, next-action vocabulary, retry/artifact blocks, and redaction-safe metadata without performing lookup or mutating state. Local CLI exposure is implemented in [GitHub PR Comment Provider Lookup Operator Recovery CLI Implementation Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_CLI_IMPLEMENTATION_REPORT.md) as `workflow-os provider github-pr-comment recovery-summary --summary <path>` and accepted in [GitHub PR Comment Provider Lookup Operator Recovery CLI Implementation Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_OPERATOR_RECOVERY_CLI_IMPLEMENTATION_REVIEW.md): it reads explicit local serialized summary input, validates the existing model boundary, and renders bounded text or JSON recovery posture. Provider-call orchestration gate clarity hardening is implemented in [Provider Call Orchestration Gate Clarity Hardening Report](docs/concepts/PROVIDER_CALL_ORCHESTRATION_GATE_CLARITY_HARDENING_REPORT.md) and accepted in [Provider Call Orchestration Gate Clarity Hardening Review](docs/concepts/PROVIDER_CALL_ORCHESTRATION_GATE_CLARITY_HARDENING_REVIEW.md): explicit executor-integrated provider-write results now expose bounded gate posture for pre-provider context, provider call/response, post-provider local transition, workflow event proof, retry, artifact event-proof, and operator recovery while preserving existing provider-call behavior. Hidden auth loading, automatic provider lookup, automatic provider writes, automatic retries, automatic repair, workflow event append from recovery, automatic report generation, automatic report artifact writes, state lookup, CLI mutation behavior, schemas, examples, hosted behavior, approval-presentation enforcement, reasoning lineage, and release posture changes remain future scoped work.

Before any real adapter implementation:

- Adapter capability, policy, idempotency, audit, and redaction contracts must remain enforced.
- External writes must remain denied unless explicitly designed, policy-gated, audited, and idempotent.
- Adapter health, error classification, dry-run/plan behavior, and redacted response summaries must be tested.
- Docs must continue to state that adapters cannot mutate core workflow state directly.

## Phase 2 Read-Only Integration Posture

Phase 2 is the read-only integration capability phase. It is documented in [docs/integrations/PHASE_2_READ_ONLY_INTEGRATIONS.md](docs/integrations/PHASE_2_READ_ONLY_INTEGRATIONS.md).

The `0.2.0-preview.1` public read-only integration preview includes initial Phase 2 read-only adapters:

- GitHub read-only adapter foundation.
- Jira read-only adapter foundation.
- GitHub Actions CI read-only adapter foundation.

GitHub Actions is the first CI target for read-only adapter proving. Other CI providers remain future work.

The `0.2.0-preview.1` posture approves a narrow public read-only integration preview after live smoke evidence was recorded and reviewed. That approval is limited to read-only provider access, fixture-first normal CI, and opt-in live tests.

Read-only adapter work must not imply write support, OAuth completeness, webhook ingestion, hosted operation, distributed workers, production database readiness, production integration readiness, broad live provider compatibility, or Level 3/4 autonomy enablement.

The following remain out of scope for Phase 2:

- Creating branches.
- Opening pull requests.
- Posting pull request comments.
- Updating Jira issues or comments.
- Changing Jira status.
- Rerunning CI.
- Workflow dispatch.
- Webhooks or an event ingestion service.
- OAuth app implementation.
- External writes of any kind.

## Governed Work Pattern Architecture

[Governed Work Pattern](docs/concepts/governed-work-pattern.md) is accepted as architecture direction by [ADR 0007](docs/adr/0007-governed-work-pattern.md). Acceptance does not implement runtime behavior or authorize schemas, CLI changes, writes, generic runtime adapter execution, or domain packs.

## P0 Blocker: Governed Multi-Step Workflows

Kernel dogfooding surfaced the next product blocker: one-governance-check workflows are not enough to govern realistic work at scale. Workflow OS becomes more valuable when a run can move through multiple deterministic governed steps, each with explicit policy checks, approval semantics, validation/check references, event history, failure behavior, and final work-report citations.

Governed multi-step workflow execution is now the P0 roadmap priority. [ADR 0010: Governed Multi-Step Workflow Execution](docs/adr/0010-governed-multi-step-workflow-execution.md) is accepted, and the bounded implementation plan is [Governed Multi-Step Workflow Execution Plan](docs/implementation-plans/governed-multi-step-workflow-execution-plan.md). The first sequential local executor slice is implemented: the local executor can run one or more ordered local steps, preserve per-step policy and approval behavior, retry/fail/escalate at the current step, and return report-bearing results for completed multi-step runs. It does not introduce parallel execution, branching execution, nested harness execution, writes, hosted/distributed runtime, schemas, examples, CLI behavior, automatic report generation, or reasoning lineage.

This pivot is distinct from Composable Harness Contracts. Multi-step governed execution is the kernel prerequisite; harness contracts and nested harness execution remain later capabilities that depend on the kernel proving durable step-by-step governance first.

The first sequential local multi-step executor slice has been reviewed and hardened with focused later-step approval, retry, policy-denial, cancellation, and report-generation-failure coverage. The self-governance dogfood workflow has been converted to a sequential multi-step workflow and reviewed. A tiny follow-up docs cleanup is implemented in [Self-Governance Dogfood Docs Cleanup Plan](docs/implementation-plans/self-governance-dogfood-docs-cleanup-plan.md), aligning the implemented conversion plan's historical current-state wording with the converted workflow.

With the dogfood docs cleanup complete, [Self-Governance Dogfood Hardening Test Plan](docs/implementation-plans/self-governance-dogfood-hardening-test-plan.md) is implemented as a test-only phase covering dogfood cancellation at the planning approval checkpoint, duplicate run-id replay/rehydration behavior, and report-bearing dogfood execution through existing explicit APIs. Real command execution, default handler registration, command-output evidence, side-effect boundary implementation, writes, and nested harness runtime behavior remain deferred.

## P0 Adoption: Agent Harness By Default

The [external developer adoption review](docs/concepts/EXTERNAL_DEVELOPER_ADOPTION_REVIEW.md)
records reported downstream dogfooding, the Python SDK contribution review
criteria, and public connector wording boundaries. It does not authorize SDK
implementation, new integrations, or a change to the Active Delivery Queue.

User feedback showed that evaluators often begin by hand-writing YAML and manually testing the kernel. The stronger adoption path is to connect Codex, Claude Code, or another coding agent to the local kernel and instruct the agent to use Workflow OS as the governing layer.

Follow-up dogfood testing showed a second adoption gap: Workflow OS can govern projects that are already Workflow OS projects, but a normal existing repository still needs a scaffold before `workflow-os validate` or `workflow-os run` has a project contract to load. Existing-repo onboarding is now a P0 adoption lane. The goal is to help a user turn an existing repository into a valid Workflow OS project, or later create a sidecar project that governs an external target repository, without asking the user to copy Workflow OS's internal dogfood workflows or hand-author all YAML from scratch. The first scaffold slice is implemented as `workflow-os init-repo-governance` and accepted in [Existing Repo Governance Scaffold Review](docs/concepts/EXISTING_REPO_GOVERNANCE_SCAFFOLD_REVIEW.md). The follow-on first-run ledger/report posture mode is implemented as `workflow-os first-run` in [First-Run Governed Ledger/Report Plan](docs/implementation-plans/first-run-governed-ledger-report-plan.md). That first-run path carries Workflow OS's default governance opinions immediately: bounded goal, context, missing-evidence disclosure, skipped checks, approval posture, side-effect disclosure, skipped work, risks, report section closure, and review-only workflow recommendations. It does not run workflows, create runtime state, inspect raw source contents, write artifacts, or auto-register workflows.

Real-repository onboarding evaluation found that this loop is valuable but still too generic for normal repositories. The P0 UX lane is documented in [Real-Repo Onboarding UX Plan](docs/implementation-plans/real-repo-onboarding-ux-plan.md): preserve existing `AGENTS.md` content by default instead of pushing users toward destructive `--force`, inspect only safe repository metadata such as manifests and conventional directory presence, make recommendations concrete without executing commands, and label the generated mock workflow as an optional approval/audit demonstration rather than repository analysis. Existing `AGENTS.md` preservation is implemented for the scaffold commands, safe metadata-aware first-run recommendations are implemented for bounded package/TypeScript, Rust, Python, Go, and GitHub Actions metadata without executing commands, reading source contents, copying script bodies, reading manifest bodies, or auto-generating workflows, and first-run human output now separates the recommended review/setup action from the optional mock approval/audit demo.

The onboarding phase is implemented in [Agent Harness Onboarding Plan](docs/implementation-plans/agent-harness-onboarding-plan.md), [Agent Harness Quickstart](docs/user-guide/agent-harness-quickstart.md), and [AGENTS.md](AGENTS.md). The explicit scaffold command `workflow-os init-agent-harness` is implemented as documented in [Agent Harness CLI Scaffold Plan](docs/implementation-plans/agent-harness-cli-scaffold-plan.md). The scaffold has been dogfooded in [Agent Harness Scaffold Dogfood And Adoption Plan](docs/implementation-plans/agent-harness-scaffold-dogfood-adoption-plan.md). The next adoption maturity layer is planned in [Agent Harness Hook Integration Plan](docs/implementation-plans/agent-harness-hook-integration-plan.md), and the first model-only agent harness hook contract is implemented.

The intended mental model is:

```text
Agent executes. Workflow OS governs.
```

This is a P0 adoption/docs layer, not nested harness runtime behavior. The scaffold command creates or updates `AGENTS.md` and `.workflow-os/agent-harness-prompt.md` only. The scaffold is an orientation layer for humans and agents: useful for declaring conventions, expectations, and structure, but not itself an enforcement layer.

The [Downstream Governance Posture Contract](docs/implementation-plans/agent-harness-hook-integration-plan.md#downstream-governance-posture-contract)
makes cooperative governance and authoritative **Observe** the default only
after explicit repository initialization. Installing the binary or importing
an SDK does not initialize a repository. **Enforce** and **Strict** are
explicit future postures whose claims must be proven at the declared boundary.
The contract defines adoption and inspection acceptance gates, not a new
initiative or a change to the Active Delivery Queue.

Hard side-effect checkpoint enforcement is a P0 product unlock. The intended production shape is that irreversible or customer-visible tools such as Slack sends, GitHub writes, Jira updates, deploy steps, and other adapter mutations are routed through deterministic hooks or adapter boundaries that can fail closed before the side effect happens. Workflow OS should define the governed contract, required evidence, approval or draft-only posture, event/audit record, and final report disclosure; the hook or adapter boundary should provide the mechanical block at the point of execution. Today this is not broadly implemented: Workflow OS has narrow explicit hook/checkpoint and side-effect/report primitives, but it does not yet provide production `PreToolUse`-style enforcement for arbitrary external tools, automatic workflow-declared hook configuration, runtime hook configuration, or hard blocking of external Slack/GitHub/Jira tool calls unless those calls are explicitly routed through implemented Workflow OS boundaries.

The future hook layer should provide deterministic, named checkpoints that a harness or agent invokes before or after important work phases. The hook contract model is implemented as vocabulary and validation only, and the in-memory invocation helper model is implemented as documented in [Agent Harness Hook Runtime Invocation Plan](docs/implementation-plans/agent-harness-hook-runtime-invocation-plan.md). Hook audit/event semantics planning is documented in [Agent Harness Hook Audit/Event Semantics Plan](docs/implementation-plans/agent-harness-hook-audit-event-semantics-plan.md), and the hook audit record core model is implemented as model-only vocabulary and validation.

WorkReport hook citation target planning is documented in [WorkReport Agent Harness Hook Citation Target Plan](docs/implementation-plans/work-report-hook-citation-target-plan.md), and WorkReport citation vocabulary for agent harness hook invocation IDs is implemented as model-only vocabulary. Terminal report helper hook citation integration is implemented in [Terminal Report Agent Harness Hook Citation Integration Plan](docs/implementation-plans/terminal-report-hook-citation-integration-plan.md) for explicit supplied IDs only. Executor report input propagation for hook IDs is implemented in [Executor Hook Report Input Propagation Plan](docs/implementation-plans/executor-hook-report-input-plan.md). Runtime hook execution planning is documented in [Agent Harness Hook Runtime Execution Plan](docs/implementation-plans/agent-harness-hook-runtime-execution-plan.md), and the explicit in-memory runtime hook execution helper is implemented.

Executor hook checkpoint planning is documented in [Executor Hook Checkpoint Plan](docs/implementation-plans/executor-hook-checkpoint-plan.md), and the explicit `BeforeReport` report-path checkpoint is implemented for `execute_with_report(...)` only. Deterministic required-checkpoint enforcement for `BeforeReport` is implemented as an explicit report input policy in [Deterministic Hook Checkpoint Enforcement Report](docs/concepts/DETERMINISTIC_HOOK_CHECKPOINT_ENFORCEMENT_REPORT.md). Executor hook event and audit semantics planning is documented in [Executor Hook Event And Audit Semantics Plan](docs/implementation-plans/executor-hook-event-audit-semantics-plan.md); the model-only hook workflow event vocabulary is implemented for bounded, state-preserving future hook events. Generic hook workflow event audit projection is implemented as projection-only in [Hook Event Audit Projection Plan](docs/implementation-plans/hook-event-audit-projection-plan.md), and the first explicit `BeforeSkillInvocation` executor hook event append path is implemented in [Executor Hook Event Append Plan](docs/implementation-plans/executor-hook-event-append-plan.md).

BeforeSkillInvocation status and failure semantics planning is documented in [BeforeSkillInvocation Hook Status And Failure Semantics Plan](docs/implementation-plans/before-skill-hook-status-failure-semantics-plan.md), boundary hardening tests cover later-step targeting, missing handlers, policy denial, and redaction behavior, the first explicit failed-closed result path is implemented as documented in [BeforeSkillInvocation Failed-Closed Result Path Plan](docs/implementation-plans/before-skill-hook-failed-closed-result-plan.md), warning/skipped disclosure semantics planning is documented in [BeforeSkillInvocation Warning And Skipped Disclosure Semantics Plan](docs/implementation-plans/before-skill-hook-warning-skipped-disclosure-plan.md), unsupported-status hardening tests are implemented in [BeforeSkillInvocation Unsupported Status Hardening Report](docs/concepts/BEFORE_SKILL_HOOK_UNSUPPORTED_STATUS_HARDENING_REPORT.md), required pre-skill checkpoint planning is documented in [BeforeSkillInvocation Required Checkpoint Plan](docs/implementation-plans/before-skill-required-checkpoint-plan.md), the first explicit selected-step required enforcement slice is implemented in [BeforeSkillInvocation Required Checkpoint Enforcement Report](docs/concepts/BEFORE_SKILL_REQUIRED_CHECKPOINT_ENFORCEMENT_REPORT.md), and the unknown required-step blocker is fixed in [BeforeSkillInvocation Required Checkpoint Blocker Fix Report](docs/concepts/BEFORE_SKILL_REQUIRED_CHECKPOINT_BLOCKER_FIX_REPORT.md).

Bounded hook disclosure core model implementation is documented in [Hook Disclosure Model Plan](docs/implementation-plans/hook-disclosure-model-plan.md), WorkReport hook disclosure citation vocabulary is implemented as model-only vocabulary as documented in [WorkReport Hook Disclosure Citation Plan](docs/implementation-plans/work-report-hook-disclosure-citation-plan.md), terminal report helper hook disclosure citation integration is implemented in [Terminal Report Hook Disclosure Citation Integration Plan](docs/implementation-plans/terminal-report-hook-disclosure-citation-integration-plan.md) for explicit supplied IDs only, and executor hook disclosure report input propagation is implemented in [Executor Hook Disclosure Report Input Propagation Plan](docs/implementation-plans/executor-hook-disclosure-report-input-plan.md). Hook disclosure discovery planning and the first in-memory implementation are documented in [Hook Disclosure Discovery Plan](docs/implementation-plans/hook-disclosure-discovery-plan.md); discovery is implemented only for already-validated in-memory `BeforeReport` hook results in the explicit report-bearing executor path. `Passed` remains the only continuing hook status today, while explicit `FailedClosed` fails the run before `SkillInvocationRequested`. Explicit report-bearing paths can now require a `BeforeReport` checkpoint before report generation. Local execution requests can now require `BeforeSkillInvocation` for explicit selected step IDs, failing closed before `SkillInvocationRequested` when a required hook is absent or mismatched, and unknown required step IDs fail closed before run creation. Warning/skipped/blocked status broadening, discovery from workflow events or audit projections, dedicated hook audit sink emission, hook persistence, workflow-declared hook configuration, runtime hook configuration, and broader automatic executor checkpoints are not implemented. This does not implement runtime harness auto-generation, workflow schema fields, automatic local check execution, recursive agents, agent swarms, hosted execution, writes, side-effect modeling, or Level 3/4 autonomy, and it must not silently enable command execution, writes, schemas, hosted behavior, or release posture changes.

The first scoped MVP concept is [EvidenceReference](docs/concepts/evidence-reference.md), proposed in [ADR 0009](docs/adr/0009-evidence-reference-core-model.md) with a phased implementation plan in [docs/implementation-plans/evidence-reference-mvp.md](docs/implementation-plans/evidence-reference-mvp.md). EvidenceReference Phase 1 core type model is implemented and reviewed. Adapter telemetry evidence attachment, `Diagnostic` evidence attachment, and selected schema-version validation diagnostic call-site evidence are implemented and reviewed. Broader validation attachment, approval attachment, persistence, CLI, and example attachments remain future scoped work.

The current scoped report foundation has advanced through the `WorkReportContract` core model, `WorkReport` core model, in-memory terminal local report generation helper, in-memory runtime result exposure helper, explicit executor-integrated report-bearing execution for local runs, and an explicit local report artifact store. These phases are documented in [docs/implementation-plans/work-report-contract-plan.md](docs/implementation-plans/work-report-contract-plan.md), [docs/implementation-plans/terminal-local-report-generation-plan.md](docs/implementation-plans/terminal-local-report-generation-plan.md), [docs/implementation-plans/runtime-result-report-exposure-plan.md](docs/implementation-plans/runtime-result-report-exposure-plan.md), [docs/implementation-plans/executor-integrated-report-result-plan.md](docs/implementation-plans/executor-integrated-report-result-plan.md), and [docs/implementation-plans/report-artifact-plan.md](docs/implementation-plans/report-artifact-plan.md). Report/audit/missing-citation semantics are hardened in [docs/implementation-plans/report-audit-missing-citation-semantics-plan.md](docs/implementation-plans/report-audit-missing-citation-semantics-plan.md): reports remain derived governed handoff artifacts rather than audit events, report-generation failures remain separate from workflow results, and absent optional references remain explicit section text instead of fabricated missing citations. Explicit high-assurance approval disclosure gating for report artifacts is implemented in [docs/implementation-plans/report-artifact-high-assurance-disclosure-gate-plan.md](docs/implementation-plans/report-artifact-high-assurance-disclosure-gate-plan.md) and accepted in [docs/concepts/REPORT_ARTIFACT_HIGH_ASSURANCE_DISCLOSURE_GATE_REVIEW.md](docs/concepts/REPORT_ARTIFACT_HIGH_ASSURANCE_DISCLOSURE_GATE_REVIEW.md). The explicit artifact-capable executor path now derives workflow-declared high-assurance artifact requirements and composes them with caller-supplied artifact policy by strictness. Automatic runtime report generation for every run, approval/cancellation report-bearing methods, automatic report artifact writing from default executor paths, CLI rendering, schema changes, and examples remain later phases and require separate accepted implementation work.

## Future Capability: Governed Extension Boundary

Workflow OS must eventually support user-specific side-effect surfaces without asking users to fork Rust core or smuggle network/write behavior through local skills. The current design correctly keeps skill handlers from hiding real SaaS, shell, network, or external write behavior, because that would bypass policy, idempotency, audit, and report gates. The long-term answer is a governed extension boundary: an out-of-process or otherwise sandboxed adapter protocol that lets third parties connect systems such as Slack, Gmail, Salesforce, internal bots, customer queues, and deploy tools while still satisfying Workflow OS capability, policy, approval, idempotency, evidence, audit, side-effect, and report contracts.

This is a future capability, not a current v0 claim. Today there is no sanctioned third-party adapter SDK, no production Slack adapter, no generic adapter registration mechanism, no automatic hook authorization check for arbitrary agent tools, no stable event-tail/export API, and no approval API beyond the implemented local/CLI-oriented surfaces. Core-owned adapter work remains focused on proving the safety boundary before generalizing extension.

The governed extension boundary should include:

- an out-of-process adapter protocol or SDK so users can add integrations without forking core;
- a hard hook/adapter authorization check, such as "does this governed run authorize this tool call?";
- a first-class human-executed side-effect pattern, where a system drafts or stages work, the human executes in the native tool, and Workflow OS later reconciles what was sent, edited, discarded, or skipped;
- an external observation and reconciliation API generalized beyond the first GitHub PR comment recovery lane;
- stable machine-readable event export or tailing so downstream audit-and-learn systems can consume workflow history without scraping CLI text;
- machine-readable pending approval surfaces so approval can happen where the human already works while preserving verified actor identity;
- clear separation between instruction scaffolds, deterministic hooks, governed adapters, report artifacts, and downstream learning loops.

Slack/customer-channel sweeps are a useful motivating shape: scan channels, stage drafts, require human send or approval, record what happened, and feed the observed outcome to downstream learning. Evidence-driven investigations are a harder shape because the workflow may branch semantically, but they still need the same hard side-effect boundary when a customer-visible claim or message is about to leave the system. This future lane should preserve the product thesis: Workflow OS governs authority, evidence, side effects, auditability, and handoffs, while agents and external tools execute inside explicit boundaries.

Workflow OS has begun self-governance dogfooding. The current dogfood slice is [dogfood/workflow-os-self-governance](dogfood/workflow-os-self-governance/README.md): local, approval-gated, sequential multi-step workflows that use the kernel as the governing wrapper for Workflow OS work. The conversion is documented in [Self-Governance Dogfood Multi-Step Conversion Plan](docs/implementation-plans/self-governance-dogfood-multi-step-conversion-plan.md). The dogfood suite now includes `dg/d` for planning/docs benchmark work, `dg/implement` for bounded implementation phases, `dg/review` for phase-level maintainer reviews, `dg/pr` for PR hygiene and conflict avoidance, `dg/runtime-composition` for connecting already-built primitives into explicit runtime paths, `dg/blocker` for focused blocker fixes, `dg/release` for release hygiene and public-preview readiness, `dg/branch-cleanup` for merged branch cleanup governance, `dg/workflow-discovery` for recommendation-only workflow discovery, and `dg/spec-field-operationalization` for turning rich scaffold/spec fields into explicit enforcement, validation, disclosure, checks, or deferred posture. These workflows govern scope, context, approvals, implementation/review handoff, validation disclosure, findings classification, conflict-risk disclosure, PR readiness reporting, runtime-composition posture, blocker regression posture, release-readiness disclosure, delete-candidate review, cleanup approval, cleanup reporting, repeated-pattern discovery, overlap/conflict review, recommendation handoff, field posture classification, and scaffold operationalization reporting. This is kernel-governed and Codex-executed. It does not add real build-command skills, git automation, automatic code execution, PR creation, branch deletion, workflow file generation, workflow registration, release publishing, recursive agents, agent swarms, production self-hosting, or Level 3/4 autonomy.

Maintainer tooling reliability is part of dogfood hygiene but remains outside runtime capability. [GitHub PR Connector Boundary Blocker Report](docs/concepts/GITHUB_PR_CONNECTOR_BOUNDARY_BLOCKER_REPORT.md) records the operating rule that GitHub UI, Codex GitHub connector, local git credential, REST API, and Workflow OS provider-auth failures are separate evidence classes, and the boundary is accepted in [GitHub PR Connector Boundary Blocker Review](docs/concepts/GITHUB_PR_CONNECTOR_BOUNDARY_BLOCKER_REVIEW.md). External connector failures must not be attributed to Workflow OS provider auth unless a Workflow OS provider path actually ran.

The `dg/*` workflows are self-governance dogfood workflows for this repository, not community-default workflows. They are useful as reference patterns for kernel-governed work, but a generic user should not be expected to adopt Workflow OS's branch cleanup, release hygiene, PR hygiene, blocker-fix, or roadmap-discovery workflows unchanged. Portable examples belong under `examples/`; user and team workflows belong in their own projects and, later, a governed workflow catalog/store with explicit ownership, lifecycle, authority, evidence, approval, state, and report boundaries.

The required P0 correction is to provide starter scaffolds for user repositories rather than treating dogfood workflows as onboarding assets. The intended separation is:

```text
dogfood/   = how Workflow OS governs building Workflow OS
examples/  = portable learning examples for evaluators
scaffolds/ = starter setup paths for a user's own repo
```

Self-governance should now become a maintained benchmark protocol for building Workflow OS with Workflow OS. Planning is documented in [Self-Governed Build Benchmark Plan](docs/implementation-plans/self-governed-build-benchmark-plan.md) and accepted in [Self-Governed Build Benchmark Plan Review](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_PLAN_REVIEW.md). The benchmark framing is: Workflow OS governs its own development loop while agents and maintainers execute the work. The benchmark runbook is implemented in [Self-Governed Build Benchmark](docs/user-guide/self-governed-build-benchmark.md), linked from the dogfood project, and accepted in [Self-Governed Build Benchmark Runbook Review](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_RUNBOOK_REVIEW.md). Focused behavior coverage through existing explicit APIs is implemented in [Self-Governed Build Benchmark Behavior Test Report](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_BEHAVIOR_TEST_REPORT.md) and accepted in [Self-Governed Build Benchmark Behavior Test Review](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_BEHAVIOR_TEST_REVIEW.md). The repo-local `npm run dogfood:benchmark` helper is implemented as development tooling, documented in [Self-Governed Build Benchmark CLI/Dev-Helper Plan](docs/implementation-plans/self-governed-build-benchmark-cli-dev-helper-plan.md), accepted in [Self-Governed Build Benchmark CLI/Dev-Helper Review](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_CLI_DEV_HELPER_REVIEW.md), hardened in [Self-Governed Build Benchmark CLI/Dev-Helper Hardening Report](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_CLI_DEV_HELPER_HARDENING_REPORT.md), and accepted in [Self-Governed Build Benchmark CLI/Dev-Helper Hardening Review](docs/concepts/SELF_GOVERNED_BUILD_BENCHMARK_CLI_DEV_HELPER_HARDENING_REVIEW.md). The helper now includes repo-local governed phase runner commands, `phase-start` and `phase-close`, for material Workflow OS roadmap work. They validate the dogfood project, start the appropriate `dg/*` workflow, display run and approval IDs, emit a structured `approval_handoff` block for agents to relay, require explicit human approval outside the runner, and summarize the governed event trail for phase reports. A P0 approval handoff emission bug is fixed and recorded in [Governed Phase Approval Handoff Context Bug](docs/concepts/GOVERNED_PHASE_APPROVAL_HANDOFF_CONTEXT_BUG.md): the helper now emits a structured approval handoff instruction block. A follow-on P0 preservation bug is fixed in [Governed Phase Approval Handoff Preservation Bug](docs/concepts/GOVERNED_PHASE_APPROVAL_HANDOFF_PRESERVATION_BUG.md): agents must preserve and present the complete emitted block in the user-facing approval request instead of collapsing it into vague prose. The P0 approval work-summary bug is fixed in [Governed Phase Approval Work Summary Bug](docs/concepts/GOVERNED_PHASE_APPROVAL_WORK_SUMMARY_BUG.md), following [Governed Phase Approval Work Summary Plan](docs/implementation-plans/governed-phase-approval-work-summary-plan.md): approval handoffs now include bounded work summary, approved scope, strict non-goals, likely touched surfaces, validation expectations, and why-now context, and live material phase starts fail closed when that context is missing. The repeated final-response preservation bug is fixed in [Governed Phase Approval Final Request Preservation Bug](docs/concepts/GOVERNED_PHASE_APPROVAL_FINAL_REQUEST_PRESERVATION_BUG.md): `phase-start` now emits a copy-safe final approval request that agents must use when the turn ends waiting for approval. Dogfood approval-presentation enforcement is implemented for material phase approvals, and phase-close proof disclosure is implemented in [Dogfood Phase-Close Proof-Enforcement Disclosure Report](docs/concepts/DOGFOOD_PHASE_CLOSE_PROOF_ENFORCEMENT_DISCLOSURE_REPORT.md). `phase-close` now reports whether matching approval-presentation proof records are present for the governed run, including bounded presentation IDs and content hashes. Approval-event proof marker planning is documented in [Approval Event Proof Marker Plan](docs/implementation-plans/approval-event-proof-marker-plan.md), accepted in [Approval Event Proof Marker Plan Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_PLAN_REVIEW.md), implemented as model-only vocabulary in [Approval Event Proof Marker Model Report](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_MODEL_REPORT.md), accepted with non-blocking follow-ups in [Approval Event Proof Marker Model Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_MODEL_REVIEW.md), wired into the opt-in approval-presentation decision path in [Approval Event Proof Marker Runtime Wiring Report](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_RUNTIME_WIRING_REPORT.md), accepted in [Approval Event Proof Marker Runtime Wiring Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_RUNTIME_WIRING_REVIEW.md), and exposed through bounded inspect/projection output in [Approval Event Proof Marker Inspect Projection Report](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_INSPECT_PROJECTION_REPORT.md). Proof-enforced approval decision events can now record which presentation proof they used and `phase-close` can report `proof_enforced` when inspect output exposes the marker, without changing default approval behavior. All material Workflow OS implementation, review, blocker, PR hygiene, release, and workflow-discovery phases should begin with a governed dogfood run unless explicitly exempted. The helper recommends using governed run identity, approvals, validation/check references, hooks, typed handoffs, WorkReports, and report artifacts as those primitives are implemented and reviewed. It does not authorize automatic kernel control of agents, hidden approvals, automatic local check execution, arbitrary shell execution, workflow schema changes, repository writes from inside the kernel, git or PR actions, recursive agents, agent swarms, hosted execution, production self-hosting, write-capable adapters, or Level 3/4 autonomy claims.


## Future Capability: Workflow Discovery And Catalog Governance

Workflow OS should eventually govern not only workflow execution, but also the workflow catalog itself. As teams adopt governed workflows, the kernel should help organizations discover repeated work patterns, recommend candidate workflows, recommend changes to existing workflows, prevent conflicting workflows from accumulating, and manage workflow lifecycle, ownership, authority, and handoffs from a central governance point.

This is a future collaboration capability, not a current local-kernel runtime claim. Today, workflows are local files validated and run by the local kernel. That manual workflow-authoring posture is acceptable for the local preview, but it is not the long-term product shape. As agents take more autonomous actions, humans should increasingly monitor, approve, reject, or amend proposed workflow changes rather than manually creating every workflow from scratch. Manual workflow creation is a collaboration-scale adoption blocker if it remains the primary path.

Over time, Workflow OS should grow toward a collaboration model where workflows can be recommended, proposed, reviewed, promoted, deprecated, superseded, and composed without becoming a pile of uncoordinated YAML files.

The strategic thesis is:

```text
Agent or human work reveals patterns. Workflow OS governs which patterns become workflows.
```

The kernel should eventually be able to recommend:

- create a workflow because the same ad hoc task recurs across users, teams, projects, or companies;
- change an existing workflow because observed execution shows a missing gate, missing evidence requirement, missing handoff, unclear failure behavior, or repeated manual workaround;
- split a workflow because it mixes planning, execution, approval, and reporting too broadly;
- merge or relate workflows because two definitions duplicate the same governed work;
- retire a workflow because it is stale, unused, superseded, or unsafe;
- add a policy gate because a workflow crosses an authority, data, side-effect, or risk boundary;
- add approval requirements because a workflow controls sensitive resources or high-impact decisions;
- add evidence requirements because downstream decisions rely on unverified claims;
- add typed handoffs because natural-language summaries are causing context drift;
- add final report requirements because work is completed without auditable closure;
- flag conflict because multiple workflows claim overlapping ownership, authority, resources, side effects, state transitions, or approval responsibilities.

The human role should shift from manual workflow authoring to governed catalog stewardship. Humans should review recommendations, inspect evidence and rationale, approve or reject proposed workflow additions and changes, resolve conflicts, assign ownership, and decide when workflow changes are promoted from draft to active. The kernel should not assume humans have enough time to hand-create every workflow needed by an increasingly autonomous agent environment.

Conflict prevention is central. In a collaboration setting, two workflows should not silently govern the same resource boundary in incompatible ways. A future catalog should reason about:

- workflow ID and ownership;
- purpose and lifecycle status;
- allowed inputs and required context;
- required outputs and handoff contracts;
- required evidence and report sections;
- policy gates and approval rules;
- authority scope and delegated capabilities;
- side-effect declarations and denied/unsupported actions;
- resources touched or reserved;
- event and audit requirements;
- terminal status and failure semantics;
- dependencies on other workflows;
- version compatibility and deprecation posture.

The first local step is implemented as dogfood-oriented and recommendation-only: a `dg/workflow-discovery` workflow that reviews recent Workflow OS build work, identifies repeated patterns, proposes new dogfood workflows, flags overlap or conflict among existing dogfood workflows, recommends workflow splits/merges/retirements, and produces a bounded workflow discovery report. It does not generate workflow files automatically, register workflows automatically, mutate specs, modify roadmap state, or approve its own recommendations.

Longer-term implementation should be staged:

1. Local dogfood workflow discovery runbook: manual/recommendation-only.
2. Workflow catalog planning: model workflow ownership, lifecycle, purpose, authority, dependencies, and review status.
3. Workflow conflict taxonomy: define what counts as resource, authority, policy, side-effect, handoff, report, and lifecycle conflict.
4. Catalog validation model: detect duplicate IDs, overlapping authority, incompatible side-effect posture, missing owners, stale lifecycle states, and unsafe dependency cycles.
5. Recommendation report model: produce bounded, redaction-safe recommendations without auto-applying changes.
6. Draft workflow proposal model: represent proposed workflow additions and changes as reviewable drafts, not active workflows.
7. Promotion/review workflow: require human approval before recommendations become workflow definitions.
8. Collaboration registry: centralize workflow discovery and lifecycle only after local contracts are stable.
9. Organization-scale discovery: use bounded signals from runs, audit records, reports, hooks, typed handoffs, approvals, and side-effect records to recommend workflow changes.

Relationship to existing concepts:

- Workflow OS remains the governed work runtime.
- A workflow is an authored unit of governed work.
- The future workflow catalog is the governed registry of authored workflows and their lifecycle.
- EvidenceReference and WorkReport provide the citation and closure substrate for workflow recommendations.
- Typed handoffs should prevent natural-language-only context drift between workflows.
- Policy gates and approvals should define authority boundaries for workflow adoption and execution.
- SideEffect boundaries should prevent workflow overlap from turning into conflicting writes.
- Composable Harness Contracts remain a later execution-topology capability; workflow catalog governance should come first.
- Reasoning Lineage / Claim Graph remains later provenance work that may eventually explain why recommendations were made.

Non-goals:

- No automatic workflow generation in v0.
- No automatic workflow registration, promotion, or deletion.
- No claim that manual workflow creation is the desired long-term adoption path.
- No automatic mutation of roadmap, specs, examples, or runtime state.
- No hosted organization registry in the current local kernel.
- No claim that Workflow OS currently resolves cross-team workflow conflicts.
- No replacement of deterministic validation and human approval with model opinion.
- No recursive agents, agent swarms, or autonomous organization design.
- No write-capable adapters or provider mutations as part of catalog discovery.
- No Level 3/4 autonomy claim.

## Future Capability: Durable Workflow State And Catalog Store

Workflow OS should not treat git as the long-term database for governed execution or workflow collaboration.

The boundary should be:

```text
Git stores authored contracts.
Workflow OS stores governed execution state.
```

Git remains valuable for versioning and reviewing workflow definitions, policies, examples, and dogfood specs. It should continue to be part of the authored contract lifecycle. But runtime state and collaboration state need an explicit Workflow OS store because they change during execution, may be concurrent, and must be queryable without rewriting source-controlled specs.

The store boundary should eventually cover:

- workflow definitions and spec hashes as immutable run inputs;
- workflow catalog metadata: owner, lifecycle, purpose, authority, dependencies, review status, promotion status, deprecation status;
- run state: current state, terminal status, retries, approvals, checkpoints, generated reports;
- event log: append-only workflow events and audit projections;
- approval records: requested, granted, denied, expired, revoked, linked evidence, linked side effects;
- evidence ledger: references, summaries, sensitivity, redaction metadata, and source preservation without raw payload copying by default;
- work reports and report artifacts: generated handoff records, integrity links, citations, and disclosures;
- hook records: checkpoint status, failed-closed results, skipped/warning disclosure, audit/event projections;
- local check records: stable check references, command identity, bounded output posture, and redaction metadata;
- side-effect records: proposed, approved, denied, attempted, completed, failed, skipped, unsupported;
- workflow recommendations: discovered patterns, proposed changes, conflicts, accepted/rejected/deferred decisions;
- collaboration state: review comments, stewardship decisions, ownership changes, and catalog promotion decisions.

This should be staged conservatively:

1. Clarify authored-contract versus runtime-state boundaries in docs.
2. Define a local durable store contract for run/event/report/evidence/approval state.
3. Keep workflow definitions in files/git while storing execution state outside the authored specs.
4. Add a local embedded store option for serious single-user dogfooding and repeatable local runs.
5. Add migration and integrity rules for local state.
6. Add catalog metadata models only after workflow discovery and conflict taxonomy are stable.
7. Add a team backend interface for collaborative workflow stewardship.
8. Add a production backend only after local contracts, event semantics, and privacy boundaries are reviewed.

Store and catalog backend work should also include conformance suites before third-party or alternate backends are treated as compatible. The suite should prove idempotency, isolation, append-only event behavior, lookup semantics, report artifact integrity, side-effect record discovery, and catalog lifecycle behavior. Future catalog objects should keep human-readable workflow identity paired with immutable content hashes. Federation and signed provenance remain future topology and trust capabilities, not v0 requirements.

Non-goals:

- No database-backed runtime is implemented by this roadmap update.
- No hosted service claim.
- No workflow catalog backend claim.
- No replacement of git for authored workflow definitions.
- No automatic migration of existing local state.
- No collaboration backend, sync service, or access-control system in v0.
- No write-capable adapter behavior as part of the store transition.
- No required RocksDB, central registry, federation, cryptographic signing, or MCP server as part of this store roadmap note.

Self-governed validation/check planning is documented in [Self-Governed Validation/Check Plan](docs/implementation-plans/self-governed-validation-check-plan.md). A local validation/check command contract model is implemented with canonical command-template binding, and the first explicit test-only handler for `WorkflowOsValidateDogfood` is implemented and documented in [Test-Only Local Check Handler Plan](docs/implementation-plans/test-only-local-check-handler-plan.md). Broader local check handler planning is documented in [Broader Local Check Handler Plan](docs/implementation-plans/broader-local-check-handler-plan.md), and the first infrastructure slice adds a structured local check result model plus injectable process-runner boundary. The first non-dogfood explicit handler, `DocsCheck`, has advanced to a production-shaped explicit `DocsCheckLocalHandler` while remaining non-default/non-CLI; it is documented in [DocsCheck Local Handler Plan](docs/implementation-plans/docs-check-local-handler-plan.md), [DocsCheck Local Handler Production-Posture Plan](docs/implementation-plans/docs-check-production-posture-plan.md), and [DocsCheck Default-Registration Plan](docs/implementation-plans/docs-check-default-registration-plan.md). An explicit non-default registry helper is implemented for callers that supply a prebuilt `DocsCheckLocalHandler`. [Local Check Handler Default-Registration Plan](docs/implementation-plans/local-check-handler-default-registration-plan.md) implements an explicit non-default registration profile/helper before any ambient default registration. The local-check dogfood lane in [Dogfood Real DocsCheck Plan](docs/implementation-plans/dogfood-real-docs-check-plan.md) is implemented: the self-governance workflow now has an explicit docs-check checkpoint that can run only when a caller supplies `DocsCheckLocalHandler` through explicit profile registration, with injected-runner tests proving the boundary. Local check side-effect/cache/write boundary planning and the model-only boundary are documented in [Local Check Side-Effect Boundary Plan](docs/implementation-plans/local-check-side-effect-boundary-plan.md), and the ignored opt-in live DocsCheck smoke is implemented as documented in [Opt-In Live DocsCheck Smoke Plan](docs/implementation-plans/opt-in-live-docscheck-smoke-plan.md). Local check result citation planning is documented in [Local Check Result Citation Plan](docs/implementation-plans/local-check-result-citation-plan.md), and the first local check result reference model is implemented. WorkReport local check citation target planning is documented in [WorkReport Local Check Result Citation Target Plan](docs/implementation-plans/work-report-local-check-citation-target-plan.md), and WorkReport citation vocabulary for local check results is implemented. Terminal report helper integration for supplied local check result references is implemented and documented in [Terminal Report Local Check Citation Integration Plan](docs/implementation-plans/terminal-report-local-check-citation-integration-plan.md). Command-output evidence policy planning is documented in [Command Output Evidence Policy Plan](docs/implementation-plans/command-output-evidence-policy-plan.md), with command-output evidence attachment explicitly deferred. Evidence attachment, command-output evidence implementation, true default registration, arbitrary shell execution, CLI exposure, automatic check execution, non-ignored live local check execution, live side-effect enforcement, and writes remain future scoped work.

Side-effect boundary modeling must be accepted before policy-gated writes, generic runtime adapter execution, or domain packs. [ADR 0011: Side-Effect Boundary Core Model](docs/adr/0011-side-effect-boundary.md) is accepted as the domain-neutral architecture boundary for side-effect intent, authority, lifecycle state, idempotency, audit, evidence, and report citation. The SideEffect core model is implemented as model-only Rust types and accepted in [SideEffect Core Model Review](docs/concepts/SIDE_EFFECT_CORE_MODEL_REVIEW.md). WorkReport side-effect citation vocabulary is implemented as model-only vocabulary and accepted in [WorkReport SideEffect Citation Review](docs/concepts/WORK_REPORT_SIDE_EFFECT_CITATION_REVIEW.md). Terminal report SideEffect citation propagation is implemented for explicit helper inputs and accepted in [Terminal Report SideEffect Citation Integration Review](docs/concepts/TERMINAL_REPORT_SIDE_EFFECT_CITATION_INTEGRATION_REVIEW.md). Executor SideEffect report input propagation is implemented in [Executor SideEffect Report Input Propagation Report](docs/concepts/EXECUTOR_SIDE_EFFECT_REPORT_INPUT_PROPAGATION_REPORT.md) and accepted in [Executor SideEffect Report Input Propagation Review](docs/concepts/EXECUTOR_SIDE_EFFECT_REPORT_INPUT_PROPAGATION_REVIEW.md). SideEffect workflow event and audit projection planning is documented in [SideEffect Workflow Event And Audit Projection Plan](docs/implementation-plans/side-effect-workflow-event-audit-projection-plan.md), and model-only SideEffect workflow event vocabulary plus bounded generic audit projection are implemented in [SideEffect Workflow Event Model Report](docs/concepts/SIDE_EFFECT_WORKFLOW_EVENT_MODEL_REPORT.md) and accepted in [SideEffect Workflow Event Model Review](docs/concepts/SIDE_EFFECT_WORKFLOW_EVENT_MODEL_REVIEW.md). Executor SideEffect event append planning is documented in [Executor SideEffect Event Append Plan](docs/implementation-plans/executor-side-effect-event-append-plan.md), and the first explicit local proposed/denied/skipped append path is implemented in [Executor SideEffect Event Append Report](docs/concepts/EXECUTOR_SIDE_EFFECT_EVENT_APPEND_REPORT.md). SideEffect persistence and discovery planning is documented in [SideEffect Persistence And Discovery Plan](docs/implementation-plans/side-effect-persistence-discovery-plan.md), the first explicit local `SideEffectRecordStore` persistence slice is implemented in [SideEffect Record Store Report](docs/concepts/SIDE_EFFECT_RECORD_STORE_REPORT.md), and the immutable run identity blocker found in [SideEffect Record Store Review](docs/concepts/SIDE_EFFECT_RECORD_STORE_REVIEW.md) is fixed in [SideEffect Record Store Blocker Fix Report](docs/concepts/SIDE_EFFECT_RECORD_STORE_BLOCKER_FIX_REPORT.md) and accepted in [SideEffect Record Store Blocker Fix Review](docs/concepts/SIDE_EFFECT_RECORD_STORE_BLOCKER_FIX_REVIEW.md). Concrete SideEffect discovery planning is documented in [SideEffect Discovery Plan](docs/implementation-plans/side-effect-discovery-plan.md), the first explicit in-memory discovery helper is implemented in [SideEffect Discovery Helper Report](docs/concepts/SIDE_EFFECT_DISCOVERY_HELPER_REPORT.md) and accepted in [SideEffect Discovery Helper Review](docs/concepts/SIDE_EFFECT_DISCOVERY_HELPER_REVIEW.md), and store-backed discovery is implemented in [SideEffect Store-Backed Discovery Report](docs/concepts/SIDE_EFFECT_STORE_BACKED_DISCOVERY_REPORT.md) following [SideEffect Store-Backed Discovery Plan](docs/implementation-plans/side-effect-store-backed-discovery-plan.md) and accepted in [SideEffect Store-Backed Discovery Review](docs/concepts/SIDE_EFFECT_STORE_BACKED_DISCOVERY_REVIEW.md). WorkReport SideEffect discovery integration planning is documented in [WorkReport SideEffect Discovery Integration Plan](docs/implementation-plans/work-report-side-effect-discovery-integration-plan.md), and the explicit WorkReport-side discovery helper is implemented in [WorkReport SideEffect Discovery Integration Report](docs/concepts/WORK_REPORT_SIDE_EFFECT_DISCOVERY_INTEGRATION_REPORT.md). Executor SideEffect discovery opt-in is implemented in [Executor SideEffect Discovery Opt-In Report](docs/concepts/EXECUTOR_SIDE_EFFECT_DISCOVERY_OPT_IN_REPORT.md), following [Executor SideEffect Discovery Opt-In Plan](docs/implementation-plans/executor-side-effect-discovery-opt-in-plan.md), and accepted with non-blocking follow-ups in [Executor SideEffect Discovery Opt-In Review](docs/concepts/EXECUTOR_SIDE_EFFECT_DISCOVERY_OPT_IN_REVIEW.md). Report artifact SideEffect referential integrity validation is implemented as an explicit helper in [Report Artifact SideEffect Referential Integrity Report](docs/concepts/REPORT_ARTIFACT_SIDE_EFFECT_REFERENTIAL_INTEGRITY_REPORT.md), following [Report Artifact SideEffect Referential Integrity Plan](docs/implementation-plans/report-artifact-side-effect-referential-integrity-plan.md), and accepted in [Report Artifact SideEffect Referential Integrity Review](docs/concepts/REPORT_ARTIFACT_SIDE_EFFECT_REFERENTIAL_INTEGRITY_REVIEW.md). Approval-side-effect linkage planning is documented in [Approval SideEffect Linkage Plan](docs/implementation-plans/approval-side-effect-linkage-plan.md), and the validation-only helper is implemented in [SideEffect Approval Linkage Report](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_REPORT.md) and accepted with non-blocking follow-ups in [SideEffect Approval Linkage Review](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_REVIEW.md). Approval-side-effect linkage composition planning is documented in [Approval SideEffect Linkage Composition Plan](docs/implementation-plans/approval-side-effect-linkage-composition-plan.md). The explicit store-backed approval linkage helper is accepted in [SideEffect Approval Linkage Store-Backed Review](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_STORE_BACKED_REVIEW.md), and explicit executor report artifact writing with SideEffect integrity and approval-linkage gates is implemented in [Executor Report Artifact SideEffect Gates Report](docs/concepts/EXECUTOR_REPORT_ARTIFACT_SIDE_EFFECT_GATES_REPORT.md) and accepted in [Executor Report Artifact SideEffect Gates Review](docs/concepts/EXECUTOR_REPORT_ARTIFACT_SIDE_EFFECT_GATES_REVIEW.md). Provider-write completed/failed workflow event append is implemented for eligible reconciled GitHub PR comment provider outcomes in [GitHub PR Comment Provider Write Event Append Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_EVENT_APPEND_HELPER_REPORT.md) and accepted in [GitHub PR Comment Provider Write Event Append Helper Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_WRITE_EVENT_APPEND_HELPER_REVIEW.md). Reconciliation-aware report/artifact disclosure is planned in [GitHub PR Comment Provider Reconciliation Report Artifact Disclosure Plan](docs/implementation-plans/github-pr-comment-provider-reconciliation-report-artifact-disclosure-plan.md), accepted in [GitHub PR Comment Provider Reconciliation Report Artifact Disclosure Plan Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_RECONCILIATION_REPORT_ARTIFACT_DISCLOSURE_PLAN_REVIEW.md), and the first bounded projection helper is implemented in [GitHub PR Comment Provider Reconciliation Disclosure Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_RECONCILIATION_DISCLOSURE_HELPER_REPORT.md). Provider lookup/query reconciliation is implemented in [GitHub PR Comment Provider Lookup Reconciliation Model Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECONCILIATION_MODEL_REPORT.md) and accepted in [GitHub PR Comment Provider Lookup Reconciliation Model Review](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECONCILIATION_MODEL_REVIEW.md). Concrete injected lookup HTTP client planning is documented in [GitHub PR Comment Provider Lookup HTTP Client Plan](docs/implementation-plans/github-pr-comment-provider-lookup-http-client-plan.md), the first explicit injected-transport lookup HTTP client is implemented in [GitHub PR Comment Provider Lookup HTTP Client Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_HTTP_CLIENT_REPORT.md), and the first explicit in-memory lookup recovery integration helper is implemented in [GitHub PR Comment Provider Lookup Recovery Integration Helper Report](docs/concepts/GITHUB_PR_COMMENT_PROVIDER_LOOKUP_RECOVERY_INTEGRATION_HELPER_REPORT.md). This does not implement default writes, hidden auth loading, automatic retries, broad provider mutations, automatic provider lookup, schemas, CLI behavior, examples, hosted behavior, runtime side-effect execution beyond explicit reviewed helper paths, EvidenceReference side-effect attachment, automatic executor report discovery, automatic artifact writes from existing executor paths, automatic approval-side-effect validation in existing report/artifact paths, or release posture changes.

## High-Assurance Approval Controls

High-assurance approval controls are a future governance capability, not a current production claim. User feedback has highlighted "nuclear key" style approval workflows as an important mental model: sensitive actions should be impossible unless the required authority, evidence, policy gates, approvals, audit trail, and report disclosures are all present.

Workflow OS already has several prerequisites in place or underway:

- event-sourced approval requests and decisions;
- policy gates before meaningful runtime actions;
- approval expiration metadata;
- denial reasons and fail-closed denial behavior;
- audit and observability records;
- EvidenceReference foundations;
- report and report-artifact foundations;
- sequential governed multi-step execution.

The future roadmap capability should be framed as **high-assurance multi-party approval controls**, not as safety-critical certification. Candidate features include:

- multi-party approval or quorum rules;
- separation of requester and approver;
- role-bound approval authority;
- prevention of self-approval for sensitive actions;
- approval expiry, revocation, and escalation semantics;
- evidence-required approval contexts;
- policy-tested approval chains;
- immutable approval audit trails;
- final work-report disclosure of approvals requested, granted, denied, expired, skipped, or deferred.

### Approval Gate Context And UX

Approval gates must become human-reviewable governed change cards, not raw machine handoff dumps. This is a general kernel requirement, not a dogfood-only convenience. Any workflow author should be able to define approval rules and have Workflow OS present the approver with enough bounded context to understand what is being authorized before the executor continues.

A future approval gate should distinguish:

- requested action: what the executor is asking permission to do;
- planned work: bounded executor-supplied intent, such as planned changes, expected outputs, and known risks;
- expected touched surfaces: files, workflows, policies, adapters, providers, systems, or stores that may be affected;
- allowed scope: what the approval unlocks;
- disallowed scope: what remains forbidden even after approval;
- required evidence: validation, checks, policy decisions, side-effect disclosures, citations, and final WorkReport obligations expected before closure;
- post-approval behavior: what Workflow OS records, permits, or expects next;
- technical IDs: run ID, approval ID, policy ID, step ID, workflow ID, and other stable audit references.

The executor may propose bounded intent context, but the kernel must validate and render it safely. Approval context must reject or redact secret-like values, raw provider payloads, raw command output, raw spec contents, local secrets, tokens, private keys, and unbounded natural-language dumps. Missing context should be explicit as `not supplied` or `not available`; the kernel must not fabricate evidence, touched surfaces, planned work, or approval authority.

The user-facing presentation should lead with human meaning and collapse technical details behind the approval card. The machine-readable approval handoff remains necessary for audit, replay, and agent integration, but it should not be the primary experience for ordinary approval review.

P0 hardening gap: [Approval Gate Presentation Enforcement Gap](docs/concepts/APPROVAL_GATE_PRESENTATION_ENFORCEMENT_GAP.md) tracks the remaining proof problem. Planning is documented in [Approval Gate Presentation Enforcement Plan](docs/implementation-plans/approval-gate-presentation-enforcement-plan.md), the first model/helper slice is implemented in [Approval Gate Presentation Core Model Report](docs/concepts/APPROVAL_GATE_PRESENTATION_CORE_MODEL_REPORT.md), and the model review is documented in [Approval Gate Presentation Core Model Review](docs/concepts/APPROVAL_GATE_PRESENTATION_CORE_MODEL_REVIEW.md). Follow-on persistence and explicit opt-in enforcement planning is documented in [Approval Gate Presentation Persistence And Enforcement Plan](docs/implementation-plans/approval-gate-presentation-persistence-enforcement-plan.md), the local persistence helper is implemented in [Approval Gate Presentation Persistence Report](docs/concepts/APPROVAL_GATE_PRESENTATION_PERSISTENCE_REPORT.md), and the helper review is documented in [Approval Gate Presentation Persistence Review](docs/concepts/APPROVAL_GATE_PRESENTATION_PERSISTENCE_REVIEW.md). The explicit opt-in enforcement path is implemented in [Approval Gate Presentation Opt-In Enforcement Plan](docs/implementation-plans/approval-gate-presentation-opt-in-enforcement-plan.md), reported in [Approval Gate Presentation Opt-In Enforcement Implementation Report](docs/concepts/APPROVAL_GATE_PRESENTATION_OPT_IN_ENFORCEMENT_IMPLEMENTATION_REPORT.md), and accepted in [Approval Gate Presentation Opt-In Enforcement Review](docs/concepts/APPROVAL_GATE_PRESENTATION_OPT_IN_ENFORCEMENT_REVIEW.md): explicit executor callers can now require matching durable presentation proof, optional freshness checks, and fail-closed proof validation before approval events are appended. Dogfood runner proof persistence planning is documented in [Dogfood Runner Approval-Presentation Persistence Plan](docs/implementation-plans/dogfood-runner-approval-presentation-persistence-plan.md), and the repo-local runner now persists bounded `ApprovalPresentationRecord` proof during material `phase-start` before approval. Default/public enforcement planning is documented in [Approval Gate Presentation Default Enforcement Plan](docs/implementation-plans/approval-gate-presentation-default-enforcement-plan.md), accepted in [Approval Gate Presentation Default Enforcement Plan Review](docs/concepts/APPROVAL_GATE_PRESENTATION_DEFAULT_ENFORCEMENT_PLAN_REVIEW.md), implemented as an explicit policy model/helper in [Approval Gate Presentation Default Enforcement Implementation Report](docs/concepts/APPROVAL_GATE_PRESENTATION_DEFAULT_ENFORCEMENT_IMPLEMENTATION_REPORT.md), accepted in [Approval Gate Presentation Default Enforcement Implementation Review](docs/concepts/APPROVAL_GATE_PRESENTATION_DEFAULT_ENFORCEMENT_IMPLEMENTATION_REVIEW.md), selected high-assurance/write-adjacent adoption is planned in [Approval-Presentation Sensitive Adoption Plan](docs/implementation-plans/approval-presentation-sensitive-adoption-plan.md), and the first selected high-assurance adoption path is implemented in [High-Assurance Approval-Presentation Adoption Report](docs/concepts/HIGH_ASSURANCE_APPROVAL_PRESENTATION_ADOPTION_REPORT.md) and accepted in [High-Assurance Approval-Presentation Adoption Review](docs/concepts/HIGH_ASSURANCE_APPROVAL_PRESENTATION_ADOPTION_REVIEW.md). Provider-write/write-adjacent approval-presentation adoption is planned in [Provider-Write Approval-Presentation Adoption Plan](docs/implementation-plans/provider-write-approval-presentation-adoption-plan.md), and the first explicit GitHub PR comment provider-write proof gate is implemented in [Provider-Write Approval-Presentation Gate Implementation Report](docs/concepts/PROVIDER_WRITE_APPROVAL_PRESENTATION_GATE_IMPLEMENTATION_REPORT.md), accepted in [Provider-Write Approval-Presentation Gate Review](docs/concepts/PROVIDER_WRITE_APPROVAL_PRESENTATION_GATE_REVIEW.md), and edge-hardened in [Provider Write Approval Presentation Edge Hardening Review](docs/concepts/PROVIDER_WRITE_APPROVAL_PRESENTATION_EDGE_HARDENING_REVIEW.md). The kernel can emit the correct approval details, and core can now model, locally persist, review, opt-in enforce, dogfood-persist, explicitly policy-route bounded presentation proof, require proof on selected high-assurance approval decisions, and require write-adjacent presentation proof on the selected explicit provider-write path with a deterministic content hash. Default public approval behavior, UI/cards, write-capable adapter defaults, hidden auth loading, CLI mutation behavior, schemas, examples, hosted behavior, and release posture changes remain unimplemented. Repo-local dogfood approval-presentation proof persistence, proof-enforced approval, and bounded freshness enforcement are implemented for material dogfood phases.

Resolved P0 dogfood follow-up: phase-close proof disclosure now resolves the
exact run bucket directly instead of scanning the accumulated global
presentation store. Focused regressions prove one target beyond 250 unrelated
records remains discoverable and an oversized target bucket fails closed. The
fix is merged in PR #466 and preserves bounded disclosure.

This belongs before any serious write-capable adapter work. Write-capable operations should not be introduced until high-risk approvals can be modeled with scoped authority, evidence requirements, durable audit, and deterministic fail-closed behavior. Approval decision proof markers are now wired into the opt-in approval-presentation decision path and accepted in [Approval Event Proof Marker Runtime Wiring Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_RUNTIME_WIRING_REVIEW.md). Bounded inspect/projection exposure for those markers is implemented and accepted in [Approval Event Proof Marker Inspect Projection Review](docs/concepts/APPROVAL_EVENT_PROOF_MARKER_INSPECT_PROJECTION_REVIEW.md). WorkReport and audit citation behavior for proof markers is planned in [Approval Proof Marker WorkReport And Audit Citation Plan](docs/implementation-plans/approval-proof-marker-workreport-audit-citation-plan.md), a pure in-memory citation derivation helper is implemented in [Approval Proof Marker Citation Helper Report](docs/concepts/APPROVAL_PROOF_MARKER_CITATION_HELPER_REPORT.md) and accepted in [Approval Proof Marker Citation Helper Review](docs/concepts/APPROVAL_PROOF_MARKER_CITATION_HELPER_REVIEW.md), terminal report opt-in integration is implemented in [Terminal Report Approval Proof Marker Citation Integration Report](docs/concepts/TERMINAL_REPORT_APPROVAL_PROOF_MARKER_CITATION_INTEGRATION_REPORT.md), executor report input propagation is implemented in [Executor Proof Marker Citation Report Input Propagation Report](docs/concepts/EXECUTOR_PROOF_MARKER_CITATION_REPORT_INPUT_PROPAGATION_REPORT.md) and accepted in [Executor Proof Marker Citation Report Input Propagation Review](docs/concepts/EXECUTOR_PROOF_MARKER_CITATION_REPORT_INPUT_PROPAGATION_REVIEW.md), audit projection persistence is implemented as an explicit helper in [Approval Proof Marker Durable Audit Projection Persistence Helper Report](docs/concepts/APPROVAL_PROOF_MARKER_DURABLE_AUDIT_PROJECTION_PERSISTENCE_HELPER_REPORT.md), the first pure in-memory report artifact proof-marker gate helper is implemented in [Report Artifact Approval Proof Marker Gate Helper Report](docs/concepts/REPORT_ARTIFACT_APPROVAL_PROOF_MARKER_GATE_HELPER_REPORT.md), the helper-level artifact-write composition with the store-backed proof-marker gate is implemented in [Report Artifact Proof-Marker Write Composition Helper Report](docs/concepts/REPORT_ARTIFACT_PROOF_MARKER_WRITE_COMPOSITION_HELPER_REPORT.md), and the proof-enforced approval-resume artifact/projection composition helper is implemented in [Approval-Resume Artifact Projection Composition Report](docs/concepts/APPROVAL_RESUME_ARTIFACT_PROJECTION_COMPOSITION_REPORT.md). Executor default artifact composition remains future scoped work.

Non-goals:

- No claim that Workflow OS supports nuclear-grade, medical, aviation, defense, or other safety-critical certification.
- No claim that v0 approvals implement multi-party approval, quorum approval, role-based authority, external identity provider integration, or approval revocation.
- No claim that v0 approval gates provide rich governed change-card UX, executor intent validation, or generalized approval-context rendering.
- No claim that default v0 approval gates durably prove the exact approval presentation shown to the human before approval.
- No replacement of deterministic policy and audit with model self-review.
- No write-capable adapter authorization as part of this roadmap note.
- No Level 3/4 autonomy claim.

## Composable Harness Contracts

Composable Harness Contracts are a future governed-work capability, not a v1 requirement. Planning is documented in [Composable Harness Contract Plan](docs/implementation-plans/composable-harness-contract-plan.md), and the core model is implemented. Typed handoff planning is documented in [Typed Handoff Plan](docs/implementation-plans/typed-handoff-plan.md), and the typed handoff core model is implemented. No harness contract or typed handoff runtime behavior is implemented.

Workflow OS should not become agents managing agents. The strategic direction is for Workflow OS to become the governed substrate that makes nested harness work safe, durable, auditable, composable, and useful.

A harness is a bounded, governed execution envelope inside a workflow. It is not synonymous with an agent: a harness may contain an agent, deterministic code, tools, policy checks, validation, or human approval. A future harness contract should define the harness name or ID, purpose, allowed inputs, required context, allowed tools, allowed side effects, output schema, evidence requirements, approval policy, timeout/budget/retry policy, failure semantics, and handoff requirements.

This belongs after the local deterministic kernel and basic governed workflow execution are stable. Nested harness execution depends on earlier primitives:

- workflow and run identity;
- durable state or event log;
- EvidenceReference and evidence-ledger behavior;
- policy gates;
- approval model;
- typed handoffs;
- scoped authority;
- validation;
- terminal work reports.

Roadmap placement:

- Local deterministic kernel: foundational.
- Governed single-run workflows: foundational.
- Core governance primitives: evidence, approval, policy gates, audit records, and work reports.
- Composable Harness Contracts: future contract model for bounded harnesses.
- Nested harness execution patterns: future execution topology after contracts are reviewed.
- Reasoning Lineage / Claim Graph: later provenance layer after evidence, reports, and harness boundaries are understood.

Initial illustrative future pattern: an AI-assisted software engineering workflow could be decomposed into a spec harness, planning harness, implementation harness, test/verification harness, review harness, security/risk harness, and final work report harness. This is illustrative only; it is not an immediate implementation promise and should not imply production nested execution support.

Non-goals:

- No arbitrary recursive agent spawning.
- No agent swarm positioning.
- No claim that Workflow OS currently supports production nested execution.
- No live write integrations as part of this roadmap direction.
- No hosted or distributed runtime claim.
- No Level 3/4 autonomy claim.
- No replacement of deterministic governance with model self-review.

Current planning decisions:

- governed multi-step workflow execution ADR and implementation planning
- remaining EvidenceReference attachment boundaries, including approval evidence and broader validation evidence
- explicit executor/helper artifact-writing planning
- report/audit/missing-citation semantics review
- explicit DocsCheck registry helper before any default production check handler registration
- whether generated report exposure should return report-generation errors separately from workflow results
- how much report structure the runtime should enforce
- how side-effect boundaries should be represented before write-capable adapters
- how future Reasoning Lineage or Claim Graph concepts should relate to governed work

Parallel planning sprint outputs are documented in [Parallel Planning Sprint Report](docs/concepts/PARALLEL_PLANNING_SPRINT_REPORT.md). Typed handoff planning is documented in [Typed Handoff Plan](docs/implementation-plans/typed-handoff-plan.md), and the core model is implemented and reviewed. WorkReport typed handoff citation planning is documented in [WorkReport Typed Handoff Citation Plan](docs/implementation-plans/work-report-typed-handoff-citation-plan.md), and WorkReport typed handoff citation target vocabulary is implemented and reviewed. Terminal report helper typed handoff citation integration is implemented and documented in [Terminal Report Typed Handoff Citation Integration Plan](docs/implementation-plans/terminal-report-typed-handoff-citation-integration-plan.md). Executor-integrated typed handoff report input propagation is implemented in [Executor Typed Handoff Report Input Propagation Plan](docs/implementation-plans/executor-typed-handoff-report-input-plan.md). Report/audit/missing-citation semantics hardening is implemented in [Report, Audit, And Missing-Citation Semantics Plan](docs/implementation-plans/report-audit-missing-citation-semantics-plan.md). Side-effect boundary ADR planning is documented in [Side-Effect Boundary ADR Plan](docs/implementation-plans/side-effect-boundary-adr-plan.md), [ADR 0011: Side-Effect Boundary Core Model](docs/adr/0011-side-effect-boundary.md) is accepted, the SideEffect core model is accepted in [SideEffect Core Model Review](docs/concepts/SIDE_EFFECT_CORE_MODEL_REVIEW.md), WorkReport side-effect citation vocabulary is accepted in [WorkReport SideEffect Citation Review](docs/concepts/WORK_REPORT_SIDE_EFFECT_CITATION_REVIEW.md), terminal report helper SideEffect citation propagation is accepted in [Terminal Report SideEffect Citation Integration Review](docs/concepts/TERMINAL_REPORT_SIDE_EFFECT_CITATION_INTEGRATION_REVIEW.md), executor SideEffect report input propagation is accepted in [Executor SideEffect Report Input Propagation Review](docs/concepts/EXECUTOR_SIDE_EFFECT_REPORT_INPUT_PROPAGATION_REVIEW.md), side-effect workflow event/audit projection planning is documented in [SideEffect Workflow Event And Audit Projection Plan](docs/implementation-plans/side-effect-workflow-event-audit-projection-plan.md), the model-only SideEffect workflow event vocabulary plus bounded generic audit projection are implemented in [SideEffect Workflow Event Model Report](docs/concepts/SIDE_EFFECT_WORKFLOW_EVENT_MODEL_REPORT.md), SideEffect workflow event/audit projection review is accepted in [SideEffect Workflow Event Model Review](docs/concepts/SIDE_EFFECT_WORKFLOW_EVENT_MODEL_REVIEW.md), the first explicit local proposed/denied/skipped SideEffect event append path is implemented in [Executor SideEffect Event Append Report](docs/concepts/EXECUTOR_SIDE_EFFECT_EVENT_APPEND_REPORT.md), SideEffect persistence/discovery planning is documented in [SideEffect Persistence And Discovery Plan](docs/implementation-plans/side-effect-persistence-discovery-plan.md), the first explicit local SideEffect record persistence slice is implemented in [SideEffect Record Store Report](docs/concepts/SIDE_EFFECT_RECORD_STORE_REPORT.md), the immutable run identity blocker is fixed in [SideEffect Record Store Blocker Fix Report](docs/concepts/SIDE_EFFECT_RECORD_STORE_BLOCKER_FIX_REPORT.md) and accepted in [SideEffect Record Store Blocker Fix Review](docs/concepts/SIDE_EFFECT_RECORD_STORE_BLOCKER_FIX_REVIEW.md), concrete discovery planning is documented in [SideEffect Discovery Plan](docs/implementation-plans/side-effect-discovery-plan.md), the first explicit in-memory discovery helper is implemented in [SideEffect Discovery Helper Report](docs/concepts/SIDE_EFFECT_DISCOVERY_HELPER_REPORT.md) and accepted in [SideEffect Discovery Helper Review](docs/concepts/SIDE_EFFECT_DISCOVERY_HELPER_REVIEW.md), store-backed discovery is implemented in [SideEffect Store-Backed Discovery Report](docs/concepts/SIDE_EFFECT_STORE_BACKED_DISCOVERY_REPORT.md) and accepted in [SideEffect Store-Backed Discovery Review](docs/concepts/SIDE_EFFECT_STORE_BACKED_DISCOVERY_REVIEW.md), WorkReport SideEffect discovery integration planning is documented in [WorkReport SideEffect Discovery Integration Plan](docs/implementation-plans/work-report-side-effect-discovery-integration-plan.md), executor SideEffect discovery opt-in is implemented in [Executor SideEffect Discovery Opt-In Report](docs/concepts/EXECUTOR_SIDE_EFFECT_DISCOVERY_OPT_IN_REPORT.md), executor SideEffect discovery opt-in helper review is accepted in [Executor SideEffect Discovery Opt-In Review](docs/concepts/EXECUTOR_SIDE_EFFECT_DISCOVERY_OPT_IN_REVIEW.md), report artifact SideEffect referential integrity validation is implemented as an explicit helper in [Report Artifact SideEffect Referential Integrity Report](docs/concepts/REPORT_ARTIFACT_SIDE_EFFECT_REFERENTIAL_INTEGRITY_REPORT.md), following [Report Artifact SideEffect Referential Integrity Plan](docs/implementation-plans/report-artifact-side-effect-referential-integrity-plan.md), and accepted in [Report Artifact SideEffect Referential Integrity Review](docs/concepts/REPORT_ARTIFACT_SIDE_EFFECT_REFERENTIAL_INTEGRITY_REVIEW.md), approval-side-effect linkage planning is documented in [Approval SideEffect Linkage Plan](docs/implementation-plans/approval-side-effect-linkage-plan.md), and the validation-only helper is implemented in [SideEffect Approval Linkage Report](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_REPORT.md) and accepted with non-blocking follow-ups in [SideEffect Approval Linkage Review](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_REVIEW.md). Approval-side-effect linkage composition planning is documented in [Approval SideEffect Linkage Composition Plan](docs/implementation-plans/approval-side-effect-linkage-composition-plan.md), and the explicit store-backed helper is implemented in [SideEffect Approval Linkage Store-Backed Report](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_STORE_BACKED_REPORT.md) and accepted in [SideEffect Approval Linkage Store-Backed Review](docs/concepts/SIDE_EFFECT_APPROVAL_LINKAGE_STORE_BACKED_REVIEW.md). Explicit executor report artifact writing with SideEffect integrity and approval-linkage gates is implemented in [Executor Report Artifact SideEffect Gates Report](docs/concepts/EXECUTOR_REPORT_ARTIFACT_SIDE_EFFECT_GATES_REPORT.md). Artifact-gated provider-write composition is implemented as an explicit helper in [Artifact-Gated Provider-Write Composition Helper Report](docs/concepts/ARTIFACT_GATED_PROVIDER_WRITE_COMPOSITION_HELPER_REPORT.md), following [Artifact-Gated Provider-Write Composition Plan](docs/implementation-plans/artifact-gated-provider-write-composition-plan.md), and accepted in [Artifact-Gated Provider-Write Composition Helper Review](docs/concepts/ARTIFACT_GATED_PROVIDER_WRITE_COMPOSITION_HELPER_REVIEW.md). The broader runtime write-readiness checkpoint is planned and accepted in [Runtime Write-Readiness Checkpoint Plan](docs/implementation-plans/runtime-write-readiness-checkpoint-plan.md) and [Runtime Write-Readiness Checkpoint Plan Review](docs/concepts/RUNTIME_WRITE_READINESS_CHECKPOINT_PLAN_REVIEW.md), and the first provider-write sandbox readiness helper is implemented and accepted in [Provider Write Sandbox Readiness Helper Report](docs/concepts/PROVIDER_WRITE_SANDBOX_READINESS_HELPER_REPORT.md) and [Provider Write Sandbox Readiness Helper Review](docs/concepts/PROVIDER_WRITE_SANDBOX_READINESS_HELPER_REVIEW.md). Default executor writes, broader write-capable adapters, runtime side-effect execution expansion, hosted behavior, provider mutation defaults, CLI mutation behavior, schemas, examples, hidden auth loading, automatic recovery, reasoning lineage, and release posture changes remain unimplemented.

This milestone must not introduce domain packs, write-capable adapters, or new runtime primitives until a scoped ADR or implementation plan is accepted.

## Future Distributed Enforcement

The [durable authority continuation plan](docs/implementation-plans/durable-authority-continuation-profile-plan.md#phase-1-architecture-decision)
will evaluate lightweight, task-scoped enforcement beside a workload. The
kernel remains the canonical authority and execution record; a cell can
enforce a bounded decision and return observations but cannot create,
expand, or renew authority. Harnesses still execute; their environments
still provide compute isolation.

The [reference enforcement plane](docs/implementation-plans/durable-authority-continuation-profile-plan.md#phase-3a-reference-enforcement-plane)
is a future prerequisite for the broad cross-host proof, not for the
current P0 work. The proof must span independently implemented harnesses and
distinct compute substrates, enforce current authority at admission, and
reconcile a bounded real effect without blind retry. Observe, Enforce, and
Strict describe deployment guarantees within a declared boundary, not
governance decisions. The [downstream posture contract](docs/implementation-plans/agent-harness-hook-integration-plan.md#downstream-governance-posture-contract)
distinguishes today's cooperative Observe scaffold from future Enforce and
Strict guarantees. An optional delegator
harness is deferred until governed replacement is proven. This section does
not modify the Active Delivery Queue or authorize implementation.

## Reasoning Lineage / Claim Graph Architecture

The [Governed Work Pattern](docs/concepts/governed-work-pattern.md) is accepted as architecture direction, and [Reasoning Lineage / Claim Graph](docs/concepts/reasoning-lineage.md) remains captured as proposed architecture direction in [ADR 0008](docs/adr/0008-reasoning-lineage-claim-graph.md). Reasoning Lineage is a follow-on provenance direction after Governed Work Pattern, and neither direction is implemented as runtime behavior.

Revisit Reasoning Lineage after the EvidenceReference and WorkReportContract foundations are scoped. Revisit these directions together before policy-gated writes, generic runtime adapter execution, or broader domain packs. Implementation of either direction requires a separate accepted ADR or scoped implementation plan.

For the distributed lane, lineage follows the enforcement and continuation
proof. It can enrich terminal provenance later but must not block the
cross-host proof or substitute for admission, provider observation, or
reconciliation evidence.

This milestone should treat reasoning lineage as supporting structure for governed work, not as the primary workflow runtime. Workflow OS must remain a declarative workflow kernel with durable state, policy gates, approvals, auditability, observability, and adapter boundaries.

### Content-Addressed Governed Artifact Identity

[Governed artifact identity](docs/concepts/reasoning-lineage.md#governed-artifact-identity)
is a future lineage and proof foundation. Bind authorization to exact immutable
revisions and digests, never to floating aliases. Artifact identity answers
what was governed; runtime history integrity answers what the execution system
recorded; Workflow OS resolves whether the exact action is authorized now.
Runtime history does not replace independent observation of an external effect.

Build on immutable run inputs, EvidenceReference and WorkReport contracts,
current-authority resolution, and effect reconciliation. Scope a local
conformance and continuation slice first, then a bounded Dapr interoperability
test. The optional hardened Metric Protocol domain demonstration follows its
own trust review. No runtime, registry, or Metric Protocol dependency is
required. This does not enter the Active Delivery Queue or delay hosted
reliability, reconciliation, authority continuation, or SDK work.

### Decision Deliberation And Alternative-Path Lineage

Reasoning Lineage must eventually preserve more than the selected outcome. At
material decision boundaries, Workflow OS should be able to show the governed
decision surface: what was decided, why it was decided, which credible
alternatives were actually considered, and why each alternative was selected,
rejected, deferred, ruled out, or left unresolved.

This requirement applies whether work is performed by one local agent, a human
and agent together, deterministic code, a future composable harness, or a
future multi-harness execution topology. Parent harnesses should cite bounded
lineage records from child harnesses through typed handoffs rather than flatten
private transcripts or every internal execution step into one log.

Workflow OS should preserve five related but distinct trails:

- **execution lineage**: what happened, in what order, and with which result;
- **decision lineage**: why the selected path was chosen;
- **alternative lineage**: which credible paths were considered but not taken
  and why;
- **governance lineage**: which policy, authority, check, approval, budget,
  sensitivity, and SideEffect constraints shaped the decision; and
- **evidence lineage**: which evidence supported, contradicted, weakened, or
  failed to resolve each option.

The future minimum decision-grade deliberation record should evaluate:

- stable decision and actor identities plus delegated authority;
- immutable input, workflow, harness, policy, and context bindings;
- the selected option and a bounded rationale summary;
- a bounded set of alternatives that were actually considered;
- bounded rejection, deferral, or unresolved reason codes and summaries;
- supporting, contradictory, missing, and inconclusive evidence references;
- assumptions, constraints, uncertainty, confidence, and evidence strength;
- policy decisions, checks, approvals, budgets, and authority boundaries;
- the evidence or changed condition that would trigger reconsideration;
- resulting actions, SideEffects, artifacts, handoffs, claims, and report
  sections; and
- additive correction, override, supersession, or escalation relationships.

Workflow OS must not claim that an alternative was considered when the actor
or harness did not provide that record. Missing deliberation must remain
explicit rather than being inferred or fabricated after the fact.

Deliberation requirements should be risk-proportional. Low-risk reversible
work may require only a concise selected-path rationale. Material decisions may
require named alternatives and rejection reasons. High-risk, irreversible, or
high-assurance actions may require evidence per option, contradictory evidence,
counterfactual reconsideration conditions, independent review, or separation
of recommender and approver. Future policy should be able to govern this
decision procedure without forcing the same ceremony onto every decision.

This is **decision-grade provenance**, not private model chain-of-thought.
Workflow OS must not require, store, or claim access to hidden token-by-token
reasoning. Raw prompts, private scratchpads, unrestricted transcripts, provider
payloads, and sensitive internal reasoning are not the lineage contract. The
durable surface should be bounded, structured, reference-first,
redaction-aware, selectively disclosable, and suitable for both machine and
human review.

This direction should eventually support workflow evolution: later reviewers
and machines should be able to identify repeatedly rejected paths, weak
rejection rationales, invalidated assumptions, unresolved alternatives,
decision reversals, and conditions under which a previously rejected option
should be reconsidered. That learning must remain advisory until separately
governed authoring, validation, policy, approval, and promotion make a workflow
change authoritative.

Before implementation, ADR 0008 and the reasoning-lineage concept must be
re-reviewed to define decision, option, rationale, alternative disposition,
evidence relationship, correction, privacy, retention, and selective
disclosure boundaries. The first implementation should remain a model-only,
domain-neutral contract. It must not add transcript capture, hidden reasoning
capture, runtime prompting, agent orchestration, automatic workflow mutation,
persistence, UI, provider behavior, SideEffects, writes, or release changes.

Candidate decisions:

- how to represent claim or finding nodes
- how to represent derivation edges between claims, evidence, validations, decisions, and reports
- how to represent selected options, considered alternatives, rejection or
  deferral reasons, and reconsideration conditions
- which risk levels require alternative-path disclosure, contradictory
  evidence, independent review, or separation of recommender and approver
- how to distinguish missing deliberation from an explicitly recorded
  no-viable-alternative decision without fabricating provenance
- how additive corrections should work without rewriting history
- whether confidence metadata belongs in core, skills, domain packs, or reports
- how actor attribution should attach to generated, reviewed, corrected, or approved claims
- how reference resolution and context binding should connect claims to evidence
- how reasoning lineage should link to evidence references, work reports, audit events, adapter invocation records, validation results, and approval decisions
- what belongs in core versus skills versus domain packs

This milestone must not interrupt Phase 2 live-smoke/public-preview readiness. Implementation of either concept requires a separate accepted ADR or scoped implementation plan.

## Later Production Backend Phase

Production backends are deferred until after local kernel preview release hygiene and adapter readiness criteria are settled.

Future backend work should include:

- Production database contract tests.
- Migration and compatibility strategy for persisted state.
- Backup and restore guidance.
- Corruption detection and repair procedures.
- Locking/fencing semantics.
- Audit persistence and export posture.
- Threat model updates.

## Deferred Until Kernel Correctness And Release Posture

- GitHub write adapters.
- Jira write adapters.
- CI write adapters and additional CI providers.
- Production database backend.
- Distributed workers.
- SaaS control plane.
- UI product.
- Marketplace or package registry.
- High-autonomy external write behavior.
