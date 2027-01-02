# Workflow OS Roadmap

**January 1, 2027.** Help a team govern one action it already performs.
Prove a different executor can recover that work without inheriting stale
permission or repeating a change. Measure whether the team comes back.

[Manifesto](MANIFESTO.md) explains why. [Strategy](STRATEGY.md) identifies
the first users and what would change our minds. The
[Engineering Standard](docs/ENGINEERING_STANDARD.md) governs how we build.
[Delivery history](DELIVERY_HISTORY.md) preserves the evidence and previous
decisions, including deferred work. None is a second queue.

## Current Status

The [current product contract](docs/user-guide/current-product-contract.md)
distinguishes shipped surfaces from source and experiments. The strongest
path is local governed execution with durable evidence and WorkReports.
Shared PostgreSQL authority paths and a single-tenant no-write hosted alpha
are not production hosting. GitHub PR comments and managed draft PRs are
explicit sandbox exceptions, not general write access. A fixture handoff is
not an independently authenticated recovery of a live effect.

## Roadmap At A Glance

The [verified preview.2 packages](docs/release/0.4.0-preview.2_PUBLICATION.md#verified-public-downloads)
are published. Human repeat use and the intended-host handoff remain unproven.
The next decision is how much work it takes to govern a team's existing
action, while the separate handoff proof continues. No v1 claim follows.

### Active Delivery Queue

**This is the only forward-looking delivery sequence.** On December 31 the
owner approved moving adoption, integration assessment and friction reduction
alongside the finite handoff. This changes scheduling, not execution grants.
It preserves the [November preview separation](docs/release/0.4.0-preview.1_RELEASE_SCOPE_DECISION.md)
and [previous queue decision](https://github.com/rcs2153/workflow-os/pull/980).
A plan, a release, a past approval or an agent's recollection cannot start work.

**Admission rule.** Apart from necessary security and correctness fixes,
every proposed phase must name an observable improvement in safe delegation,
ease of adoption, independent verification, continuity across executors or
operating cost. State the baseline, proof and stop condition before starting.

**Selection rule.** Safety, integrity and supported-path regressions preempt
affected work. Otherwise, take the first ready item in each parallel track
below, in listed order within a track. Use a separate governed scope per
deliverable. With one available executor and no participant or host window,
start **A1**. Record the item, prerequisite evidence, owner, exclusions and
exit test in the handoff. Prefer [one runnable result](docs/implementation-plans/roadmap-vertical-slice-acceleration-plan.md)
over a series of helper-only phases.

If a step is unavailable, record the missing evidence or decision, its owner,
what would resume it, and which work is independent. Skip only that dependency;
resume the same lawful work after rechecking current facts. No silent grade
reduction, duplicate attempt or automatic permission. Follow the
[engineering evidence rules](docs/release/0.4.0-preview.1_RELEASE_SCOPE_DECISION.md#engineering-tests-and-release-assurance):
use disposable local tests first, label the actual environment and limits,
and reserve independent acceptance for the decisions requiring it.

#### P0 A: Adoption And Distribution

- **A1 - One existing action.** SDK maintainer: baseline an existing, read-only
  repository check in a disposable checkout through the [native Python SDK](docs/sdk/python.md).
  Keep the team's function and runner. Use declared YAML and explicit callback
  registration today. Count configuration, glue code, setup time and help.
  Show the exact action, no invocation on denial or changed approved inputs,
  one invocation on the allowed path, and inspection from a fresh process
  with the same run ID and no additional invocation. Distinguish callback
  output from independently attested evidence. Deliver a reproducible example
  and the smallest justified ergonomic fix, or document a specific blocker.
  No implicit interception, new policy engine or provider write.
- **A2 - GitHub feasibility, not implementation.** Integration maintainer:
  compare one eligible native safe output with the existing Core contracts
  using the [assessment criteria](STRATEGY.md#github-integration-decision).
  Produce a version-pinned mapping, unanswered questions, failure cases and
  adopt/defer/reject decision. No live endpoint, credentials or dispatch.
  A positive decision still requires its own security review and scoped plan.
- **A3 - Repeat use.** After A1 and participant consent, observe a team
  integrating a second action from the guide without maintainer-written glue.
  Compare with its usual process and record abandoned attempts. Use the
  [scorecard](STRATEGY.md#pilot-scorecard) to decide what to simplify.

#### P0 B: Supervised Maintainer Pilot

Pilot owner: Ryan Segar. The delegated maintainer prepares and records the
trial. **Outreach requires a separate owner decision** on recipient and
channel; participation is opt-in. No invitation or announcement is implied.

1. Before the first session, verify the exact [preview.2 pair](docs/release/0.4.0-preview.2_EXACT_PAIR_ADMISSION.md)
   and give the [shipped review warning](docs/release/0.4.0-preview.2_PUBLICATION.md#shipped-authoring-review-limitation).
   Use a disposable copy of a participant's own repository without credentials.
2. Observe install, preserved instructions, a real persisted WorkReport and
   inspection, then a recommendation through inactive draft, preflight and
   non-persisting review. Stop before stewardship persistence or promotion.
   A mock, summary or incomplete draft is not successful completion.
3. Capture time, first blocker, assistance, review outcome and whether the
   participant would reuse the procedure. Separate unassisted and assisted
   attempts, humans and rehearsals, shipped packages and source fixes.
   Review human evidence before considering a separate announcement.

#### P0 C: Authority And Recovery

Host operator owns the boundary evidence. An independent reviewer assesses
it; the delegated maintainer records the decision. First close the exact
preboot and capture gap in the [live admission plan](docs/implementation-plans/live-sandbox-continuation-admission-plan.md).
Record a dated host choice or rejection, named operator and reviewer,
remaining evidence and alternatives before any further trial. A decision
deadline cannot pass a safety gate. Do not commission another host, spend
money or repeat generic cleanup trials. If unavailable, continue A, B or D
where eligible. Exit only on **all eight** criteria below and the
[milestone's negative controls](docs/implementation-plans/cross-harness-authoritative-continuation-milestone-plan.md).

#### P0 D: Proportional Governance And Quiet Success

Core and CLI maintainers: use A1 or a documented pilot interruption to
compare the same workload under unchanged policy before and after a UX
change. Separate the [decision from its presentation](docs/implementation-plans/proportional-governance-decision-axis-and-inference-plan.md).
Count avoidable prompts, required interventions and complete evidence per
eligible run. Demonstrate fewer unnecessary stops without losing receipts,
disclosures or required checks. Test changed facts, missing evidence, denial,
expiry and revocation. Never present an unmet prerequisite as an actionable
approval or silently turn a human requirement into delegated permission.

#### Parallel decision: Relay (not admitted for implementation)

**Ready for a separate comparison decision now.** The
[admission review](docs/concepts/RELAY_LOCK_CHECK_ADMISSION_REVIEW.md)
found that a replacement can distinguish denial from a failed invocation
but cannot detect changed inputs from the saved run alone. Use that limit
as a control, not a reason to build new Core infrastructure.
A1 has a [source baseline](docs/sdk/python.md#integration-baseline)
and [lost-start case](https://github.com/rcs2153/workflow-os/pull/1040);
D has a [prompt comparison](docs/sdk/python.md#prompt-comparison).
Neither is a human recovery benchmark. A2's [defer decision](docs/concepts/GITHUB_SAFE_OUTPUT_AUTHORIZATION_ASSESSMENT.md)
stands. No new integration, live handoff or v1 decision is needed to
evaluate a local read. Before starting, separately admit and approve
[one read-only comparison](docs/implementation-plans/relay-recovery-plan.md#first-slice--recover-one-package-check)
with a named owner, reviewer, pinned inputs and stop conditions.
With spare capacity it can run alongside A and D. It does not displace
ready A-D work, depend on their completion or block them or a release.

#### Scoped V1 Decision And Later Priorities

**Queued, not declared.** After C and the required local evidence, the
maintainer and release authority assess the [v1 criteria](docs/release/V1_READINESS_CRITERIA.md)
with independent evidence. Record a bounded supported contract and enter
hardening, or list the remaining blockers. Adoption targets inform product
investment; they neither waive safety nor create new release requirements.
No GitHub integration, sales target or ledger design is a handoff prerequisite.

| Priority | Outcome and dependency | Exit evidence |
| --- | --- | --- |
| P1 | Shared organizational authority and state, building on the bounded PostgreSQL work | Current identity, scope and revocation survive competing decisions, restart and restore without duplicate authority. |
| P1 | Adapter conformance after the supported effect contract is known | A second adapter passes common denial, drift, lost acknowledgment, conflicting observation and no-resend tests. |
| P1 | [Discovery and evolution](DELIVERY_HISTORY.md#future-capability-workflow-discovery-and-catalog-governance) after repeated work is observed | A team reviews a useful non-conflicting suggestion, with ownership and change history; no inferred activation. |
| P1 | Portable work records and independent inspection, following the post-v1 sequence below | A replacement can recover exact inputs and an independent reviewer can distinguish history from current permission. |
| P2 | Enterprise stewardship after identity and isolation; cross-domain adoption after conformance | A steward enforces organizational minima, then a second domain demonstrates its own invalidation and reconciliation rules. |
| Post-v1 | Terminal provenance and later federation, in profile order | Independent verification of one terminal record, not a new execution grant or a reasoning graph. |

These are investment priorities, not parallel implementation grants. The
profile order below governs post-v1 dependencies. Broader writes, nested
execution and production hosting retain their [existing blockers](DELIVERY_HISTORY.md#blocked-or-dependency-tracked).

#### Cross-Harness Exit Criteria

The published preview permits parallel product evaluation. It grants no
authority to boot, connect transport or perform a live effect.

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

### Relay — independent product initiative

**Proposed product, not a Core subsystem.** Give a replacement operator
and an agent consistent answers within their access. Which work is this?
What happened? What can I safely do next, and why? Relay would be the human
and agent interface over authorized reads. Workflow OS remains the durable
continuity-of-authority layer. The harder test is a new executor **and**
changed requirements: preserve valid work, challenge stale permission and
account for prior effects without a transcript, second ledger or new runtime.

Start with the [lost-start comparison and interface contract](docs/implementation-plans/relay-recovery-plan.md).
The source Python example already finds a run. Compare a new operator using
today's inspection tools with one using Relay, including missing inputs and
an ID written before dispatch. Require correct, cited decisions, no new
authority and half the median investigation time. Keep a simpler CLI fix if
it matches the result. The first slice needs no graph or kernel expansion.

Only pursue [Rebase Work](docs/implementation-plans/relay-recovery-plan.md#when-a-requirement-changes)
if operators repeatedly redo valid work or miss stale dependencies. First
test an explanation of change against manual steering and current Core.
Treat a work graph as a derived view until a flat comparison demonstrably
falls short. The [Autonomy Scheduler](docs/concepts/RELAY_AND_INTERVENTION_RESEARCH.md)
is a separate research hypothesis, not a dependency or a delivery item.

The [Active Delivery Queue](#active-delivery-queue) remains the sole sequence.
A1 and D supply comparison cases only. Each evaluation needs separate admission
and approval. All adoption, security, host, cross-harness, release and post-v1
gates stand. No outreach, configuration change, execution or write is granted.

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

Packaging provenance: PR #712 at
`0d5a9c2ae26f42fc4efa907942a66e49a9e41c59` (final packager) and
PR #713 at `b0bbb4994c8b6b9816e43e38eae8cd17005e908a` (Linux workflow).
See [published preview feedback](DELIVERY_HISTORY.md#published-preview-feedback)
for the source-only correction and its limits.

### Preview Migration Release Blocker

The [historical denial and replacement](DELIVERY_HISTORY.md#preview-migration-release-blocker)
remain bound to their respective candidates. Never discard approval receipts.

### Closed Evaluation Findings

The [independent local evaluation](DELIVERY_HISTORY.md#closed-evaluation-findings)
and [hosted recovery acceptance](docs/concepts/HOSTED_PARTIAL_RUN_CREATION_FINAL_ACCEPTANCE.md)
do not authorize broader execution or a release. See also the
[remaining dependency limitation](docs/security/DEPENDENCIES.md).
