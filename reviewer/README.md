# Separate Reviewer Linux Reproduction

Non-release, push-only trial branch. Do not PR, merge, publish or rebuild the
candidate. Local preparation is not execution evidence. A parent scope check
must approve the exact ready commit before its single remote push.

Base: 0a244b36781ec42f0ac76e70b8f1270a60314917.
Only branch: codex/preview-linux-reviewer-reproduction-08798a0a.
Only event: push to that exact branch; the job admits attempt one only.

The candidate is fixed in candidate.json. Collection/extraction are reused
from the maintained prior transport implementation, not its runtime verdict.
The runtime probe is ported from this separate reviewer's independently
authored native Mac rerun; it does not reuse the prior maintainer Linux probe.
compare-migration.py is the separate reviewer's canonical payload comparator.

The built-in job GITHUB_TOKEN has actions:read and contents:read and is exposed
only to collection. API authorization is not forwarded to blob storage.
Fresh extraction validates exact source, archive, evidence and binary digests
and regular-file allowlists before any candidate execution.

The candidate runs as the unprivileged runner user inside a separate network
namespace. The probe verifies Linux/x64 and loopback-only interfaces before
launch. Every child receives an explicit credential-free environment.
No candidate or access bytes are included in the upload allowlist.

The fresh Node/Python fixtures exercise preserved agent guidance, real report
and authoritative check identity, exact state/event replay, report-bearing
SQLite staging/activation and canonical payload comparison, emitted mock
aggregate/authored approvals and separate denials, installer refusal and
state-preserving uninstall. Mock completion is not real repository work.

Outputs are bounded synthetic transcripts, canonical reports/events,
snapshots/digests and results only. They remain under out/reviewer-reproduction.
Errors must fail the job; no candidate retry loop is present. The supported
tests do not claim hostile-runner containment or prevent a deliberately
malicious binary from exploiting the trusted hosted runner user.

This is separate reviewer-authored execution on the shared maintainer account
and GitHub infrastructure, not external-human or independent-infrastructure
assurance. Automated timings are not cold human usability. No release
admission, publication or third-party notification is authorized.

Local checks (network-free; never override the native guard):

```sh
node --test reviewer/reviewer.test.mjs
python3 -B reviewer/extract_test.py
python3 -B reviewer/migration_test.py
git diff --check
```

No native execution or download is part of these local checks. Parent closes
dg/review run-1795935110473960000-2 after inspection; this kit never starts,
approves or closes that parent run.
