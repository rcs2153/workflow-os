# Where oversight earns its cost

January 1, 2027 · Research assessment for the [roadmap](../../ROADMAP.md).
No experiment, scheduler, new policy or implementation is authorized.

## What remains worth proving

The costly moment is a change of responsibility **and** a change of facts.
Can a different executor cheaply establish which evidence still applies,
which authority has ended and which exact outcome still needs investigation?
[Relay](../implementation-plans/relay-recovery-plan.md) first tests whether
people can read that distinction. The independent handoff tests whether it
holds outside the original session. Neither result implies the other.

A defensible asset would be a growing set of independently scored failure
cases and reusable adapter contracts that make the second integration
cheaper. Measure marginal engineering hours, custom checks and unresolved
outcomes on a second action against native authorization, an operation key
and target lookup. If that combination matches safety and costs less, keep
native execution and reduce Workflow OS to the useful inspection or
conformance layer. Do not build a fleet manager to create demand.

## Primary-source comparison

These are documented mechanisms, repository examples and published claims.
No competing product was run or benchmarked. Silence in documentation cannot
establish absence. The comparisons identify controls for future evaluation.

| Evidence and overlap | Consequence for the comparison |
| --- | --- |
| [Orchestrator](https://github.com/OrchestratorInc/agent-orchestrator) manages parallel coding sessions and branches. [Paperclip](https://github.com/paperclipai/paperclip) connects goals, agent assignments and cost tracking. [Multica](https://multica.ai/docs) keeps issue context and deliverables across local and cloud workers. | Treat switching workers, tracking cost and shared context as existing alternatives. Remove the chat and ask a new reader to justify an exact decision. |
| [Warp Factories](https://docs.warp.dev/factories/) carries source context through work items, stage transitions and review checkpoints. [InfinityOS](https://arya.ai/infinityos) describes replay from recorded data without invoking the original tools. | Compare against a staged workflow with durable history. Replay of an earlier decision cannot by itself establish today's permission. InfinityOS is vendor-described. |
| [Datadog's runnable prototype](https://github.com/DataDog/durable-agents-prototype) includes approval and retry scenarios backed by deployment operation IDs. [Cayu](https://cayu.ai/docs/build/tool-effects) distinguishes safe replay, downstream deduplication and ambiguous external mutations. | Include a functioning deduplicating target in the baseline. Separately test a lost response without reliable attribution. A local retry count cannot establish the target outcome. |
| [GitHub safe-output authorization](https://github.github.com/gh-aw/reference/governance/#safe-output-authorization) checks eligible invocations separately from workflow admission. | Preserve [A2](../../STRATEGY.md#github-integration-decision). Investigate binding the decision to observed results before proposing any gateway. This survey does not complete the version-pinned assessment. |
| [Traceway](https://traceway.com/) already flags work linked to an outdated decision. [Taskflow](https://heggria.github.io/taskflow/en/docs/compiler-runtime/incremental-recompute/) tracks observed inputs and previews invalidation before recomputing. | Changed-decision alerts and selective recomputation are weak novelty claims. Compare the cost of finding stale authority and reconciling an already attempted action. |
| [Sanna's design paper](https://sanna.dev/papers/governance-envelopes.html) links signed evidence across handoffs. [Actae](https://actae.dev/) describes step-level forks with inherited state. | Compare evidence portability and prefix reuse separately. A signed history or cloned state cannot establish a replacement actor's current rights. |
| [Agent Rewind](https://github.com/spei04/agent-rewind) restores agent checkpoints and compares interventions across trials. [DoOperator](https://www.dooperator.ai/) describes assignment and policy feedback infrastructure. | Reuse experimental methods. The open question is incremental benefit under fixed governance and independent verification. Vendor descriptions alone provide no comparative performance estimate. |

## Thinner harnesses

[Autonomous ML engineering](https://arxiv.org/abs/2609.40303) reports no
advantage from elaborate scaffolding over a minimal coding session on the
tested benchmarks with model and time matched. [Harness-Zero](https://arxiv.org/abs/2609.24974)
transfers some specialized behavior into model weights through training.
Neither establishes that a model can certify its own work, revoke another
process's access or observe a lost external result. Favor flexible exploration
inside enforced limits. Keep identity, budgets, independent checks and
effect mediation outside the model. Retest as models change. The supplied
[Katz talk](https://www.youtube.com/watch?v=7Y4sbZgBdnc) was inaccessible
for direct review and carries no evidentiary weight here.

[Knowing When to Intervene](https://arxiv.org/abs/2611.09792) studies
randomized choices within trajectories. [Calibration Is Not Control](https://arxiv.org/abs/2606.21399)
finds that failure likelihood can rank actions poorly, with gains varying
by task. [Irreversibility Budget](https://arxiv.org/abs/2609.00275) shows
in controlled conditions how individually permitted actions can accumulate
risk. Results depend on defensible charges and correlations. Do not turn
uncertain loss estimates into permission. Use hard limits and zero external
effects in research.

## Autonomy Scheduler: a separate research hypothesis

The question is whether choosing **one optional verification** helps more
than a simple fixed check. It is not how to schedule workers. No change to
execution windows, waits, recovery, delegation or policy is proposed.
Relay, Rebase Work, the pilot, P0 D and release decisions do not depend on
this study. Neither a successful read nor a positive study admits a scheduler.

**Decision now — defer implementation.** First ask whether optional
verification before handoff helps enough to pay for itself. P0 D continues
to compare presentation under unchanged policy. Only consider this study if
repeated D observations show both wasted optional review and preventable
handoff errors. Observations can select cases but confound difficulty with
intervention. They cannot identify a causal benefit.

**Estimand.** At one predeclared eligible checkpoint, estimate
Δ(s,a) = E[Y | do(a), s] − E[Y | do(continue), s].
Y is independently verified correct completion within budget, including a
justified stop where required. Score useful completions and correct stops
separately to expose excessive refusal. Fix subsequent behavior rules.
Only optional actions with genuine overlap qualify. Never randomize a
required check, decision, denial, expiry, revocation or evidence threshold.

**Minimum study, subject to separate review.**

1. Use isolated, credential-free local fixtures for interrupted package
   review and changed inputs. Reserve a distinct family such as conflicting
   simulated receipts for held-out evaluation. No network, live effects,
   shared mutable state or reuse of real credentials or grants. Recreate
   identical fixture facts in separate namespaces. Do not fork real runs.
2. Block by task, runtime, model version and budget. Pin tools, input hashes,
   policy, initial evidence, environment and verifier version. Repeat across
   seeds and two independent runtime implementations. Verify equivalent
   starting observations before randomization. Exclude incomparable states
   with reasons. This supplies no independent live handoff evidence.
3. In development, randomly assign eligible cases equally to continue or
   receive one optional independent diagnostic before submitting an answer.
   Keep the final hidden evaluator distinct from the diagnostic. Record
   eligibility, assignment probability, delivered action, failures and cost.
   Estimate differences by prespecified state strata. Freeze a simple rule
   choosing the diagnostic only where estimated gain justifies its cost.
   Avoid multi-step optimization, reassignment and learned policy updates.
4. On untouched families randomize matched repetitions across minimal
   harness, fixed orchestration, current Workflow OS and current Workflow OS
   plus the frozen rule. Hold mandatory protections constant in an external
   test boundary. Compare the last two for incremental value. Include
   always-check and never-check results as simple controls. If equal
   protections are infeasible, exclude the comparison from causal claims.
5. Blind reviewers to arm. Independently check expected artifact, decision,
   evidence completeness, trace and simulated target history. Analyze as
   assigned including timeouts. Report verified completions per operator
   hour alongside absolute counts, attention minutes, elapsed time, tokens,
   compute cost, optional checks yielding no correction, missed errors,
   required interventions and unauthorized attempts and effects. Report
   zero-attention cells separately. A check without a correction is not
   automatically wasteful.
6. Before collecting outcomes, set sample size from pilot variance and a
   minimum worthwhile gain. Proposed hurdle for review is 20% more verified
   completions per operator hour over current Workflow OS at equal hard cost
   and latency caps, without lower absolute completion or weaker evidence.
   Require a task-clustered 95% interval excluding no gain, replication by
   runtime and advantage over the best predeclared non-adaptive control
   (always or never add the optional check). Report family-level reversals.
   Stop on any bypass, missing mandatory proof, unauthorized effect, leakage,
   unsafe recommendation or inconclusive benefit. Sparse data means defer.

**Evidence gap.** Immutable bundles, run IDs, events, checks, approval
disclosures and WorkReports can identify inputs and audit outcomes. They
do not supply a reproducible snapshot of arbitrary environments, randomized
assignment probabilities, comparable attention accounting or independent
ground truth. Use a separate redacted study manifest linking trial IDs to
those references, environment commitments, timing, assignment, evaluator
and exclusions. Keep it outside authority decisions. Require a named research
owner and independent security and domain reviewers to inspect failures,
uncertainty and cost before proposing any change. No automatic policy
promotion or feedback into live enforcement.
