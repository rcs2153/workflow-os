# The Workflow OS Manifesto

**Agent executes. Workflow OS governs.**

An agent posts an approved change, then disappears before recording success.
Its replacement finds an unfinished run. Should it try again?

Not on that evidence. The change might already exist. The approval might
cover a different revision. The replacement might be allowed to verify the
outcome but not to repeat the action. A conversation summary cannot settle
any of those questions.

We build Workflow OS so people can delegate real work without losing the
ability to answer four questions: **What was intended? What was authorized?
What happened? What can happen next?**

## Let people delegate more

A person should not have to supervise every tool call to stay accountable.
Leave room for judgment in how work gets done. Enforce the boundaries that
matter: required checks, evidence, permission to act and the conditions for
claiming completion. Routine work should be quiet when policy permits it.
When a person is needed, show the exact choice, consequences and limits.
Do not ask for approval when the missing ingredient is evidence.

## Carry the work, not the permission

A change of agent, model, runtime or machine should not force people to
reconstruct a decision from chat. Keep a durable record of the exact work,
not just a branch, path or alias. Authenticate the next executor and check
current policy, scope, facts, expiry and revocation. An old signature can
help establish history. It cannot grant new authority.

## Make outcomes independently checkable

Approval is not execution. A successful call is not always a confirmed
outcome. A reviewer should be able to tell what the agent claimed, what the
kernel recorded and what the receiving system independently confirmed.
If those accounts disagree, preserve the uncertainty. Reconcile before
retrying. If no reliable check exists, say what is missing and who can help.

## Start with one action

People should be able to keep their tools and govern one consequential step.
A team should not need to replace its runtime, adopt a new model or describe
every branch in a process. Start locally. Make each added boundary earn its
place by reducing risk or saving real work.

## Learn procedures from practice

Repeated work should suggest a procedure. A failed check should show where
it needs improvement. Propose changes with evidence, check for conflicts
and give the responsible owner a way to accept, revise or reject them.
Repetition alone never makes a rule or expands permission.

## Keep the kernel independent

Engineering is our first proving ground, not the limit of the idea. A commit
changing after review and a supplier changing payment details both call for
fresh scrutiny. The rules and trustworthy sources differ. The obligation to
bind permission to the right action does not.

Keep the kernel open, local-first and independent of any industry, model,
agent harness or execution runtime. Let domain owners define what matters.
Let a different reviewer verify it.

These are design commitments, not claims of universal support. See the
[current product contract](docs/user-guide/current-product-contract.md),
[strategy](STRATEGY.md) and [active delivery queue](ROADMAP.md#active-delivery-queue).
