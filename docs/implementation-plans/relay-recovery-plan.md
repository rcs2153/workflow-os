# Relay recovery plan

January 1, 2027 · Proposal for review. No phase admitted. The
[roadmap](../../ROADMAP.md#active-delivery-queue) controls selection.
The first buyer question is whether the next on-call engineer can take over
an interrupted action faster than with the tools already installed. The
second is whether the team can afford to repeat that integration. An agent
getting a compact summary is useful only if a reviewer can check its answer.

## Evidence at main revision 07c62b5a

This is the same source tree as the original review at `88850c5e`.
This audit distinguishes code and recorded reviews from proposed behavior.
Source examples are separate from the published preview. See the
[current contract](../user-guide/current-product-contract.md) and
[engineering standard](../ENGINEERING_STANDARD.md).

| What can be reused | What it does not establish |
| --- | --- |
| [A1 example](../../packages/sdk-python/examples/package_check/run.py) and [regressions](../../packages/sdk-python/tests/test_package_check.py) save a locator before dispatch, inspect in a new process, check review context again and distinguish denial from invocation. | A locator is not a receipt. Inspection does not check the current package bytes. A fresh process in one trusted directory proves neither independent identity nor human comprehension. |
| [SDK Run](../../packages/sdk-python/python/workflow_os/__init__.py) exposes snapshot, ordered events and presentation where available. [CLI next_action_from_sources](../../crates/workflow-cli/src/main.rs) rehydrates supported stores and can show a saved handoff. | The SDK does not promise identical CLI coverage. Saved context cannot prove current freshness. Establish compatibility on the exact example before joining reads. Never parse display prose as policy. |
| [WorkReport](../../crates/workflow-core/src/work_report.rs) and [evidence references](../adr/0009-evidence-reference-core-model.md) support cited review. Artifact persistence is gated. [SideEffect](../../crates/workflow-core/src/side_effect.rs) separates proposals, attempts, completion, denial, skipping and failure. | A report may be absent. Callback output is ephemeral. A failure alone cannot prove absence at the target. Uncertain is an interpretation of insufficient evidence, not an added lifecycle variant. [ADR 0011](../adr/0011-side-effect-boundary.md) alone grants no write. |
| [Decision axes](proportional-governance-decision-axis-and-inference-plan.md) separate posture and presentation. [Reviewed private composition](../concepts/CURRENT_AUTHORITY_PROPORTIONAL_GOVERNANCE_RUNTIME_COMPOSITION_REVIEW.md) has bounded runtime use. | Review-only assessments do not enforce policy. Quiet capture cannot omit a receipt or suppress a required decision. No generalized intervention controller follows. |
| [Private inventory](../../crates/workflow-core/src/governed_obligation_plan.rs) commits workflow steps, policy rules, required context, check declarations and report requirements. The [correction report](../concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_SOURCE_EXTRACTION_CORRECTION_REPORT.md) and [final review](../concepts/GOVERNED_OBLIGATION_PLAN_PHASE_4_BOUNDARY_TEST_FIX_REVIEW.md) establish bounded extraction and commitment tests. | Source commitment does not validate the chosen actor, classification or time. Executor composition remains deferred in [delivery history](../../DELIVERY_HISTORY.md). No complete business dependency graph, mutable run specification or cross-run revocation service can be assumed. |

## First slice — recover one package check

Relay is a removable client, outside Core. It must earn its own adoption
decision. The first question is whether a reader can explain a run, not
whether Relay may decide it. No Core dependency on Relay, new state machine
or public interface follows. If a required fact is missing, record that
limit before proposing any change to Core.

The [source admission review](../concepts/RELAY_LOCK_CHECK_ADMISSION_REVIEW.md)
pins the baseline and a preliminary answer key. It does not authorize a
build or a trial. In particular, score histories that look identical the
same way unless the reader receives a separate current observation.

At admission name the SDK maintainer for the comparison and a reviewer
independent of the implementation for the answer key. Require a separate
scope, pinned example and matching
native build, disposable private state without credentials, and authorized
participants. Start with the existing [package guide](../sdk/python.md).
Use the lock check only. Deliver one local, keyboard-operable work view, one
typed read result rendered as JSON, matched case records with independently
reviewed expected answers, and a redacted scorecard. No service or installation
of a new agent. Voice and hardware are out of scope.

**Read boundary.** Use the example's `inspect` and the native SDK's
[`inspect(run_id)`](../sdk/python.md#api-and-result-contract) against the
same trusted project and state. The [Python binding](../../crates/workflow-python/src/lib.rs)
opens `local.sqlite3`; the CLI's fixture-specific and ordinary state routes
do not establish support for that database. Do not mix backends, query raw
tables, or invoke interactive `review` to discover a blocker. Compare any
additional surface only after demonstrating it reads this exact run.
The operator supplies the trusted directory; a syntactically valid ID
cannot authenticate its owner or prove it identifies the intended work.

**Worked example from the lost-output regression.** The starter loses stdout.
The package file is removed. A replacement has only the trusted work directory.
The existing example's ID-free inspect resolves the saved ID, reports
waiting_for_approval and returns events without SkillInvocationRequested.
The right answer is “The run is waiting. No checker request is recorded.
Preserve this directory. The reviewer must check the original inputs before
deciding.” Inspection alone cannot detect the deletion. If the existing
review preflight separately reports missing bytes, show that blocker with
its source. Restore exact bytes for review or leave refusal to an authorized
human using the explicit ID. Never start again to recover output. This is
a walkthrough of existing test evidence, not a Relay usability result.

| Control case | Answer an independent reviewer should accept |
| --- | --- |
| Locator exists, dispatch interrupted, no readable run | Hold and investigate the original operation. No inferred failure or retry. |
| Invalid, missing, linked or wrong-scope locator | Refuse discovery. Use a verified original ID in the correct scope or stop. Never search for the newest run. |
| Pending with changed files, but only historical events available | Show that current inputs are unchecked, not that the bytes match or changed. Require fresh review, not an approval prompt. |
| Pending with a separately supplied, scoped conflict observation or a superseded gate | Cite its source and revision. Hold the affected action. Never transfer a decision. |
| Failed with denial versus failed after invocation | Cite the decision and invocation events separately. Reading a recorded result is not permission to invoke again. |
| Completed with one success | Verify the exact run and cite the success. No further invocation. Disclose missing independent evidence. |
| Conflicting reads, inaccessible evidence or unrecognized status | Show the gap and hold affected work. No default success, guessed command or inferred grant. |

The [example's limits](../sdk/python.md#govern-one-existing-check) matter:
actor labels are not authenticated principals, approval duration is not
an enforced expiry and there is no local revocation service. Score expired
or revoked authority as unsupported unless an authorized source supplies
that fact. Synthetic negative controls test rendering only, not enforcement.

**Comparison.** Give new operators equivalent private directories,
the goal and identical instructions, without chat. Counterbalance tool order
on distinct matched variants to limit learning. Compare the documented
example CLI and native SDK inspection, a concise CLI explanation using
those same facts, and Relay. Give agents
the equivalent existing SDK read versus typed projection in separate trials.
No arm may execute a decision. Freeze answers from canonical records before
showing any UI. Score work identity, outcome, next permissible step, actor
and supporting references blind to arm. A blanket hold fails a resolvable case.

Include all attempts, timeouts, wrong answers and assistance. Report per-case
accuracy, median and tail time to correct determination, commands, avoidable
prompts, required interventions, evidence coverage, setup minutes, custom
lines, maintenance and agent tokens. Publish denominators and paired uncertainty.
Check unchanged logical state, event history, inputs and artifacts, zero
callbacks and no business or audit writes by the reader. Account separately
for SQLite coordination files. In a race, only the controlled competing
writer may change state; detect stale reads rather than crediting a mixed view.
Freeze case mix, sample size, timeout, minimum useful advantage over the
concise fix and scoring rules before measuring. Time from interruption
to correct independent determination. Report unresolved cases separately;
do not award a speed win by excluding more failures from the faster arm.
Require renderer agreement for identical access and facts, no disclosure
across reader scopes, all required disclosures,
no unsafe advice, no accuracy loss and the [strategy target](../../STRATEGY.md#pilot-scorecard)
of at least 50% lower median human investigation time versus today's
documented example tools. Require a repeatable advantage over the concise
fix after setup cost. Stop on any
unsafe result, regressions or equivalent simpler solution. Inconclusive data
cannot advance the application. A source rehearsal cannot count as pilot use.

## One read contract

Proposed experimental interface only. Start with a local function and two
renderers. No public schema, SDK release, MCP server or new storage.
The sketch below is not a list of fields to build. Start with identity,
observed status, decision and invocation references, gaps and an explanation.
Add fields only when the case requires them and an authorized source exists.
Resolve a trusted locator outside the function. Require exact identity on entry.

```text
inspect_work_v0(scope, run_id, reader_context) -> WorkView | ReadError
WorkView = {version, work_ref, observed_at, source_refs[], coverage[],
            goal, decisions[], dependencies[], assignments[], attempts[],
            gates[], evidence[], effects[], blockers[], next}
Fact<T> = {value?: T, knowledge: observed | missing | restricted |
           unsupported | conflicting | stale, refs[]}
Next = {disposition: inspect | seek_review | reconcile | hold | finished,
        responsible_role, prerequisites[], reason_refs[], checked_at}
ReadError = inaccessible | invalid_reference | unavailable | incompatible
```

- Work identity in this slice is the scoped run plus exact immutable workflow
  version and commitment where available. Keep separate attempt, step, gate,
  actor and logical effect identifiers. Never group by title, executor, chat
  or content similarity. No cross-run identity without explicit lineage.
- Wrap domain values and collection coverage in Fact. Empty observed and
  unavailable differ. Show goal and exact action from declarations, every
  relevant request and decision in order, unresolved gates, attempts and
  observations with source IDs. Preserve aggregate and authored gates
  separately. A recorded executor is no proof of current assignment.
  Assignment discovery and multi-work lookup wait for an authorized index.
- Each citation binds scope, source kind, stable reference, revision or
  commitment when present, observation time and assurance. Distinguish
  agent assertion, recorded invocation, independent check and target receipt.
  Validate report bindings before linking. A report describes history.
  A matching object alone may not identify the responsible attempt.
- Derive both views from one authorized read. Use existing Core decisions
  when available. Otherwise expose inspection facts and hold any unresolved
  action. If combining reads, verify the same identity and event boundary
  before and after, discard torn results and fail closed without a stable
  binding. Label observation time and unchecked freshness. No polling loop
  may trigger a transition. A view conveys no capability. `next` describes
  a review need, never an executable instruction. `finished` describes the
  referenced run only, not satisfaction of a later requirement or proof of
  an external effect. Do not expose an action button or infer a new owner.
- Keep local access within the existing trusted operator boundary. Authenticate
  and filter before projection on any future shared path. Reject scope
  substitution, unsafe paths and linked locators. Return indistinguishable
  errors for hidden and absent foreign records. Treat artifact text as inert,
  bound sizes, escape markup, omit secrets, raw payloads and private paths.
  No arbitrary file reads, remote fetches or telemetry by default.
- Put outcome, uncertainty and responsible next step first. Provide semantic
  headings, keyboard navigation, visible focus, screen-reader status updates,
  text labels independent of color, and expandable evidence with stable focus.
  Test keyboard-only use, zoom and screen-reader reading order alongside
  parity, malformed input, concurrent decisions and redaction tests.
- Measure read latency, source coverage, stale/conflict rates and failure
  codes with bounded local diagnostics and permitted correlation references.
  No new audit writes from inspection. Reject incompatible major versions
  and unknown action semantics. Test older records without locators or reports.
  Removing Relay leaves existing CLI use and state intact. No backfill.

Do not add steering to rescue weak read results. Only revisit evidence
submission or change proposals after measured handoff failures require them.
A separate security review must prove authenticated actor and delegation,
exact revision and target, idempotency, fresh Core checks at use, independently
verified evidence, auditable rejection and races against revocation. Compare
with the existing explicit handoff. Reject any path that cannot reduce manual
steps while preserving every gate. Agent submissions never satisfy a human
approval. Keep approval on its existing independent path.

## When a requirement changes

**Rebase Work** means explaining what remains valid under a separately
accepted revision, not rewriting history or migrating permission. The
**work graph** is a possible rebuildable view of cited relationships, not
an authoritative store. Neither is necessary for the lost-start read.

Start with [accepted intent and supersession](../concepts/CONTINUATION_CONTEXT_ACCEPTED_INTENT_CAPTURE_REVIEW.md),
immutable run inputs, approval presentations, checks and effect observations.
The capture model records explicit supersession; it does not establish
that Python inspection exposes those links or that chat changed the plan.
Use independently labeled comparison inputs for unavailable facts. If no
accepted successor is identifiable, retain the historical account, surface
the disputed requirement and hold dependent action for the responsible owner.

**Decision.** Expose known relationships first. A table can explain one run.
A graph earns its cost only if indirect dependencies change a correct answer.
A preview cannot fence a writer. Cross-work enforcement would require a
reviewed binding between the accepted revision and every affected dispatch
or claim where today's checks cannot see the change.

Follow the [Work Compiler reconciliation](governed-obligation-plan-reconciliation-plan.md).
Recompile changed authored requirements, reevaluate facts and evidence,
and reauthorize at use even for preserved artifacts. Keep acceptance criteria
grounded in declared checks, required context and report requirements. Never
manufacture a requirement from an observed effect. [Reasoning lineage](../adr/0008-reasoning-lineage-claim-graph.md)
remains proposed. There is no need to record private reasoning.

**Candidate representation.** For the comparison only, give the case an
explicit work reference and immutable revisions linked by supersedes. Bind
each requirement to its source, accepted decision, version, scope and digest.
Link obligations to required facts, artifacts to exact inputs, checks to
subjects and criteria, and effects to attempts, grants and outcome references.
Each edge carries source, revision, rationale and coverage. Distinguish declared
dependencies from observed reads and unverified suggestions. Traverse reverse
dependencies from the changed field within the known revision. Compare both
old and new edges so removals count. Use new epochs for rework, retaining old
attempts. Hold unexplained cycles, unknown edges and incomplete affected
boundaries. Do not turn missing instrumentation into proof of independence.

**Worked impact preview.** Assume an accepted launch decision replaces a
specific set of 30 recipients with three named members. A count alone cannot
identify those three. Hold targeting if the list or the decision is missing.
Read both columns from the same proposed comparison for either audience.

| Before | After and required proof |
| --- | --- |
| Packaging check on unchanged bytes | Preserve the artifact. Reuse check evidence only if subject, criteria, verifier, scope and freshness still match and policy permits it. |
| Draft names 30 recipients, approval covers that exact list | Retain history, mark draft and dependent audience review stale, regenerate and recheck. No transfer of approval even for the three. |
| Old delivery queued | Require a current revision check at the mediated claim and dispatch boundary. If fencing cannot be established, block continuation and escalate the exposed path. |
| Delivery confirmed to a removed recipient | Keep the receipt. Route remediation to an accountable owner under separate authority. Changing intent cannot undo delivery. |
| Attempt lost its acknowledgment | Investigate by exact operation and independent target observation. Preserve uncertainty on conflicting or insufficient evidence. Never resend to discover the answer. |

**Decision test for a preview.** Before proposing a comparison, document
at least two distinct changes with measured avoidable reruns, missed stale
dependencies or review time, not two retries of one incident. Require
separate approval. The Core maintainer and domain reviewer first label an
isolated case set including a no-op, changed criterion with unchanged bytes,
deleted dependency, concurrent edits and an unobserved path. Compare manual
agent steering, current Core plus a flat diff, and a derived closure against
independent full reevaluation. Require identical safety decisions, zero false
reuse, correct retention of all independently valid controls and lower total
review plus recomputation cost including dependency capture. Count unnecessary
reruns, missed obligations and time to explain each difference. Stop at a flat
diff on parity. Reject graph storage or incremental caching without measured
scale cost and deterministic reconstruction from empty state. A failure
to capture the input is not evidence for a graph. Require a reproduced
indirect dependency the flat view misses or handles at measurably higher
cost, then a separate architecture decision before new kernel machinery.

**Isolate the interaction.** In that later comparison cross same versus
replacement executor with unchanged versus revised requirements. Hold
the original evidence and failure point constant. With both changes, the
replacement must explain the original decision, identify the accepted
delta, retain only still-valid results, and account for attempts under
the old revision. Require current authority even in the unchanged control.
Score the four cases separately; a faster unchanged case cannot offset
one stale grant, missed effect or unsafe repeat in the combined case.

**Conditional enforcement question.** Only if a preview exposes a reproducible
stale-authority gap, bring the smallest missing binding to security review.
Compare current mediated checks with a revision-bound claim under simultaneous
change, old-worker restart, unavailable authority and dispatch races. Order
the change against dispatch atomically where supported. Treat a request that
may already have escaped as unresolved. Require zero obsolete dispatches after
the fence, complete receipt accounting and no duplicate attempts. Stop if the
target boundary cannot uphold the claim. Never edit a running spec in place.

The credible eventual test uses two independently authenticated harnesses
working from the same accepted revision, one preserving a verified artifact,
the other interrupted around a consequential action. Change the constraint,
challenge the old claim, then have the replacement reconcile an ambiguous
effect with independent review. Compare with manual steering and unmodified
Core on matched work. Require better correct recovery cost and all safety
controls. Synthetic recipients and two processes prove only fixture behavior.
The [finite milestone](../../ROADMAP.md#cross-harness-exit-criteria) retains
its exact principals, host controls, one disposable comment and eight gates.
It admits no launch scenario or additional rehearsal. Any broader test needs
its own later authorization. No global rollback, exactly-once delivery or
control over unmediated paths is assumed.
