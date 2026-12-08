# Live Sandbox Continuation Admission Plan

Status: proposed after the native fixture trial; no live dispatch authorized.
Scope: one GitHub pull-request comment family, one interrupted run, one
independent replacement principal, and one disposable target.

## Evidence And Gap

The [native trial](../concepts/CLAUDE_DESKTOP_FIXTURE_HANDOFF_TRIAL.md) observed
the positive, repeat, and state-dependent fixture cases through Claude Desktop.
It did not observe a provider effect or an independent reconstruction of a live
run. The live-readiness review (`run-1794076118340894000-2`) confirmed:

- The public delegated CLI and Desktop bridge accept fixture mode only. A
  fixture grant is non-consuming, uses a fixture-only capability, and must
  remain incapable of opening or reserving a live attempt.
- The existing approval-backed GitHub live-sandbox composition requires a
  matching terminal run. It cannot authorize the active interrupted run from
  the [preregistration](../concepts/CROSS_HARNESS_AUTHORITATIVE_CONTINUATION_MILESTONE_PREREGISTRATION_REVIEW.md).
- Core already persists the operational opening, trusted time, attempt
  reservation, and dispatch admission projection. The opening returns an
  in-memory capability once; exact replay returns an observation, not another
  capability. The fixture snapshot check and ordinary dispatch reservation
  currently own separate SQLite transactions.
- Provider lookup and event-proof helpers exist, but the public recovery
  summary renders an input supplied by the caller. That is not recovery of
  the exact interrupted run or proof that GitHub accepted one effect.

Do not call the fixture validator and then dispatch based on its verdict.
Do not relax the terminal sandbox helper or recover an opening capability
from a checkpoint, a serialized bearer, or a replay response.

## Exact Live Authority

Implement a distinct live capability under the same scoped authority model.
Its immutable intent commits to the original and replacement principals,
issuer/delegation, run and bundle, step and attempted SideEffect, approval
decision and presentation proof, workflow and policy revisions, required
evidence/check facts, exact request and target, live operation kind,
idempotency key, execution window, and bounded validity. Check issuance
against current proof before creating the grant. Unknown authority, absence
of verifiable evidence, and fixture or dry-run credentials fail closed.

Only the kernel may bind the provider action. The operator supplies the
exact synthetic or later approved live target and injects scoped provider
authentication into the transport boundary. The replacement tool gets a
bounded request locator, not a provider credential, store path, arbitrary
body, or override. No hidden provider auth or fallback transport. If an
approved head predicate must hold at the effect, a separate read followed by
an unconditional POST is not atomic head enforcement; require a provider
guarantee for that predicate or do not dispatch under that condition.

The private Core binding now separates the exact live action from the grant.
The approval label commits to the run, step, immutable bundle, original actor,
effect, target, body, and idempotency key. It contains neither the body nor
provider credentials. The grant binder requires the live capability family,
an exact distinct replacement and issuer, and a matching granted decision
and fresh presentation for that action. It binds evidence, policy,
registration, and attempt commitments so a later verification can reject
changed facts. The binder does not resolve these facts from storage or
authenticate a principal; the trusted issuance and reservation paths must
do that before using it.

## Atomic Admission

Keep the opening and attempted intent durable before handoff. Introduce an
internal, live-only reservation entry point that derives the exact active
attempt from the durable opening and validates live grant use inside the
existing immediate SQLite reservation transaction. It is not a public
general-purpose way to rehydrate a capability.

Within the transaction:

1. Compare the authoritative event cursor and current run, bundle commitment,
   attempted record, required evidence/check state and exact opening.
2. Recheck the proof, distinct principal registration revision, grant scope,
   expiry, revocation, current trusted-time epoch, and execution window.
3. Check the exact operation and request commitment and the absence of any
   conflicting reservation. Bind the live grant use to the reservation and
   append its admission projection atomically. An error leaves no new grant
   use, reservation, or event.
4. Only the first committed admission may return a non-serializable right to
   call the injected provider once. Existing or uncertain reservations expose
   recovery posture only, even if they are exact replays. Keep the fixture
   validation and existing trusted-host entry points behaviorally unchanged.

No network call may run inside the transaction. Commit is the authority
linearization point; it is not evidence the request was sent or accepted.
If commit outcome is uncertain, reacquire only an observation of the durable
reservation. Never issue another dispatch right from that observation.

The first implementation adds the private in-transaction admission check to
the existing reservation path. Trusted time is sampled after acquiring the
write transaction. A test-only grant-use write proves denial and pre-commit
failure roll back both sides, and post-commit ambiguity and exact replay
return no dispatch right. Existing callers use their prior policy; this
change does not implement live issuance, bind a real live grant use, or
make recovery receipts available to an unverified caller.

The implementation run `run-1794078982477702000-2` covers the live action
and grant binder, including synthetic rejection of fixture grants, action
drift, changed evidence, changed policy, changed registration, stale
presentation, revocation, and expiry. It does not close delivery item 1.
The next change must connect distinct durable live grant issuance and
revocation to the atomic guard, consume the grant with the reservation, and
prove replay cannot regain an invocation right. No provider call or CLI
surface was added.

The private SQLite path in implementation run `run-1794080442376776000-2`
adds explicit V10-to-V11 opt-in for ready stores. The default and transfer
format remain V10; no command enables live storage. The live path verifies
the exact persisted opening, latest effective approval and presentation
before grant issuance and use. It records an immutable grant binding and
durable revocation. An attempt with a live grant cannot fall back to
ordinary reservation, including after revocation.

The grant use and reservation share an immediate transaction and the use
has a deferred foreign key to its exact attempt's reservation. A failure
before commit leaves neither record; a lost result after commit exposes no
dispatch right. A contended trial returns exactly one right. These are
synthetic Core tests with no provider call. The store still accepts evidence,
policy, and principal facts only from a trusted Core caller. The live
opening and resolver must authenticate the replacement, reconstruct those
facts and the attempted SideEffect from durable sources, and prevent
ordinary reservation before issuance. Do not expose this private path to
the harness until those boundaries are implemented.

Implementation run `run-1794082035335242000-2` reserves an action-derived
live opening and window identity in the existing V11 store. Ordinary opening
rejects that identity. The private live path checks the exact persisted
approval and presentation under the opening transaction, uses a bounded
single-attempt window, and reserves the window identity for live grant
admission before any grant is issued. Ordinary dispatch rejects this window
after restart, including before grant issuance. Grant issuance and use
require the matching live opening projection. No schema version, public
entry point, or provider call was added. Authentication and durable
reconstruction of evidence, policy, and the attempted record remain open.
The V11 readiness checksum now commits to the opening protocol as well as
the unchanged physical schema. Earlier V11 dispatch writers reject this
checksum in their transaction; the new writer also rejects earlier
experimental V11 stores. There is no implicit upgrade or change to V10.

Implementation run `run-1794083121561276000-2` adds distinct private
live principal registrations. Issuance binds the current registration
from SQLite rather than a caller-provided commitment. Reservation resolves
the principal and harness from the persisted grant, verifies possession
against the live verifier, and checks registration and grant status under
the same write lock before replay or consumption. Revocation survives
restart and the same principal ID cannot be re-registered. The fixture
registry cannot issue live grants. Raw credentials are not stored.
The opt-in V11 manifest and readiness checksum cover the new tables and
registration binding; earlier experimental V11 stores remain unsupported.
This is not a public authentication path. The durable attempted record,
policy, and evidence resolver is still required.

Implementation run `run-1794084480503610000-2` resolves the exact attempted
SideEffect, linked latest adapter policy decision, and passing check events
under the SQLite issuance and consumption transactions. The record must
cite the exact opening and approval; the check IDs must match the grant
requirements and resolve to unsuperseded results for the run's bundle with
matching successful invocation events. Their commitments are derived from
durable records, not accepted from the caller. Missing, changed, denied,
failed, or unsupported referenced facts fail closed.

The allowed write decision in the test is synthetic. The default V0 policy
still denies external writes. Before any live route is connected, Core must
verify immutable declarations and required check assurance and produce a
separately scoped sandbox policy decision. This change does not enable
provider execution or public commands.

Implementation run `run-1794085918903339000-2` reads the exact validated
bundle under both SQLite admission transactions. It matches the run
identity, bundle root, workflow content, and approval's resolved execution
context, then resolves the canonical declaration sets through the selected
step. Missing, legacy, or changed bundles are denied. A required declaration
is denied until the store can prove its attestation; a passing result and
invocation event alone cannot satisfy required assurance. The bundle's
sensitivity also contributes to the grant ceiling. No checks run in the
transaction and no route, schema, or policy default changed.

Implementation run `run-1794087216226519000-2` adds storage for an explicitly
verifier-backed projection in the existing local create-only assurance store.
It does not upgrade the current selected validation route, whose injected
runner can supply process results and whose durable posture stays unattested.
Reopening the store validates the proof's integrity and exact projection
binding. Ordinary deserialization still rejects accepted-proof assertions.
Existing unattested records retain their format; legacy accepted references
without verifier proof fail closed. The local record trusts the storage owner
and is not external attestation or permission to reuse a prior check.
SQLite live admission still denies required checks until it can resolve the
same proof and evaluate its declared constraints at time of use in its own
transaction.

Implementation run `run-1794089581194127000-2` adds opt-in SQLite proof storage
and resolves each required declaration against the exact referenced result
event, successful invocation, and verifier record inside issuance and
reservation. It commits that proof to the grant, checks the immutable command
and requirement, and rechecks the bounded maximum age using trusted time.
`NoReuse` remains ineligible for a persisted observation. Ordinary state
keeps its current schema; existing opt-in live stores can upgrade in place
without synthesizing proofs. The private writer has synthetic coverage but is
not yet wired to a trusted production producer. This does not make the
existing local runner authoritative, authorize a sandbox launch, or enable
provider writes.

Implementation run `run-1794091942389997000-2` adds a private native proof
producer for one exact required check with bounded freshness. Only Core's
native process-runner constructors can enter this path. It compares the
resolved process request with the reviewed execution fingerprint before launch
and includes the verifier proof only after a passing result. The injected
runner path remains unattested. A real disposable subprocess and substitution
tests verify this boundary. The fingerprint identifies the resolved request
and pinned executable content; it is not a process sandbox or proof that the
host, interpreter, or workspace was immutable. The producer is not yet
connected to the supervisor's transactional result projection or to any
public or live dispatch route.

Implementation run `run-1794092896536764000-2` connects the native producer
to the existing supervised local-check attempt in opt-in V12 stores. A
required bounded check must use the native runner. The producer reuses the
execution fingerprint bound to the attempt and derives its result ID from
that attempt. SQLite writes the accepted proof with the exact result event
and outcome in one transaction. The outcome request binds the proof and
exact operation replay verifies the persisted row. A failure after proof
insertion rolls back the proof and result together, but not the earlier
dispatch reservation. Ordinary stores and checks without required proof
keep their existing behavior. No sandbox dispatch, external action, or
public schema changes are enabled here.

Implementation run `run-1794094353607782000-2` replaces the generic adapter
allow check with an exact private sandbox policy decision. The trusted
operator supplies one provisioned target, revision, and validity bound.
The policy event commits to the comment action, approval proof, replacement,
requirements, and opening window without carrying the comment text or
credentials. Issuance and reservation both require the latest correlated
decision to match, after the approval event. A generic allow, later denial,
or changed provisioning revision cannot admit. V12 now requires an explicit
protocol checksum upgrade before operational writes; no physical schema or
ordinary policy changes. Tests provision synthetic targets only. A trusted
production resolver and provider route remain unconnected.

Implementation run `run-1794095556237154000-2` adds a private opt-in V13
target registry. The trusted operator can register one exact PR target with
an operator, revision and expiry, and revoke it without permitting
re-registration of the same target. Opening, grant issuance, and reservation
resolve the current registration under their SQLite transaction, not from a
caller-provided provisioning object. Core records the scoped policy event
only after matching durable approval and immutable bundle identity. Exact
recording replay returns the same event; a later conflicting decision
cannot be overwritten. Upgrade preserves history and does not infer target
registrations from earlier policy events. Tests use disposable local stores
and synthetic targets; no real target or provider route is enabled.

At reservation, the replacement supplies a grant ID, attempted-effect
locator, exact proposed comment bytes, and principal proof. Core resolves the
grant scope, approval decision and presentation, immutable run identity,
attempted effect, and registered target in the reservation transaction.
Proposed bytes must reproduce the original action commitment; a missing
effect or changed body leaves the grant and reservation untouched. Sensitivity
comes from the persisted presentation, bundle, and effect, not the caller.
This admission path does not perform a dispatch.

## Post-Admission Recovery

After a reservation, an interrupted process is recovery-only. This includes
death before sending, a lost response, and provider acceptance before local
acknowledgement. Preserve an exact provider-observable reconciliation
commitment bound to the request and authorized target. Review the lookup
contract for that commitment before permitting an effect. A body-only match,
caller-supplied summary, absent result, or ambiguous match is not proof of
one accepted effect and must not authorize another POST.

The private SQLite path now exercises this boundary through injected,
non-network callbacks. Only fresh reservation can invoke send. Exact replay
and ambiguous commit return recovery-only. Recovery validates the stored
reservation projection and grant use before recomputing a marker bound to
the action and reservation. A positive synthetic observation requires an
exact target, marker, action commitment and provider reference. The callback
is trusted in this test; a real adapter must independently verify the author
and exact accepted payload, not infer authorship from a copyable marker.
Synthetic recovery now binds the exact attempted SideEffect into the
reservation commitment. A verified observation can atomically complete that
record and append one proof event referencing its admission. Replay verifies
the same completed record and event; drift, conflicting observations, or
older reservations without the attempted-record commitment cannot create
proof. A separate synthetic-recovery Desktop bridge mode exposes only the
bounded read-only inspection command through operator-allowlisted cases.
It does not expose a dispatch tool or a production lookup adapter. See the
[Desktop fixture guide](../user-guide/claude-desktop-fixture-handoff.md) for
snapshot export and trial setup.

Local reviewers can inspect an existing synthetic reservation:

```sh
workflow-os --state-dir <state-dir> provider github-pr-comment inspect-synthetic-recovery \
  --run-id <id> --operation-id <id> --side-effect-id <id>
```

The command opens the existing continuation SQLite database read-only. Its
bounded JSON distinguishes verified historical admission from unresolved
reconciliation or verified completion. It never grants dispatch authority,
calls a provider, or returns comment bytes, markers, or provider references.

After positive provider observation, bind the remote reference and observation
to the reservation and attempted record. Persist eligible SideEffect and
event proof before report disclosure. Repeated recovery can confirm an
existing proof but cannot duplicate it or reopen admission. Expose a bounded
public view separating procedure authority, invocation authority, execution
truth, and unresolved reconciliation. Do not expose payloads, authentication,
raw tool transcripts, or private database access to the reviewer.

## Focused Maintainer Review: Live Lookup Not Admitted

The synthetic dispatch, atomic proof, read-only CLI, and MCP bridge are
implemented. [PR #818](https://github.com/rcs2153/workflow-os/pull/818) made
the real CLI bridge round trip and unchanged snapshot hashes mandatory in
clean-checkout CI. That is headless synthetic evidence. Native Desktop
recovery inspection is pending separate operator consent; the earlier
native delegated fixture validation is not evidence for this recovery mode.
This is a maintainer review, not independent assurance or live approval.

### Why The Existing Lookup Cannot Establish Completion

- [The legacy lookup classifier](../../crates/workflow-core/src/provider_write.rs)
  matches the exact target and either the provider reference or the managed
  marker. It has no raw body commitment or verified author in the observation.
  A copied marker or a known ID on an edited comment must not qualify.
- Its absent-result next action can suggest reevaluating retry. That is not
  allowed for this lane: after a committed or uncertain reservation, all
  lookup outcomes are recovery-only, including absence and deletion.
- The new private recovery code checks target, reservation-derived marker,
  provider reference, and a verified action commitment. Today the trusted
  synthetic callback supplies that commitment. This verifies the kernel
  binding, not the origin or accuracy of a real GitHub response.

### Acceptance For A Provider Observer

1. Use a distinct read-only observation boundary. Bind the trusted adapter
   and expected provider principal to the exact reservation before dispatch.
   The observer must derive the result from provider data, never from a
   replacement's asserted digest. A credential, login, author association,
   or marker alone does not establish the expected stable provider identity.
2. Verify the exact canonical repository and PR, stable comment ID, stable
   author identity, exactly one correctly placed reservation marker, and the
   exact raw payload commitment. Bind the marked payload format before
   dispatch; do not hash rendered Markdown or tolerate undocumented
   normalization. Establish that the observed content corresponds to the
   acceptance boundary. If edits or provider metadata leave that uncertain,
   do not record completion.
3. Treat pagination and changes during lookup as evidence limits. Do not
   classify the first matching page as unique; enforce a bounded enumeration
   or an independently verified comment reference. Truncation, an incomplete
   scan, conflicting results, or unsupported response metadata stays
   unresolved. A verified observation is not a claim of global exactly-once
   provider delivery.
4. Exercise copied markers, wrong author with identical bytes, wrong target,
   changed body with the same ID, edited or deleted comment, duplicate
   matches across pages, and unavailable, unauthorized or incomplete
   responses. Each must produce no completion proof and no additional POST.
   Exact positive replay must preserve one proof. Keep raw body, author and
   provider response out of reviewer output.

GitHub's [issue comment REST contract](https://docs.github.com/en/rest/issues/comments#list-issue-comments)
documents the PR conversation endpoint and raw body, comment ID, user ID,
issue URL and timestamps. Its [pagination contract](https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api)
documents how subsequent pages are advertised. Those fields are inputs to
an observer, not a guarantee about historical accepted bytes or a consistent
snapshot. A production observer and its failure tests still need
implementation and review. Do not select a live target or invoke a real
write under this review.

The private offline verifier now checks synthetic current observations
against stable repository, PR, author and comment identity; exact raw body
and marker placement; creation bounds; and a bounded complete enumeration.
It rejects edits, drift and ambiguous observations. Its strongest result is
`ExactCurrentMatch`, not accepted-payload proof. Equal creation and update
timestamps alone cannot rule out changes at the provider's clock resolution.
No production transport feeds this verifier, no completion path consumes its result,
and it cannot authorize a resend. A trusted adapter and independent evidence
of accepted bytes remain prerequisites for live completion.

The private target registration now requires stable provider repository and
expected author IDs plus an operator-selected adapter commitment. The
scoped policy commits to all three; reopening, grant issuance and
reservation revalidate that policy rather than accepting recovery-supplied
identity. Missing or substituted binding fields fail closed for new
admission. Older synthetic reservations are not upgraded into new authority.
This pins expectations only; it does not verify a running adapter, its
credential, or any accepted provider payload.

New private reservations persist the provider binding and exact attempted
record commitment atomically with admission. The versioned reservation
commitment covers that witness; recovery verifies it and the existing
attempt or completion proof before lookup. Registry revocation prevents
new admission but does not erase historical recovery evidence. Removing
the witness cannot downgrade a new reservation or proof to the older
synthetic format. Older snapshots retain their original read-only
inspection posture without gaining provider identity or send authority.

The private SQLite observation path now connects that witness to the offline
verifier. It validates the exact action and adapter commitment before invoking
a bounded synthetic lookup, and requires the observed creation time to fall
between reservation and the exclusive execution-window deadline. Target
revocation does not erase those historical expectations. A witness without a
recorded deadline remains readable for synthetic inspection but cannot admit
this observation path. A current match cannot complete the run or authorize a
resend; the adapter commitment is not an attestation of a running adapter.

### Focused Maintainer Review Of Reservation-Bound Observation

Reviewed the merged observation at `cac2ebd4` under `dg/review` run
`run-1794110383756795000-2`, with proof-backed approval
`approval/run-1794110383756795000-2/review-scope-approved`. This is a maintainer
review, not independent assurance.

- **Blocker before a real provider lookup:** the lost-acknowledgement path has
  no known comment ID. Candidate selection starts with marker matches, so a
  complete enumeration containing one exact marked row and a second row with
  the same provider comment ID but no marker can return `ExactCurrentMatch`.
  The second row might represent an edit seen on a later page. Count identity
  conflicts across the entire bounded enumeration, not just across marker
  matches. A repeated candidate ID must stay unresolved even when only one
  row has a marker, in either order. Identical repeated rows are not proof of
  a stable enumeration either. Distinct IDs with the same marker must remain
  ambiguous; unrelated unique rows must not obscure an exact candidate.
- **Provider time evidence still needs a contract:** reservation time is
  recorded at local precision, but a provider creation timestamp can be
  coarser or come from a different clock. An observation overlapping either
  bound cannot prove creation within the window. Do not round the reservation
  down or add a tolerance that silently admits pre-reservation or expired
  effects. Specify and test the conservative mapping before using live data.

The SQLite path checks the historical binding before lookup, closes the
read transaction before invoking the callback, and returns only current
posture. No code path converts that posture to a completion record. The
legacy synthetic reconciliation writer is separate and must not be fed live
observations or adapter-asserted digests. Close the duplicate-identity blocker
with synthetic regression coverage before wiring a transport. Even then,
bounded enumeration is not a consistent provider snapshot and cannot prove
the bytes originally accepted. No target selection, live dispatch, or retry
of an uncertain write is authorized by this review.

Both existing offline verifier tests and the SQLite lost-acknowledgement
test passed. The conflicting-row case above was found by tracing candidate
selection; those tests do not exercise it. Repository reads, tests, and
documentation edits were performed outside the phase runner. No WorkReport
artifact or provider evidence was generated.

### Duplicate Candidate Identity Correction

The offline verifier now checks candidate IDs against the full bounded
enumeration before reporting a match or ambiguity. A repeated candidate ID
is unresolved even if only one row carries the marker, and even if the rows
are identical. Distinct unique IDs carrying the marker remain ambiguous;
unrelated unique rows do not hide a match. The offline regression reproduced
the false match before the correction. The SQLite lost-acknowledgement test
now exercises both row orders and checks that recovery posture and events
remain unchanged. Provider time mapping, transport completeness, and proof
of the originally accepted payload are still separate requirements.

### Conservative Provider Timestamp Mapping

The private verifier requires an explicit pair of inclusive signed
corrections from the reported provider timestamp to the trusted local
timeline. The bounds must cover the combined uncertainty from timestamp
encoding and clock differences at creation, not just at lookup. All possible
creation times must be at or after the recorded reservation, strictly before
the recorded deadline, and no later than the observation. Unknown or reversed
bounds stay unresolved, as does unrepresentable timestamp arithmetic. Zero
correction is used only by exact-time synthetic fixtures. Nothing in this
path estimates clock skew, trusts provider display precision, or attests a
live adapter's mapping. Before admitting live data, establish a defensible
source for those bounds; otherwise leave the outcome unresolved. Matching
creation and update timestamps still do not prove the original payload.

### Bounded Synthetic Page Chain

The private verifier now requires normalized page links before classifying
an observation. A scan starts at the initial request, follows each advertised
cursor exactly once, ends at a terminal page, and stays within eight pages
and 128 rows total. A broken link, missing terminal page, repeated cursor,
or exhausted budget leaves the result unresolved even if an earlier page
matches. Identity conflicts are checked across the whole chain.

GitHub's [pagination documentation](https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api)
describes navigation, not snapshot consistency. The synthetic cursor IDs
do not parse or authorize following external URLs. Live admission still
needs a trusted adapter that validates links and provider identity. Neither
the [comment endpoint](https://docs.github.com/en/rest/issues/comments#list-issue-comments)
nor the [HTTP Date contract](https://www.rfc-editor.org/rfc/rfc9110.html#section-6.6.1)
establishes a bound between the clock that recorded comment creation and the
local reservation clock. Do not derive that bound from a later response
header or an observed timestamp's display precision.

### Exact Marked Dispatch Body

Before creating a reservation, the private live-sandbox path now rejects
empty bodies, reserved marker injection, and bodies that exceed the verifier's
raw byte budget once encoded. After a fresh reservation, Core sends the
injected callback one exact raw body: original bytes followed by the canonical
reservation-derived marker suffix. The verifier shares that suffix contract;
neither path normalizes newlines or Markdown. The existing reservation and
marker commitments are unchanged. The SQLite lost-acknowledgement fixture
feeds the exact bytes received by the sender into the observer after reopening
the database. This binds the attempted bytes in the synthetic path, not what
a real external service originally accepted.

### Exact Synthetic Creation Response

The private dispatch no longer accepts a boolean acknowledgement. Before
consuming a fresh grant, reservation checks the adapter commitment against
the active registered target. Dispatch then reopens the committed witness
read-only and checks the exact reservation and invocation before handing
bytes to the injected sender. A synthetic response verifies only when it
matches the [creation response contract](https://docs.github.com/en/rest/issues/comments#create-an-issue-comment):
status `201`, a positive comment ID, exact raw body, and the expected target,
stable repository and author. Missing or substituted responses remain
recovery-only. The injected sender and its claimed adapter commitment are not
authenticated live evidence.

The synthetic sender now passes bounded JSON to the same verifier used
before proof persistence. The decoder requires one positive comment ID and
author ID, the exact raw body, and exact issue and comment URLs at the
expected `api.github.com` target. It rejects duplicate required fields,
malformed payloads, and responses larger than 512 KiB before decoding.
The repository ID is supplied by the adapter's separate identity resolution;
it is not inferred from the comment body or URL. A real adapter must still
establish that identity, enforce the byte limit while reading, and disable
redirects and write retries. The parser does not follow response URLs.

### Private HTTP Exchange

The private transport pins production requests to `https://api.github.com`.
It compares the reserved stable repository ID and canonical name with
[repository metadata](https://docs.github.com/en/rest/repos/repos#get-a-repository)
and the expected author ID with the
[authenticated user](https://docs.github.com/en/rest/users/users#get-the-authenticated-user)
before exposing a single-use creation request. Redirects, connection reuse,
and environment proxy discovery are disabled. Both identity and creation
responses are capped while reading. A dropped connection, redirect,
unexpected status, or oversized response is not a successful acknowledgement
and is never retried by this transport. Loopback tests use fake auth only.

This exchange is not wired to the kernel's dispatch path or any public
command. Identity preflight is not atomic with the POST and cannot protect
against a name moving between requests. Live admission still requires a
provider-side authorization boundary scoped to the disposable repository,
operator approval, and review of the exact transport-to-reservation binding.

An exact synthetic response now persists a completed SideEffect and a
distinct creation-response proof event in the same SQLite transaction.
Reopening the database verifies the proof against the original reservation
and completed effect without calling the sender. Legacy lookup proof IDs
and commitments remain readable. A later synthetic lookup may confirm the
same outcome but cannot replace it, create a second proof, or authorize a
resend. Missing responses and interrupted persistence still need recovery;
this does not establish acceptance when an HTTP response never arrived.

### Focused Maintainer Review Of The Private Exchange

Reviewed merged commit `18b35f5b`. Accept the isolated transport as a tested
building block; do not connect it to live dispatch yet. This is an owner review,
not independent security assurance. Three requirements block live composition:

1. **Prove the target is the approved pull request before POST.** GitHub's
   [issue-comment endpoint](https://docs.github.com/en/rest/issues/comments#create-an-issue-comment)
   accepts both issues and pull requests. Matching the repository and author
   does not prove that the number identifies a pull request. Require bounded
   [pull request metadata](https://docs.github.com/en/rest/pulls/pulls#get-a-pull-request)
   matching the approved target and stable repository identity. Test that an
   issue-only number, a missing PR, or mismatched metadata produces no POST.
2. **Bind the send to the durable reservation and current execution window.**
   The prepared client is single-use but accepts caller-supplied body text; it
   does not prove the adapter commitment or carry the dispatch capability.
   Compose it so only the freshly committed reservation supplies the exact
   adapter binding, target, and marked body. Do preflight before the final
   authority check, and check the trusted deadline before dispatch rather than
   treating a prior reservation as permission to send after a slow preflight
   or process pause. The local check is not atomic with remote acceptance;
   retain repository-scoped provider authorization and the bounded target.
3. **Keep uncertainty recoverable, never retryable as a write.** An invalid or
   missing acknowledgement, expiry after reservation, or interruption after
   POST must not release another send right. Test the composed path with
   delayed preflight, exact retry, and acceptance followed by response loss.
   Only the exact response or independently bound observation can establish
   an effect; never infer that no comment exists from a transport failure.

The private preflight now addresses item 1: it requires a bounded successful
pull-request response with the exact number and matching base repository ID and
canonical name before returning a prepared client. A missing pull request
(including an issue-only number), incomplete or mismatched metadata, and an
oversized response all stop before POST. Items 2 and 3 still block live
composition; none of these preflight reads is atomic with remote acceptance.

The injected SQLite dispatch path now commits the earlier of the grant and
window expiry to the reservation witness. Immediately before giving the marked
body to the sender, it checks a fresh trusted-time observation against the
committed admission, current time provenance, and the strict deadline. An
unusable observation or elapsed deadline leaves the durable attempt in
recovery-only posture. An exact retry cannot regain the send right. This is a
local check, not an atomic deadline at GitHub. The HTTP preflight and adapter
binding are not connected to a production sender, and no live proof is issued.

The test-only loopback composition checks the prepared target and provider
registration inside admission, before consuming the grant, and compares the
prepared binding again to the committed witness before send. It exercises the
actual HTTP exchange with a disposable SQLite store: a changed adapter binding
cannot POST, the matching request sends one reservation-marked body, and a
dropped acknowledgement followed by restart and exact retry sends nothing
again. The fixture reconciles the received body using a synthetic observation;
this is not evidence of live GitHub behavior or a production recovery route.

### Live Admission Review After Loopback Composition

**Verdict: accept the loopback evidence at `07c46c16`; do not admit a live
trial.** This is a maintainer review, not independent assurance. The fixture
demonstrates that binding mismatch does not consume the grant, that the
successful local exchange sends the reservation-marked bytes once, and that
response loss and restart do not mint another send right. The following gaps
must close before requesting live approval:

1. **Resolve the adapter and provider scope independently.** The prepared
   exchange currently copies the expected adapter commitment. The fixture
   proves comparison with the registry, not independent identification of the
   selected implementation or provider authorization. Derive a versioned,
   payload-free binding from the trusted adapter and its reviewed configuration;
   compare that binding with the registry and reservation. Verify provider-side
   access is restricted to the disposable repository. A caller-provided scope
   summary, a matching user ID, or a successful repository GET is not proof
   of that restriction.
2. **Define the last local authority check before POST.** The send path rereads
   the reservation witness and checks time but does not re-resolve grant,
   principal, or target revocation after reservation. A production caller must
   reject changes visible at a final consistent local read and preserve the
   consumed reservation for recovery. Test revocation between reservation and
   send and a prepared exchange that expires before dispatch. Do not hold a
   SQLite transaction across HTTP or claim atomicity with provider acceptance.
3. **Use a real read-only recovery source and distinct evidence provenance.**
   The current observation verifier receives injected pages, and the loopback
   recovery writer receives a synthetic observation of the captured body.
   Implement a bounded provider reader that proves the complete page chain
   and exact identity without inventing timestamps or turning an incomplete
   read into absence. Persist live creation or recovery evidence through a
   distinct verified path; do not route HTTP results into the synthetic
   proof writer. Verify response loss, restart, read-only recovery, and no
   resend as one scenario. Keep a separately approved exact target and an
   independent reviewer as trial prerequisites.

Start with the bounded read-only provider observer and its adverse-page tests.
It can be verified on loopback without enabling any real write. Do not promote
the test-only dispatch wrapper or broaden the roadmap to another mutation family.

### Bounded Read-Only HTTP Observation

The private observer verifies the repository, authenticated actor, and pull
request before listing comments against the stable repository ID and exact
number. It validates [GitHub pagination links](https://docs.github.com/en/rest/using-the-rest-api/using-pagination-in-the-rest-api)
and constructs each request itself. Only sequential same-origin links for
the exact named or stable-ID target are accepted. It bounds the scan to eight
pages of sixteen comments and 512 KiB per page, validates row identity and
ascending IDs, and rejects malformed, unauthorized, oversized, or incomplete
responses without inferring absence. Complete observations use the existing
current-comment verifier and require separately supplied trusted time bounds.
Page traversal is not a snapshot, a live acceptance proof, or permission
to retry. Loopback exercises the HTTP boundary; no production caller, writer,
or provider request is enabled.

### Final Local Revocation Check

After reservation, the injected dispatch path samples trusted time and reads
the historical admission and current grant use, principal registration, and
exact target and provider binding in one SQLite snapshot. A grant, principal,
or target revocation visible at that boundary prevents adapter entry and
leaves the consumed reservation intact for recovery. Tests commit each
revocation after reservation and verify that restarting cannot send, add
another admission event, or turn uncertainty into completion. The transaction
ends before the sender is called; a later local change cannot be made atomic
with provider acceptance. Live wiring and evidence provenance remain gated.

### Separate Provider Observation Provenance

The private reservation reader now compares the registered adapter binding
with a versioned identity derived by the fixed GitHub HTTP reader. It uses
the same durable action, reservation marker, repository and author IDs, and
creation interval as the offline verifier, without holding SQLite open across
HTTP. Only an exact match from the fixed production origin can create the
private, non-deserializable current-observation witness. The witness binds the
reservation, target context, comment ID and observation time without storing
the body or authentication material. Injected pages still return a posture;
loopback HTTP can also return a matching posture but cannot mint the witness.
This does not attest provider-side scope, prove creation, persist completion,
or authorize a send. A production caller and durable live evidence path
remain separate review requirements.

### Durable Current Observation

An explicit V13-to-V14 SQLite upgrade adds a separate observation table.
The private writer accepts only the fixed reader's verifier witness and
revalidates the exact durable context in its write transaction. One immutable
record is retained per reservation: exact replay returns it and any changed
record is rejected. Reads recheck the reservation and a domain-separated
payload commitment; storage remains trusted, not externally attested. The
record contains no raw comment or authentication material and cannot be
decoded back into a verifier witness. It records a historical current match,
not provider creation or ongoing presence. It does not complete the SideEffect,
append a completion event, or permit a resend. No live caller is enabled.

### Maintainer Admission Recheck At `d5bb32f8`

**Accept the merged local safeguards; do not admit a live trial.** The final
SQLite check rejects visible revocation before the injected sender. The
bounded reader, private witness, and opt-in V14 store preserve the distinction
between a current match and a completed external effect. Their tests establish
local behavior, not live transport behavior or independent assurance.

1. **The write adapter still has no independently derived identity.** The
   prepared creation path carries a copy of the expected binding, while the
   HTTP reader derives its own versioned commitment. The registry and witness
   currently carry one adapter commitment. Before composing production
   dispatch, bind the read and creation configurations explicitly and prove
   that a substituted implementation, target, or fixture origin cannot reach
   POST. The production path must consume an exact reservation, not promote
   the test-only callback that routes responses into synthetic proof.
2. **Observation time inputs still need a trusted source.** The private reader
   accepts supplied correction bounds; a caller's zero-uncertainty value is
   not evidence of provider clock behavior. Bind reviewed bounds and their
   provenance to the exact operator run. Missing or contradictory bounds must
   leave the result unresolved. Similarly, the local revocation read is not
   atomic with HTTP; carry the approved deadline to the transport handoff and
   do not claim provider-side deadline or cancellation enforcement.
3. **A real trial still needs a separately approved operating boundary.**
   Verify repository-limited provider access for the exact disposable target,
   not just account identity or a declared scope summary. Review the bounded
   operator entry point, the distinction between creation acknowledgement and
   historical observation, and the no-resend behavior after interruption.
   Require a distinct reviewer and explicit trial approval before any live
   provider request. A persisted current observation alone must never advance
   the run as if a creation acknowledgement had been verified.

Next, derive and compare the creation transport identity against the
registration and reservation, retaining the fixed reader's separate
provenance. Prove substitutions on loopback before adding an operator entry
point. Do not enable live dispatch as part of that change.

### Bind The Creation Adapter To The Reservation

The private creation transport derives a versioned adapter commitment from
the fixed GitHub origin and creation configuration, together with the fixed
reader's commitment. Preparation compares that identity against the reserved
binding before HTTP and rebuilds the prepared binding from verified target
and author identities. Existing reader-only reservations remain valid for
observation and its durable evidence, but do not authorize creation. The
test-only loopback transport derives a distinct commitment and cannot produce
a production provider witness.

This does not add an operator command, grant GitHub access, or enable live
dispatch. Trusted observation bounds, the final transport deadline, and
independent trial approval remain separate requirements.

### Maintainer Review Of Observation Time At `d11a1644`

The creation adapter binding is merged and locally accepted. Do not admit
a live trial on that evidence. The remaining time problem has two distinct
boundaries:

- **Local execution window.** `read_reserved_comment_context` reconstructs
  its start and deadline from the verified reservation; the reservation
  commits to the trusted local observation. The observation clock sampled
  after pagination establishes when the reader finished. Neither value
  calibrates the provider's creation clock.
- **Provider creation interval.** `observe_reserved_live_comment` accepts
  caller-supplied corrections and passes them to `observe_bound_comment`.
  `verify_current_comment_identity` checks interval arithmetic, not where
  those corrections came from. The V14 stored projection records reservation,
  context, comment identity, and observation time, but not a source or
  commitment for the corrections. A plausible interval can therefore pass
  the arithmetic without proving its provenance.

There is no reviewed evidence in this lane that bounds the creation clock
for the exact GitHub run. Do not substitute local UTC, displayed timestamp
precision, a lookup response header, or calibration measured only after the
fact. The next code change must remove caller-supplied bounds from the
production witness path and keep that path unresolved until a defensible
source exists. Synthetic loopback tests can still exercise interval math but
must not mint a production witness. Prove the unresolved path does not insert
an observation row, complete an effect, or authorize resend after reopen.

Any future positive time proof must cover timestamp encoding and clock
uncertainty at creation, bind its reviewed source and validity interval to the
exact reservation and adapter, and carry that commitment into the durable
observation and its replay checks. A missing, stale, mismatched, or
contradictory proof must remain unresolved. This does not prohibit separately
reviewing the final local deadline at transport handoff: that deadline limits
when the executor may start a request, not when GitHub will apply it. A lost
acknowledgement remains unresolved and must not lead to another POST.

### Enforce Missing Observation Time Provenance

The private live observation boundary now validates the reservation and
returns unresolved without starting HTTP. It accepts neither time corrections
nor a caller-provided transport. There is no production constructor for the
persistable current-match witness. Loopback verification still tests bounded
pagination and timestamp arithmetic but only returns a non-persistable
posture. The V14 format is unchanged; tests on both supported adapter
bindings verify that an unresolved attempt leaves no row or new events,
requires reconciliation after reopen, and cannot send again.

### Recheck The Deadline At HTTP Handoff

The prepared sender receives the final Core-validated local time and the
exclusive deadline from the committed reservation. It samples the same
local UTC source again after building the request and before handing it to
HTTP. A sample before the validated time or at or after the deadline rejects
the POST. Loopback tests cover the boundary and confirm the consumed
reservation remains recovery-only after reopening. No production dispatch
entry point is enabled. This is a local handoff check, not an atomic network
deadline, provider clock proof, or guarantee of remote cancellation.

### Repository-Scoped Access Review At `a96a241b`

**Do not admit a live trial.** The fixed transport's repository, PR, and
`GET /user` preflight checks establish target and user identity, not the
set of repositories reachable by the supplied access token. Use a dedicated
GitHub App installation on a disposable repository for the first trial.
Do not accept an arbitrary bearer, an installation-wide default, a human
account's access, or evidence assembled by a harness.

GitHub documents narrowing installation issuance by numeric
`repository_ids` and `permissions` and returning granted permissions and
expiry. Enterprise-level installations do not support the same narrowing.
For the proposed path, require one selected repository, exactly the
`pull_requests: write` and `metadata: read` permission set, no account
permissions, and a fresh expiration. Pull request write is sufficient for
issue-comment creation but is not comment-only permission. Workflow OS
must still enforce the exact PR and create action; the provider does not.
See [installation issuance](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app)
and [comment endpoint permissions](https://docs.github.com/en/rest/issues/comments?apiVersion=2022-11-28#create-an-issue-comment).

Before admitting an operator path:

1. A trusted issuer must bind the reviewed App, installation, numeric
   repository ID, and explicit permissions to the actual issuance
   exchange. Require affirmative issuance evidence, then enumerate
   [installation repositories](https://docs.github.com/en/rest/apps/installations?apiVersion=2022-11-28#list-repositories-accessible-to-the-app-installation)
   using that exact in-memory bearer. Require one unambiguous complete
   result with the expected ID and name; extra rows, advertised further
   pages, missing facts, and substitutions fail closed. This proves the
   installation repository scope, not inability to read public resources.
2. Resolve the App and installation independently through the
   [authenticated App API](https://docs.github.com/en/rest/apps/apps?apiVersion=2022-11-28#get-the-authenticated-app)
   and require a reviewed mapping to the numeric bot author used in
   comment evidence. Do not equate the App ID with the author ID or retain
   a user-authenticated fallback. The documented
   [authenticated user endpoint](https://docs.github.com/en/rest/users/users?apiVersion=2022-11-28#get-the-authenticated-user)
   does not list installation access tokens as supported. Confirm the
   author mapping and response contract before enabling that transport.
3. Keep the issuer's signing key outside Workflow OS and both harnesses.
   The verifier and prepared sender must use the same opaque in-memory
   bearer instance, with no raw-token entry point or silent rotation.
   Bind a payload-free scope receipt to the immutable run, provider
   identities, target and adapter; retain the earlier of provider expiry
   and local deadline. Never persist the bearer, signing material, raw
   issuance payload, or a reusable credential fingerprint. A replacement
   bearer must not inherit an existing send right.
4. First implement and test the verifier on fixtures without provisioning,
   dispatch, or a public command. Cover broad or omitted grants, wrong
   installation, author or repository, mismatched bearer continuity,
   expiry, incomplete enumeration, and redaction. Fixture verification
   must not admit a live reservation. A distinct live review is required
   for the issuer trust boundary, exact disposable target, real issuance
   and author evidence, and the creation and recovery paths.

### Synthetic Installation Scope Verification

The test-only verifier checks the reviewed App, installation, and bot IDs
against separately supplied fixture observations. It rejects incomplete
repository enumeration, any grant other than the exact repository and
permission set, and observations attached to a different in-memory bearer
even when the bytes match. Its non-serializable receipt is bound to the
run, immutable inputs, target, and fixture adapter, and expires at the
earlier of provider expiry and the local deadline. Diagnostics contain
neither the bearer nor raw provider inputs.

This verifies decision behavior against synthetic facts, not the facts'
provenance. The fixture module is excluded from production and cannot
admit live reservations. Issuer integration, authenticated enumeration,
bot-author mapping, and provider-backed creation proof remain gated.

### Bind Issuance To Repository Enumeration

The private fixed-origin exchange uses a signed App assertion supplied by
the future trusted issuer. It checks the authenticated App and selected,
unsuspended user or organization installation before requesting one
numeric repository and the exact permission set. It requires affirmative
scope and expiry in the issuance response, then verifies a complete
singleton repository list using the same bearer it just received. Missing,
broader, redirected, incomplete, mismatched, or expired responses fail
closed. The opaque in-memory result cannot be serialized or passed to the
comment sender. Loopback tests exercise the HTTP boundary with synthetic
assertions and bearer values; no GitHub App has been provisioned or used.

This does not implement the trusted issuer, verify the bot author, bind the
result to an immutable run, or connect it to live reservation and response
proof. Those remain admission gates.

### Corroborate The Bot And Bind The Scope To The Run

The installation exchange now checks the authenticated App's reviewed ID
and slug, then looks up the separately reviewed numeric author through
[GitHub's account-by-ID endpoint](https://docs.github.com/en/rest/users/users?apiVersion=2022-11-28#get-a-user-using-their-id)
using the same bearer that enumerated the repository. For this sandbox it
requires both a Bot account and the App's expected `[bot]` login. The login
convention is a corroboration check, not an independent source for the
numeric App-to-bot mapping. [GitHub documents bot attribution for installation tokens](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/differences-between-github-apps-and-oauth-apps#token-based-identification).
The future comment response must still name the exact reviewed author.

The private receipt commits to the reviewed run ID, immutable-run hash,
target, App, installation, author, repository, local deadline, and
separately versioned scope adapter. It contains no bearer, raw provider
payload, or reusable secret fingerprint. Reuse requires exact binding and
time within the verified interval; loopback evidence uses a distinct
adapter commitment. This does not establish that the caller obtained the
run inputs from durable Core state. A trusted issuer and Core-owned
admission must supply those inputs and enforce the remaining gates before
any live send. No production dispatch or persistent receipt is enabled.

### Bind The Verified Scope Inside Core Admission

The private SQLite reservation lane for the installation comment adapter
requires its verified scope receipt. It matches the run and immutable
bundle already verified against the durable window, the registered exact
target and provider identities, the adapter commitment, and the Core
grant/window deadline in the reservation transaction. Any mismatch or
expiry rolls back the grant use and reservation together. Production
admission rejects loopback provenance, and the unscoped reservation path
cannot admit either installation adapter identity.

The reservation witness commits to the payload-free scope receipt and
shortens its deadline to the earlier verified expiry. This does not
persist the bearer, full receipt, or raw provider payload. Existing
unscoped witness encodings are unchanged. Reopen and exact replay cannot
issue a new send right, and the synthetic proof writer cannot complete
an installation-scoped reservation. The trusted issuer, provider-backed
completion path, and operator entry point are not connected.

### Exact Installation Creation Acknowledgement

The private transport verifies a bounded `201` response from the same
installation bearer against the exact marked body, PR, provider repository,
and bot author. It binds the resulting opaque proof to the reservation and
scope commitments. A missing or mismatched response yields no proof; lookup
does not substitute for the original response.

Core reconstructs that context from the durable reservation and requested
action before accepting the proof. It persists completion in one transaction
with a distinct proof event identity and commitment domain. Exact replay
returns the same event; conflicting outcomes and cross-reservation proof
are rejected. Loopback uses a separate proof identity, and the existing
synthetic writer and inspection do not promote it to provider evidence.
The transport and Core completion writer are not connected to an operator
or live dispatch route. Connecting them still requires a one-shot reserved
send capability, final authority and PR preflight, and trial admission.

### Compose The One-Shot Installation Dispatch

The private Core path consumes a fresh scoped reservation before any
comment preflight. An exact replay never reaches the provider. The same
installation bearer verifies the pull request number and base repository;
an ordinary issue, mismatched response, or unavailable preflight cannot
reach POST. Core then rechecks the committed reservation, grant,
principal, target, and trusted time in one final read. Only that path
mints the non-cloneable send permit, and the transport consumes it and
checks the deadline again before handing the request to HTTP.

The private sender persists only the exact acknowledgement proof. A
failed preflight, observed revocation, elapsed deadline, or lost response
leaves the committed attempt recovery-only; reopening cannot mint
another permit. Loopback and disposable SQLite exercise this composition
without a real provider or live operator route. Revocation and time
checks are local and not atomic with remote acceptance. The reviewed
issuer, operator admission, and independent trial remain outstanding.

### Operator Admission Review At `da26a691`

**Accept the loopback composition; do not admit an operator or live
trial.** The merged path proves local one-shot behavior and exact response
persistence under the tested conditions. It has no public caller, trusted
issuer, or independent assurance. Three gaps remain:

1. **Recheck current execution authority before POST.**
   `checked_comment_send` verifies the historical admission projection and
   current trusted time, grant, principal, and registered target.
   `validate_existing_projection` verifies historical events and snapshot
   consistency; it does not require that the current window and attempt
   still match the admitted revisions and execution states. The attempted
   effect commitment is verified when writing completion, after POST.
   Require the exact current executing window, started attempt, expected
   post-reservation cursor and revisions, and unchanged attempted effect
   in the final read transaction. Deny a legitimate closure or supersession
   if exposed by the supported lifecycle; separately inject state or effect
   drift in a disposable test. Prove no POST and no resend after reopen.
   These are missing preconditions, not evidence that a public caller
   can currently exploit the private route.
2. **Make historical disposition inspectable before acquiring provider
   authority.** The private dispatch currently returns no event for both
   replay and unresolved sends. The synthetic inspector intentionally
   rejects an installation completion, and provider time remains unproven.
   Add a read-only, credential-free scoped inspector for exact run,
   operation, and effect that distinguishes verified creation from an
   unresolved reservation, and rejects corruption, synthetic proof, and
   mismatched identities. Reopening and inspection must issue no provider
   request or new permit, even after local grant revocation or expiry. The
   future operator must check durable disposition before requesting an
   App assertion or minting a bearer; no operator retry may substitute a
   new identity for an unresolved send.
3. **Bind the operator and issuer to one admitted trial.** Accept only
   reviewed App, installation, bot, repository, and PR identities bound
   to the exact immutable run. Use a separately reviewed issuer with
   signing material outside the harness and Kernel, and keep assertions
   and installation bearers out of CLI arguments, workflow YAML, durable
   state, and diagnostics. Require exact prior evidence, an independent
   reviewer, and separately scoped approval for the live run. Confirm
   actual issuance, repository scope, and provider attribution before
   treating any fixture result as representative. A lost acknowledgement
   stays unresolved unless an independently defensible recovery source
   is admitted; neither a timestamp guess nor a fresh POST is recovery.

Next, harden the final local execution-state check and reproduce drift
between preflight and send. Then add credential-free inspection before
composing an operator entry point. Keep both slices local and preserve the
one-shot boundary. None of this permits another provider mutation family.

### Recheck Current Execution State Before POST

The final read transaction now requires the admitted window and attempt
to remain executing and started, at the exact committed revisions and
cursor, with unchanged authority, governance, immutable bundle, and
attempted effect. A newer run event also invalidates the send cursor.
The historical reservation remains consumed; it does not become a new
send right if current execution state changes. Disposable post-preflight
drift tests exercise the denial and no-resend boundary without requiring
a live operator or changing the persisted history contract. This is a
local precondition, not atomic with provider acceptance.

### Inspect Scoped Installation Disposition Offline

Core can read the exact run, reservation operation, and SideEffect in one
read-only SQLite transaction. It verifies the durable admission, projected
history, installation scope commitment, and matching attempted effect or
installation-creation proof. It returns only verified creation or reconciliation
required. Missing or inconsistent records and synthetic or fixture proof fail
closed; reconciliation required does not mean the provider rejected the POST.

Historical inspection does not depend on a currently usable grant, request
provider authority, write state, or yield a send permit. The contract tests seed
disposable production-shaped records without transport and separately reject
actual fixture records. These tests are not evidence of a live GitHub creation.
The trusted issuer, operator route, and independently reviewed live trial remain
separate admission steps.

### External Signer Admission Review At `85e2533f`

**Accept offline inspection; do not admit a signer, operator, or live trial.**
The inspector verifies an existing reservation. Missing history is an error,
not proof that a fresh exchange is safe. The current installation dispatcher
requires an already verified scope before reserving a send. Its serialized
reservation and final send check can prevent a duplicate POST, but they cannot
prevent duplicate App-assertion requests or installation exchanges that
precede the reservation. Do not move the existing send permit before scope
verification or catch an inspection error and call the signer.

The first executable step is one **Core-owned pre-issuance claim**, private to
the existing live comment lane. In one immediate transaction, derive the
canonical operation from the admitted attempt and immutable action; validate
the exact current principal, authority, approval evidence, window, cursor,
grant, target, attempted SideEffect and reviewed App/installation/bot/repo/PR
binding. Check the reservation, event, grant-use and claim records for that
attempt, not just the requested operation row. A mismatched key, missing
counterpart or contradictory record fails closed. Only an exact fresh attempt
may commit a new claim. Bind it to the existing grant and an exclusive deadline;
it is an ordering fence, not a parallel grant or permission to POST. Return one
process-local exchange right only after commit. Do not hold a database
transaction open across signer or network calls.

On replay, an existing reservation takes precedence: verify and return its
historical disposition without signer or GitHub calls. A claim without a
reservation after process loss is an explicit issuance-uncertain wait. A
replacement must not reacquire by changing IDs, and a timeout is not proof
that nothing was issued. Until an independently reviewed reconciliation path
is admitted, keep the wait inspectable and block automatic reissuance. Recheck
the same claim and current authority before using an assertion or attaching a
verified scope to the existing atomic send reservation; final pre-POST checks
remain mandatory. No claim, assertion or scope receipt by itself enables a send.

Use a separately administered signer with a protected channel and a caller
identity the harness cannot impersonate. The signer verifies the exact admitted
claim and signs only for the configured App; no raw signing endpoint, shared
harness identity, or caller-selected executable. The short-lived App assertion
is more powerful than the eventual installation bearer: it is not scoped by
the local claim at GitHub. Keep the signing key outside the kernel and both
harnesses, and deliver the assertion only to the fixed-origin exchange in the
trusted process. Exclude assertions, bearers and raw responses from durable
records, arguments, environment, and diagnostics. A deployment that cannot
isolate the exchange process from the harness must not run the trial.

Test the pre-issuance claim with a counted injected exchange boundary before
adding a signer channel: fresh exact admission permits one exchange across
competing callers; wrong binding, stale approval, expired or revoked grant,
or corrupt or partial records permit zero. Fault before commit, after commit
before return, and after assertion issuance before reservation. Exact replay
must distinguish absence, unresolved claim, unresolved reservation and
verified creation without issuing a second exchange right. Exercise a later
revocation and a mismatched scope at reservation time. This maintainer review
does not replace independent review of the signer deployment, provider facts,
or live trial.

### Fence The First Installation Exchange

The private SQLite lane now requires explicit V15 activation before claiming
an exchange. Core derives the operation from the exact attempt and immutable
invocation, and the reviewed App and installation must match the target
revision already bound into the scoped policy decision. The claim and its
grant binding commit together without consuming the grant or creating a send
reservation. Fresh authority is rechecked before invoking the exchange, and
the process-local result must carry that same claim into the send reservation.
The transaction does not extend across the exchange or make local revocation
atomic with a remote request.

After restart, a durable claim without a send reservation means issuance is
uncertain, even when the claim outlives the grant. An existing reservation is
classified by the offline inspector. A missing counterpart, changed request,
or inconsistent evidence is not permission to start over. No public route,
signer channel, real assertion, or live provider call is enabled by this slice.

### Authenticate The Local Signer Channel

The next private slice accepts a connected Unix stream from the trusted
launcher on macOS or Linux. The client checks the configured exchange UID
against its effective UID and the configured signer UID against the OS
peer credentials before sending any bytes. Root and identities shared with
either harness are rejected. This does not authenticate a process that shares
the approved UID; the deployment must isolate and administer those accounts.

One bounded request carries the operation, claim and scope commitments, and
deadline. The single response must echo both commitments and supply a fresh,
short-lived App assertion within the claim deadline. The response timestamps
bound local use; they are not independent proof of the signed JWT lifetime.
The kernel rechecks the
claim and current authority before the socket exchange and after the reply,
before the fixed-origin installation exchange. A lost, malformed, denied or
late response leaves the original claim uncertain; the client does not retry
or fall back. It does not log or persist the assertion.

Socket-pair fixtures exercise the protocol and verify that an unexpected OS
peer receives no data. They do not prove a deployed signer or cross-account
isolation. A separately reviewed signer must authenticate the exchange peer,
independently validate the exact claim, and keep the key outside Workflow OS
and both harnesses. No service, account, public route or live trial is admitted
by this client implementation.

### Consume Signer Admission Before A Reply

The private receiver checks its own and the exchange peer's configured UIDs
before reading a frame. It accepts one bounded request and passes only the
operation, claim and scope commitments, and deadline to the admission check.
The fixture composes that check with trusted Core inputs, not values or
principal secrets supplied on the socket. Core revalidates current authority
and commits a payload-free admission in explicitly enabled SQLite V16 before
the callback receives its one-shot permit.

Concurrent or restarted receivers cannot acquire a second permit. Failure
after admission commit leaves the claim uncertain even if no assertion was
returned. A matching socket response cannot enter the provider exchange unless
Core also reads the exact durable admission and verifies that the assertion's
reported issuance follows it. No assertion is stored in the admission.

Fixtures exercise the reciprocal protocol and its durable gate without a key
or provider access. They do not prove deployed account isolation, a custody
boundary for the signer key, or a live provider result. A deployment still
requires a protected way for the isolated signer to obtain the exact Core
decision without sharing harness authority or giving the signer general access
to kernel state.

### Isolate The Signer Decision Channel

The private signer receiver requests admission over a second Unix connection.
Both ends authenticate the expected local UID independently of the assertion
exchange. The signer sends the exact operation, claim and scope digests, and
deadline with a fresh challenge. Core alone accesses the admission store and
replies only after the exact one-shot admission commits. The signer verifies the
echoed challenge and request, the admission timestamp, and the deadline before
invoking its signing callback. The signer receives neither the store nor the
principal inputs used to decide admission.

Denial, mismatch, expiry, or lost reply cannot produce an assertion. A lost
reply after commit does not reopen the consumed admission. Tests use disposable
local socket pairs and a synthetic callback; they do not establish production
process separation, key custody, or provider access.

### Focused Signer Deployment Review At `ac8accf8`

**Accept the private protocol; deny live deployment.** This is an owner
review, not independent assurance. The source separates three boundaries:

- [Peer authentication](../../crates/workflow-core/src/provider_comment_transport/installation_signer_channel.rs)
  checks effective local UID and the OS-reported peer UID on the assertion
  socket and on both ends of the
  [decision socket](../../crates/workflow-core/src/provider_comment_transport/installation_signer_channel/decision.rs).
  It rejects root and identities shared with either harness as service peers.
  It does not distinguish two processes with the same allowed UID, authenticate
  a binary, or attest file, socket, or process permissions.
- [Core admission](../../crates/workflow-core/src/sqlite_state/dispatch_reservation_store.rs)
  revalidates the exact claim under an immediate SQLite transaction and
  commits one compare-and-set admission before the challenge-bound reply.
  The signer cannot infer permission from an open socket or a lost reply.
- The exchange rechecks exact current authority before requesting the
  assertion and after it returns, then uses the existing installation-scope
  and final send gates. Neither local clock checks nor a committed admission
  make revocation atomic with signing or provider acceptance. Process loss
  after commit is issuance-uncertain, not evidence that no assertion exists.

The next executable proof is one **disposable, network-free deployment
rehearsal** of the actual private protocol with distinct non-root service
UIDs and a separate untrusted UID. Use a synthetic signing callback and a
counted exchange substitute; no provider app, key material, live calls, or
operator command. Run it first in an isolated Linux CI environment. That
proves only that environment; repeat on the intended macOS host using its
native peer-credential API before any macOS live trial. In particular, a
root-created socket pair inherited across a UID switch is not proof of who
connected: establish listeners and connections under the expected service
identities and exercise the production authentication constructors.

The deployment candidate must satisfy the following before live admission
is reconsidered:

| Boundary | Required observation |
| --- | --- |
| Process identity | Trusted launch config pins reviewed executables, service identities and socket roles. A process running as the harness, a wrong service role, and an unexpected/root peer cannot reach admission or signing. No harness-writable path, argument, environment override, or inherited descriptor can substitute a service or its connection. |
| State and custody | The signer cannot read or modify Core's state or principal inputs. Exchange and harness processes cannot read a signer-owned synthetic custody marker. The harness cannot replace or connect to the private endpoints. Check effective groups, directory/socket ownership and permissions, and descriptor inheritance; peer UID checks alone are insufficient. |
| Exact fresh exchange | The authenticated services produce one durable admission, one synthetic signature callback, and at most one counted exchange for the exact claim. Competing connections and process restart with that claim never produce a second admission or exchange. No assertion, raw response, or custody contents appear in process arguments, environment, logs, or durable evidence. |
| Interruption and revocation | Interrupt before commit, after commit before the decision reply, and after the callback before assertion delivery. Check durable claim/admission counts, distinguish pre- and post-commit records, and verify no fallback, blind retry, or second exchange. Reject expired, revoked, or changed scope at the existing Core boundaries and record uncertainty rather than declaring no external effect. |

Only the trusted exchange may use the resulting assertion, and only at the
fixed provider origin in a separately admitted live deployment. Real custody,
network restrictions, provider scope, exact target and window, and independent
review are still required. Do not use the rehearsal to authorize provider
mutation, broaden the action family, or claim live exactly-once behavior.

### Linux Signer Isolation Rehearsal

The Rust CI job runs the private rehearsal on disposable GitHub-hosted Linux.
The launcher uses unused numeric UIDs without creating accounts, stages the
test binary read-only, and drops credentials, supplementary groups, inherited
capabilities and host networking before executing the Core, signer, and
untrusted probe. The service UIDs share only a fixture socket group; Core's
SQLite directory and the signer's synthetic custody directory are private.
Each service binds its own filesystem Unix listener after dropping privileges.
The untrusted probe checks that it cannot open private files or connect to or
remove the socket paths. Both receivers reject a wrong-role peer through the
production authentication constructors.

The suite runs a success, abrupt Core exits immediately before and after
admission commit, and a signer exit after the synthetic callback but before
assertion delivery. All interruption modes require their exact exit status.
For Core exits, a fresh process reopens the original SQLite file, verifies the
claim and admission commitments and the absence of a send reservation, and
confirms that historical inspection cannot report success. The replacement
has no transport and does not retry the claim. The other scenarios also check
exchange calls and exact replay after reopening SQLite in the same process.
The rehearsal uses no live key or provider request and cannot admit a live
trial or substitute for native macOS verification or independent review.

### Hosted macOS Signer Rehearsal

A separate hosted macOS job runs the same synthetic protocol and interruption
matrix through Darwin peer credentials. The launcher uses the system
`chroot` identity options with the existing root directory to set numeric
UID and group without creating accounts. It stages the same tracked project
and binary, strips the inherited environment, and applies a test-only
`sandbox-exec` profile to deny IP networking while allowing Unix sockets
under the disposable case directory. Each worker checks its identities and
groups and requires IPv4 and IPv6 loopback bind and connect probes to fail.

The profile is a disposable CI control, not a supported production launcher,
a full sandbox claim, or proof on the intended deployment host. CI must pass
both platform rehearsals on the exact reviewed head. No local account change,
real signing material, provider traffic, or independent assurance is included.

### Inspect Interrupted Issuance Without Provider Authority

The private read-only installation inspector distinguishes an exact durable
issuance claim without a send reservation from a reserved send. It returns
`IssuanceUncertain` only after checking the run and effect, the linked
window, attempt and grant, the claim and optional signer-admission digests,
and the absence of contradictory dispatch records or events in the same
SQLite snapshot. Missing, mismatched, or corrupt history fails closed. The
reserved-send and verified-creation results retain their existing checks.

Both fresh Core crash observers require this disposition, whether admission
rolled back or survived. It is historical only: it does not inspect the
provider, depend on a currently usable grant, issue another permit, or
establish that no assertion or provider effect occurred. No public operator
route or retry path is added.

### Compose The Private One-Shot Installation Path

The private Core coordinator binds the complete action to the request,
reviewed target and immutable run before claiming issuance. Its atomic claim
returns an existing reservation or issuance uncertainty without opening the
signer. A fresh path requires the signer-admission schema, commits the claim,
and rechecks current authority before opening one authenticated signer
connection. Only the exact resulting installation scope reaches the existing
final dispatch path. The returned outcome comes from durable inspection,
not a callback return value or a new attempt.

An unavailable signer or a missing exchange response leaves issuance
uncertain. A reserved send without verified creation remains reconciliation
required. Errors fail closed; none invokes a fallback or resets a claim.
Focused fixtures exercise action drift, pre-admission schema rejection,
unavailable signer, one synthetic reservation, and historical replay without
signer access. The coordinator has no public caller or deployed signer.

The hosted Linux and macOS crash rehearsals enter through this same
coordinator before opening the isolated signer connection. The exchange
substitute counts the attempt but returns no send scope. If the original
Core process survives, exact replay must return issuance uncertainty without
opening a second connection; after abrupt Core exits, a fresh process checks
the durable result without reissuing. These tests do not send to a provider.

### Post-Acceptance Recovery Review

Maintainer verdict at `b2cf18dc` (PR #863): accept hosted signer isolation,
but keep live sandbox admission denied. Linux and macOS each passed the
success, before-commit, after-commit, and after-callback coordinator cases.
The injected exchange counts an attempt without returning a send scope. Those
tests do not establish what happens if the provider accepts the comment but
Core loses the creation acknowledgement.

The existing installation `Lost` fixture does reach the send path and asserts
that the SideEffect stays attempted on replay. It does not run through the
coordinator or independently inspect a committed provider-side effect. Reuse
that fixture where practical instead of introducing another transport.

The installation path commits the reservation before sending. An exact `201`
response can produce a typed creation witness, which the outcome transaction
rebinds to the durable action and installation scope. If the response never
reaches the verifier, exact replay can inspect the reservation but cannot
reopen the signer or send again. The disposition is `ReconciliationRequired`,
not verified failure or permission to retry the write.

Independent evidence must answer two questions: is a single matching comment
currently present, and was it created by the approved attempt within its
execution window? The [GitHub issue-comment API](https://docs.github.com/en/rest/issues/comments?apiVersion=2022-11-28)
exposes comment identity, body, and timestamps. The documented fields do not
establish a bound from the provider's creation clock to Core's trusted
timeline. Matching content and timestamps alone cannot justify completion;
a later response's `Date` does not establish the creation-time bound. Do not
turn the existing page verifier or synthetic outcome writer into an
installation creation witness.

Next executable gate: use the private installation coordinator and a fixture
provider with a separate effect ledger. Have the one-shot POST commit exactly
one marked comment, drop the response before Core can verify it, and reopen
Core. Assert that the effect exists and exact replay calls neither signer nor
POST. Feed the bounded observer the fixture record without and then with
independently controlled clock bounds to distinguish unresolved timing from
an exact fixture observation. Exercise identity or body drift, incomplete
enumeration, and duplicate markers. No observation may use the installation
creation writer or mint send authority. The fixture clock proves nothing about
GitHub's clock.

Until trusted evidence establishes provenance and time, retain the original
operation and reservation for reconciliation. Do not manually complete the
SideEffect, start a replacement run for the same intent, or infer success from
presence. Recovering a durably captured exact response would cover loss between
transport and Core, but not loss before any trusted component received the
response. The live milestone must distinguish those cases. This review is
maintainer-conducted, not independent live assurance.

The coordinator rehearsal now commits one marked comment to a separate
SQLite fixture ledger after the final send check and returns no creation
witness. After reopening both stores, exact replay does not invoke the
signer or send callback. The ledger supplies one effect for the observation
checks: absent clock bounds, changed content or author, and incomplete
enumeration remain unresolved; duplicate markers are ambiguous. Exact
fixture observation with controlled clock bounds still leaves the SideEffect
attempted and the coordinator in `ReconciliationRequired`. The separate
installation loopback fixture covers loss at the HTTP boundary. Neither test
supplies live provider time or changes production dispatch and recovery.

### Independent Creation Evidence Decision

Maintainer review at `b5634012` (PR #864): keep live admission denied. A
bounded lookup verifies current presence, not which request caused creation
or when it happened. A trusted sender could durably capture the exact `201`
and make it replayable, but that cannot recover a response that never arrived.
For the latter case, take an authenticated creation notification into offline
validation as a candidate independent witness. Do not enable a receiver or
replace the current exact-response proof.

GitHub documents an [`issue_comment` creation payload](https://docs.github.com/en/webhooks/webhook-events-and-payloads#issue_comment)
and [HMAC verification over the delivered body](https://docs.github.com/en/webhooks/using-webhooks/validating-webhook-deliveries).
The signature does not prove when the event arrived, authenticate arbitrary
headers, or provide third-party nonrepudiation. The subscription also needs
Issues read access for a GitHub App; do not add it to the one-shot writer or
assume the current installation grant covers it. A live observer registration
and its key custody, repository scope, and trusted receiving host would need
independent review and explicit admission.

A candidate witness must establish both ends of a conservative interval
on Core's trusted timeline, without treating a provider timestamp as a local
clock:

1. **Lower bound:** reserve the exact operation and commit to a fresh,
   unpredictable correlation value bound to the reservation, attempt,
   installation scope, target, and marked request. Keep the value private to
   the trusted send path until the one-shot final send check releases it for
   the exact POST. Prove that release occurred after reservation and in the
   approved window. The current deterministic marker is not this witness;
   historical reservations must not acquire the new proof by migration.
2. **Upper bound:** a separately controlled receiver authenticates the
   bounded original body, then attests to the trusted local receipt interval
   and the digest of the authenticated event. Require the whole inferred
   interval `[release.earliest, receipt.latest]` to fit inside the reservation
   window and require `release.latest <= receipt.earliest`. Require signed body
   fields for creation, exact installation,
   repository and PR identity, exact App author, nonzero comment identity,
   and the full committed marked body. Reject schema ambiguity, an unknown
   receiver or clock epoch, or any mismatch. Receipt after expiry is not an
   in-window witness, even if the provider reports an earlier creation time.
3. **Replay:** bind proof to the operation and comment identity, not an
   unsigned delivery header. Identical deliveries add no authority and no
   second outcome; contradictory identities stay unresolved. Do not infer
   enumeration completeness from one notification. The milestone still
   requires an independently observed count at its declared boundary. Do not
   persist full payloads, verification material, or the unexposed value in
   public evidence.

The next executable gate is an offline, test-only evidence composition:
drive the existing lost-ack fixture with a separately authenticated creation
record and controlled receipt interval; require exact scope, body and
correlation before classifying it as an in-window candidate. Test tampering,
replay, conflicting identity, wrong target, missing or late receipt, and a
pre-release or out-of-window interval. The verifier must not call the signer,
authorize another send, or enter the existing creation writer. This gate
must demonstrate the causal proof before any durable outcome or hosted
receiver implementation is approved.

[Failed GitHub deliveries are not automatically redelivered](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries).
Missing, late, or untrusted evidence leaves the original operation in
`ReconciliationRequired`. A recovered notification is never permission to
retry the comment, and the system must not manufacture success to complete
the pilot. No GitHub subscription, access change, or live provider action
was performed for this review.

The offline coordinator fixture now takes this path through a synthetic
creation record derived from the independent effect ledger. The approved
fixture body includes a fresh correlation, the final send check supplies the
release sample, and a simulated receiver supplies the receipt sample and
body digest. The test uses HMAC over the exact record bytes; a valid signature
cannot substitute a different receipt body. It covers duplicate and conflicting
identities, scope and content drift, tampering, missing receipt, wrong epoch,
pre-release receipt, and the exclusive deadline. Its exact candidate still
leaves the reopened Core operation in `ReconciliationRequired` with no second
signer or send call. This is not a GitHub webhook parser, independently
attested receiver, or production mechanism for minting and protecting a
correlation value. Those boundaries remain unimplemented and unadmitted.

### Private Installation Send Preparation

An explicit private SQLite V17 upgrade admits a create-only preparation row
for a new installation reservation. Its witness commits to the preparation
protocol at reservation time; an older reservation gains no correlation or
send right when its store upgrades. The final send check and preparation
insert share one transaction. Only the caller holding the fresh process-local
dispatch capability can receive the marked body after commit. Core stores the
marker and body commitments, exact reservation, action and installation scope,
and the trusted clock observation and deadline, not the raw marker or body.
The transport still checks the deadline before starting the POST.

After interruption, the preparation is evidence of a committed pre-send check,
not of transport entry or provider acceptance. Tests cover rollback before
commit, loss of acknowledgement after commit, private payload readback, and
exact replay without opening the signer or send path. A direct creation
witness must match the committed marked body for V17; old direct witnesses
still use their original deterministic marker. No notification, read-only
observer endpoint, or provider-derived outcome was admitted by this slice.

### Private Creation Notification Verification

The private verifier now reads the exact V17 preparation and historical
reservation in a read-only transaction. It checks bounded GitHub-shaped
payload bytes using the provider HMAC, and independently verifies an Ed25519
receiver receipt over the payload digest, receiver installation, repository,
and trusted receipt interval. The interval must use the preparation's clock
source, provenance, and epoch and end before the deadline and no later than
Core's current sample. The verifier ignores provider creation timestamps.

The webhook installation identifies the **receiving** App installation, not
the authorizing writer. A reviewed receiver is bound separately to the stored
writer scope. The payload must identify the exact repository, PR and comment
author, and the full marked body must match both stored commitments. A
candidate contains no payload or verification material. Exact replay yields
the same candidate but does not write evidence, complete an effect, or make
a new send possible. One candidate is not an exhaustive provider count.

The offline rehearsal signs provider-shaped fixtures from the independent
effect ledger, verifies the result against the reopened store, and exercises
signature, target, receipt, clock and body substitution. The reviewed
receiver input is internal; no receiver is provisioned, and no live provider
traffic, registration, permission change, or outcome persistence is enabled.

### Independent Bounded Comment Inventory

Core can compare a verified creation candidate with a separate GET-only
inventory of the exact PR. The reviewed read identity is distinct from the
writer and bound to the durable repository and writer scope. The fixed reader
checks repository ID, authenticated read identity, and PR identity before
following its existing bounded pagination rules. Core reloads the historical
preparation after the read; no SQLite transaction spans transport I/O.

An exact match requires the candidate comment ID, writer, marked body, and
marker commitment. A second row carrying the same marker is ambiguous even
when its body or author differs. An edited or substituted candidate, wrong
reader, or truncated traversal remains unresolved. Absence in a complete
traversal is only current absence. The fixture rehearses all of these cases
with the reopened V17 store and a local GET-only server.

An exact current match establishes one matching row in the bounded traversal,
not a provider snapshot or the number of historical creations. The reader
does not infer time of creation from inventory timestamps, persist outcomes,
or issue a send right. No reader was provisioned or called against GitHub.

### Private Installation Observation Journal

An explicit V18 upgrade adds a bounded, create-only journal under the exact
V17 preparation. It records the verified notification and receiver-receipt
commitments, independent reader identity, candidate comment ID, normalized
page traversal commitment, finding, and Core clock observation. Raw comments,
provider response bodies, receipt bytes, and verification material are not
stored. A partial or unauthorized traversal supplies no journal receipt.

Core reloads the preparation and validates the entire existing journal in
one write transaction after transport has finished. Repeating identical
evidence returns the same receipt and preserves its first observation time.
Distinct findings, including a later duplicate marker, are retained together.
The per-operation limit rejects new evidence rather than evicting earlier
rows. Readback fails closed on damaged or transplanted rows. A receipt is not
an outcome and does not change the SideEffect, workflow event history, or
send authority. No live observer or credentials were provisioned.

### Private Recovery After A Lost Acknowledgement

Core can now reconcile the attempted installation comment using a verified
creation candidate and a fresh traversal by the independently reviewed
GET-only reader. The traversal and local decision must finish within a
30-second monotonic interval. The write transaction reloads the exact
preparation and journal, and accepts only an exact current match with no
stored contrary finding or different candidate. Incomplete traversals and
full journals cannot complete an effect. A complete contrary finding remains
recorded even when recovery cannot proceed.

The recovery-specific journal record binds the fresh read interval, even
when an older traversal returned identical rows. That record, the completed
SideEffect, and the distinct observation proof are committed together.
Readback revalidates the record, interval, and outcome binding. Exact replay
after reopening uses this durable proof,
without reader traffic, signer access, or another POST. A direct creation
response remains a separate proof source. This covers one reconciliation
boundary, not a global historical count or a provider snapshot; it does not
admit a live operator, new provider mutation, public CLI, or harness tool.

### Ordered Private Recovery Entry

The private Core recovery entry first resolves the exact reserved action
and its durable disposition without loading notification or reader inputs.
An already verified creation or reconciled observation returns directly.
An older reservation without a preparation or an enabled journal remains
unresolved. Pending recovery requests a notification through the trusted
host, verifies it against the stored preparation, and only then opens the
reviewed read-only inventory. Missing or invalid evidence cannot complete
the effect, and neither input loader can acquire a write permit through
this entry. The entry does not provision or authorize a live host.

### Process Replacement Recovery Rehearsal

The offline fixture runs the producer and replacement in separate Core
processes. The producer exits after the fixture provider commits exactly one
marked comment, before Core receives a creation acknowledgement. The
replacement reopens the original reservation, verifies a synthetic signed
notification and performs the independent loopback inventory through the
ordered entry. A third process verifies that the original history is intact,
one distinct recovery event was appended, and replay requires neither
evidence input. The independent fixture ledger still contains one unchanged
comment. This test does not establish isolation between operating-system
principals, custody of live credentials, or native harness behavior.

### Live Observer Admission Review

Maintainer review of `5b448985` (PR #872): accept the private process
replacement rehearsal; **keep live admission denied**. The reviewed Linux
run exercised the crash-after-acceptance test, and both signer-isolation jobs
passed. These are separate results: the signer rehearsal does not isolate a
live receiver or reader, and the recovery test uses synthetic custody and a
loopback inventory, not a native harness or a provider account.

**Blocker: the original operation does not pin its observers.** The V17
preparation commits to the exact reservation, invocation, writer scope,
marked body, clock, and deadline. The later notification verifier trusts the
receiver installation, HMAC material, and attestation public key supplied
by trusted composition at recovery time. It checks them against the receipt
and payload, but no earlier durable admission identifies that receiver or
key generation. The GET-only inventory similarly authenticates the reader
identity supplied to its constructor and rejects the writer's identity; it
does not establish that this reader was approved for the operation or that
its credential is provider-restricted to read access on that repository.
The journal records which evidence was used, but a receipt created after
the attempt cannot establish which identities were authorized before it.
These private callers assume trusted composition. This is a blocker to
exposing the path, not evidence that a public caller can reach it today.

Next executable gate: bind a reviewed observer profile to the exact live
admission before dispatch. Make the immutable binding cover the repository
and writer scope, receiver installation and attestation public key, a
versioned protected resolver reference for webhook verification, and the
reviewed read principal and access posture. Persist commitments or safe
identifiers, not verification secrets. Check the binding before accepting
a notification or opening the reader, carry it into the journal and
completion proof, and verify terminal history without reopening custody.
Prior preparations must not gain eligibility through backfill. Rotation
must not silently reinterpret an older operation; an unavailable or
retired observer leaves an unresolved effect rather than permitting a new
POST. Exercise substitution of an otherwise valid signed receipt under a
different key, a different authenticated non-writer reader, old
preparation replay, and proof replay after provider access is removed.

A live trial still needs separate approval for one disposable target,
evidence of scoped access and custody on the intended host, and a distinct
reviewer. The native Claude Desktop recovery inspection and public live
operator path remain unverified. This is a maintainer review, not
independent assurance.

### Private Observer Profile Binding

A reviewed observer profile now changes the installation target revision
and issuance scope. The exact reservation commits to the receiver
installation and attestation public key, webhook verifier generation, read
principal, and read-access review commitment. The profile is bound before
dispatch, alongside the exact repository and writer scope. Neither webhook
verification secrets nor the reader bearer enter durable state.

Recovery rejects a changed receiver or key generation before opening the
reader. It rejects a changed read principal or access review before making
a GET, then still authenticates the reader at the provider boundary.
Candidates and journal records carry the pinned profile commitment, and
the existing observation proof revalidates it during input-free replay.
A pending legacy reservation without a profile cannot gain completion
eligibility by upgrading the store. Existing historical proofs remain
inspectable under their original contract.

The private fixtures substitute a correctly signed notification under a
different key, change the verifier generation and reader review, and
attempt to change the reviewed target profile before signer access. This
binds the reviewed identities; it does not establish real resolver custody
or prove that a live reader's access is limited to the reviewed repository.
Provider setup, intended-host verification, native recovery inspection,
independent review, and separate live approval remain outstanding.

### Webhook Verifier Material Binding

The receiver profile also binds the actual webhook verification material
before dispatch. The protected enrollment side derives a domain-separated
HMAC verification tag over the exact receiving installation, attestation
public key, and verifier generation. Core stores the tag, not the HMAC key,
and checks the tag against the key supplied by the resolver before accepting
the provider notification. A replacement cannot relabel a different key
as the same generation, even if its alternate notification HMAC is valid.

Pending profiles created without a material tag cannot open the receiver
or complete through this path. Their historical encoding and already
recorded terminal proofs remain unchanged. The tag is an offline verifier:
enrollment must use independently generated high-entropy webhook material,
not a password or a reused key. This does not verify the resolver's
operating-system custody or a live reader's repository permissions.

### Private Scoped Reader Exchange

The private reader path now requires a typed result from a fixed-origin
installation exchange rather than accepting an arbitrary bearer plus a
review label. The reviewed access commitment covers the exact App,
installation, reader bot, repository, PR, and local deadline. Before issuing
access, the exchange verifies the authenticated App and the selected,
unsuspended installation with the exact read permissions. It requests only
the reviewed repository and checks the issued scope, expiry, exact
installation repository listing, and bot identity. GitHub documents the
[scoping inputs and issuance response](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app)
and [read permission for issue-comment inventory](https://docs.github.com/en/rest/issues/comments?apiVersion=2022-11-28#list-issue-comments).

The credential stays inside the private typed result. Its inventory path
checks the pinned access commitment and exact PR before sending requests,
and checks the effective deadline before each GET and after traversal.
The loopback fixture rejects changed review, write or extra permissions,
repository expansion, expired issuance, and bot substitution. This proves
the local contract, not a live issuance, signer custody, intended-host
configuration, or permission state. No live path or public tool was enabled.

### Scoped Reader Composition Across Replacement

The private production recovery entry consumes an owned, verified
installation scope rather than a caller-assembled inventory. Core passes the
reviewed observer profile to the host exchange only after verifying the
notification, and derives the inventory's writer-scope binding from the
durable preparation. The raw-bearer entry remains test-only for adversarial
fixtures.

The process replacement rehearsal now runs the scoped issuance exchange
before inventory: the replacement uses a distinct fixture reader App and
installation, and the loopback server checks the exact repository and
read-only issuance request before serving bounded GETs for the pinned PR.
The final observer still proves one recovery event, unchanged provider
effect count, and replay without reopening notification or reader inputs.
This does not deploy a signer or receiver, establish intended-host custody,
verify live provider permissions, or authorize a live trial.

### Writer Signer Assertion Binding

The private writer exchange now consumes an assertion only for the same
admitted operation, claim commitment, reviewed writer scope, and request
deadline. The signer client rejects non-writer operations before opening the
protocol, and the fixed-origin exchange independently derives the writer
scope before it can extract the assertion. Offline socket tests substitute
each binding, including an observer operation, and reject every substitution.

The unused reader entry that accepted a writer assertion is removed. The
synthetic reader exchange and replacement recovery rehearsal still exercise
the reviewed reader scope. Live reader issuance requires its own admitted
assertion source and host custody proof; the writer channel cannot supply it.

### Exact Recovery Reader Authorization

Before opening the reader exchange, Core rechecks the unresolved operation,
durable send preparation, pinned observer profile, and verified notification
candidate in a read transaction. Its private authorization binds the exact
operation, invocation, preparation, reviewed reader scope, and notification
commitments. A changed App review or repository is rejected before issuance;
the returned scope is checked before inventory and cannot be substituted from
a different recovery binding. Terminal replay still opens neither input.

The authorization is short-lived and process-local. It is not a durable
signing admission, deployed service credential, or proof of OS custody.
The offline replacement-process rehearsal exercises this boundary before the
existing bounded issuance and inventory fixture. No live access is enabled.

### Separate Reader Signer Protocol

The private reader signing channel binds the exact pending recovery, reader
access review, purpose, and short request deadline. The signer accepts one
bounded frame from the pinned Core UID, under its own UID distinct from the
writer signer and harnesses. The assertion response must echo the exact
request and pass freshness checks; only a reader assertion can enter the
scoped reader exchange. The writer signing protocol remains unchanged.

The offline replacement process now obtains the synthetic assertion over
this protocol before the loopback issuance and inventory exchange. Negative
socket tests reject role aliases, unexpected peers, writer requests, changed
reviews or recovery commitments, and stale responses. The socket-pair
fixture does not establish distinct deployed UIDs or custody. A hosted
reader isolation rehearsal and intended-host review remain required; no
live credential, public route, or provider operation is admitted here.

### Hosted Reader Custody Rehearsal

The Linux and macOS signer launcher also runs a network-isolated reader case.
It stages a separate reader UID and private custody directory, and binds the
reader socket after dropping privileges. The writer shares the socket group
but its connection is refused by the authenticated reader receiver; the
harness cannot connect or replace the socket. Neither can read or write the
reader custody marker, and the reader cannot access writer custody or Core
authority files. Core must authenticate the reader peer, receive no assertion
for a mismatched review, and consume one assertion for the exact request.
The synthetic signing callback creates an exclusive marker, so an unexpected
callback or duplicate callback fails the rehearsal.

This proof is limited to disposable hosted identities and synthetic inputs.
It does not establish intended-host provisioning, live key custody, or actual
provider access, and does not authorize a live trial.

### Private Notification Receipt Producer

The private receiver binds the reviewed attestation public key and webhook
material before intake. It bounds the original body, brackets the read with
trusted time observations in the same domain, authenticates the raw bytes,
and verifies the receiving installation, repository, and PR before signing
the receipt. Late, reversed, or incompatible time observations and changes
to the key, webhook material, target, or body fail closed.

The replacement recovery fixture consumes a receipt produced by this path,
not a hand-assembled success receipt. Core independently revalidates the
signature, pinned profile, writer, marked body, and durable execution
window.

The private Linux and macOS intake consumes an already connected Unix stream.
It accepts one length-prefixed body of at most 256 KiB and requires end of
stream immediately after the frame. Header, body, and end of stream share a
five-second monotonic deadline; progress cannot extend it. Short, oversized,
trailing, stalled, and expired input produces no receipt. The monotonic
budget bounds the local socket read only; the receipt still requires its
separate trusted-time observations around that read. The isolated rehearsal
uses the same intake with synthetic frames. There is still no listener,
reviewed ingress peer or resolver, HTTP request timeout policy, deployment,
or live custody.

### Protected Receiver Descriptor Intake

The private Linux and macOS receiver can load separate webhook and signing
material from pre-opened descriptors supplied by a trusted host. It requires
the exact non-root service UID, POSIX mode `0400`, regular files,
one link each, stable metadata across the bounded reads, and separate file
identities and material. Before constructing an attester it checks the
webhook verification tag and attestation public key against the reviewed
profile. No pathname or material is emitted into runtime evidence.

Replacement recovery exercises this intake with disposable files. The
checks do not prove how a host opened or provisioned the files, which ACLs
apply, what descriptors were inherited, or how credentials are rotated.
This is not a deployment or intended-host custody review.

### Private Receiver Receipt Handoff

The private Unix handoff transports one size- and time-bounded receipt
packet from a pinned non-root receiver UID to a distinct Core UID. Both
ends authenticate the socket peer and reject configured writer, reader, or
harness aliases. The packet contains original body bytes, signature headers,
and the signed receipt, not custody material. Malformed or additional frames
and a body inconsistent with its receipt are rejected before Core's separate
verification of the HMAC, signature, and durable operation.

The offline replacement recovery fixture now exercises the framed packet
over a disposable socket pair. That fixture does not prove cross-UID
receiver deployment or intended-host custody. The handoff has no public
listener, route, or authority to issue a new provider operation.

### Hosted Receiver Custody And Handoff Rehearsal

The isolated Linux and macOS launcher stages a distinct notification receiver
UID. That receiver cannot open Core authority, writer custody, or reader
custody. It loads synthetic material through the descriptor checks, refuses
the writer's connection, and sends one attested notification to authenticated
Core. The harness cannot connect or replace the socket. Core, the writer, and
the harness cannot open the receiver's material files. Core independently
verifies the receipt against a prepared fixture and rejects a changed writer.

This evidence covers a synthetic prepared fixture and clock, not a deployed
receiver, actual key provisioning, webhook delivery, or an intended-host
review. The launcher never needs provider network access or live material.

### Hosted And Headless Evidence Review

Maintainer verdict at `25a55ca4`: accept the synthetic receiver boundary;
at that revision, native recovery was unverified and live admission was denied.
[PR #885](https://github.com/rcs2153/workflow-os/pull/885) preserves the
reviewed tree. The [exact-head CI run](https://github.com/rcs2153/workflow-os/actions/runs/42550430994)
passed all ten jobs, including all four notification workers on each of the
Linux and macOS runners. Those workers independently verified the synthetic
receipt, rejected it for a changed writer, and exercised socket and custody
denial. They did not receive a live webhook or provision a deployment host.

The governed local review `run-1794191681180292000-2` ran
`npm run test:synthetic-recovery-bridge` against the rebuilt kernel at that
merged revision. All eight tests passed. The real CLI reconstructed both
unresolved and completed lookup states and the creation-response proof
without changing snapshot hashes. The exporter used disposable state and
cleaned it afterward. Claude Desktop could not be inspected because the Mac
was locked. No native tool invocation or configuration change occurred in
that review.

### Native Desktop Recovery Inspection

At `ba684b9a2ce81bbbd48ac30d6aaa4cdc5008c68b`, with one-time operator
consent, Claude Desktop 4.23118.0 launched the staged local bridge. In a
fresh incognito chat with unrelated connectors disabled, the operator
observed three tool responses directly in the Desktop tool cards:

| Read | Execution posture | Completion proof |
| --- | --- | --- |
| Unresolved | `reconciliation_required` | None |
| Completed | `completion_verified` | `lookup` |
| Completed replay | `completion_verified` | `lookup` |

All three returned `status=inspected`, `evidence_source=synthetic_sandbox`,
`historical_admission_verified=true`, `dispatch_authorized=false`, and
`provider_called=false`. SHA-256 matched before and after for the manifest,
kernel executable, bridge script, and both case snapshots. The temporary
connector was removed, existing settings were preserved, and the disposable
files were deleted. No raw tool transcript was retained as an artifact.

The `dg/review` run `run-1794204067960497000-2` closed with 39 events,
one proof-backed grant
(`approval/run-1794204067960497000-2/review-scope-approved`), no retries,
and no escalations. The Desktop configuration, tool calls, hash verification,
and cleanup were operator actions outside kernel execution. This closes the
synthetic native lookup-inspection gate only. The native trial did not test
creation-response recovery, use live credentials, or provide independent
assurance. **Live admission remains denied.**

### Exact Operator Composition Review

Maintainer verdict at `9cb5fa55`: **live admission remains denied**.
The [private coordinator](../../crates/workflow-core/src/sqlite_state/dispatch_reservation_store.rs)
checks the action and immutable run, commits a single issuance claim, and
opens the signer only for a fresh claim. Its dispatch recheck binds the
current actor, attempt, window, grant, target and trusted clock. Exact replay
returns the stored posture rather than opening the signer again.

The [private recovery entry](../../crates/workflow-core/src/sqlite_state/dispatch_reservation_store/observation_journal.rs)
loads and validates the historical operation first. It requests a
notification against the pinned observer profile, then gives a separate
reader a candidate-bound authorization. It checks that authorization on
return and bounds the age of the observation. Recovery has no POST path.
Terminal replay needs neither observer. The [receiver descriptor checks](../../crates/workflow-core/src/provider_comment_transport/installation_notification/custody.rs)
verify the non-root UID, mode, file identity, and enrolled material; they
do not prove who opened the descriptors, their inheritance, or host ACLs.

**Gap:** the scoped coordinator and recovery entry have only test callers.
The adapter and immutable run commitments do not identify the launched
executables and configuration of Core, signer, writer, reader, and receiver
as a reviewed composition. The host callbacks for signer and observer access
are a trust boundary, not an operator route. The existing split-role and
process-replacement rehearsals do not establish that both paths use the
same protected launch binding or that a replacement cannot substitute it.

Next executable gate: compose the existing private entry points in one
offline operator rehearsal with disposable state, a fixed synthetic target,
and no provider access. Bind the reviewed launch identity and configuration,
role and socket identities, exact action and target, actor, trusted clock
and execution window to admission. Recheck the launch binding before
opening custody or making a transport call. Reopen the original operation
in a fresh process and exercise both completed replay and acknowledgement
loss without opening the writer again. Inject changed executable/config,
wrong roles or inherited descriptors, changed target/actor, and stale
window/clock. Assert zero signer or transport calls for rejected dispatch
and no completion proof on unresolved recovery. A missing or retired
recovery role must not make a new POST eligible. Do not expose a public
route or add a mutation family in this phase.

Before any live trial, verify these same bindings on the intended host:
protected executable and configuration provenance, service identities and
ACLs, descriptor lifecycle, bounded webhook ingress, clock and restart
behavior, and actual writer, reader and receiver installation scope. Obtain
separate approval for the exact disposable repository and PR, scoped
authentication and execution window, and name a distinct reviewer. None of
these deployment facts is supplied by the native or hosted fixtures.

Governed review `run-1794206244093912000-2` received a proof-backed grant
(`approval/run-1794206244093912000-2/review-scope-approved`). All eight
focused `live_installation` Core tests passed with local socket access,
including process replacement; the first sandboxed attempt denied loopback
in three fixtures. Source inspection, commands, and documentation were
operator work. No live credentials, provider calls, or deployment were
used, and this is not independent assurance.

### Private Offline Operator Rehearsal

The implementation in governed run `run-1794207410323028000-2` adds a
fixture-only operator trial to the existing hosted launcher. The root-owned
launch record pins the executable, launcher, sandbox profile, role IDs and
reader deadline. Core commits the launch and exact action to the original
execution window; its replacement verifies that binding before loading
recovery evidence. The launcher also injects an unexpected descriptor and
requires denial before the signer socket can be opened.

The operator trial uses a distinct writer signer and commits one synthetic
effect before losing the acknowledgement. After the writer and original
Core exit, the replacement uses authenticated Unix peers for the independent
receiver and read signer. The receiver attests the original synthetic
notification; the reader's bounded inventory is tied to the candidate-bound
recovery request. Core reuses the notification verifier, inventory
classification, and durable reconciliation journal. The final assertion
requires one unchanged provider-fixture effect, one appended completion,
and terminal replay without contacting either observer.

The Unix inventory source is test-only; the existing loopback tests cover
the actual HTTP adapter. The rehearsal is not a public operator route,
actual installation scope, intended-host evidence, or independent assurance.

The corrected [PR #889](https://github.com/rcs2153/workflow-os/pull/889)
head `d96e3c121169a78a65e6c3e3df432aae51be595c` passed all ten
[exact-head CI checks](https://github.com/rcs2153/workflow-os/actions/runs/42581525100).
The separate-identity steps passed on
[Linux](https://github.com/rcs2153/workflow-os/actions/runs/42581525100/job/129041127180)
and [macOS](https://github.com/rcs2153/workflow-os/actions/runs/42581525100/job/129041127251).
The squash merge `bdc141359373f0eec5fd4aa66400f82901900b71` and
local `main` matched that reviewed tree. Accept this as offline synthetic
evidence only. **Live admission remains denied.**

### Intended-Host Preflight

The next review needs a designated host and operator, an exact reviewed
build and launch configuration, a maintainer-owned disposable repository
and PR, and a named reviewer distinct from the operator and implementer.
The hosted runners and local Desktop fixture are not an intended host.
Do not ask for secret material in the preflight record.

| Evidence | Acceptance |
| --- | --- |
| Launch | Record executable and configuration digests, host platform, service UIDs and groups, and socket paths and owners. Demonstrate a changed binary/configuration and wrong or root peers fail before custody access. |
| Custody | Record effective ACLs, protected descriptor provenance and lifecycle, and denial of unexpected inheritance. Verify signer, reader, receiver and harness cannot read one another's custody or Core authority. Do not read or persist secret contents. |
| Ingress and time | Establish bounded webhook intake and verifier generation, clock provenance, monotonic restart behavior and revocation. Use synthetic events to prove missing, stale or ambiguous evidence remains unresolved. |
| Provider access | Review exact repository/PR and distinct writer, reader and receiver installation permission evidence. Do not infer actual scope from fixtures or a local configuration claim. Any live scope verification that needs provider access requires its own explicit authority. |
| No dispatch | The preflight must not mint a live grant, exchange a writer assertion, submit a POST, or record fixture evidence as a live outcome. Record which checks were not run and why. |

After those facts are reviewed, seek a separate trial decision bound to the
exact target, actor, build, action and execution window, with explicit
interruption points and no resend on uncertainty. The maintainer review
`run-1794221406179844000-2` is not that approval and is not independent
assurance.

The [offline ARM64 fixture build](../../.github/workflows/preflight-arm64-bundle.yml)
prepares inputs without giving the intended VM a compiler, repository
checkout, or network access. The read-only build pins the source commit and
records its tree, runner target and build identity with checksums for the
test worker, reviewed hosted launcher, and tracked synthetic project.
The short-lived CI artifact is not a release or a deployment. Verify its
source, tree and digests outside the VM before a separate governed offline
transfer. The fixture launcher keeps its original hosted-runner guard.
The explicit `--intended-host COMMIT SHA256SUMS_DIGEST` entry instead
requires the designated Linux ARM64 VM, an unprivileged operator, a
root-owned host designation, and an enabled firewall whose full ruleset
matches the reviewed digest. It verifies the protected bundle before
privileged staging, then reuses the same separate-UID and no-network
worker path and rechecks the firewall. The designation file
`/etc/workflow-os-preflight-host` must contain the version marker
`workflow-os/intended-preflight-host/v1`, the guest hostname
`lima-wos-pf`, and the reviewed stateless ruleset SHA-256, one per line.
Create it only in the designated guest during the governed host phase.
Building or transferring the bundle does not prove intended-host
isolation; run the probes under separate governance and keep live
admission denied until the remaining requirements are verified.

### Intended-Host Synthetic Result

The designated offline Ubuntu ARM64 VM ran the fixture from merged
`95204e9e28e0199c10f968f0af6ce039ad64142d`, tree
`5c0fba6986d0d00c8c3356e9c32fa848f15e03cd`. The
[exact-source ARM64 build](https://github.com/rcs2153/workflow-os/actions/runs/42727609883)
produced artifact `13722523495`; its ZIP SHA-256
`64e3994a8c32af0ad32db0ebfd24411b968bfdf7286b1899406aba8707e4bd75`
matched GitHub's digest. The launcher matched the tracked source; the
guest rechecked the verified archive and file hashes after transfer.

Missing designation and a mismatched checksum manifest both exited 2
before worker staging. The protected launcher then exited 0. Under
separate guest UIDs and network namespaces, a replacement Core process
recovered one accepted synthetic effect after acknowledgement loss,
appended one completion, and replayed it without reopening either
observer or resending. Wrong-peer, harness custody, inherited-descriptor,
and signer interruption cases passed in the same launch.

The outbound firewall ruleset digest was unchanged. No fixture workers,
scratch directories or one-time designation remained after cleanup;
the read-only staged bundle still verified. Governed run
`run-1794270127547129000-2` closed with 39 events, one proof-backed
approval, zero retries and zero escalations. Guest staging, commands
and evidence inspection were operator actions outside the kernel.

The designated human reviewer, separate from the implementation and VM
operator, reviewed the evidence and answered: "Accept the synthetic result
only." This accepts the bounded claim that the designated VM recovered one
synthetic effect without a resend, not live GitHub access. The decision was
received in the maintainer conversation after the rehearsal; it is a human review
record, not an independently signed attestation or a new kernel capability.
The documentation review is governed by `run-1794348486888103000-2`, with
proof-backed approval `approval/run-1794348486888103000-2/review-scope-approved`.
That delegated documentation gate does not substitute for the human decision.
The private sandbox draft target exists but was not used by
the fixture. No GitHub App installation, actual custody or provider
scope check, public ingress, live clock check, provider request, or
live grant occurred. This result satisfies the bounded intended-host
synthetic check only. Review actual deployment and provider scope
under separate authority before requesting any live trial.

### Post-Rehearsal Production Readiness Review

The follow-up code-path review at `3c16b797` identifies a prerequisite to
actual deployment, not a reason to repeat the synthetic proof. The
`installation_signer_channel::rehearsal` module is `cfg(test)`; its
`launch_commitment` function checks the protected test worker, launch record,
launcher and platform isolation. The operator composition in
`sqlite_state/operational_opening_store.rs` is inside its `cfg(test)` module.
The scoped dispatch coordinator has no production caller outside its own
internal composition. The accepted bundle therefore executes a test worker,
not a production service. Installing App material cannot close this code gap.

Next bounded implementation: extract the existing protected-launch verifier
into production-compiled, Unix-only code and expose one explicit local
**no-dispatch preflight** command. Keep the rehearsal on that shared verifier
so its isolation evidence continues to test the deployed boundary rather than
a parallel implementation. Do not expose dispatch or a general service runner
as part of this increment.

Required acceptance:

- Read only an explicitly selected, bounded protected launch configuration;
  reject unknown fields, malformed identities, unprotected ancestors,
  symlinks, unexpected links, non-regular inputs and unsafe modes. Do not
  follow references outside the reviewed launch roots.
- Verify the exact executable/configuration digests and configured role
  identities before accessing custody or invoking any callback. Preserve
  the descriptor and platform checks already exercised by the rehearsal.
  Fail closed on unsupported platforms or unavailable isolation evidence.
- Return a bounded payload-free result identifying verified launch facts and
  explicitly missing deployment, custody, ingress/time and provider scope
  facts. A successful launch check is not live admission or proof that an
  undeployed service exists.
- Have no provider transport, signing, access-material load, live grant,
  dispatch, installation, firewall mutation or state-repair path. In
  particular, do not call the installation exchange: it can acquire access
  material and is not a harmless local inspection.
- Exercise success and executable/configuration drift, wrong UID, root peer,
  inherited descriptor, invalid ownership/mode, symlink and oversized-input
  rejection through the public command. Prove zero custody and network
  activity on both success and denial, and retain native isolated rehearsal
  coverage of the shared verifier.

After focused maintainer/security review and exact-head CI, run the
non-dispatch command on the designated host under a separate governed scope.
Actual signer/reader/receiver provisioning and provider permission inspection
remain subsequent explicit phases; neither this review nor the earlier human
synthetic acceptance authorizes them. Do not mint a live grant until actual
deployment evidence, provider scope, reviewer acceptance and the exact trial
decision satisfy the existing admission table.

Governed review `run-1794349470752294000-2` received proof-backed approval
`approval/run-1794349470752294000-2/review-scope-approved`. This is a
maintainer code-path review, not independent security assurance. Source
inspection and documentation edits are executor work outside the kernel;
no provider access, provisioning or dispatch was performed.

### Protected-Launch Preflight Candidate

The local production entry is `workflow-os launch-preflight --manifest
<absolute-path> --sha256 <reviewed-manifest-sha256>`. It accepts exactly those
options and emits bounded JSON on success. It does not initialize a project
or runtime store. Linux is the supported production verification platform;
all others fail closed. The macOS rehearsal continues to exercise the shared
protected-file, identity and descriptor checks with its existing sandbox probes.

The bounded JSON manifest uses version `workflow-os/protected-launch/v1`,
the lowercase SHA-256 of the sibling `workflow-os` executable, one selected
role (`core`, `signer`, `reader`, `receiver`, `harness`), and an `identities`
object containing numeric `uid` and `gid` for all five roles. Role UIDs must
be distinct and neither UID nor GID may be root or the invalid sentinel.
Unknown and duplicate fields fail closed. The installed executable must be
root-owned `0555`, the manifest root-owned `0444`, with a single link each.
Production requires root-owned ancestors without group/other write or special
mode bits, never the sticky temporary-directory exception used by fixtures.
The file opened for hashing must match the running Linux executable inode.

The launch check requires no inherited descriptors beyond standard streams,
matching real/effective/saved/filesystem IDs, no supplementary groups,
no-new-privileges, empty capability sets and loopback-only interfaces from
Linux procfs. It trusts the OS and the root-controlled launch environment;
this is not evidence of who deployed the executable, the trustworthiness of
the caller's standard streams, or the identity of other running services.
Only the current role is observed; other role entries are configuration.
Success explicitly leaves deployment, custody, ingress, trusted time and
provider scope unverified. It supplies no grant or action authority.

The hosted Linux CI rehearsal runs the real CLI under separate identity and
network isolation and checks syscall traces for no network or custody access.
Its denial matrix covers manifest and executable drift, executable
substitution, wrong identity, root, inherited descriptors, unprotected mode
and ownership, links, writable ancestor, unknown fields, duplicate roles and
oversized manifest. No provider exchange or state backend is reachable from
this command. Native CI and focused maintainer review remain delivery gates;
the designated VM is not used for this implementation phase.

Governed implementation `run-1794359754262798000-2` has proof-backed approval
`approval/run-1794359754262798000-2/implementation-approved`. Builds, file
edits and test execution are executor work outside kernel preview handlers.
Local macOS validation passed the strict CLI/no-state denial and clean versus
inherited descriptor regressions, Core/CLI all-target Clippy with warnings
denied, formatting, docs, shell syntax and whitespace checks. The privileged
Linux rehearsal guard denied local invocation with exit 2, as intended.
Linux compile, native success and syscall evidence remain CI requirements;
they were not run on this Mac or on the designated VM.

Focused maintainer review accepts the candidate for CI delivery, not live
admission. The production command bypasses project/state invocation, rejects
unknown options before inspection, and reads only the selected manifest,
its fixed sibling executable and local process metadata. Metadata and digest
checks use the same opened regular file. The root-managed environment is
trusted; the result is neither independent assurance nor a deployment receipt.
The temporary-directory exception is reachable only from the test rehearsal.
Successful and denied Linux process traces, plus the existing Linux and macOS
role rehearsals, must pass on the exact PR head before merge. The approved
review `run-1794360772798636000-2` preserves the separate intended-host gate.

The initial exact-head Linux CI run `42940073951` passed Rust Clippy and
ordinary tests, but the signer notification receiver/Core missed their
socket deadlines. The public preflight step was skipped; macOS isolation and
the other eight jobs passed. The extracted verifier had replaced the original
accelerated streaming digest with slower debug-mode hashing. The correction
restores the original `ring` SHA-256 implementation on the same opened,
bounded descriptor, without changing any deadline or isolation check. A
digest equivalence regression checks exact content hashing. The corrected
head still needs both native Linux rehearsals to pass; the initial result is
not evidence of public preflight success. Blocker phase
`run-1794361853841034000-2` received a proof-backed scoped approval for this
correction only.
Local digest equivalence, shared descriptor regression, warnings-denied
Core/CLI Clippy, formatting, docs and whitespace checks passed after the
correction. Native positive and syscall evidence remain pending.

Exact-head run `42942476785` passed the shared Linux signer rehearsal after
restoring the accelerated digest. The public rehearsal then exited 1 before
reporting its first case; the original shell assertions did not identify the
failure. The diagnostics correction records the case, exit and bounded error
or unexpected syscall category, rejects an empty trace, and captures enough
pathname bytes to detect the synthetic custody path. It runs the public
rehearsal earlier without removing any merge check. This does not claim that
the public verifier has passed. Governed blocker `run-1794363116148792000-2`
approved this diagnostics-only change.

Run `42944688840` reached the positive case and passed syscall inspection,
but the verifier denied unprotected fixture metadata. The follow-up stages
under a unique directory directly beneath the disposable runner root, checks
the root and fixture owner/modes and exact file link counts before launch, and
logs the previous `/opt` metadata for diagnosis. The production verifier,
denial matrix and deadlines are unchanged. Governed blocker
`run-1794363566953618000-2` authorizes only this fixture correction; the
positive Linux result is still pending exact-head CI.

### Offline ARM64 Production CLI Evidence

[PR #897](https://github.com/rcs2153/workflow-os/pull/897) merged at
`a769339a` after all ten exact-head checks passed. The final Linux log showed
`/opt` mode `777`, root-owned protected fixture directories, single-link
manifest/executable files, and passing public success, denial and syscall
checks. The shared Linux and macOS isolation rehearsals passed on the same
tree. No intended-host execution or deployment followed from that merge.

The separate [ARM64 CLI build](../../.github/workflows/protected-launch-arm64-bundle.yml)
checks out the event's exact commit without retained checkout credentials,
builds the production CLI with a pinned toolchain and locked dependencies,
checks the ELF machine, and runs the public rehearsal on native ARM64 before
upload. The packaged executable must retain the digest recorded before the
rehearsal. The archive has only `workflow-os`, `build.json` and `SHA256SUMS`;
its external checksum travels alongside it. Build evidence binds commit,
tree, target, run/attempt, toolchain, lockfile digest and executable digest.
This is distinct from the test-worker fixture artifact, not a release or an
independently signed attestation.

Verify the exact merged build, GitHub artifact digest, archive inventory and
both checksum layers offline before any separately governed VM transfer.
The launch manifest and service identity are intended-host inputs and are not
included in the artifact. This work does not provision roles, open custody,
contact a provider, mint a grant, dispatch, or change live admission.
Implementation run `run-1794364595902626000-2` proof-approved this build scope;
native ARM64 CI and artifact verification remain delivery requirements.

### Intended-Host Production Launch Result

[PR #898](https://github.com/rcs2153/workflow-os/pull/898) merged at
`bc96b962012e2a7b5e223b1d04ef000aa012cd1e`, tree
`3987ba1e17fdb463d11be1f754e6471f90b96e04`. The
[exact-main native run](https://github.com/rcs2153/workflow-os/actions/runs/42949475400)
passed build, launch and syscall rehearsal. Artifact `13823659837` had ZIP
SHA-256 `c2a80c7125db00eb1022ec03c09d4883a6833a6aafa5d3063f102d54ff881809`.
Offline review `run-1794365908771346000-2` verified the Actions digest, exact
archive inventory, both checksum layers, build identity, lockfile and ELF
architecture. It did not execute or transfer the binary.

The separate governed VM phase used existing local management SSH to transfer
only the verified executable to `lima-wos-pf`. Its executable SHA-256,
`77e557d550f31ac72210727d97a10da0fcdae89a850c8dde1617b97b737244dd`,
matched on the Mac, guest upload and protected staging path. The temporary
root-owned manifest SHA-256 was
`baf9141e1896c0f55be8308e71f52d289a3aa47377786e3cbca1b4b7f9f64bac`.
The single-link manifest and executable were root-owned modes `0444` and
`0555`, with protected ancestors.

Core UID `61021`, GID `61020`, returned `verified_no_dispatch` with exit 0
under isolated launch. Manifest digest drift, a same-byte different executable
inode, the wrong UID, a root caller and an inherited descriptor each returned
the expected diagnostic and exit 3. The syscall filter observed no network
calls, child creation or custody opens in the traced launches. No Workflow OS
runtime state was created. Both staging directories and an empty upload
directory from an initial wrapper attempt were removed; no Workflow OS
process remained. The active stateless firewall digest was unchanged:
`baa6ee62d4224545ab4247b9bdb42cc49bfa021d2d6942f2d28c1f0358b3d78a`.

Governed run `run-1794366158978371000-2` closed with 39 events, one
proof-backed approval
`approval/run-1794366158978371000-2/composition-approved`, zero retries and
zero escalations. Transfer, guest staging, probes and cleanup were operator
work outside the kernel. The retained operator probe log has SHA-256
`1e78d116470f86954b744d044d85961f605126c363c53641dfd037e6025e866a`;
it is not a WorkReport or independent attestation.

This establishes the bounded production launch check only. Other role
identities were configuration, not deployed processes. Deployment, custody,
ingress, trusted time and provider scope remain unverified. No provisioning,
provider request, grant or dispatch occurred. Live admission remains denied.

### Shared-Role Production Launch Preflight

The v1 manifest selects one role in its bytes. The shared
`workflow-os/protected-launch/v2` manifest omits `role` and fixes the same
executable digest and five distinct UID/GID role mappings in a single reviewed
file. The existing `launch-preflight` command resolves the role from the
verified process credentials; no argument or environment value selects it.
A UID without its reviewed GID, a duplicated role UID, an explicit v2 role,
an unknown version or a changed digest fails closed. V1 retains its required
role and cannot select a different role even if the other identity is listed.

The native rehearsal runs the exact production binary independently under
Core, signer, reader, receiver and harness identities. It checks the same
manifest and executable digests in all five results, both allow and deny
syscall traces, and absence of runtime state. Each result describes only its
current process: it does not establish simultaneous deployment, peer/socket
identity, ACLs, custody, ingress, trusted time or provider scope. The process
still cannot contact a provider, open custody, issue grants or dispatch.

Implementation run `run-1794368560016222000-2` received proof-backed approval
`approval/run-1794368560016222000-2/implementation-approved`. Edits and tests
are executor work outside the kernel preview handlers. Local formatting,
warnings-denied Core/CLI Clippy, the CLI option/no-state regression, shell
syntax, docs and whitespace checks passed. The macOS-to-musl cross-check
stopped before checking the Linux code because the C cross-compiler was
unavailable. Exact-head native CI is required before accepting the shared-role
proof; the designated VM result above remains single-role v1 evidence.

### Designated VM Shared-Role Result

[PR #901](https://github.com/rcs2153/workflow-os/pull/901) merged at
`e6056d003322d3a9d70d2f5fe4d912c95639c008`, reviewed tree
`b63c49530e1f64aa09e4e23c18c9dfa62cf0474f`, after all ten standard checks and
the native ARM64 rehearsal passed. The
[exact-main build](https://github.com/rcs2153/workflow-os/actions/runs/42957255678)
repeated the five-role proof and uploaded artifact `13826979879`. Its
ZIP SHA-256 was
`1d80949e40f7f8d51a219aba5be60080395e9338506a30792faccd0b85598ca6`.
Offline review `run-1794370139959999000-2` verified the archive, checksums,
source and build bindings and ELF architecture before any guest transfer.

The verified executable SHA-256,
`6493de150016a54b1f0d867177d8766c4c60c09d4d3162936be23a8864ae0ed4`,
matched on the Mac, temporary upload and protected path. On the designated
offline `lima-wos-pf` VM, isolated Core, signer, reader, receiver and harness
processes each returned `verified_no_dispatch` with their exact reviewed
UID/GID. The same single-link, root-owned `0444` v2 manifest bound every
result to SHA-256
`ff76416ca111160919a6b610f08e5c93f5a2f134c884bb3ae6e5ff3e0f2d1bcf`.
A mismatched GID, wrong expected manifest digest, and explicit role in v2
each produced the expected exit 3 denial. The traced probes observed no
network calls, custody opens or child creation. No runtime state was created;
temporary directories were removed and no Workflow OS process remained.
The active stateless firewall digest matched before and after.

Governed VM run `run-1794370396023953000-2` closed with 39 events and one
proof-backed approval `approval/run-1794370396023953000-2/composition-approved`,
with no retries or escalations. Transfer, guest checks and cleanup were
operator work outside preview handlers. The retained operator log SHA-256 is
`299b4feaa32f8581008fb98b89a6e2f90ff88310e371ff5b6f68046bd1e08d42`.

These are sequential per-process observations, not a running multi-role
composition. Service provisioning, peer/socket identity and ACLs, custody,
ingress, trusted time and provider scope remain unverified. No grant, live
provider action, or independent acceptance occurred. Live admission remains
denied. The next operator boundary is reviewed local peer identity and
protected role composition without custody or dispatch, not another isolated
launch rehearsal.

### Core Signer Peer Preflight

`workflow-os launch-peer-preflight --manifest <absolute-path> --sha256 <digest>`
is a separate Linux-only inspection. It uses the shared v2 launch verifier,
then requires an already-connected Unix stream on standard input. Only the
fixed Core/signer pair is supported. Linux-reported peer UID and GID must
both match the opposite role in the same manifest. No caller-provided role
or peer identity is accepted. The existing launch preflight is unchanged.

The inspection neither opens a new connection nor exchanges a payload.
The CLI silently rejects socket-backed output streams so that evidence and
diagnostics cannot be written directly to the inspected channel. The native
rehearsal runs the public binary under both roles, checks denial of an
unlisted counterpart, wrong group, unconnected or non-stream input, v1 and
socket output, and traces for no payload on standard input, no extra network
calls, no custody opens and no child creation.

The output is a snapshot of connection-establishment credentials, not peer
liveness, peer executable identity, peer-side manifest verification or a
deployment receipt. The trusted launcher and OS remain part of the boundary.
Socket path ownership, ACLs, provisioning, other role edges and an actual
custody protocol remain unverified. It returns no capability, opens no
custody, initializes no state and does not admit any provider action.

Governed implementation `run-1794371708456251000-2` received proof-backed
approval `approval/run-1794371708456251000-2/implementation-approved`.
Edits and validation are executor work outside the kernel. Exact-head
native Linux validation is required before accepting the peer proof.

### Designated VM Core Signer Peer Result

[PR #903](https://github.com/rcs2153/workflow-os/pull/903) merged at
`1a0e68fd6377b597246279c6910d92eeb57dfebf`, reviewed tree
`c3d62ca7b16d44f8194629bc2dfc1a612a80ce72`, after ten standard checks and
the native ARM64 rehearsal passed. The
[exact-main native build](https://github.com/rcs2153/workflow-os/actions/runs/42962722490)
passed all eleven peer cases and uploaded artifact `13829832422`, ZIP
SHA-256 `8b3ccf95f3bc3c1d3ad3a3b275e20f24e06ceb6096b554c8a63e33060fcc26a1`.
Offline review `run-1794373230807919000-2` verified the exact build, archive
inventory, checksum layers, lockfile, executable and native logs before
transfer.

On the designated offline ARM64 VM, the protected executable SHA-256
`67c3ec6c622e70be54e1abfd29f50720e1b98a0f39c8c8c3994121b29586213d`
matched the downloaded binary. The shared v2 manifest SHA-256 was
`9c9a5a1865dfaddf2575cdedf840755ef58a8e47f1522afd0c01365ca7609939`.
The reviewed peer test section ran under a temporary isolated network
namespace. Both directions verified the opposite role; wrong peer or group,
null/datagram/unconnected input, v1 and socket output were rejected. All
eleven traces passed the payload, custody and child-process checks. No
runtime state was created, the active firewall digest was unchanged, and
temporary staging and probe processes were removed.

Governed VM run `run-1794373404358344000-2` closed with 39 events and one
proof-backed approval `approval/run-1794373404358344000-2/composition-approved`,
without retry or escalation. Transfer, guest commands and verification were
operator work outside kernel preview handlers. The retained probe log SHA-256
is `64327e100d718e9cd739da86b2f1f5d26dbb87fc54b0f4ea179b352a46da648d`.

This evidence is limited to connection-establishment credentials for the
fixed pair under the reviewed launcher. It does not establish peer liveness,
socket path ownership or ACLs, a deployed operator, custody, ingress, trusted
time or provider scope. The next protected composition review must cover
endpoint ownership and descriptor lifecycle before any separate custody
scope. No provider access, grant, dispatch or independent acceptance occurred.
Live admission remains denied.

### Protected Named Endpoint Preflight

The opt-in `--named-endpoint` mode of `launch-peer-preflight` retains
the v2 launch and reciprocal credential checks, then requires the fixed
`peer/signer.sock` beside the manifest. The pathname must sit beneath
protected root-owned directories. The socket must be single-link,
root-owned, mode `0620`, and grouped to the Core GID, which no other
configured role may share. Under [Linux pathname socket](https://man7.org/linux/man-pages/man7/unix.7.html)
and [POSIX ACL](https://man7.org/linux/man-pages/man5/acl.5.html)
semantics, group write permits connection; other write and
unprivileged directory mutation are not permitted. This does not verify
host-wide group membership or non-POSIX ACL policy.

Core observes the named peer address; signer observes the named local
address. A matching path and stable path metadata are distinct from
kernel-observed connection credentials. Neither is a claim that the
descriptor's socket inode is the filesystem inode, that the peer is still
live, or that a privileged launcher cannot replace the endpoint. The trusted
launcher must create the listener under the signer identity, seal its
directory before handoff, and control retirement. The verifier does not
create, bind, connect, read or write the socket.

Native rehearsal tests both directions, unrelated-role access denial,
wrong mode, owner and pathname, shared Core group, extra inherited descriptor,
listener exit and removal of the path. Syscall traces restrict the command
to socket inspection and show no payload, custody opens or child creation.
No persistence or live operator entry is enabled.

Read-only review `run-1794373752272164000-2` found the prior fixture's
shared service group was insufficient to infer exclusive access.
Implementation `run-1794374746985770000-2` received proof-backed approval
`approval/run-1794374746985770000-2/implementation-approved`. Edits and
checks are executor work outside preview handlers. Native exact-head
validation remains required; provider access, custody and dispatch remain denied.

### Designated VM Named Endpoint Result

[PR #905](https://github.com/rcs2153/workflow-os/pull/905) merged as
`d4b6349d9d89952c5c0d6b0bcea4acfd2a50ab60`, tree
`d44fa67e2a959eb65db7d10d282ce1af7a7eeb26`. The separate
[exact-main ARM64 build](https://github.com/rcs2153/workflow-os/actions/runs/42968352706)
passed the native rehearsal. Artifact `13831943670` was verified against the
Actions digest, archive checksums, source and tree metadata, and AArch64
executable format. The staged executable matched SHA-256
`4596864c84cc1ba42f1b31560b48f9cb68f3b0efcdb7e7c2bf6ee4613aefc14a`
before transfer and after protected installation on the designated offline VM.

The reviewed rehearsal verified both endpoint roles and denied connection by
an unrelated role. Wrong mode, owner, pathname and shared Core group were
rejected. With an extra inherited descriptor the Core probe failed closed;
the signer's otherwise valid peer observation remained valid. All six test
listeners retired, and 23 nonempty probe traces passed the syscall bounds
without payload exchange, custody access or child creation. No runtime state
was created by the probes. Temporary staging was removed and the firewall
digest was unchanged. The private transcript SHA-256 is
`adeed420d22fb6c0b93010e05c6615795755b631d2126cd3f98b63f235af1aad`.

Dogfood `dg/runtime-composition` run `run-1794376495374879000-2` closed with
39 events, one proof-backed approval
(`approval/run-1794376495374879000-2/composition-approved`), no retries and
no escalations. Artifact verification, transfer, shell checks and cleanup
were executor work outside the kernel; preview handler events are not host
attestation. This result does not establish an installed operator, secret
custody, reviewed ingress or trusted time, provider scope, or authorization
for live dispatch. Independent operator review is not asserted.

### Receiver Descriptor Metadata Preflight

`launch-preflight --manifest <absolute-path> --sha256 <digest>
--receiver-descriptors` is a Linux-only, no-dispatch check for the shared
receiver launch. After the existing manifest, executable, isolation and role
checks, it requires exactly two inherited inputs at slots 3 and 4. Each must
be a distinct, receiver-owned, single-link 32-byte regular file with mode
`0400` and a read-only descriptor (not a path-only handle). Aliases to
standard streams are rejected, and CLI output is restricted to pipes or
character devices. Existing launch modes still deny inherited inputs.

The verifier inspects kernel-generated metadata and does not open, read,
map or write either supplied file. It reports neither paths nor file
identities. Success does not establish file origin, material identity,
host ACL policy, continuous descriptor integrity, or deployment. It cannot
be used as custody evidence or authority for a later provider action.

The native Linux rehearsal uses disposable inputs and traces success and
denials for missing, extra, aliased, writable, path-only, wrong-owner,
wrong-mode and wrong-size descriptors and a wrong role. It also checks the
default mode still denies inherited inputs. The trace boundary rejects
access to the fixture files, provider transport, and child creation during
inspection. No project state is initialized. These checks do not install a
receiver, read real material, or enable ingress, signing, or dispatch.

Implementation is scoped to governed run `run-1794380558503574000-2`,
approval `approval/run-1794380558503574000-2/implementation-approved`.
Edits and validation are executor work outside preview handlers. Native
exact-head evidence was required before delivery.

### Designated VM Receiver Descriptor Result

[PR #909](https://github.com/rcs2153/workflow-os/pull/909) passed all ten
exact-head checks and its native ARM64 rehearsal before merging at
`7910d8b9c5cd17a873a4a37f2bb6732c829086cb`, tree
`ae5e930f8df5c5267e08b3ef6d4033c410ac7fda`. The separate
[exact-main ARM64 build](https://github.com/rcs2153/workflow-os/actions/runs/42979298619)
passed the same native rehearsal. Artifact `13837165829` matched the GitHub
ZIP digest, archive checksums, source, tree, lockfile and build metadata,
and AArch64 executable format. The binary matched SHA-256
`fa71f42ba4edb3cb36890cb8a7a13b71e600838020e483cc3019f6ce54d8d631`
before transfer and after protected staging on the designated offline VM.

The reviewed receiver rehearsal passed one matching case and ten denials:
missing, extra, default mode, wrong role, alias, writable, path-only,
wrong mode, wrong owner and wrong size. All eleven probe traces met the
no-input-access and no-network bounds. No runtime state was initialized by
the probes. Temporary files and upload staging were removed; the firewall
digest was unchanged. The private transcript SHA-256 is
`3de8225bfd8beb0cba3a69b23ff603777dc74c0fd4a83ca3f3d9361323dcd5d3`.

Dogfood `dg/runtime-composition` run `run-1794381972171215000-2` closed with
39 events, one proof-backed approval
(`approval/run-1794381972171215000-2/composition-approved`), and no retries or
escalations. Archive verification, transfer, native probes, and cleanup
were executor work outside preview handlers. This is not material provenance,
host-wide access-control assurance, a deployed receiver, or authorization for
provider scope verification, ingress, signing, or dispatch. Independent
operator review is not asserted.

### Protected Synthetic Recovery Preflight

The Linux-only `launch-recovery-preflight --manifest <absolute-path> --sha256
<digest> --recovery-sha256 <digest>` composes the verified shared Core launch
with the existing read-only SQLite synthetic recovery verifier. It accepts
no state path, credentials, or transport selector. The protected sibling
`recovery.json` binds the launch digest, snapshot digest, exact run, operation
and SideEffect to one reviewed configuration. The fixed sibling
`recovery.sqlite3` must be a bounded, root-owned, single-link `0444` rollback
format snapshot with no SQLite sidecars. The snapshot digest and sidecar
posture are checked before and after inspection.

The command distinguishes unresolved historical admission, verified synthetic
lookup completion, and verified synthetic creation-response completion.
Missing or mismatched evidence is denied; it is not classified as unresolved
admission. Output is redacted and carries no current execution authority.
There is no call to dispatch, authorize or contact an observer, open material,
repair state, or create a new project. The reviewed launcher and storage owner
remain trusted; matching digests are not proof of live deployment or who
produced the synthetic snapshot.

The exact-head Linux rehearsal uses disposable snapshots exported by the
existing synthetic recovery tests, including both proof sources and the
unresolved case. It checks drift, wrong role, unrelated run, missing snapshot,
and sidecar rejection, and requires unchanged snapshot bytes and no network
or child-process syscalls. This is the read-only operator entry, not a live
admission path or an active recovery worker. Live admission remains denied.

Implementation is scoped to `run-1794383425414936000-2` and proof-backed
`approval/run-1794383425414936000-2/implementation-approved`. Source edits and
verification are executor work outside preview handlers. Native exact-head
evidence passed before delivery.

### Designated VM Protected Synthetic Recovery Result

[PR #911](https://github.com/rcs2153/workflow-os/pull/911) merged at
`b12b64fe7a024dab97d6f69f9194adbcc4559afa`, tree
`3e9e7fa469283762e847e4525b881835755822a6`. The
[exact-main Linux recovery job](https://github.com/rcs2153/workflow-os/actions/runs/42985171161/job/130404515569)
passed all twelve cases. The separate
[exact-main ARM64 artifact](https://github.com/rcs2153/workflow-os/actions/runs/42985171306)
`13838594802` matched the Actions ZIP digest, source tree, lockfile, build
metadata, archive checksums and AArch64 executable format. The binary digest
`50079287e849413e02732197f05e9d7f385454f6f57f9b65045c59a1ac79cb6a`
matched before and after transfer to the designated offline VM.

Two local fixture exporters passed; the existing read-only CLI verified each
export before transfer. On the VM, the reviewed rehearsal verified unresolved,
lookup-completed and creation-response-completed posture and denied all nine
invalid cases. The probes left snapshot bytes and file inventory unchanged,
with no network or child-process syscalls. Temporary protected staging and
upload files were removed and the firewall digest was unchanged. The private
stdout transcript SHA-256 is
`2b9ff95c49930d576471d14a6a0bade1e2b6d852ba4c49340c799bd9f4020d40`.

Guest tar warned on stderr that archive timestamps were about 21 hours in
its future. That warning is not a measured clock offset or root-cause finding.
The read-only verifier checks historical proof and does not use the guest
clock to authorize fresh work. Do not interpret this result as trusted-time
evidence. Compare host and guest UTC, clock-source and restart posture in a
separate review before any time-sensitive admission; no clock was changed.

The rehearsal `dg/runtime-composition` run `run-1794384848652280000-2`
closed with 39 events, one proof-backed approval
(`approval/run-1794384848652280000-2/composition-approved`), no retries, and
no escalations. Artifact verification, transfer, execution and cleanup were
executor work outside preview handlers. No live data, authority, provider
contact or dispatch was used. Independent operator review is not asserted.

### Intended Host Trusted Time Blocker

Read-only review `run-1794385404273517000-2`, proof-backed approval
`approval/run-1794385404273517000-2/review-scope-approved`, took three host UTC
brackets around guest UTC samples on the running offline VM. Across those
brackets, guest minus host was between `-75858.762` and `-75858.690` seconds
(rounded outwards). Guest UTC and uptime advanced over the four-second sample
span. The guest reported `arch_sys_counter`, `Etc/UTC`, active
`systemd-timesyncd`, and `NTPSynchronized=no`. The host clock was a comparison
reference, not an independently verified time source. The private observation
SHA-256 is `4ec7113c22f56e615410467a3df90a28cc94db70204a9bcfaccfd99695310554`.
No restart, clock adjustment, or configuration change was performed. The
review closed with 39 events, one approval, and no retries or escalations;
measurements were executor work outside preview handlers. This is not a
root-cause diagnosis or restart test.

The [SQLite system clock](../../crates/workflow-core/src/sqlite_state/continuity_store.rs)
samples local UTC and attaches the expected provenance and epoch. Those
labels enable continuity checks but do not authenticate an external source,
establish an error bound, or qualify an unsynchronized guest. A one-time
clock correction or a short period of monotonic progress is not acceptance.
Do not change firewall or network isolation to make this VM appear qualified.

The Core production entry points for issuing a live sandbox grant and opening
a fresh installation exchange claim now reject unqualified time. The
installation coordinator returns an exact historical disposition before
applying this guard; the read-only recovery verifier does not consult the
current clock. Synthetic tests exercise issuance and the exchange path
with the existing continuity clock explicitly. That clock is not a fallback
in production. The guard does not qualify a source, deploy an operator, or
certify the downstream deadline checks for live use.

Before any live admission, review the exact intended host and source as a
separate governed phase. A qualified path must:

1. Identify the independently trusted time reference, how its provenance and
   freshness are verified, and the host, boot or source epoch to which each
   observation is bound. Record how the source and local observation can fail
   separately. Keep the current VM offline for no-dispatch tests if it cannot
   meet this requirement under its existing isolation.
2. Set and test an explicit uncertainty and observation-age budget derived
   from the shortest permitted approval, grant, window and observer deadline.
   The full accepted observation interval must lie inside the permitted window;
   overlap or unavailable source evidence denies a fresh action. Do not infer
   freshness from a provider timestamp or a stale last-known value.
3. Prove no new admission on rollback, suspended or unsynchronized source,
   stale observation, or unreviewed epoch change. Requalify after restart or
   restore before granting new authority. Preserve already consumed attempts
   and unknown effects for read-only reconciliation without a resend.
4. Use deterministic fault cases plus a separately authorized intended-host
   rehearsal to distinguish in-process monotonic time from wall time across
   restart, suspend and restore. Do not retrofit a live source into the
   historical synthetic verifier. Source qualification closes only the time
   prerequisite, not deployment, custody, ingress, provider scope, or the
   separate trial decision and independent review.

This update is scoped to docs run `run-1794386319492771000-2` and proof-backed
`approval/run-1794386319492771000-2/planning-approved`. It does not authorize
clock-source integration or live work.

### Trusted-Time Pilot Qualification Contract

The governed source review rechecked `lima-wos-pf`: `NTPSynchronized=no`,
`systemd-timesyncd` active, no active chrony service, and the reviewed firewall
digest unchanged. Keep that VM offline for synthetic and historical work.
Do not repair its wall clock to convert its previous results into live evidence.

Evaluate [NTS](https://www.rfc-editor.org/rfc/rfc8915.html) on a separate,
explicitly designated pilot host. Prefer a host-owned synchronization service
and a bounded, read-only observation path for Core over a new time protocol.
NTS authenticates the selected source; it does not guarantee that source is
correct or remove uncertainty from network delay. Review certificate-time
bootstrap without allowing unauthenticated fallback for admission. A signed
[RFC 3161 timestamp](https://www.rfc-editor.org/rfc/rfc3161.html) could bind a
one-time challenge to an independent time reference, but does not by itself
qualify the current execution clock or its behavior after suspend or restore.
Do not introduce a timestamp relay for this pilot.

Before any qualification run, record the exact host and operator, reference
identity and trust roots, bootstrap and allowed network paths, protected
local observation interface, independent reviewer, and the exact approval,
grant, execution, signer, and observer deadline policy. None has been
approved for a new host here. The first qualification rehearsal is
no-dispatch, with no provider credentials or provider egress.

| Requirement | Qualification evidence |
| --- | --- |
| Source and provenance | Bind the selected authenticated reference, host, observation interface, source configuration, and epoch. Deny a source substitution, unauthenticated fallback, synchronization loss, bootstrap-only sample, or unverifiable collection path. A synchronization flag alone is not sufficient. |
| Interval and age | Derive the uncertainty from verified reference accuracy, path and clock error, and collection and projection to the decision point. For chrony, [tracking](https://chrony-project.org/doc/4.8/chronyc.html#tracking) bounds host error using system offset, root dispersion, and half the root delay, conditional on a correct reference. Record that assumption and any additional independently established bound. Do not accept a caller's zero uncertainty. |
| Boundary enforcement | Use the tightest applicable interval, including not-before conditions, approval, grant, window, assertion or access expiry, and observation deadline. At each current-authority decision, require the full uncertainty interval inside that interval, with the upper bound strictly before exclusive expiry. Include age and elapsed handoff time, and recheck after waits or callbacks. Test both sides of each boundary, equal expiry, an interval straddling expiry, and stale or unavailable observations. |
| Suspend, rollback, restart and restore | Use suspend-aware elapsed time for sample age, not wall-clock deltas. On Linux, [`CLOCK_BOOTTIME`](https://man7.org/linux/man-pages/man2/clock_gettime.2.html) includes system suspend; it does not prove continuity across a restored VM image. Require a reviewed epoch outside rollbackable state, fresh source qualification after lifecycle change, and denial on an unknown generation. Test rollback, resume and restore without reusing a grant or silently rebinding a window. |
| Historical disposition | Read already consumed attempts and unknown effects without a new grant or current clock. Prove that loss of qualification creates no new send, exchange, or success proof and that historical inspection still works without provider contact. |

The pilot must set numeric age, uncertainty and remaining-time budgets from
its shortest allowed lifetime and measured collection latency. Do not pick
global tolerances from a fixture or from the signer's maximum assertion
lifetime. Reject the candidate if it cannot meet those budgets with isolation
intact. These are acceptance criteria, not an implementation decision or a
claim of trusted time. The current guard stays closed.

#### Offline Time Qualification Model

The private `trusted_host_time_qualification` test module projects a
synthetic UTC interval using elapsed ticks and a fixed projection error
budget. It requires a matching source, provenance, and epoch, rejects
future or stale samples and malformed or excessively wide intervals, and
requires the full projected interval inside an inclusive start and exclusive
expiry. Tests cover an age advance representing suspend and uncertainty
that reaches or crosses expiry.

This is a test-only model, not a live observation producer. Its inputs and
budgets are fixtures, not operator defaults. It does not derive uncertainty,
read a suspend-aware clock, authenticate the epoch, or change the existing
live-authority denial. Protected-host measurement and review remain required.
Implementation run `run-1794550521545388000-2` used proof-backed approval.

The offline model also requires a separately supplied current epoch. A
restored sample and policy can still match each other, so that comparison
alone cannot detect rollback. The model denies when the current epoch is
missing or differs from the stored policy. This is synthetic input: it
does not establish external epoch custody or detect a real VM restore.
Implementation run `run-1794551479113642000-2` used proof-backed approval.

#### Protected-Host Time Rehearsal Handoff

The current protected-launch result deliberately lists `trusted_time` as
unverified. [PR #927](https://github.com/rcs2153/workflow-os/pull/927)
established that the fixed SQLite epoch cannot be changed in place: an
invalid stored epoch blocks inspection and replay, and restoring the
valid fixture makes the historical outcome readable without provider work.
Do not use epoch rotation in SQLite as an operational recovery procedure.

Before the first protected-host measurement, the operator must record:

| Input | Required evidence |
| --- | --- |
| Clock domain and custody | Name the intended Linux host, exact launcher and collector build, and controlling operator. Collector and verifier use the same elapsed-time domain. The verifier has read-only access to observations and cannot alter clock or source configuration. |
| Generation | Establish a current generation outside guest and database snapshots, bound to the measured launch. A host boot ID is not a guest generation. Missing custody or a generation change between capture and evaluation denies fresh authority. Prohibit restore if its lifecycle cannot be controlled. |
| Reference and network | Record the source identity, roots, bootstrap proof, and external default-deny evidence before contact. No guest path to provider endpoints, no provider credentials, and no new timestamp relay. |
| Deadline envelope | Identify the applicable approval, grant, window, signer and observer bounds. Measure collection and handoff latency and account for source and projection error. Set explicit fixture-only age and uncertainty budgets before testing. |
| Review | Record the named reviewer separately from the operator and retain exact-build, source, generation and decision evidence. A successful fixture is not live admission. |

First exercise the protected collector and read-only observation boundary
without provider dispatch. Require positive source evidence before
interpreting negative cases. Withhold or replace the generation after
capture, age the sample beyond its bound, and move the projected interval
to the exclusive deadline. Verify fresh authority remains denied, while
valid historical evidence can be inspected without any resend. Keep the
production live-time guard unconnected until qualified host measurements
and independent review exist.

Documentation run `run-1794554006235786000-2` used proof-backed approval.
Source inspection and docs validation ran outside the preview handlers.

#### Operator-Owned Generation Rehearsal

Keep the current generation in operator-owned host state outside the guest
and database restore boundary. Bind it to one reviewed launch, including
the image, launcher, collector, verifier, and attachment configuration.
The guest cannot write that state, allocate the next generation, or supply
the verifier's expected value. A guest boot ID may corroborate a reboot,
but does not replace the operator's generation or detect snapshot rollback.

Retire the generation before an operator-controlled restart or restore and
on loss of the trusted handoff. A new generation requires a new launch
binding and a fresh observation; never relabel old observations. If the
operator cannot observe or prevent a lifecycle transition, that mode is
ineligible for fresh authority. Restart of the operator process must not
make a retired generation current again. A host rollback is outside this
rehearsal's trust boundary and must remain unqualified.

For the offline rehearsal, keep one observation and its matching guest
policy fixed. Verify that the current host generation first matches, then
retire it and reject the same observation against a new generation. Repeat
with a missing host handoff and a replay of the old guest-side state. The
verifier must not fall back to the sample's own generation or a cached
value after handoff loss. Then capture a new synthetic observation and
prove the new generation succeeds without rewriting historical evidence.
Record which transitions were actual and which were simulated. No
provider access, production clock qualification, or live admission is
authorized by this contract.

Planning run `run-1794563053625520000-2` used proof-backed approval.

##### Offline Process-Replacement Result

A local scratch harness used separate operator and simulated guest stores.
Every operator command and verification ran in a new process. The verifier
accepted the initial observation and policy with the current generation,
denied a missing handoff after retirement, and denied replay of the same
guest pair under the replacement generation. A fresh operator process
refused to reactivate the retired generation, and a new observation
matched the new generation. Hashes of the original observation and policy
were unchanged.

| Evidence | SHA-256 |
| --- | --- |
| Scratch harness | `51139546d1283487cde7fa7eefb975a6dec596e4eee9adf1eb698a97b10438d7` |
| Final operator journal | `6feb05b63759ca98e956508adecbc4839df19a87889d6cf44672c250fd5ed786` |
| Original guest observation | `50943f474b8f5890c51394032047cc9baf703b115131bff003e754c79b3b4cd2` |
| Original guest policy | `cff76365d487d864578f2b71bc288f87a7422c05dad9d9e89b50c13360f8b78a` |

Process replacement was real; guest rollback was represented by replaying
unchanged files. The same-user fixture used a synthetic launch binding and
does not establish privilege separation, authenticated handoff, behavior
under concurrent lifecycle transitions, or custody across VM restore.
Those gaps still bar fresh authority. No VM or provider was contacted.

Implementation run `run-1794563945418206000-2` closed with 39 events, one
proof-backed approval, and no retries or escalations. The fixture ran
outside the preview handlers. Documentation run
`run-1794564024990387000-2` rechecked the evidence hashes.

#### Deadline Measurement Checklist

Record the exact applicable values for each decision. These source limits
are ceilings, not candidate settings or evidence that the pilot meets them:

| Decision | Bounds to record |
| --- | --- |
| Open and grant | The [opening check](../../crates/workflow-core/src/sqlite_state/live_sandbox_grant_store.rs#L932) limits the remaining window to five minutes and does not let it outlive a present approval expiry. Record actual approval, grant and window bounds and each required check's freshness deadline. |
| Sign and exchange | The [writer signer](../../crates/workflow-core/src/provider_comment_transport/installation_signer_channel.rs#L283) caps the assertion at two minutes and at the request deadline. Record the actual assertion and access expiry. Signer-side UTC is sampled separately; Core qualification alone does not qualify it. |
| Dispatch | The [final send check](../../crates/workflow-core/src/sqlite_state/dispatch_reservation_store.rs#L1684) requires time strictly before the stored creation deadline. Use the remaining time at dispatch, not the duration at opening; recheck after waits and callbacks. |
| Reconcile | The [observation journal](../../crates/workflow-core/src/sqlite_state/dispatch_reservation_store/observation_journal.rs#L77) caps fresh read observation at 30 seconds and clamps the reader signer deadline to the earlier reviewed deadline. Historical lookup of durable evidence must not depend on a fresh send right. |

For each no-dispatch trial, record the reference uncertainty, collector
and verifier clock domain and generation, collection and handoff elapsed
time, projection error, observation age, and remaining time at the
decision point. Compare the full projected interval with the tightest
applicable bound. Include a positive control and explicit denials for a
missing bound, stale sample, generation change, and an interval whose
upper bound reaches expiry. Treat measurements as observations, not
worst-case guarantees; retain the configured limits and the basis for
each separately. Do not fill missing values from the synthetic fixture.
The pilot stays unqualified until exact values and host evidence are
reviewed. This does not admit a boot, source access, or live authority.

Source audit `run-1794562112877601000-2` and documentation run
`run-1794562170543608000-2` used proof-backed approvals.

#### Protected Observation CI Evidence

[PR #930](https://github.com/rcs2153/workflow-os/pull/930) established
protected-file custody and bounded reads in Linux CI. [PR #931](https://github.com/rcs2153/workflow-os/pull/931)
then composed those checks with the synthetic time decision model. The
[Linux custody step](https://github.com/rcs2153/workflow-os/actions/runs/43391036390/job/131770711980)
passed on head `d8d9d6925b256b1b54f045a5d13a6c48edea8561`, merged at
`7312828ef05254d0e677f11923bee80084d72aed`. An unprivileged process read
one root-owned observation through the protected opener and bounded reader.
The valid case succeeded; missing and changed generations, excess sample age,
and an upper interval bound equal to expiry were rejected.

The CI runner provisioned the file, and the decision inputs were synthetic.
This verifies neither an operator-owned collector nor a generation outside
guest snapshots. Before an intended-host rehearsal, the operator still needs
to bind the exact collector and verifier to the same suspend-aware elapsed
clock, demonstrate read-only access and external generation custody, and set
measured age and uncertainty budgets against the shortest relevant deadline.
Reference bootstrap and egress must be reviewed before any source contact.
Keep the rehearsal no-dispatch and the production time guard closed; CI
success does not replace independent review or qualify live admission.

Documentation run `run-1794558153452117000-2` used proof-backed approval.
GitHub evidence inspection, edits, and docs validation ran outside the
preview handlers.

#### Stopped Pilot Designation

The maintainer confirmed a separate disposable Ubuntu ARM64 VM for the
no-dispatch rehearsal. The delegated maintainer created `wos-time-pilot`
under Lima, with the pinned Ubuntu 24.04 ARM64 image SHA-256
`50e24e1fb79e89116e939d90aa7738f7af48c442fa1bc2510131e0b39c50348e`.
The plain, no-mount configuration SHA-256 is
`ee51fd65f0b46efbe3e62639f27b3d5658fcf2af1867f734849601d153c4ab5c`.
The instance was verified stopped, and the existing offline VM's
configuration digest was unchanged. A no-mount profile is not proof of
restricted egress.

The candidate is [Netnod public NTS](https://www.netnod.se/nts/network-time-security)
at `nts.netnod.se`, for testing authenticated synchronization only. The
public endpoint's accuracy is not assumed to meet a production deadline
budget. Before the first network-enabled run, review bootstrap and trust
roots, permitted NTS and name-resolution paths, the read-only observation
interface, and how to prove provider egress is unavailable. Before time
qualification, the independent reviewer, epoch evidence, and numeric
deadline budgets must also be recorded. This designation does not close
any of those gates.

Setup run `run-1794544520824885000-2` closed with one proof-backed approval,
39 events, and no retries or escalations. Lima creation and configuration
verification were executor work outside preview handlers. No boot, source
contact, provider access, or live admission occurred.

#### Static Bootstrap And Egress Review

**Decision: do not boot the current pilot configuration.** Both instances
were stopped and both configuration digests matched the recorded baseline.
The pilot declares no additional networks, but [Lima's default network](https://lima-vm.io/docs/config/network/user/)
still permits outbound traffic with host loopback disabled. Plain mode, no
mounts, and no SSH agent forwarding do not prove network confinement. A
firewall enabled by a late guest startup script would leave the early boot
window unverified.

Before a separately governed boot, require a default-deny boundary outside
the guest that is active before its first packet and survives guest restart.
Review the exact image, network attachment and rules together. Stage pinned
packages and trust material offline rather than opening egress for bootstrap.
Allow only the reviewed resolution path and exact destination and transport
tuples for time. [RFC 8915](https://www.rfc-editor.org/rfc/rfc8915.html#section-4)
uses TCP 4460 for key establishment; the authenticated response can nominate
a different time host or UDP port (123 by default). An unreviewed destination
must stay blocked, including on address changes. Cover IPv4, IPv6, host and
LAN routes, and unintended resolver or proxy paths. Require a capture or
counters outside the guest from before boot plus negative cases against
controlled endpoints, not probes against GitHub or any other provider. Keep
provider credentials and dispatch components off the pilot.

Use a separately sourced, bounded initial clock for certificate validation;
do not count it as a qualified observation. Pin and review the expected
service name and trust roots. Keep certificate validity checks enabled and
exclude alternate unauthenticated clock sources. If bootstrap cannot meet
these conditions, stop rather than using [chrony's certificate-time bypass](https://chrony-project.org/doc/4.8/chrony.conf.html).
Keep the clock daemon and its control socket under operator custody. A
separate read-only collector may project selected-source, authentication,
error and sample-age evidence; Core must not receive clock-control access.
This review does not select or qualify a collector, external epoch, reviewer,
or deadline budget, and does not approve a network or deployment change.

Review run `run-1794545567001607000-2` used a proof-backed approval. Local
status and digest checks, documentation review and edits, and docs validation
were executor work outside the preview handlers. No VM was booted or changed,
no time source or provider was contacted by the pilot, and no live access
was authorized.

#### Preboot Boundary Selection

The installed `limactl` reports `2.3.0`. In the
[pinned VZ driver](https://github.com/lima-vm/lima/blob/v2.3.0/pkg/driver/vz/vm_darwin.go),
`attachNetwork` constructs a primary user-network attachment before adding
any unmanaged socket, managed network, or VZ NAT attachment. Selecting
`user-v2` changes the primary user network; it does not remove it. Do not
treat a second, filtered interface as containment for the first one or
change global Lima settings to work around this. Keep both instances intact.

For a local follow-up, evaluate an externally owned launcher with exactly
one [socket-backed VZ network attachment](https://developer.apple.com/documentation/virtualization/vzfilehandlenetworkdeviceattachment)
to a separately controlled filter. The filter must own the only route to an
uplink; the guest must not also receive NAT, bridged networking, host mounts,
or an unrestricted host relay. Prefer an existing supported tool if its
effective configuration can prove these properties. Do not add a network
stack or hypervisor fork to Workflow OS. If a supported local path cannot
prove isolation, stop and seek separate approval for a dedicated host with
an independently managed network boundary.

The first acceptance test is offline against synthetic endpoints. Bind the
launcher, image and effective attachment configuration to the reviewed
policy. Require refusal to start with a missing or mismatched policy or an
extra attachment; capture traffic from before boot and verify both an
explicitly allowed synthetic exchange and blocked non-allowlisted traffic.
Repeat across guest restart and loss of the filter: no fallback route and
no further egress after loss. Do not add public time-source rules until the
offline result is reviewed. This is a candidate architecture, not deployed
isolation, trust bootstrap, time qualification, or permission to boot.

Review `run-1794546429083038000-2` used proof-backed approval; version and
source inspection, edits, and validation ran outside the preview handlers.

#### QEMU Offline Launcher Candidate

Evaluate stock QEMU before building a VZ launcher. The
[QEMU invocation reference](https://www.qemu.org/docs/master/system/invocation.html)
documents both the implicit user network when no network is specified and an
explicit `stream` backend over an inherited socket descriptor. Pair that
backend with one explicit virtio NIC, disable default devices, and keep
automatic reconnect disabled. Do not use a user-network backend or expose a
monitor that the guest or its executor can use to add devices. The QEMU
socket is only transport; it does not enforce the allowlist.

Neither `qemu-system-aarch64` nor `qemu-img` was found on the reviewer's
command path. Before staging anything, pin and review the actual ARM64
binary and firmware and confirm their supported options. The offline trial
should give the operator-owned peer no uplink and connect it only to
controlled synthetic endpoints. Bind the peer and policy to the same
launch record and reject a missing or wrong peer before guest execution.
Verify exactly one NIC and backend from the realized device configuration,
not just from the intended arguments. Keep capture outside the guest. Show
that an allowed exchange succeeds, denied traffic does not reach the
synthetic sink, and filter loss does not reconnect or open a second path.
Use a new disposable disk; do not reuse or change either Lima instance.

Keep packaging, launch, and filter custody with the pilot operator, outside
Workflow OS. If an existing filter cannot meet the startup and failure
requirements, use a separately reviewed dedicated host rather than writing
a filter or hypervisor for the kernel. The review does not stage or run
QEMU, qualify time, or authorize a network-enabled rehearsal.

Review `run-1794547234946274000-2` used proof-backed approval. Documentation
and path checks, edits, and validation ran outside the preview handlers.

#### VFKit And Host-Side Peer Evidence

Prefer stock VFKit to the inspected QEMU 11.1.3 Homebrew bottle for the
offline rehearsal. The QEMU bottle matched its published digest, but the
extracted ARM64 binary has relocation placeholders and non-system dynamic
dependencies. It was not installed or executed.

The [VFKit v0.6.4 release](https://github.com/crc-org/vfkit/releases/tag/v0.6.4)
asset matched SHA-256
`0ed83fc8ca7aa708598835480dba1362406aa7cd1dab3b27464eb76327d9652d`.
Its ARM64 slice linked only macOS libraries and frameworks. Strict signature
verification for both slices passed outside the shell sandbox, and static
inspection confirmed the virtualization entitlement. The
[pinned network constructor](https://github.com/crc-org/vfkit/blob/v0.6.4/pkg/vf/virtionet.go)
uses a file-handle attachment when given a socket and otherwise creates NAT
for the configured network device. Require exactly one explicit connected
datagram descriptor; refuse an absent or wrong peer rather than falling
back to a bare network device. This is source and artifact evidence only.

| Governed run | Bounded evidence |
| --- | --- |
| `run-1794548142864983000-2` | QEMU bottle and firmware inspected without execution; the binary requires relocation and dependencies. |
| `run-1794548243877707000-2` | VFKit release digest, architecture, linkage, signature and pinned source checked; no launcher execution. |
| `run-1794548343948914000-2` | 20/20 same-process Unix datagram trials: exact reply, five denied inputs, valid control after denial and failed send after peer retirement. Scratch harness SHA-256 `21528214c0f6c78eb2b19173b246707b9e05134a0e78174cf48ebcd187a7caca`. |
| `run-1794548419987400000-2` | 140/140 stand-in child cases: intended descriptor accepted; missing, leaked, wrong-type, unconnected, wrong-response and retired endpoints refused. Scratch harness SHA-256 `ba7615e1fe53533cd37c6ceb78e59938dff0200b255faac022e6dd83042678a1`. |

All four runs closed with 39 events and one proof-backed approval each,
without retries or escalations. Downloads, static checks and synthetic test
execution ran outside the kernel. The socket tests had no IP sockets or
guest and do not authenticate a hostile peer. Digests identify the scratch
harnesses; they are not a published test distribution.

Before a separately governed offline boot, bind the exact launcher,
disposable image, operator-owned peer and capture to the launch record.
Keep the peer without an uplink. Verify the realized guest has only the
reviewed attachment, show an allowed synthetic exchange and blocked traffic
at the outside capture point, and repeat after restart and peer loss. Do not
modify either Lima instance. This record does not authorize boot, real time
source contact, live admission, or claim independent acceptance.

Documentation run `run-1794548503410626000-2` used proof-backed approval;
digest rechecks, edits, and docs validation ran outside preview handlers.

#### VFKit No-Uplink Guest Result

The disposable guest used Alpine 3.24.4 ARM64 netboot artifacts. The
archive matched Alpine's published SHA-256; no independent GPG verification
was performed. The derived raw ARM64 kernel SHA-256 was
`a2cecb9b6fdbd83e87bd43c8040de67300d5b8dde1fc50c34714faa272888f17`.
The first boot (`run-1794549407107739000-2`) reached the controlled init,
which exited before readiness with no observed frames. Its exact failing
command was not established. The diagnostic rerun did not overwrite those
logs.

In `run-1794549590449854000-2`, the pinned VFKit v0.6.4 binary booted two
fresh diskless guests. Both launcher logs report one inherited Unix
datagram attachment with NAT disabled. Both guests reported only loopback
and the expected `eth0`, with IPv4 and IPv6 link-local routes and no default
route. The host peer had no uplink and did not forward frames.

| Boot | Combined initramfs SHA-256 | Host peer observation |
| --- | --- | --- |
| Diagnostic | `e00db1878d74cb8246bf52b8da748177eadbb6d0e58b2e490ed208cdfe820eaf` | One allowed ARP and echo, three denied ARP requests, five other drops. |
| Peer retirement | `e676e42d6df0f6b7a00c66b54dbcccb4245340a45024f7352852108a0a14ece4` | One allowed ARP and echo, two denied ARP requests, five other drops. After the host closed the sole peer, the previously successful address produced no reply. |

The diagnostic and retirement serial logs hashed to
`132b66798dbbd4c087871fa8feeef4f167735796a59ef10a51818d423ca15976`
and `ac4887e2f9b10d282d576543a423f0a63032d70a2624e51baba1e063ca95cc1e`
respectively. Frame counts were emitted by the local harness; no general
host packet capture or independent attestation was collected. Both
launchers needed SIGKILL after the bounded termination grace period and
were reaped; a separate process check found neither still running.

This verifies the controlled synthetic fixture across cold boots only. It
does not verify an in-guest reboot, graceful teardown, a production egress
filter, trusted time, or live admission. Keep the no-uplink posture until
an operator-owned default-deny boundary has been reviewed and separately
authorized. Neither Lima instance was changed; no provider or public time
source was contacted.

The diagnostic run closed with 39 events, one proof-backed approval and
no retries or escalations. Artifact checks, boot, peer handling, teardown
and documentation were executor work; no separate WorkReport was created.
Documentation run `run-1794549741740709000-2` rechecked digests and logs.

#### VFKit No-Uplink Reboot Result

The follow-up kept one VFKit process and one inherited Unix datagram
attachment with NAT disabled and no uplink. Two distinct Linux boot IDs
and a single reboot request in the serial log establish an in-guest reboot,
not a second cold launch. The controlled init required exactly one
non-loopback interface and no IPv4 or IPv6 default route on each boot.
The allowed probe passed and the denied probe received no reply on both
boots. The local peer counted two allowed ARP requests, two ordinary echo
requests, five denied ARP requests and twelve other drops. It responded
to the first reboot trigger and withheld the second.

| Artifact | SHA-256 |
| --- | --- |
| Combined initramfs | `bd938a806f2438861f4eef29e34305521feb979b9db7c6cbcffaba727c335b75` |
| Scratch harness | `ed6d1fea69a4bc77afb730407e254bc3e589cad344ff58fddb022088bc48251e` |
| Serial log | `587bca75781f64f825a0b7e069ee82aa071d3de682b478b668bd9f037eef97f3` |
| Launcher log | `4334e4ed040477876acfe8497264fd42db02d2e5560f9326b7b7c8d1557187a7` |

The launcher needed SIGKILL after the bounded teardown grace period and
was reaped. Both Lima instances remained stopped and their configuration
digests were unchanged. This verifies only the synthetic no-uplink fixture
through one reboot. It does not establish graceful teardown, an
operator-owned egress filter with an uplink, an external generation, or
trusted time. The stopped pilot is still not admitted.

Implementation run `run-1794561128607988000-2` closed with 39 events, one
proof-backed approval, and no retries or escalations. Artifact checks,
the reboot trial, and teardown ran outside the preview handlers.
Documentation run `run-1794561282409705000-2` rechecked the logs and digests.

Review run `run-1794392678677450000-2` closed with 39 events, one
proof-backed approval
`approval/run-1794392678677450000-2/review-scope-approved`, and no retries
or escalations. Standards review and read-only host inspection were executor
work outside preview handlers. No configuration, source, or provider state
changed, and no independent acceptance was recorded.

#### Offline Nested Linux Containment Rehearsal

The candidate Mac ran a disposable serial-only VFKit outer Linux guest
using pinned launcher and boot inputs. The outer guest had no external
network device, verified the offline Alpine QEMU package set, and
required KVM for the inner boot without an emulation fallback. Neither
staged Lima VM was used. No provider or real time reference was contacted.

| Governed run | Bounded result | Primary serial SHA-256 |
| --- | --- | --- |
| `run-1794812231389786000-2` | KVM-only inner guest booted with loopback only; QEMU and VFKit shut down cleanly. | `68ff216368579f208c2a1413e58662c7689ac8378298d91448d063a7cdb50c2c` |
| `run-1794812754612591000-2` | Inner IPv4 and IPv6 controls passed across two distinct boots. The launch guard refused down, changed, address-incomplete and absent boundaries; launch two required restoring both approved address bindings. | `c0e29795aa281ed5bd8a76d329d7e331efc1c481d24f968d24d8c4063872f7e3` |
| `run-1794812930590318000-2` | Synthetic IPv4 and IPv6 management addresses answered in their separate Linux namespace before and after the trial, not from the protected guest. Management packet counters stayed unchanged during the inner run while its TAP controls passed. | `a099f4394d437a9915d8d2b47668e0d73efae009672c4a837d581abad8f7f641` |

The first restoration attempt is preserved as a failed IPv6 control:
link and MAC restoration alone did not restore the IPv6 address. The
corrected guard checked both address bindings before launching. The
trials tested serialized boundary changes. They do not establish an
atomic check-and-launch boundary under concurrent mutation, a deployed
management service, or firewall enforcement with an actual uplink.
The serial digests identify operator-local traces, not distributed
fixtures or independent acceptance.

Each listed phase closed with 39 events and one proof-backed delegated
approval. Artifact verification, launches, traffic probes, and evidence
capture were executor work outside the preview handlers. The intended
host qualification still needs the exact operator-owned preboot policy,
collector and verifier custody, externally held generation, authenticated
reference bootstrap, independent review, and the separately authorized
deadline measurement. Live admission remains denied.

#### Offline Preboot Filter Lifecycle

The serial-only outer Linux guest verified 61 pinned Alpine archives
offline, loaded nftables from the matching kernel module tree, and
installed a synthetic TAP policy before the KVM guest started. The
allowed and denied destinations were assigned to the same TAP, so the
outer filter counters distinguished actual drops from missing routes.
There was no external network interface or provider contact.

| Governed run | Bounded result | Primary serial SHA-256 |
| --- | --- | --- |
| `run-1794814208508780000-2` | Preboot rules were active and counters started at zero. The outer filter counted three IPv4 accepts, two IPv6 accepts and one same-subnet drop per protocol. | `418e966fb6e93a5c70aeaeaf7c0c92ebef8b137a2fc90cfa2c7f3e855d7013f1` |
| `run-1794814348344761000-2` | A stateless loaded-rules digest excluded packet counters. With the approved TAP restored, the actual launcher refused restart under changed or missing rules. Restoring the rules matched the digest without an additional launch. | `38783d5ac6c3221bc2ea368cd4d89aecee747d42f399cb688e5d929779a5d629` |
| `run-1794814462659176000-2` | With QEMU still running, the outer operator confirmed the sole TAP was down before deleting the policy. The inner guest lost both working paths, shut down and was not restarted. | `46f64169a17d1bab8f66c95db65b4cc470754d43035ea81aa9c691b201dfa0b5` |

Each phase closed with 39 events and one proof-backed delegated approval.
Package verification, guest launch, filter operations and evidence capture
were performed outside preview handlers. These digests identify
operator-local traces, not distributed fixtures or independent acceptance.

The test of withdrawal was ordered: detach first, then delete the policy.
It did not exercise unsolicited rule changes with the link up or prove an
atomic check-and-launch boundary. The connected design must bind the
sole attachment, external filter and preboot capture to the exact launch,
separate boundary ownership from the executor, and deny unauthorized
destinations without relying on the inner guest. Source bootstrap, clock
custody and deadline measurement remain open. Keep both staged Lima
instances stopped and live admission denied.

#### Offline Dedicated Operator Custody

The disposable serial-only outer Linux VM provisioned non-login
`wos-boundary` (UID/GID 19001) and `wos-executor` (UID/GID 19002).
The root supervisor controlled KVM and nftables; `wos-boundary` owned
the capture, not unrestricted firewall privileges. No macOS user or
staged Lima configuration was changed.

| Governed run | Bounded result | Primary serial SHA-256 |
| --- | --- | --- |
| `run-1794817486045289000-2` | Dedicated identities were provisioned. The executor could not read or overwrite the operator capture, change the test network interface, or open KVM. | `438bba4eb3ee9a90bfcbee94081ff8225409503e0fbd7fa9c452d0b9a8817b56` |
| `run-1794817621506711000-2` | The working offline launch recorded real preboot and post-probe nftables counts under the boundary identity. Executor capture reads, writes, nftables table creation and KVM access were denied; drifted and missing policy still prevented restart. | `8a62c17d3e5d0b090d7a3cf21aaf2c9f9d04aa8e7774004b87151187104b2ee9` |

Both phases closed with proof-backed delegated approval and 39 events.
Account provisioning, launches and custody assertions ran outside
preview handlers. This is an observed privilege boundary in the offline
candidate; it does not verify connected operator custody, privileged
supervisor deployment, concurrent mutation handling, or independent
acceptance. The exact connected manifest and no-dispatch measurement
remain required; no external egress or live admission is authorized.

#### Zero-Egress Preboot Payload

The reviewed initramfs refused a missing NIC before loading the policy.
With the pinned MAC attached only to an isolated Unix datagram peer,
the supervisor kept the NIC down, verified the package set, loaded the
dual-stack default-deny policy and recorded zero-valued preboot counters
under `wos-boundary`. The external peer observed zero frames and no inner
guest was launched. Both boots shut down cleanly.

| Evidence | SHA-256 |
| --- | --- |
| Supervisor initramfs | `0e2e160718d9e3b999e44ba7a6ed2fb7699f9ea07c32f3cbb5d7f55f912ab91d` |
| Missing NIC trace | `6527dd2afeee4be4a74b23d7b50ba4c318e4e0d39baede16750df5dad76c0aed` |
| Isolated NIC trace | `64ef81583c775be194794c44b8a382adf2d13fd9371003f8c14d9f6b50a0c1d2` |
| Operator-local portable review kit | `c741b9f5ae519e56718b98bbac76630193978a801e796dc79b82f2bfde499586` |

The portable kit contained no activation command. A clean extraction
verified 15 members and passed all four read-only checker tests.
The checker verified artifact integrity but refused on the current Mac:
IPv4 and IPv6 default routes were present, and external isolation and
preboot capture had not been demonstrated. An absent default route alone
would not demonstrate isolation.

Runs `run-1794818864768905000-2`, `run-1794819306865340000-2` and
`run-1794819400754584000-2` closed with proof-backed delegated approvals.
Boots, packaging and checks ran outside the preview handlers. The kit
was not published. The socket result is not a VFKit NAT result or
independent acceptance. Review the exact proposed trial, verify host
isolation and capture independently before backend start, and keep source
contact and live admission disabled.

#### Same-Mac Power And Capture Controls

On November 18 the user selected temporary isolation of the current Mac.
This is an alternative way to obtain the existing intended-host evidence,
not permission to bypass independent review or redefine isolation.

The first root trial refused before disconnect because macOS nohup could
not detach from the administrator session's console. The corrected helper
uses an explicitly hangup-ignoring child. Its six tests include child
survival after a non-terminal parent exits. The independent watchdog repeats
restoration while the parent can still act, avoiding a single-shot
restore-before-delayed-disconnect race. The successful helper SHA-256 is
`38a39c87c8b573e07dcb4e0111ff16758110afe421750606adfa8a76578e066a`.

The actual power control returned exit 0: the watchdog armed before Wi-Fi Off
at 09:05:47 UTC, the parent requested restoration at 09:05:50, and the separate
watchdog requested restoration at 09:05:56. Final Wi-Fi and en0 link state
were On/active with the default route restored and no helper left running.
This observes one successful control, not a real-time recovery guarantee
or a privileged parent-death test.

A separate bounded off-window capture control also returned exit 0. It
reported Wi-Fi Off at 09:13:56 UTC, capture ready, parent restoration at
09:13:59, and watchdog restoration at 09:14:05. The off-window snapshot
showed Wi-Fi, AWDL, Ethernet and Thunderbolt inactive. Tunnel interfaces
remained listed, and scutil still reported en0 Reachable. Those stale
reachability and route entries cannot alone establish a working path.

PKTAP wrote 41 text records but raised the requested one-byte snapshot to
524288 bytes. The helper wrote neither a raw packet file nor a payload dump;
nevertheless, its acquisition bound was not honored. The count alone does
not establish loopback traffic, attempted output or physical egress.
The later authenticated read classified those records as 36 lo0 and five
en0 matches, with none unclassified. Interface labels do not establish
physical delivery. The excessive acquisition bound remains a failed control.

The staged correction explicitly requests non-promiscuous en0 EN10MB capture
with a 14-byte Ethernet-header snapshot and rejects unknown, duplicate,
oversized or raised-snapshot status and PKTAP fallback. All 12 synthetic tests
passed. Its SHA-256 is
`b8017560ec9456af335b333be405a62d0477079f87955880c23fb96c7adac789`.
The first combined request was cancelled without authentication. A later
attended authenticated trial returned exit 0: Wi-Fi Off at 23:45:18 UTC,
capture-ready status with exactly EN10MB and a 14-byte snapshot, capture stop
before parent restoration at 23:45:23, and separate watchdog restoration at
23:45:27. It produced two en0 header records. Final Wi-Fi/link/default-route
state was restored and no helper or capture process remained. This is live
component-control evidence, not a VM, internal-NAT or over-the-air proof.

A private stopped integrated candidate subsequently added explicit owned
process-group cleanup, capture-loss/deadline abort, and guest-stop-before-
capture-stop-before-reconnect ordering. A repeated harmless-process test
exposed OS permission denial during cleanup; the correction treats it as
unconfirmed termination and retains isolation. Thirteen tests and twenty
native harmless-process cleanup repetitions passed after that correction.

The next stopped revision verifies six artifact hashes, the exact unique
artifact set, fixed command arrays and the bounded guest window. Its
read-only staging-directory check rejects unsafe paths and non-root-owned
directories. Seventeen tests passed; five additional launcher-death trials
killed the launcher while a detached supervisor stopped its two harmless
children and recorded synthetic restoration. No network or VM command ran
in those tests. The inactive manifest SHA-256 is
`0908a7c6d03ad628bc191c0ce9f0edfc73e9bc96a5f22999b2a75bd8a320e980`.

This supervisor is rehearsal-only, not a redundant recovery service or live
host entry point. Supervisor death may leave isolation in place for attended
operator recovery. At that revision, root-owned input/output staging, real
lifecycle composition, positive observation attribution and independent
exact-trial acceptance remained open. The later inactive custody result is
recorded below; it does not establish composed runtime behavior. CLI
activation is explicitly denied. These results
must not be used to satisfy the intended-host gate or authorize a VM boot.

| Governed run | Result |
| --- | --- |
| `run-1794992690553283000-2` | Watchdog launch correction and actual power control |
| `run-1794992831022784000-2` | Actual off-window capture; snapshot override disclosed |
| `run-1794993307703646000-2` | Read-only classification/design review; saved-log access incomplete |
| `run-1794993769140976000-2` | Native capture candidate and 12 synthetic checks |
| `run-1794993846833190000-2` | Combined candidate request; authentication incomplete, no trial |
| `run-1795045475265194000-2` | Attended native capture control and saved-log classification |
| `run-1795045621146075000-2` | Host-readiness review; not admitted for boot |
| `run-1795045729331669000-2` | Stopped integrated candidate; eleven initial lifecycle tests |
| `run-1795046020901022000-2` | Focused review; repeated process cleanup exposed permission denial |
| `run-1795046077434552000-2` | Fail-closed permission-denial fix and native process repetitions |
| `run-1795046156506286000-2` | Stopped detached supervisor and exact command-surface checks |

All used proof-backed delegated approvals. Shell operations, native
authentication, installations, power changes, captures, edits and tests
were outside the kernel's preview handlers. Terminal dogfood events do not
independently attest those host operations. Protected artifacts and network
metadata remain operator-local, not repository fixtures. No guest, NAT backend,
time reference, provider call, live grant or publication was authorized or
performed. The next existing gate remains exact host/capture verification
and independent acceptance before any VM trial.

#### Inactive No-Uplink Bootstrap Staging

The subsequent trust-layer review rejected treating an en0 capture or an
upstream forwarding counter as a complete attributable view of built-in NAT.
The corrected stopped candidate is configured to boot the outer Linux boundary with
one retained Unix datagram peer and **no connected network backend**. An
observer exists before launch; any queued datagram, including an empty one,
refuses without draining. A guest hold fragment bounds its wait and rechecks
the declared NIC, policy and counters. Readiness remains a guest report, not
an attestation or a grant to attach transport. At this staging checkpoint,
the revised guest hold had not yet been executed. This does not qualify NAT
or replace the outside-inner-guest Linux filter with a custom packet relay.

Owner-conducted review found that the first offline wrapper accepted caller
hashes and launched from mutable paths. The stopped correction consumes an
exact manifest, requires protected root custody and fixed artifact modes, and
rejects code imported from outside the protected stage. The standalone copier
imports standard library only, validates every artifact before writes and
emits an explicitly inactive receipt. Neither the copier nor its receipt is
a Core authorization verifier. Root, macOS and the attended operator remain
trusted; this is not protection from hostile host root.

The final offline sweep passed 43 bootstrap/custody/copier tests and 45 existing
process-ownership/staging tests. These 88 tests include mocked custody paths,
three historical defect reproductions and a harmless real descriptor-passing
child. They are not 88 VM or connected-host tests. An inspect-only source
archive contains 20 regular members, each checked against its source. Images
are omitted and pinned by digest; the archive is not a runnable distribution.

On November 19, after an earlier unanswered authentication request was
cancelled without creating a stage, the attended native copy returned exit 0.
A fresh root-owned `0700` directory contains seven pinned runtime artifacts:
VFKit is `0500`; the other six are `0400`. A separate owner-operated read-only
command returned exit 0 and confirmed every artifact's bytes, UID 0, single
link and fixed mode. It imported no staged runtime code and started no VM.

| Identity | SHA-256 |
| --- | --- |
| Exact seven-artifact candidate manifest | `9be1ed9feefd4a9606fe3b1bc2d4fb3c97de2147f554329b19d151f6bbb34987` |
| Copy-only helper | `e7899854cb35acbcd4034ce313d99132b5a7566821b5ac6b9e77cda62b9c8261` |
| Persisted inactive custody receipt | `a72ed8d7a8648689ccecbe75a75a703452c708c37f465cbeb98ae43a1d90b65c` |
| Revised guest initramfs | `1a90bba2a7353b20ef87aeda56755e39ac1b58a1798ae08d2e9ea10616afe01a` |
| Inspect-only source archive | `58067ae835698cc2c3cced39df9b1ec20b95592670dd834c82899155f05c9653` |

The source archive predates successful root staging; its claim matrix is a
historical pre-copy snapshot. The receipt remains `activation_allowed=false`,
`transport_connected=false`, `handoff_granted=false`, with no independent
decision. Private paths and artifacts remain operator-local. These hashes
identify records; they are not signatures or independent attestations.

| Governed run | Result |
| --- | --- |
| `run-1795054917828627000-2` | Stopped no-uplink bootstrap and refusal candidate |
| `run-1795055594387575000-2` | Review exposed mutable-path and caller-hash limits |
| `run-1795055667783550000-2` | Exact-manifest and custody refusal correction |
| `run-1795055924119824000-2` | Standalone copy-only recipe and unprivileged preparation |
| `run-1795056125166617000-2` | Owner-conducted exact copy-only review |
| `run-1795056192562276000-2` | Unanswered native request cancelled; no stage created |
| `run-1795056648095884000-2` | Inspect-only review packet and 88-test sweep |
| `run-1795151415539850000-2` | Attended protected copy and separate read-only verification |

Each phase used a proof-backed delegated approval. The native copy phase
closed with 39 events and one approval, not an independent host receipt from
the kernel. File edits, packaging, tests, native authentication, copying and
verification were executor work outside the mock preview handlers.

**Remaining gate at this checkpoint:** independently review the exact stopped
launch, protected custody, outside-peer observation and bounded measurement
scope before any VM trial. Successful staged-runtime admission, guest hold execution, connected
transport, attributable observation, protected time/generation and live-effect
admission remain unproven. Do not turn an inactive copy receipt into launch
authority, treat the socket as NAT evidence, or advance an unrelated roadmap
lane while the active gate remains unmet.

#### Attended Offline Hold And Cleanup

On December 7, the operator ran one separately authorized held-guest
observation on the same Mac. The exact candidate followed the historical
staging result above but had a new manifest and a locally ad-hoc-signed
VFKit build. Workflow OS accepted the new inactive copy receipt once; a
repeat submission returned the original commitment with no new receipt.
A separate AI reviewer checked the exact launch packet, including the
deadline recheck immediately before spawn. This was not independent human
assurance. The operator performed the native action outside the kernel;
the kernel did not execute it or generate a WorkReport.

The local capture exited zero and matched the operator's output. It
reported the guest held, the pinned VFKit stopped message, one TERM and
no KILL, child exit zero and reap, and confirmation that the owned group
was absent. The stop observation elapsed 5,046 ms. Transport and handoff
remained false. Local capture metadata put the attempt inside the
approved start window; that is not an authenticated clock measurement.

| Evidence | Binding |
| --- | --- |
| Seven-artifact manifest SHA-256 | `6c74811e78f29f25823119be25b58ca7ff673e0aba6cae1a9052f02375baa360` |
| Accepted copy commitment | `24c6d7bba972ed2e7c25e7c62b79d1ae5bb299f77774b7c07c86b33f8ea75981` |
| Bounded observation capture SHA-256 | `43e5eeacc9c24dcd07df5f7abc0fc440defe191a4347fff91447cff31616d598` |
| Governed observation | `run-1796708786661155000-2`; proof `presentation/815643a4ec0009f8`; terminal, 39 events, one approval, no retries or escalations |

The operator retains the raw capture and private paths. A digest is a
record identifier here, not an attestation. This is evidence of an exact
offline lifecycle, not proof of graceful teardown, hard VM lifetime,
zero egress, or attributable NAT and outside capture. It does not
qualify the intended host, authenticate UTC, establish generation
custody outside rollback, meet the deadline checklist, or authorize
provider activity. Preserve the spent attempt. Next, compare the
isolated preboot/NAT and outside capture proposal against the intended-host
criteria; do not repeat this trial unless a specific evidence gap warrants it.

#### Offline Routed Sink And Pre-Forwarding Refusals

A separate December 7 diskless Linux trial placed the workload, router and
receiving sink in three private namespaces joined only by two internal veth
links. It had no external NIC, NAT backend, shared host mounts or management
endpoint. IPv4 source translation occurred only inside the synthetic routing
fixture; IPv6 used static neighbor entries for its known veth peers.

Missing sink observation and changed rules each refused while forwarding
was disabled. Restoring the exact rules and zero baseline allowed one IPv4
request from the translated source and one IPv6 request from the expected
workload source to reach the sink. The sink saw zero denied requests; the
router counted one IPv4 and one IPv6 denial at each of forwarding and local
input. Forwarding was disabled before terminal counter verification. Guest
exit was zero; the VFKit process was reaped and its group was absent.

| Evidence | Binding |
| --- | --- |
| Diskless image SHA-256 | `8a894fda128c8eb87d831fa416b702244c275165aafe23514f4ebb3b6ea3eb2e` |
| Local serial capture SHA-256 | `5786765d7eea3d92b65bcda93b475872ca81c40571c183ec24d591ba91a56e75` |
| Governed native trial | `run-1796709900366794000-2`; proof `presentation/83e279cec23ac7ad`; terminal with one approval, no retries or escalations |

This proves the named controls in the exact local fixture. It does not
prove dynamic neighbor discovery, enforcement during concurrent privileged
rule changes, independently managed capture custody or coverage of a live
carrier, MAC NAT, time or generation qualification, or any external
effect. The kernel did not launch VFKit or collect an automatic WorkReport.
No runtime scripts, private captures or operator paths are distributed here.

Do not repeat the same fixture for stronger claims. Select an exact managed
boundary with observation that covers both host-local and forwarded traffic
before the carrier can forward, pin its ownership and capture configuration,
and require separate review before enabling it. The audited inherited-FD
carrier alone is not an observer or policy-readiness gate. Preserve the
published-preview and cross-harness sequence.

### Designated VM Framed Notification Result

[PR #915](https://github.com/rcs2153/workflow-os/pull/915) merged at
`878c168437d2111200ca0da3f1039f52126c28bd`, tree
`46b416c56de031ddec77ad70d5ab9b1364a870c9`. All ten checks passed,
including separate-identity rehearsals on
[Linux](https://github.com/rcs2153/workflow-os/actions/runs/42997681506/job/130445742732)
and [macOS](https://github.com/rcs2153/workflow-os/actions/runs/42997681506/job/130445742805).
The [exact-main ARM64 fixture build](https://github.com/rcs2153/workflow-os/actions/runs/43000033792)
produced artifact `13846295251`. The Actions ZIP digest, archive and input
checksums, source tree, launcher bytes, and tracked fixture contents verified
on the Mac. The AArch64 worker SHA-256
`b1e0e69a80c7deec87108bab9fcf31f8041657e4a7f644c841e75c7b8c2405cc`
matched after protected staging on the designated offline VM.

The existing isolated launcher exercised the new frame intake through the
distinct receipt producer and the replacement Core. The rehearsal passed:
one fixture effect survived lost acknowledgement, the replacement recovered
it without resending, and terminal replay required no provider inputs.
The VM run checked this composition; the malformed-frame matrix remains
focused test evidence, not an independent VM ingress test. A first transfer
stopped before protected staging on unexpected archive metadata and left no
files; the plain two-file retry passed. The firewall hash matched before
and after, and no worker, upload, protected bundle or temporary designation
remained. The private transcript SHA-256 is
`20c10468843bb0d54c51ab59e3c11980af6fda4c7b5a584df9061ab148f6b6e9`.

Governed run `run-1794391228794696000-2` closed with 39 events, one
proof-backed approval `approval/run-1794391228794696000-2/composition-approved`,
and no retries or escalations in the kernel. Build, transfer and guest
execution were operator work outside preview handlers. Guest archive-time
warnings do not qualify its clock. There was no public listener, real
installation access, provider call, live grant or dispatch. This is not
independent assurance or a change to the live-admission decision.

## Delivery And Tests

1. Implement live authority issuance and atomic reservation in Core with an
   injected, non-network transport. Test exactly one dispatch right under
   two concurrent replacements; reject wrong principal, fixture grant, target
   or body drift, revoked or expired grant, stale proof or window, changed
   evidence, terminal run, and conflicting operation. Fault-inject before
   commit and after commit before return; assert no orphan writes and no
   replay dispatch right respectively.
2. Implement explicit dispatch and recovery against the same reservation.
   Inject provider acceptance followed by local acknowledgement loss, and
   prove recovery observes one exact effect without a second call to the write
   transport. Test absent, ambiguous, mismatched, unauthorized and unavailable
   observations; none produces successful proof or permits another dispatch.
   Verify stable public record reconstruction without local store access.
3. Add the narrow public CLI and Desktop tool for synthetic transport first.
   Verify redaction, rejection before transport, tool isolation, and the
   bounded result through the actual replacement harness. Collect recovery
   turns, lookups, latency, interruptions and token counts when available.
4. Only after implementation and focused security review, seek separate
   explicit approval for an exact maintainer-owned disposable target, scoped
   authentication, bounded execution window, and independent reviewer.
   Preserve interruption before dispatch and after provider acceptance, and
   reconcile without retrying the effect. Do not claim production readiness or
   broad cross-harness exactly-once behavior.
