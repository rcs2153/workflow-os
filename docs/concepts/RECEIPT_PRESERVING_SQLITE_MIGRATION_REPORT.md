# Receipt-Preserving SQLite Migration

This fixes the local migration blocker reproduced after a scaffolded
approval-governed run. It does not readmit or publish a preview artifact.

## Disposition

Keep governance-decision authority receipts in the source filesystem as
explicit, verified companion evidence. SQLite imports the ordered run
events and WorkReport as before. An unverified serialized claim does not
become a trusted receipt or acquire authority by passing migration.

Receipt-bearing inventories and plans use V2. The family hash covers the
exact stored address and bytes. Inventory checks the receipt's deterministic
identity and commitment and matches its run, workflow, approval reference,
event, timestamp and proof-marker commitment to the durable grant. Invalid,
unaddressable and duplicate records fail closed. The migration receipt retains
family counts and digests, not evidence payloads or source paths.

The CLI holds the shared filesystem writer guard across the approval operation
that can create this receipt. Staging uses the existing exclusive guard and
source recheck. Receipt-bearing activation also requires the original verified
filesystem state, as selected by the same project and state directory.
Post-activation evidence lookup checks the retained family commitment against
the persisted migration receipt and matches the migrated SQLite grant event.
Receipt-free inventory/plan fingerprints and existing V1 activation remain
unchanged. No SQLite schema change or move of the filesystem state is required.

## Verification

The adopter regression scaffolds a project, persists first-run evidence,
grants both approvals, and migrates the completed report and event history.
It checks migration and activation, exact retry after receipt output loss,
companion presence, byte drift before and after activation, duplicate and
wrong-address refusal, bounded diagnostics, writer contention, and evidence
recovery without a new grant. Existing migration model and CLI tests retain
the pre-approval and legacy cases. PostgreSQL and hosted-specific receipt
contracts are distinct; this change neither maps these local approval
records to those contracts nor changes their storage. Their existing
conformance and recovery CI jobs remain required.

Governed by `dg/blocker` run `run-1795943812285920000-2`, approval
`approval/run-1795943812285920000-2/fix-approved`, presentation
`presentation/2011b26d28fa0fb6`. The executor performed code and documentation
edits, validation, and delivery outside the mock dogfood handlers. The
[preview denial](0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md#exact-pair-admission-decision)
remains binding for the old candidate pair.
