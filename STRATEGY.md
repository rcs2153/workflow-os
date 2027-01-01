# Workflow OS Product Strategy

Decision date: December 31, 2026. Read the [manifesto](MANIFESTO.md) for
principles and the [product contract](docs/user-guide/current-product-contract.md)
for current support. Only the [Active Delivery Queue](ROADMAP.md#active-delivery-queue)
sets delivery order. This strategy describes hypotheses to test, not
authorization to contact people, release software or execute an action.

## The first customer

Start with a platform engineering team that already delegates software
changes through multiple agents or automation systems. Look for a team
that can show us a recent change where someone had to reconstruct an
approval, investigate a timeout or decide whether a retry was safe.

The developer integrates one action. A release engineer or on-call operator
recovers it. A security or change reviewer verifies it without the original
chat. The platform lead decides whether that saves more effort than building
and maintaining the integration. A maintainer trial tests usability; it
cannot by itself establish enterprise demand.

**Product promise to test:** keep the runner you use. Govern one action.
After interruption, know whether to proceed, wait, reconcile or stop, and
show another person why.

## Where we compete

An existing approval rule, an idempotency key and a provider lookup may be
enough. Compare against that combination, not an unprotected agent. Ask
what happens when the original worker has gone away, the reviewer is new,
and the target or authority has changed.

| Existing choice | What we should leave there | What the pilot must prove we add |
| --- | --- | --- |
| [AgentCore temporal policies](https://aws.amazon.com/blogs/machine-learning/control-agent-behaviors-and-cost-beyond-a-single-action-new-capabilities-in-amazon-bedrock-agentcore/) and [Nomos](https://github.com/NVIDIA/Nomos) | Tool enforcement, scoped execution and native policy checks | A replacement outside that session can establish what remains permissible without inheriting credentials. |
| [Temporal](https://docs.temporal.io/ai) and [Dapr](https://docs.dapr.io/developing-applications/building-blocks/workflow/workflow-history-signing) | Scheduling, durable execution and runtime history | The exact authorized inputs and current decision remain inspectable across runtime boundaries. |
| [GitHub safe outputs](https://github.github.com/gh-aw/reference/safe-outputs/) and existing change controls | Native restrictions, credentials and execution | A reviewer can connect the authorization to the actual target outcome, including a lost response. |
| [Cayu recovery](https://cayu.ai/docs/build/tool-effects) and a team's own reconciliation code | Domain-specific lookup and safe retry rules | A second team can reuse an adapter contract and its failure tests with less custom work. |

These are comparisons with published designs, not measured superiority.
The opportunity is making the entire relationship portable at low cost.
Neither an audit log, a signature, a demo nor a reduction in gross recovery
tokens establishes that advantage.

## Adoption path

1. **Use what ships.** Observe the released CLI on the participant's own
   disposable checkout. Record a real WorkReport and the first useful
   procedure review separately. Never substitute a source fix mid-trial.
2. **Keep the existing action.** Measure explicit registration, declarations
   and process restart with the [experimental SDK](docs/sdk/python.md).
   The SDK is a separate source-based evaluation, not a feature of the CLI
   archive. Remove unnecessary setup, not the binding between declared work
   and executable code.
3. **Give the record to someone else.** Compare recovery with and without
   Workflow OS on matched cases. Include unchanged authority, a changed
   target, denial, an accepted effect without acknowledgement and inconclusive
   evidence. A correct stop counts as correct; a fast unsupported claim does not.
4. **Let the team extend it.** Observe a second action without our engineers
   writing the integration. Capture what still needs custom evidence or
   duplicate-prevention logic. A deliberately restricted first pilot is not
   permission to activate either action in production.

## GitHub integration decision

Investigate the [external authorization interface](https://github.github.com/gh-aw/reference/governance/#safe-output-authorization)
before designing a new gateway. Pin a version of the
[safe-output specification](https://github.github.com/gh-aw/specs/safe-outputs-specification/)
and compare a single eligible native operation against the kernel:

- Can a trusted caller and audience be authenticated independently? Can the
  repository, revision, implementation, exact input, attempt, logical action
  and reviewed evidence be bound without collecting private payloads?
- Can an existing decision be rechecked and claimed atomically within the
  protocol deadline? Human deliberation belongs before a short-lived grant.
  Test expiry, drift, conflicting claims, a lost decision response and
  unavailable authority. Never convert a timeout into a new claim.
- What does the target let a different principal observe? Distinguish
  permission to start an invocation from proof of an effect. If a target
  cannot distinguish two identical writes, preserve uncertainty. An observed
  matching object alone need not prove which invocation produced it.
- Identify bypass paths, credential custody, network exposure, cost of a
  reachable service and the operator responsible for outages. Staged mode
  skips live authorization; a successful preview proves no enforcement.

Recommend **adopt** for a separately reviewed prototype only if the bindings,
latency and recovery contract hold. **Defer** for a named missing capability.
**Reject** if required guarantees depend on chat identity, unchecked retries
or weakening native controls. Do not build a competing runtime to fill a gap.

## Pilot scorecard

First 90-day learning targets, not results, safety exceptions or v1 gates.
Count time from first setup attempt, including failures and requests for
help. Report distributions and denominators, not only successful runs.

| Question | Target | What counts |
| --- | --- | --- |
| Can someone get started? | Under 15 minutes to first governed action | A real local run with inspectable evidence; record installation, first persisted WorkReport and procedure review times separately. |
| Can a developer integrate existing work? | Under one engineering day | Include setup, adapter code, tests and restart. Record custom lines, dependencies and ongoing maintenance. |
| Is there repeat use? | Five external teams complete a pilot; three return unprompted; two integrate a second action without us | Count distinct teams and actual repeat use, not stated intent, internal dogfood or rehearsals. |
| Does recovery save effort? | At least 50% less median investigation time | Compare matched cases against existing tools from interruption to a correct independent determination. Report errors and unresolved cases separately. |
| Does automation remain safe? | Zero observed duplicate effects or stale grants in supported trials | Count attempts, distinct target effects and rejected substitutions. Any violation stops that path for repair. Unknown is not zero. |
| Is there a buyer? | Two organizations willing to discuss paid deployment | Record the accountable buyer, cost they would replace and requested operating model, not a revenue claim. |

Collect consented, redacted observations only. Separate package versions,
human and simulated runs, assisted attempts, host trust assumptions and
provider-confirmed outcomes. Compare prompts avoided with missing evidence,
not prompt counts alone.

## Investment decisions

Over the first cycle, aim for 40% adoption and distribution, 40% authority
and recovery, 20% enterprise foundations. These are effort guides, not
budgets or a reason to start deferred work. Use the last share for evidence
quality, adapter contracts and identity requirements within admitted work.

At 30 days, review the first setup failures and integration costs. At 60,
look for independent repeat use and compare investigation effort. At 90,
expand only where teams return and the benefit exceeds integration overhead.
Without a second action, simplify integration before adding providers.
Without recovery benefit, test whether independent verification alone solves
a recurring problem. Without a buyer, keep commercial assumptions open.

Keep local governance, inspection and verification accessible in open source.
Test willingness to pay for managed shared policy, organizational identity,
retention, recovery operations and supported integrations. Do not assume a
per-action toll or a hosted service is needed.

Software change is the starting market. A later non-coding test could bind a
support refund to the exact order, amount and destination and check a provider
receipt after interruption. Require domain owners to define invalidation and
trustworthy evidence first. No payments, cryptographic infrastructure, general
registry, sandbox distribution or execution platform are part of this reset.
