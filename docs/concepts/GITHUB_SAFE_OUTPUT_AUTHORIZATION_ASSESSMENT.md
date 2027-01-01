# Can Workflow OS authorize one GitHub Agentic Workflows comment?

**A2 decision: defer an exact-effect integration.** A team should be able
to keep its existing workflow and ask Workflow OS whether one approved PR
comment can be sent. The native gate is a promising place to check permission
to *start a handler*. Its request does not establish that the handler will
perform only the single PR comment creation we agreed to. Do not put a
Workflow OS permit behind this path yet.

## What was compared

One native `add-comment` through the manager, for one PR in a fixed repository.
The desired effect is a new top-level comment with an approved body and a
known recovery marker. No edits, discussion replies, hiding earlier comments,
batch, queue adapter, temporary targets or other operations. These are
requirements for the candidate, not assurances about its current behavior.

- Upstream: GitHub `gh-aw` v1.5.7, commit `e68eb75e5d197aeba0c6c8d5057115a273087835`,
  [Safe Outputs 1.46.1 working draft](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/docs/src/content/docs/specs/safe-outputs-specification.md#safe-output-invocation-authorization)
  and [v1 request and decision schema](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/docs/src/content/docs/specs/safe-output-authorization.tsp).
- Local: Workflow OS `b783c2222426ed0dfdffc334eda7a7137adc09e9`.
  [A2](../../ROADMAP.md#active-delivery-queue) and the
  [decision criteria](../../STRATEGY.md#github-integration-decision) govern this review.
  Existing sandbox contracts are comparison points, not an Actions integration.
- Evidence: source review and synthetic Rust tests only. No upstream code
  executed, reachable service, live identity exchange, provider call, measured
  service latency or independent acceptance. No change to release or handoff gates.

## Where the contracts differ

| Decision | GitHub supplies | What Workflow OS would still have to prove |
| --- | --- | --- |
| Who is asking? | An HTTPS request with a GitHub OIDC bearer for the configured audience, plus caller fields. | Validate issuer, signature, audience and time, then match authoritative repository ID, workflow reference and revision, run and attempt to an enrolled caller. Do not trust caller JSON alone. Resolve the current principal, delegation, approval presentation, policy and evidence separately. Neither a workflow identity nor a diagnostic job ID identifies the approver. |
| Which action? | Workflow hash, output name/type, executor and implementation digest, input and policy digests, batch position and scope references. | Verify a protected source-to-lock build and independently known implementation. Match an existing, immutable action and approved evidence by trusted reference. A selector is not an immutable PR head. Do not treat the caller's workflow SHA as the target head or a digest as the underlying approval. |
| How many attempts? | A logical invocation ID across attempts for the same batch record, plus a fresh request ID, request digest and attempt. | Bind the complete attempt to one durable effect identity. Distinct equal inputs can be legitimate; a different batch or run can also repeat the same business action. Neither a new request UUID nor a changed attempt resets a consumed effect. |
| What actually happened? | Separate authorization evidence and handler outcome. | A second, independently authenticated reader must reconcile a provider-issued comment ID, target, author, exact rendered content and reserved operation marker against the original decision. A successful handler, copied marker, or matching text alone cannot prove causality. |

The [manager](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/safe_output_handler_manager.cjs#L1544-L1643)
commits a snapshot of the message, temporary-ID resolutions and defaults.
It requests `invocation` binding. The schema also permits `resolved_effect`,
but that does not mean this handler supplies it. In this path the manager
passes policy context, not a Workflow OS evidence bundle. The
[identity calculation](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/safe_output_authorization.cjs#L178-L248)
is deliberately different from the [Core comment commitment](../../crates/workflow-core/src/provider_write.rs#L60-L108),
which binds run, step, bundle, actor, effect, target, body and idempotency key.
Never equate the hashes. An independently enrolled mapping would need to
resolve both to the same reviewed operation without sending private content.

**Concrete counterexample:** the [native handler](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/add_comment.cjs#L796-L1012)
can sanitize and format text after the decision. It supports reuse and update
paths. An explicit item number and a not-found response on the issue/PR path
can lead to a discussion attempt at the same number. That might be useful
for general commenting. It is outside a grant to create one PR comment.
A maximum of one input does not constrain the network effects to that grant.

## Failure and recovery checks

Human review must finish before any short-lived decision. The pinned contract
allows 64 KiB in, 8 KiB out, 10 seconds per HTTP request, 20 seconds including
identity acquisition, a maximum 30-second permission and at least two seconds
remaining at release. This is a start deadline, not a transaction with GitHub.
A viable authority would need to recheck and claim atomically within the
remaining budget, persist a decision bound to the request, invocation, attempt,
policy revision and validity window, and never extend the underlying grant.

| Fault | Required behavior | Evidence and remaining test |
| --- | --- | --- |
| Changed target, body, implementation or input | Refuse substitution; require new review. | Core commitment mutations tested. Native final-effect binding still missing. |
| Expiry, revocation, wrong audience or stale evidence | Refuse release, including after waiting. | Core window, grant and evidence controls tested. Actions identity validation and the interval between release and write remain unproved. |
| Competing requests or interrupted claim commit | At most one durable right; recover the committed state before deciding. | SQLite contention and rollback tested. No shared authority transaction with an upstream client tested. |
| Unavailable authority, malformed or lost decision response | Do not start, automatically retry the consuming request or mint another permit. A committed claim can exist without a writer. Reconcile by logical identity. | [Client tests](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/safe_output_authorization.test.cjs#L490-L532) inspected, not run. No cross-process decision lookup demonstrated. |
| Lost acknowledgement after write | Freeze resend. Reconcile from independent target evidence. Keep missing, conflicting or ambiguous evidence unresolved; escalate rather than infer non-execution. | Local synthetic recovery tested. No GitHub observation by a second principal. |
| Staged, unenrolled or missing decision evidence | Staging and opt-out are not approvals. Refuse protected execution if enrollment or durable evidence is absent. | [Configuration](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/docs/src/content/docs/reference/governance.md#safe-output-authorization) and [client evidence tests](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/safe_output_authorization.test.cjs#L561-L636) inspected. No deployment enforcement claimed. |

Reproduce the eight local checks from the repository root:

```sh
cargo test --locked -p workflow-core --lib --all-features -- \
  live_commitment_binds_effect live_grant_matches_exact \
  live_grant_consumption_survives live_grant_concurrent_reservation \
  live_comment_recovers_lost fixture_predispatch_inspection_rejects_expired \
  fixture_predispatch_inspection_rejects_revoked dispatch_admission_check_and_reservation_share
```

The [grant checks](../../crates/workflow-core/src/live_sandbox_continuation_authority.rs)
and [reservation and recovery tests](../../crates/workflow-core/src/sqlite_state/operational_opening_store.rs)
exercise the local kernel, not a new bridge. The
[client contract](https://github.com/github/gh-aw/blob/e68eb75e5d197aeba0c6c8d5057115a273087835/actions/setup/js/safe_output_authorization.cjs#L383-L499)
requires evidence before release. Losing that evidence after a possible
write cannot justify repeating it.

## Cost and reconsideration

A participating team would have to protect enrollment, compiled workflows,
runtime pins and endpoint configuration independently. Preserve every native
check. Keep write access with a restricted executor, not the agent or decision
service. A separate broad write path would defeat the claim. The platform
operator would own a reachable HTTPS endpoint, issuer-key refresh, durable
claim storage, outage response, evidence retention and latency monitoring.
The repository owner would own enrollment and exceptions. Outage means a
blocked write, not fallback to a local allow. No operating cost was measured.

Reopen only when a reviewer can answer all three questions:

1. Can the supported native path bind the final create-only PR request before
   release, including rendered bytes and target, and exclude updates, secondary
   mutations and rerouting? What prevents target drift after the check?
2. Can a trusted operator independently reproduce that binding, enforce
   enrollment and demonstrate one claim under conflict, expiry, revocation
   and response loss within the protocol deadlines?
3. Can a different reader recover exactly one provider effect after writer
   loss, and correctly refuse to conclude success for ambiguous matches?

If the sole option is repeated blind submission or weakening native checks,
reject that option. A positive reassessment would still need a separate
security review and scoped prototype decision. Do not implement a gateway,
runtime or broader provider family to make this comparison pass.
