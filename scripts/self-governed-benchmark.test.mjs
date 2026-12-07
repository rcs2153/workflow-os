import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import test from "node:test";
import { join, resolve } from "node:path";

import {
  buildApprovalPresentationApproveCommand,
  buildApprovalPresentationPersistCommand,
  buildWorkflowCommand,
  containsSecretLike,
  discoverApprovalPresentationProof,
  displayCommand,
  parseArgs,
  phaseApprovalNonScope,
} from "./self-governed-benchmark.mjs";

const repoRoot = resolve(new URL("..", import.meta.url).pathname);
const helperScript = join(repoRoot, "scripts", "self-governed-benchmark.mjs");
const nodeBin = process.execPath;

test("aggregate check builds the debug kernel before dogfood helper tests", () => {
  const packageJson = JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8"));
  const ciWorkflow = readFileSync(join(repoRoot, ".github", "workflows", "ci.yml"), "utf8");

  assert.equal(
    packageJson.scripts["build:check-kernel"],
    "cargo build -p workflow-cli --bin workflow-os",
  );
  assert.match(packageJson.scripts.check, /^npm run build:check-kernel && /);
  assert.match(packageJson.scripts.check, /npm run check:dogfood/);
  assert.match(
    ciWorkflow,
    /fresh-checkout-aggregate-check:[\s\S]*?uses: actions\/checkout@v4\n\s+with:\n\s+fetch-depth: 0/,
  );
});

function approvalPresentationRunDir(stateDir, runId) {
  const encodedRunId = createHash("sha256").update(runId).digest("hex");
  return join(stateDir, "approval_presentations", "records", encodedRunId);
}

test("start dry-run builds expected dogfood command shape", () => {
  const parsed = parseArgs([
    "start",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
    "--run-id",
    "run/dogfood-test",
  ]);
  const command = buildWorkflowCommand(parsed, "target/debug/workflow-os");

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
    "--mock-all-local-skills",
    "run",
    "dg/d",
    "--run-id",
    "run/dogfood-test",
  ]);
});

test("phase-start dry-run maps implementation phase to dg implement workflow", () => {
  const parsed = parseArgs([
    "phase-start",
    "--phase",
    "implementation",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
    "--run-id",
    "run/governed-phase-test",
  ]);
  const command = buildWorkflowCommand(parsed, "target/debug/workflow-os");

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
    "--mock-all-local-skills",
    "run",
    "dg/implement",
    "--run-id",
    "run/governed-phase-test",
  ]);
});

test("phase-start dry-run prints explicit approval boundary without approving", () => {
  const result = runHelper([
    "phase-start",
    "--phase",
    "review",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /workflow_id: dg\/review/);
  assert.match(result.stdout, /approval_policy: explicit_human_approval_required/);
  assert.match(result.stdout, /approval_outcome: not_requested/);
  assert.match(result.stdout, /approval_reason: approved-review-phase/);
  assert.match(result.stdout, /runner_boundary: governance coordination only/);
  assert.match(result.stdout, /approval_handoff_required: true/);
  assert.match(result.stdout, /approval_handoff:/);
  assert.match(result.stdout, /  workflow_id: dg\/review/);
  assert.match(result.stdout, /  run_id: <run-id-after-start>/);
  assert.match(result.stdout, /  approval_id: <approval-id-after-start>/);
  assert.match(result.stdout, /  approval_presentation_proof: not_persisted/);
  assert.match(result.stdout, /  status: NotRequestedDryRun/);
  assert.match(result.stdout, /  approval_reason: approved-review-phase/);
  assert.match(result.stdout, /  work_summary: <work-summary-required>/);
  assert.match(result.stdout, /  approved_scope: <approved-scope-required>/);
  assert.match(result.stdout, /  strict_non_goals: .*hidden approvals/);
  assert.match(result.stdout, /  expected_touched_surfaces: <expected-touched-surfaces-required>/);
  assert.match(result.stdout, /  validation_required: <validation-required>/);
  assert.match(result.stdout, /  why_now: <why-now-required>/);
  assert.match(result.stdout, /  approval_allows: proceed with the maintainer review phase only/);
  assert.match(result.stdout, /  approval_does_not_allow: .*hidden approvals/);
  assert.match(result.stdout, /  next_action_after_approval: run phase-start without --dry-run/);
  assert.match(result.stdout, /  redaction_note: approval command display redacts the approval reason/);
  assert.match(result.stdout, /  agent_instruction: relay this complete approval_handoff block/);
  assert.match(result.stdout, /copy_safe_approval_request_required: true/);
  assert.match(result.stdout, /copy_safe_approval_request:/);
  assert.match(result.stdout, /Governed approval required before proceeding\./);
  assert.match(result.stdout, /    approval_handoff:/);
  assert.match(result.stdout, /      workflow_id: dg\/review/);
  assert.match(result.stdout, /      run_id: <run-id-after-start>/);
  assert.match(result.stdout, /      approval_id: <approval-id-after-start>/);
  assert.match(result.stdout, /      approval_presentation_proof: not_persisted/);
  assert.match(
    result.stdout,
    /agent_instruction: preserve this complete block in the final approval request/,
  );
  assert.match(result.stdout, /Please approve this governed phase if you want me to proceed\./);
  assert.match(result.stdout, /end: copy_safe_approval_request/);
  assert.doesNotMatch(result.stdout, / approve .*--reason /);
  assert.doesNotMatch(result.stdout, /approval_presentation_persisted: true/);
});

test("ordinary governed phases keep schema changes outside approval scope", () => {
  assert.match(phaseApprovalNonScope("implementation"), /, schema changes,/);
  assert.doesNotMatch(
    phaseApprovalNonScope("implementation"),
    /outside the explicitly approved spec-field scope/,
  );
});

test("spec-field phase permits only explicitly approved schema scope", () => {
  const nonScope = phaseApprovalNonScope("spec-field-operationalization");

  assert.doesNotMatch(nonScope, /, schema changes,/);
  assert.match(nonScope, /schema changes outside the explicitly approved spec-field scope/);

  const result = runHelper([
    "phase-start",
    "--phase",
    "spec-field-operationalization",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /workflow_id: dg\/spec-field-operationalization/);
  assert.match(
    result.stdout,
    /approval_does_not_allow: .*schema changes outside the explicitly approved spec-field scope/,
  );
  assert.doesNotMatch(result.stdout, /approval_does_not_allow:.*, schema changes,/);
});

test("phase-start builds bounded approval presentation persistence command", () => {
  const parsed = parseArgs([
    "phase-start",
    "--phase",
    "implementation",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
    "--work-summary",
    "Implement dogfood runner presentation proof persistence.",
    "--approved-scope",
    "Update helper, focused tests, and docs only.",
    "--strict-non-goals",
    "No automatic approvals, writes, schemas, or release posture changes.",
    "--expected-touched-surfaces",
    "scripts/self-governed-benchmark.mjs, tests, docs.",
    "--validation-required",
    "npm run test:dogfood-helper; npm run check:docs.",
    "--why-now",
    "Accepted persistence plan requires durable presentation proof.",
  ]);
  const command = buildApprovalPresentationPersistCommand(
    "target/debug/workflow-os",
    parsed.options,
    "implementation",
    {
      runId: "run/dogfood-test",
      approvalId: "approval/run-dogfood-test/implementation-approved",
    },
    {
      workSummary: parsed.options.workSummary,
      approvedScope: parsed.options.approvedScope,
      strictNonGoals: parsed.options.strictNonGoals,
      expectedTouchedSurfaces: parsed.options.expectedTouchedSurfaces,
      validationRequired: parsed.options.validationRequired,
      whyNow: parsed.options.whyNow,
    },
  );

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
    "dogfood",
    "approval-presentation",
    "persist",
    "--run-id",
    "run/dogfood-test",
    "--approval-id",
    "approval/run-dogfood-test/implementation-approved",
    "--phase",
    "implementation",
    "--work-summary",
    "Implement dogfood runner presentation proof persistence.",
    "--approved-scope",
    "Update helper, focused tests, and docs only.",
    "--strict-non-goals",
    "No automatic approvals, writes, schemas, or release posture changes.",
    "--expected-touched-surfaces",
    "scripts/self-governed-benchmark.mjs, tests, docs.",
    "--validation-required",
    "npm run test:dogfood-helper; npm run check:docs.",
    "--why-now",
    "Accepted persistence plan requires durable presentation proof.",
    "--presented-by",
    "user/dogfood-reviewer",
  ]);
});

test("phase-start builds proof-enforced approval command with presentation id", () => {
  const parsed = parseArgs([
    "phase-start",
    "--phase",
    "implementation",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);
  const command = buildApprovalPresentationApproveCommand(
    "target/debug/workflow-os",
    parsed.options,
    {
      runId: "run/dogfood-test",
      approvalId: "approval/run-dogfood-test/implementation-approved",
    },
    {
      presentationId: "presentation/1234abcd5678ef90",
      contentHash: "1234abcd",
    },
    "approved-implementation-phase",
  );

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
    "--mock-all-local-skills",
    "dogfood",
    "approval-presentation",
    "approve",
    "--run-id",
    "run/dogfood-test",
    "--approval-id",
    "approval/run-dogfood-test/implementation-approved",
    "--presentation-id",
    "presentation/1234abcd5678ef90",
    "--max-presentation-age-ms",
    "86400000",
    "--actor",
    "user/dogfood-reviewer",
    "--reason",
    "approved-implementation-phase",
  ]);
});

test("repo agent instructions require preserving approval handoff blocks", () => {
  const instructions = readFileSync(join(repoRoot, "AGENTS.md"), "utf8");

  assert.match(instructions, /approval_handoff_required: true/);
  assert.match(instructions, /complete `approval_handoff` block/);
  assert.match(instructions, /Do not replace it with vague prose/);
  assert.match(instructions, /final response must include the complete handoff block/);
  assert.match(instructions, /Do not ask for approval from an underspecified governed phase handoff/);
  assert.match(instructions, /concrete work being approved/);
  assert.match(instructions, /copy_safe_approval_request_required: true/);
  assert.match(instructions, /copy-safe approval request/);
  assert.match(instructions, /final approval request/);
});

test("phase-start live mode fails closed when work context is missing", () => {
  const result = runHelper([
    "phase-start",
    "--phase",
    "implementation",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.work_context_missing/);
  assert.doesNotMatch(result.stdout, /approval_handoff_required: true/);
});

test("live phase-start rejects no-build even when a binary exists", async () => {
  const fixture = await createFreshnessFixture();
  try {
    const result = runFixtureHelper(fixture.root, [
      "phase-start",
      "--phase",
      "blocker",
      "--no-build",
      ...materialWorkContextArgs(),
    ]);

    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /dogfood\.helper\.kernel_freshness_required/);
    assert.match(result.stderr, /rebuilding workflow-os from the current checkout/);
    assert.equal(readFixtureLog(fixture.kernelLog), "");
    assert.equal(readFixtureLog(fixture.cargoLog), "");
  } finally {
    await rm(fixture.root, { recursive: true, force: true });
  }
});

test("live phase-start rebuilds even when the binary already exists", async () => {
  const fixture = await createFreshnessFixture();
  try {
    const result = runFixtureHelper(fixture.root, [
      "phase-start",
      "--phase",
      "blocker",
      ...materialWorkContextArgs(),
    ]);

    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /kernel_freshness: rebuilt_from_current_checkout/);
    assert.match(readFixtureLog(fixture.cargoLog), /build -p workflow-cli --bin workflow-os/);
    assert.match(readFixtureLog(fixture.kernelLog), / validate$/m);
    assert.match(readFixtureLog(fixture.kernelLog), / run dg\/blocker$/m);
    const events = readFixtureLog(fixture.eventLog).trim().split("\n");
    assert.equal(events.length, 4);
    assert.equal(events[0], "cargo build -p workflow-cli --bin workflow-os");
    assert.match(events[1], /^kernel .* validate$/);
    assert.match(events[2], /^kernel .* --mock-all-local-skills run dg\/blocker$/);
    assert.match(events[3], /^kernel .* dogfood approval-presentation persist /);
  } finally {
    await rm(fixture.root, { recursive: true, force: true });
  }
});

test("failed live phase build creates no governed run or approval state", async () => {
  const fixture = await createFreshnessFixture({ cargoExitCode: 17 });
  try {
    const result = runFixtureHelper(fixture.root, [
      "phase-start",
      "--phase",
      "blocker",
      ...materialWorkContextArgs(),
    ]);

    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /dogfood\.helper\.command_failed/);
    assert.match(result.stderr, /workflow-os build failed with status 17/);
    assert.match(readFixtureLog(fixture.cargoLog), /build -p workflow-cli --bin workflow-os/);
    assert.equal(readFixtureLog(fixture.kernelLog), "");
  } finally {
    await rm(fixture.root, { recursive: true, force: true });
  }
});

test("phase-start dry-run prints supplied bounded work context before approval handoff", () => {
  const result = runHelper([
    "phase-start",
    "--phase",
    "implementation",
    "--dry-run",
    "--no-build",
    "--work-summary",
    "Implement governed approval work-summary handoff fields.",
    "--approved-scope",
    "Update repo-local dogfood phase runner and focused tests only.",
    "--strict-non-goals",
    "No runtime approval semantic changes, schemas, writes, or artifacts.",
    "--expected-touched-surfaces",
    "scripts/self-governed-benchmark.mjs, tests, docs.",
    "--validation-required",
    "npm run test:dogfood-helper; npm run check:docs; git diff --check.",
    "--why-now",
    "P0 approval work-summary bug blocks meaningful dogfood approvals.",
  ]);

  assert.equal(result.status, 0);
  assert.match(
    result.stdout,
    /work_summary: Implement governed approval work-summary handoff fields\./,
  );
  assert.match(
    result.stdout,
    /approved_scope: Update repo-local dogfood phase runner and focused tests only\./,
  );
  assert.match(
    result.stdout,
    /strict_non_goals: No runtime approval semantic changes, schemas, writes, or artifacts\./,
  );
  assert.match(
    result.stdout,
    /approval_does_not_allow: No runtime approval semantic changes, schemas, writes, or artifacts\./,
  );
  assert.doesNotMatch(
    result.stdout,
    /approval_does_not_allow: hidden approvals, automatic approvals/,
  );
  assert.match(result.stdout, /expected_touched_surfaces: scripts\/self-governed-benchmark\.mjs/);
  assert.match(result.stdout, /validation_required: npm run test:dogfood-helper/);
  assert.match(result.stdout, /why_now: P0 approval work-summary bug/);
});

test("phase-start rejects secret-like work context without leaking value", () => {
  const secret = "token-sk-work-summary";
  const result = runHelper([
    "phase-start",
    "--phase",
    "implementation",
    "--dry-run",
    "--no-build",
    "--work-summary",
    secret,
  ]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.usage/);
  assert.doesNotMatch(result.stderr, new RegExp(secret));
  assert.doesNotMatch(result.stdout, new RegExp(secret));
});

test("phase-start requires a known phase without echoing unsupported value", () => {
  const secret = "token-sk-bad-phase";
  const result = runHelper([
    "phase-start",
    "--phase",
    secret,
    "--dry-run",
    "--no-build",
  ]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.usage/);
  assert.doesNotMatch(result.stderr, new RegExp(secret));
  assert.doesNotMatch(result.stdout, new RegExp(secret));
});

test("phase-start dry-run displays bounded approval reason while preserving command redaction", () => {
  const result = runHelper([
    "phase-start",
    "--phase",
    "implementation",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /approval_reason: approved-implementation-phase/);
  assert.match(result.stdout, /approval_handoff_required: true/);
  assert.doesNotMatch(result.stdout, /--reason approved-implementation-phase/);
});

test("phase-start rejects secret-like run id without leaking value", () => {
  const secret = "token-sk-bad-run-id";
  const result = runHelper([
    "phase-start",
    "--phase",
    "implementation",
    "--run-id",
    secret,
    "--dry-run",
    "--no-build",
  ]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.usage/);
  assert.doesNotMatch(result.stderr, new RegExp(secret));
  assert.doesNotMatch(result.stdout, new RegExp(secret));
});

test("phase-close dry-run prints status and inspect commands", () => {
  const result = runHelper([
    "phase-close",
    "run/governed-phase-test",
    "--phase",
    "implementation",
    "--dry-run",
    "--no-build",
    "--state-dir",
    "/tmp/workflow-os-governed-phase-state",
  ]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /workflow_id: dg\/implement/);
  assert.match(result.stdout, /status_command: .* --json status run\/governed-phase-test/);
  assert.match(result.stdout, /inspect_command: .* --json inspect run\/governed-phase-test/);
  assert.match(result.stdout, /next_action: run without --dry-run/);
});

test("phase-close proof discovery reports matching proof record with bounded fields", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-proof-"));
  try {
    const recordsDir = approvalPresentationRunDir(tempRoot, "run/proof-test");
    mkdirSync(recordsDir, { recursive: true });
    writeFileSync(
      join(recordsDir, "record.json"),
      JSON.stringify({
        presentation_id: "presentation/1234abcd5678ef90",
        run_id: "run/proof-test",
        approval_id: "approval/run-proof-test/implementation-approved",
        content_hash: "1234abcd5678ef901234abcd5678ef90",
      }),
    );

    const proof = discoverApprovalPresentationProof(
      { stateDir: tempRoot },
      "run/proof-test",
      {
        approvals: 1,
        events: [{ kind: "ApprovalGranted" }],
      },
    );

    assert.equal(proof.status, "proof_record_present_granted_approval_seen");
    assert.equal(proof.records, 1);
    assert.equal(proof.presentationId, "presentation/1234abcd5678ef90");
    assert.equal(proof.contentHash, "1234abcd5678ef901234abcd5678ef90");
    assert.equal(proof.approvalId, "approval/run-proof-test/implementation-approved");
    assert.equal(proof.eventMarker, "not_available");
    assert.match(proof.note, /does not yet expose/);
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("phase-close proof discovery reports absent proof store without leaking paths", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-no-proof-"));
  try {
    const proof = discoverApprovalPresentationProof({ stateDir: tempRoot }, "run/no-proof", {
      events: [],
    });

    assert.equal(proof.status, "no_proof_record_store");
    assert.equal(proof.records, 0);
    assert.equal(proof.eventMarker, "not_available");
    assert.doesNotMatch(proof.note, new RegExp(tempRoot));
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("phase-close proof discovery reports proof-enforced event marker when inspect exposes marker", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-proof-marker-"));
  try {
    const recordsDir = approvalPresentationRunDir(tempRoot, "run/proof-marker-test");
    mkdirSync(recordsDir, { recursive: true });
    writeFileSync(
      join(recordsDir, "record.json"),
      JSON.stringify({
        presentation_id: "presentation/1234abcd5678ef90",
        run_id: "run/proof-marker-test",
        approval_id: "approval/run-proof-marker-test/implementation-approved",
        content_hash: "1234abcd5678ef901234abcd5678ef90",
      }),
    );

    const proof = discoverApprovalPresentationProof(
      { stateDir: tempRoot },
      "run/proof-marker-test",
      {
        approvals: 1,
        events: [
          {
            kind: "ApprovalGranted",
            approval_proof_marker: { status: "present" },
          },
        ],
      },
    );

    assert.equal(proof.status, "proof_enforced");
    assert.equal(proof.records, 1);
    assert.equal(proof.eventMarker, "present");
    assert.match(proof.note, /exposes a presentation proof marker/);
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("phase-close proof discovery treats multiple matching records as ambiguous", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-ambiguous-proof-"));
  try {
    const recordsDir = approvalPresentationRunDir(tempRoot, "run/ambiguous-proof");
    mkdirSync(recordsDir, { recursive: true });
    for (const bucket of ["a", "b"]) {
      writeFileSync(
        join(recordsDir, `record-${bucket}.json`),
        JSON.stringify({
          presentation_id: `presentation/${bucket}234abcd5678ef90`,
          run_id: "run/ambiguous-proof",
          approval_id: "approval/run-ambiguous-proof/implementation-approved",
          content_hash: `${bucket}234abcd5678ef901234abcd5678ef90`,
        }),
      );
    }

    const proof = discoverApprovalPresentationProof(
      { stateDir: tempRoot },
      "run/ambiguous-proof",
      {
        approvals: 1,
        events: [{ kind: "ApprovalGranted" }],
      },
    );

    assert.equal(proof.status, "proof_record_ambiguous");
    assert.equal(proof.records, 2);
    assert.equal(proof.presentationId, undefined);
    assert.match(proof.note, /multiple approval presentation records/);
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("phase-close proof discovery resolves one run beyond 250 unrelated records", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-scaled-proof-"));
  try {
    for (let index = 0; index < 251; index += 1) {
      const runId = `run/unrelated-${index}`;
      const recordsDir = approvalPresentationRunDir(tempRoot, runId);
      mkdirSync(recordsDir, { recursive: true });
      writeFileSync(
        join(recordsDir, "record.json"),
        JSON.stringify({
          presentation_id: `presentation/unrelated-${index}`,
          run_id: runId,
          approval_id: `approval/unrelated-${index}`,
          content_hash: `unrelated-${index}`,
        }),
      );
    }

    const targetRunId = "run/scaled-proof-target";
    const targetRecordsDir = approvalPresentationRunDir(tempRoot, targetRunId);
    mkdirSync(targetRecordsDir, { recursive: true });
    writeFileSync(
      join(targetRecordsDir, "record.json"),
      JSON.stringify({
        presentation_id: "presentation/scaled-proof-target",
        run_id: targetRunId,
        approval_id: "approval/scaled-proof-target",
        content_hash: "scaled-proof-target-content-hash",
      }),
    );

    const proof = discoverApprovalPresentationProof(
      { stateDir: tempRoot },
      targetRunId,
      {
        approvals: 1,
        events: [
          {
            kind: "ApprovalGranted",
            approval_proof_marker: { status: "present" },
          },
        ],
      },
    );

    assert.equal(proof.status, "proof_enforced");
    assert.equal(proof.records, 1);
    assert.equal(proof.presentationId, "presentation/scaled-proof-target");
    assert.equal(proof.approvalId, "approval/scaled-proof-target");
    assert.equal(proof.eventMarker, "present");
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("phase-close proof discovery fails closed for an oversized target run bucket", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-phase-close-oversized-proof-"));
  try {
    const targetRunId = "run/oversized-proof-target";
    const targetRecordsDir = approvalPresentationRunDir(tempRoot, targetRunId);
    mkdirSync(targetRecordsDir, { recursive: true });
    for (let index = 0; index < 251; index += 1) {
      writeFileSync(
        join(targetRecordsDir, `record-${index}.json`),
        JSON.stringify({
          presentation_id: `presentation/oversized-${index}`,
          run_id: targetRunId,
          approval_id: `approval/oversized-${index}`,
          content_hash: `oversized-${index}`,
        }),
      );
    }

    const proof = discoverApprovalPresentationProof({ stateDir: tempRoot }, targetRunId);

    assert.equal(proof.status, "proof_record_read_error");
    assert.equal(proof.records, 250);
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("approve requires explicit reason", () => {
  const result = runHelper(["approve", "run/dogfood-test", "approval/test", "--dry-run"]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.usage/);
  assert.match(result.stderr, /approve requires --reason/);
});

test("operator receipt survives restart, does not block other runs, and is consumed once", async () => {
  const dir = await mkdtemp(join(tmpdir(), "workflow-os-operator-receipt-"));
  const id = "operator-receipt-fixture";
  const base = ["--project-dir", join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir", dir, "--json", "--mock-all-local-skills"];
  const cli = (...args) => spawnSync(join(repoRoot, "target", "debug", "workflow-os"), [...base, ...args],
    { cwd: repoRoot, encoding: "utf8" });
  const ok = (r) => {
    assert.equal(r.status, 0, r.stderr);
    return JSON.parse(r.stdout);
  };
  const prep = (runId, step, scope) => cli("dogfood", "approval-presentation", "persist",
    "--run-id", runId, "--approval-id", `approval/${runId}/${step}`,
    "--phase", step, "--work-summary", "Synthetic local evidence test only.",
    "--approved-scope", scope, "--strict-non-goals", "No copy or boot.",
    "--expected-touched-surfaces", "Synthetic local state.",
    "--validation-required", "Inspect exact receipt binding.", "--why-now", "Verify receipt wait continuity.");
  const approve = (runId, step, presentation) => cli("dogfood", "approval-presentation", "approve",
    "--run-id", runId, "--approval-id", `approval/${runId}/${step}`,
    "--presentation-id", presentation, "--max-presentation-age-ms", "86400000");
  const manifest = "a".repeat(64), receipt = "b".repeat(64), helper = "c".repeat(64);
  const report = { run_id: id, manifest, receipt, helper_sha256: helper, verified_artifacts: 7,
    stage: "/private/tmp/wos-bootstrap.synthetic", device: 1, inode: 2,
    helper: "/private/tmp/wos-offline-entry.synthetic/preimport_offline.py",
    helper_device: 1, helper_inode: 3,
    activation_allowed: false, transport_connected: false, handoff_granted: false };
  const file = join(dir, "operator.json");
  const submit = (input) => {
    writeFileSync(file, JSON.stringify(input));
    return cli("dogfood", "operator-receipt", "submit", "--run-id", id, "--receipt-file", file);
  };
  try {
    assert.equal(ok(cli("run", "dg/operator-receipt", "--run-id", id)).status, "WaitingForApproval");
    assert.match(cli("approve", id, `approval/${id}/copy-authorized`).stderr, /specialized_path_required/);
    const proof = ok(prep(id, "copy-authorized", `operator-receipt-v1 ${manifest} ${receipt} ${helper}`));
    const approved = ok(approve(id, "copy-authorized", proof.presentation_id));
    assert.equal(approved.status, "waiting_for_operator_receipt");
    assert.equal(approved.copy_presentation_id, proof.presentation_id);
    assert.match(approved.required_evidence, /Final verification JSON/);
    // All CLI calls are new processes; neither rewind nor reconstruct from chat.
    assert.deepEqual(ok(cli("next-action", id)), approved);
    assert.deepEqual(ok(cli("status", id)), approved);
    assert.deepEqual(ok(cli("run", "dg/operator-receipt", "--run-id", id)), approved);
    assert.equal(approved.copy_replay_allowed, false);
    assert.equal(approved.blocks_other_work, false);
    assert.equal(approved.terminal, false);
    assert.equal(approved.boot_authorized, false);
    const beforeRead = cli("inspect", id).stdout;
    const next = runHelper(["next-action", id, "--state-dir", dir, "--no-build"]);
    assert.equal(next.status, 0, next.stderr);
    assert.match(next.stdout, /^blocks_other_work: false$/m);
    assert.match(next.stdout, /^copy_replay_allowed: false$/m);
    assert.match(next.stdout, /^status: waiting_for_operator_receipt$/m);
    assert.match(next.stdout, /^terminal: false$/m);
    assert.equal(cli("inspect", id).stdout, beforeRead);
    const pending = runHelper(["phase-close", id, "--phase", "operator-receipt", "--state-dir", dir, "--no-build"]);
    assert.equal(pending.status, 3, pending.stderr);
    assert.match(pending.stdout, /phase_closed: false[\s\S]*blocks_other_work: false/);
    assert.doesNotMatch(pending.stdout, /governed_phase_close_summary: true/);

    const before = cli("inspect", id).stdout;
    for (const [input, status] of [
      [{ manifest: "d".repeat(64), receipt }, "different_candidate"],
      [{ manifest, receipt }, "current_manifest_incomplete_or_mismatched"],
      [{ ...report, helper_sha256: "e".repeat(64) }, "current_manifest_incomplete_or_mismatched"],
      [report, "matches_pending_binding"],
    ]) {
      writeFileSync(file, JSON.stringify(input));
      const comparison = runHelper(["check-receipt", id, file, "--state-dir", dir, "--no-build"]);
      assert.equal(comparison.status, 0, comparison.stderr);
      const result = JSON.parse(comparison.stdout.trim().split("\n").at(-1));
      assert.equal(result.status, status);
      assert.equal(result.observed_manifest, input.manifest);
      assert.equal(result.expected_manifest, manifest);
      assert.equal(result.copy_presentation_id, proof.presentation_id);
      assert.equal(result.copy_replay_allowed, false);
      assert.equal(result.receipt_consumed, false);
      assert.equal(result.boot_authorized, false);
    }
    assert.equal(cli("inspect", id).stdout, before);
    assert.match(cli("approve", id, `approval/${id}/operator-receipt`).stderr, /specialized_path_required/);
    assert.match(approve(id, "operator-receipt", proof.presentation_id).stderr, /specialized_path_required/);
    assert.match(prep(id, "operator-receipt", "Unrelated proof.").stderr, /specialized_path_required/);
    for (const wrong of [{ ...report, receipt: "d".repeat(64) }, { ...report, run_id: "another-run" },
      { ...report, activation_allowed: true }, { ...report, transport_connected: true }]) {
      assert.match(submit(wrong).stderr, /dogfood\.operator_receipt\.invalid/);
    }
    assert.equal(cli("inspect", id).stdout, before);
    const unrelated = "unrelated-review-fixture";
    const other = ok(cli("run", "dg/review", "--run-id", unrelated));
    assert.equal(other.status, "WaitingForApproval");
    assert.equal(ok(cli("approve", unrelated, `approval/${unrelated}/review-scope-approved`)).status, "Completed");
    assert.equal(ok(cli("status", id)).status, "waiting_for_operator_receipt");

    assert.deepEqual(
      (({ status, run_id, boot_authorized, already_recorded }) =>
        ({ status, run_id, boot_authorized, already_recorded }))(ok(submit(report))),
      { status: "completed", run_id: id, boot_authorized: false, already_recorded: false },
    );
    const after = cli("inspect", id).stdout;
    assert.equal(ok(submit(report)).already_recorded, true);
    assert.match(submit({ ...report, inode: 4 }).stderr, /dogfood\.operator_receipt\.invalid/);
    assert.equal(cli("inspect", id).stdout, after);
    const events = JSON.parse(after).events;
    assert.equal(events.filter((event) => event.kind === "RunCompleted").length, 1);
    assert.equal(events.filter((event) => event.kind === "ApprovalGranted").length, 2);
    const closed = runHelper(["phase-close", id, "--phase", "operator-receipt", "--state-dir", dir, "--no-build"]);
    assert.equal(closed.status, 0, closed.stderr);
    assert.match(closed.stdout, /governed_phase_close_summary: true/);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});

test("status dry-run builds expected dogfood command shape", () => {
  const parsed = parseArgs([
    "status",
    "run/dogfood-test",
    "--dry-run",
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
  ]);
  const command = buildWorkflowCommand(parsed, "target/debug/workflow-os");

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
    "status",
    "run/dogfood-test",
  ]);
});

test("inspect dry-run builds expected dogfood command shape", () => {
  const parsed = parseArgs([
    "inspect",
    "run/dogfood-test",
    "--dry-run",
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
  ]);
  const command = buildWorkflowCommand(parsed, "target/debug/workflow-os");

  assert.deepEqual(command, [
    "target/debug/workflow-os",
    "--project-dir",
    join(repoRoot, "dogfood", "workflow-os-self-governance"),
    "--state-dir",
    "/tmp/workflow-os-self-governance-state",
    "inspect",
    "run/dogfood-test",
  ]);
});

test("approve dry-run redacts reason in displayed command", () => {
  const result = runHelper([
    "approve",
    "run/dogfood-test",
    "approval/test",
    "--reason",
    "reviewed-governance-task",
    "--dry-run",
    "--no-build",
  ]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /<redacted-reason>/);
  assert.doesNotMatch(result.stdout, /reviewed-governance-task/);
});

test("secret-like approval metadata is rejected without leaking value", () => {
  const secret = "token-sk-test-secret-value";
  const result = runHelper([
    "approve",
    "run/dogfood-test",
    "approval/test",
    "--reason",
    secret,
    "--dry-run",
  ]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.usage/);
  assert.doesNotMatch(result.stderr, new RegExp(secret));
  assert.doesNotMatch(result.stdout, new RegExp(secret));
});

test("commands output describes helper boundary", () => {
  const result = runHelper(["commands"]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /repo-local development helper only/);
  assert.match(result.stdout, /no automatic approval/);
  assert.match(result.stdout, /phase-start/);
  assert.match(result.stdout, /implementation\s+-> dg\/implement/);
  assert.match(result.stdout, /no hidden approval/);
});

test("prompt output preserves benchmark boundary", () => {
  const result = runHelper(["prompt"]);

  assert.equal(result.status, 0);
  assert.match(result.stdout, /Agent executes\. Workflow OS governs\./);
  assert.match(result.stdout, /Treat approval checkpoints as mandatory/);
  assert.match(result.stdout, /Do not invent run IDs/);
});

test("display command redacts reason values", () => {
  const display = displayCommand([
    join(repoRoot, "target", "debug", "workflow-os"),
    "approve",
    "run/dogfood-test",
    "approval/test",
    "--reason",
    "reviewed-governance-task",
  ]);

  assert.match(display, /\.\/target\/debug\/workflow-os/);
  assert.doesNotMatch(display, new RegExp(repoRoot));
  assert.match(display, /<redacted-reason>/);
  assert.doesNotMatch(display, /reviewed-governance-task/);
});

test("secret-like helper values are detected", () => {
  assert.equal(containsSecretLike("normal governance reason"), false);
  assert.equal(containsSecretLike("private_key=abc123"), true);
  assert.equal(containsSecretLike("sk-test-value"), true);
});

test("unsupported command error does not echo arbitrary command text", () => {
  const secret = "token-sk-unknown-command";
  const result = runHelper([secret]);

  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /dogfood\.helper\.unsupported/);
  assert.doesNotMatch(result.stderr, new RegExp(secret));
  assert.doesNotMatch(result.stdout, new RegExp(secret));
});

test("missing binary with no-build fails closed", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-helper-missing-bin-"));
  try {
    mkdirSync(join(tempRoot, "scripts"), { recursive: true });
    copyFileSync(helperScript, join(tempRoot, "scripts", "self-governed-benchmark.mjs"));
    const packageJson = JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8"));
    mkdirSync(join(tempRoot, "dogfood", "workflow-os-self-governance"), { recursive: true });
    assert.equal(packageJson.scripts["dogfood:benchmark"], "node scripts/self-governed-benchmark.mjs");

    const result = spawnSync(nodeBin, [
      join(tempRoot, "scripts", "self-governed-benchmark.mjs"),
      "validate",
      "--no-build",
    ], {
      cwd: tempRoot,
      encoding: "utf8",
    });

    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /dogfood\.helper\.binary_missing/);
    assert.match(result.stderr, /target\/debug\/workflow-os is missing/);
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

test("dry-run with no-build does not require a kernel binary", async () => {
  const tempRoot = await mkdtemp(join(tmpdir(), "workflow-os-helper-dry-run-no-bin-"));
  try {
    mkdirSync(join(tempRoot, "scripts"), { recursive: true });
    copyFileSync(helperScript, join(tempRoot, "scripts", "self-governed-benchmark.mjs"));

    const result = spawnSync(nodeBin, [
      join(tempRoot, "scripts", "self-governed-benchmark.mjs"),
      "phase-start",
      "--phase",
      "review",
      "--dry-run",
      "--no-build",
    ], {
      cwd: tempRoot,
      encoding: "utf8",
    });

    assert.equal(result.status, 0);
    assert.match(result.stdout, /kernel_freshness: not_applicable_dry_run/);
    assert.match(result.stdout, /approval_outcome: not_requested/);
    assert.doesNotMatch(result.stdout, /build:/);
    assert.doesNotMatch(result.stderr, /dogfood\.helper\.binary_missing/);
    assert.equal(result.stderr, "");
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});

function runHelper(args) {
  return spawnSync(nodeBin, [helperScript, ...args], {
    cwd: repoRoot,
    encoding: "utf8",
  });
}

function materialWorkContextArgs() {
  return [
    "--work-summary",
    "Harden governed phase kernel freshness.",
    "--approved-scope",
    "Update the repo-local phase runner, focused tests, and docs.",
    "--strict-non-goals",
    "No runtime semantics, provider access, schemas, releases, or unrelated edits.",
    "--expected-touched-surfaces",
    "scripts/self-governed-benchmark.mjs, focused tests, and docs.",
    "--validation-required",
    "Focused helper tests and documentation checks.",
    "--why-now",
    "A stale kernel can misrepresent the governing behavior of a live phase.",
  ];
}

async function createFreshnessFixture({ cargoExitCode = 0 } = {}) {
  const root = await mkdtemp(join(tmpdir(), "workflow-os-kernel-freshness-"));
  const scriptsDir = join(root, "scripts");
  const targetDir = join(root, "target", "debug");
  const dogfoodDir = join(root, "dogfood", "workflow-os-self-governance");
  const toolsDir = join(root, ".tools", "cargo", "bin");
  const cargoLog = join(root, "cargo.log");
  const kernelLog = join(root, "kernel.log");
  const eventLog = join(root, "events.log");
  mkdirSync(scriptsDir, { recursive: true });
  mkdirSync(targetDir, { recursive: true });
  mkdirSync(dogfoodDir, { recursive: true });
  mkdirSync(toolsDir, { recursive: true });
  copyFileSync(helperScript, join(scriptsDir, "self-governed-benchmark.mjs"));

  const kernelPath = join(targetDir, "workflow-os");
  writeFileSync(kernelPath, fakeKernelScript(kernelLog, eventLog));
  chmodSync(kernelPath, 0o755);

  const cargoPath = join(toolsDir, "cargo");
  writeFileSync(
    cargoPath,
    `#!/bin/sh\nprintf '%s\\n' "$*" >> ${JSON.stringify(cargoLog)}\nprintf 'cargo %s\\n' "$*" >> ${JSON.stringify(eventLog)}\nexit ${cargoExitCode}\n`,
  );
  chmodSync(cargoPath, 0o755);

  return { root, cargoLog, kernelLog, eventLog };
}

function fakeKernelScript(kernelLog, eventLog) {
  return `#!/bin/sh
printf '%s\\n' "$*" >> ${JSON.stringify(kernelLog)}
printf 'kernel %s\\n' "$*" >> ${JSON.stringify(eventLog)}
case " $* " in
  *" validate "*) exit 0 ;;
  *" dogfood approval-presentation persist "*)
    printf '%s\\n' 'approval_presentation_persisted: true' 'presentation_id: presentation/freshness' 'presentation_content_hash: freshness-hash'
    exit 0
    ;;
  *" run dg/blocker "*)
    printf '%s\\n' 'run_id: run/freshness' 'status: WaitingForApproval' 'approval_id: approval/run-freshness/blocker-approved'
    exit 0
    ;;
esac
exit 0
`;
}

function runFixtureHelper(root, args) {
  return spawnSync(nodeBin, [join(root, "scripts", "self-governed-benchmark.mjs"), ...args], {
    cwd: root,
    encoding: "utf8",
  });
}

function readFixtureLog(path) {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return "";
  }
}
