import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repoRoot = resolve(new URL("..", import.meta.url).pathname);
const dogfoodProject = join(repoRoot, "dogfood", "workflow-os-self-governance");
const defaultStateDir = join(tmpdir(), "workflow-os-self-governance-state");
const workflowId = "dg/d";
const dogfoodApprovalPresentationMaxAgeMs = 24 * 60 * 60 * 1000;
const maxApprovalPresentationRecordsPerRun = 250;

const helperErrors = {
  usage: "dogfood.helper.usage",
  binaryMissing: "dogfood.helper.binary_missing",
  commandFailed: "dogfood.helper.command_failed",
  kernelFreshnessRequired: "dogfood.helper.kernel_freshness_required",
  unsupported: "dogfood.helper.unsupported",
  workContextMissing: "dogfood.helper.work_context_missing",
};

const commandSpecs = {
  commands: "print this command guide",
  validate: "validate the dogfood project",
  start: "start the dogfood governance workflow",
  "phase-start": "validate and start the mapped governed phase workflow",
  "phase-close": "inspect and summarize a governed phase run",
  status: "show status for a run",
  "next-action": "show the kernel's next-action projection for a run",
  inspect: "inspect event history for a run",
  approve: "grant an explicit approval checkpoint",
  "submit-receipt": "verify the operator receipt and continue its exact dogfood run",
  "check-receipt": "compare operator evidence with the exact pending run without accepting it",
  prompt: "print the agent setup prompt",
};

const phaseWorkflowSpecs = {
  planning: {
    workflowId: "dg/d",
    approvalReason: "approved-planning-phase",
    description: "planning/docs benchmark work",
  },
  docs: {
    workflowId: "dg/d",
    approvalReason: "approved-docs-phase",
    description: "planning/docs benchmark work",
  },
  implementation: {
    workflowId: "dg/implement",
    approvalReason: "approved-implementation-phase",
    description: "accepted implementation phase",
  },
  "operator-receipt": {
    workflowId: "dg/operator-receipt",
    approvalReason: "approved-copy-only-handoff",
    description: "external copy receipt wait; no native operation",
  },
  review: {
    workflowId: "dg/review",
    approvalReason: "approved-review-phase",
    description: "maintainer review phase",
  },
  blocker: {
    workflowId: "dg/blocker",
    approvalReason: "approved-blocker-fix-phase",
    description: "focused blocker fix phase",
  },
  pr: {
    workflowId: "dg/pr",
    approvalReason: "approved-pr-hygiene-phase",
    description: "PR hygiene and conflict-avoidance phase",
  },
  release: {
    workflowId: "dg/release",
    approvalReason: "approved-release-hygiene-phase",
    description: "release hygiene phase",
  },
  "runtime-composition": {
    workflowId: "dg/runtime-composition",
    approvalReason: "approved-runtime-composition-phase",
    description: "runtime-composition phase",
  },
  "branch-cleanup": {
    workflowId: "dg/branch-cleanup",
    approvalReason: "approved-branch-cleanup-phase",
    description: "merged-branch cleanup readiness phase",
  },
  "workflow-discovery": {
    workflowId: "dg/workflow-discovery",
    approvalReason: "approved-workflow-discovery-phase",
    description: "recommendation-only workflow discovery phase",
  },
  "spec-field-operationalization": {
    workflowId: "dg/spec-field-operationalization",
    approvalReason: "approved-spec-field-operationalization-phase",
    description: "scaffold/spec field operationalization phase",
  },
};

const defaultPhaseApprovalNonScope =
  "hidden approvals, automatic approvals, runtime approval semantic changes, repo/git/PR automation, local command execution by the kernel, report artifacts, persistence, schema changes, side-effect modeling, writes, or release posture changes";

const specFieldPhaseApprovalNonScope =
  "hidden approvals, automatic approvals, runtime approval semantic changes, repo/git/PR automation, local command execution by the kernel, report artifacts, persistence, schema changes outside the explicitly approved spec-field scope, side-effect modeling, writes, or release posture changes";

export function phaseApprovalNonScope(phaseName) {
  if (phaseName === "operator-receipt") {
    return "repeat copy, administrator access by the kernel, VM boot, transport, provider calls, or other work";
  }
  return phaseName === "spec-field-operationalization"
    ? specFieldPhaseApprovalNonScope
    : defaultPhaseApprovalNonScope;
}

export function parseArgs(argv) {
  const command = argv[0] ?? "commands";
  const rest = argv.slice(1);
  const options = {
    actor: "user/dogfood-reviewer",
    dryRun: false,
    expectedTouchedSurfaces: undefined,
    json: false,
    noBuild: false,
    phase: undefined,
    reason: undefined,
    runId: undefined,
    stateDir: defaultStateDir,
    strictNonGoals: undefined,
    validationRequired: undefined,
    whyNow: undefined,
    approvedScope: undefined,
    workSummary: undefined,
  };
  const positionals = [];

  for (let index = 0; index < rest.length; index += 1) {
    const value = rest[index];
    switch (value) {
      case "--actor":
        options.actor = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--dry-run":
        options.dryRun = true;
        break;
      case "--json":
        options.json = true;
        break;
      case "--no-build":
        options.noBuild = true;
        break;
      case "--approved-scope":
        options.approvedScope = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--expected-touched-surfaces":
        options.expectedTouchedSurfaces = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--phase":
        options.phase = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--reason":
        options.reason = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--run-id":
        options.runId = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--state-dir":
        options.stateDir = resolve(readFlagValue(rest, index, value));
        index += 1;
        break;
      case "--strict-non-goals":
        options.strictNonGoals = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--validation-required":
        options.validationRequired = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--why-now":
        options.whyNow = readFlagValue(rest, index, value);
        index += 1;
        break;
      case "--work-summary":
        options.workSummary = readFlagValue(rest, index, value);
        index += 1;
        break;
      default:
        if (value.startsWith("--")) {
          throw helperError(helperErrors.usage, `unknown option ${value}`);
        }
        positionals.push(value);
        break;
    }
  }

  if (containsSecretLike(options.reason) || containsSecretLike(options.actor)) {
    throw helperError(
      helperErrors.usage,
      "secret-like approval metadata is not allowed in benchmark helper arguments",
    );
  }
  if (containsSecretLike(options.runId)) {
    throw helperError(helperErrors.usage, "secret-like run ID value is not allowed");
  }
  if (containsSecretLike(options.phase)) {
    throw helperError(helperErrors.usage, "secret-like phase value is not allowed");
  }
  validateWorkContextOption("work summary", options.workSummary);
  validateWorkContextOption("approved scope", options.approvedScope);
  validateWorkContextOption("strict non-goals", options.strictNonGoals);
  validateWorkContextOption("expected touched surfaces", options.expectedTouchedSurfaces);
  validateWorkContextOption("validation required", options.validationRequired);
  validateWorkContextOption("why-now", options.whyNow);

  return { command, options, positionals };
}

export function buildWorkflowCommand(parsed, workflowOsBin = workflowOsPath()) {
  const { command, options, positionals } = parsed;
  const base = [
    workflowOsBin,
    "--project-dir",
    dogfoodProject,
    "--state-dir",
    options.stateDir,
  ];
  if (options.json) {
    base.push("--json");
  }

  switch (command) {
    case "validate":
      return [...base, "validate"];
    case "start": {
      const args = [...base, "--mock-all-local-skills", "run", workflowId];
      if (options.runId) {
        args.push("--run-id", options.runId);
      }
      return args;
    }
    case "phase-start": {
      const phase = phaseWorkflow(options.phase);
      const args = [...base, "--mock-all-local-skills", "run", phase.workflowId];
      if (options.runId) {
        args.push("--run-id", options.runId);
      }
      return args;
    }
    case "phase-close":
      requirePositionals(positionals, 1, "phase-close requires <run-id>");
      return [...base, "inspect", positionals[0]];
    case "status":
      requirePositionals(positionals, 1, "status requires <run-id>");
      return [...base, "status", positionals[0]];
    case "next-action":
      requirePositionals(positionals, 1, "next-action requires <run-id>");
      return [...base, "next-action", positionals[0]];
    case "inspect":
      requirePositionals(positionals, 1, "inspect requires <run-id>");
      return [...base, "inspect", positionals[0]];
    case "submit-receipt":
      requirePositionals(positionals, 2, "submit-receipt requires <run-id> <receipt-file>");
      return [...base, "--mock-all-local-skills", "dogfood", "operator-receipt", "submit",
        "--run-id", positionals[0], "--receipt-file", positionals[1]];
    case "check-receipt":
      requirePositionals(positionals, 2, "check-receipt requires <run-id> <receipt-file>");
      return [...base, "dogfood", "operator-receipt", "check",
        "--run-id", positionals[0], "--receipt-file", positionals[1]];
    case "approve":
      requirePositionals(positionals, 2, "approve requires <run-id> <approval-id>");
      if (!options.reason) {
        throw helperError(helperErrors.usage, "approve requires --reason");
      }
      return [
        ...base,
        "--mock-all-local-skills",
        "approve",
        positionals[0],
        positionals[1],
        "--actor",
        options.actor,
        "--reason",
        options.reason,
      ];
    default:
      throw helperError(helperErrors.unsupported, "unsupported helper command");
  }
}

export function buildApprovalPresentationPersistCommand(
  workflowOsBin,
  options,
  phaseName,
  summary,
  workContext,
) {
  if (!summary.runId || !summary.approvalId) {
    throw helperError(
      helperErrors.commandFailed,
      "approval presentation persistence requires detected run and approval identifiers",
    );
  }
  return workflowBaseCommand(workflowOsBin, options, false).concat(
    "dogfood",
    "approval-presentation",
    "persist",
    "--run-id",
    summary.runId,
    "--approval-id",
    summary.approvalId,
    "--phase",
    phaseName,
    "--work-summary",
    workContext.workSummary,
    "--approved-scope",
    workContext.approvedScope,
    "--strict-non-goals",
    workContext.strictNonGoals,
    "--expected-touched-surfaces",
    workContext.expectedTouchedSurfaces,
    "--validation-required",
    workContext.validationRequired,
    "--why-now",
    workContext.whyNow,
    "--presented-by",
    options.actor,
  );
}

export function buildApprovalPresentationApproveCommand(
  workflowOsBin,
  options,
  summary,
  presentationProof,
  approvalReason,
) {
  if (!summary.runId || !summary.approvalId || !presentationProof?.presentationId) {
    throw helperError(
      helperErrors.commandFailed,
      "approval presentation enforcement requires run, approval, and presentation identifiers",
    );
  }
  return workflowBaseCommand(workflowOsBin, options, false).concat(
    "--mock-all-local-skills",
    "dogfood",
    "approval-presentation",
    "approve",
    "--run-id",
    summary.runId,
    "--approval-id",
    summary.approvalId,
    "--presentation-id",
    presentationProof.presentationId,
    "--max-presentation-age-ms",
    String(dogfoodApprovalPresentationMaxAgeMs),
    "--actor",
    options.actor,
    "--reason",
    approvalReason,
  );
}

export function displayCommand(args) {
  const displayed = args.map((arg, index) => {
    if (args[index - 1] === "--reason") {
      return "<redacted-reason>";
    }
    return shellQuote(displayPath(arg));
  });
  return displayed.join(" ");
}

export function containsSecretLike(value) {
  if (!value) {
    return false;
  }
  return /(?:authorization|bearer|credential|password|private[_-]?key|secret|token|api[_-]?key|sk-[a-z0-9_-]+)/i.test(
    value,
  );
}

function validateWorkContextOption(label, value) {
  if (!value) {
    return;
  }
  if (containsSecretLike(value)) {
    throw helperError(helperErrors.usage, `secret-like ${label} value is not allowed`);
  }
  if (value.length > 240 || /[\r\n]/.test(value)) {
    throw helperError(helperErrors.usage, `${label} must be one bounded line`);
  }
}

function redactSecretLike(value) {
  if (!value) {
    return "not_available";
  }
  return containsSecretLike(value) ? "<redacted>" : value;
}

export function main(argv = process.argv.slice(2)) {
  try {
    const parsed = parseArgs(argv);
    return runParsed(parsed);
  } catch (error) {
    if (error instanceof HelperError) {
      console.error(`error[${error.code}]: ${error.message}`);
      return 2;
    }
    console.error(`error[${helperErrors.commandFailed}]: benchmark helper failed`);
    return 1;
  }
}

function runParsed(parsed) {
  switch (parsed.command) {
    case "commands":
      printCommands();
      return 0;
    case "prompt":
      printPrompt();
      return 0;
    case "validate":
    case "start":
    case "status":
    case "next-action":
    case "inspect":
    case "approve":
    case "submit-receipt":
    case "check-receipt":
      return runWorkflowCommand(parsed);
    case "phase-start":
      return runPhaseStart(parsed);
    case "phase-close":
      return runPhaseClose(parsed);
    default:
      throw helperError(helperErrors.unsupported, "unsupported helper command");
  }
}

function runWorkflowCommand(parsed) {
  const bin = ensureWorkflowOsBinary(parsed.options);
  const command = buildWorkflowCommand(parsed, bin);
  printBoundary(parsed.options);
  console.log(`command: ${displayCommand(command)}`);
  if (parsed.options.dryRun) {
    console.log("dry_run: true");
    return 0;
  }

  const [executable, ...args] = command;
  const result = spawnSync(executable, args, {
    cwd: repoRoot,
    env: commandEnv(),
    stdio: "inherit",
  });
  if (result.status !== 0) {
    throw helperError(
      helperErrors.commandFailed,
      `${parsed.command} failed with status ${result.status ?? "unknown"}`,
    );
  }
  printNextStep(parsed.command);
  return 0;
}

function runPhaseStart(parsed) {
  const { options } = parsed;
  const phase = phaseWorkflow(options.phase);
  const workContext = phaseWorkContext(options);
  if (!options.dryRun) {
    assertMaterialWorkContext(workContext);
  }
  if (options.phase === "operator-receipt" &&
      !/^operator-receipt-v1(?: [a-f0-9]{64}){3}$/.test(workContext.approvedScope ?? "")) {
    throw helperError(helperErrors.usage, "operator-receipt requires --approved-scope 'operator-receipt-v1 <manifest> <receipt> <helper>'");
  }
  const liveMaterialPhase = !options.dryRun;
  const bin = ensureWorkflowOsBinary(options, {
    requireCurrentCheckoutBuild: liveMaterialPhase,
  });
  const validateCommand = workflowBaseCommand(bin, options, false).concat("validate");
  const runCommand = buildWorkflowCommand(parsed, bin);

  printBoundary(options);
  printPhaseBoundary(options.phase, phase);
  console.log(
    `kernel_freshness: ${liveMaterialPhase ? "rebuilt_from_current_checkout" : "not_applicable_dry_run"}`,
  );
  console.log(`validation_command: ${displayCommand(validateCommand)}`);
  console.log(`start_command: ${displayCommand(runCommand)}`);
  if (options.dryRun) {
    console.log("dry_run: true");
    console.log("approval_outcome: not_requested");
    console.log(`approval_reason: ${phase.approvalReason}`);
    console.log("next_action: run without --dry-run, review the printed scope, then approve explicitly");
    printApprovalHandoff({
      phaseName: options.phase,
      phase,
      runId: options.runId ?? "<run-id-after-start>",
      status: "NotRequestedDryRun",
      approvalId: "<approval-id-after-start>",
      approvalCommand: undefined,
      workContext,
    });
    return 0;
  }

  runCapturedCommand("validation", validateCommand);
  const runOutput = runCapturedCommand("phase_start", runCommand);
  const summary = parseRunSummary(runOutput.stdout);
  if (options.phase === "operator-receipt" && summary.runId && !summary.approvalId) {
    console.log("governed_phase_started: false");
    console.log("approval_required: false");
    console.log("next_action: use the existing run status; do not repeat the operator copy");
    return 0;
  }
  console.log("governed_phase_started: true");
  console.log(`phase: ${options.phase}`);
  console.log(`workflow_id: ${phase.workflowId}`);
  console.log(`run_id: ${summary.runId ?? "unknown"}`);
  console.log(`status: ${summary.status ?? "unknown"}`);
  console.log(`approval_id: ${summary.approvalId ?? "not_available"}`);
  console.log("approval_outcome: pending");
  console.log("approval_required: true");
  console.log(`approval_reason: ${phase.approvalReason}`);
  let approveCommand;
  let presentationProof;
  if (summary.runId && summary.approvalId) {
    const persistCommand = buildApprovalPresentationPersistCommand(
      bin,
      options,
      options.phase,
      summary,
      workContext,
    );
    const persistOutput = runCapturedCommand("approval_presentation_persist", persistCommand);
    presentationProof = parseApprovalPresentationPersistence(persistOutput.stdout);
    approveCommand = buildApprovalPresentationApproveCommand(
      bin,
      options,
      summary,
      presentationProof,
      phase.approvalReason,
    );
    console.log("next_action: review phase scope, then run the proof-enforced approval command explicitly");
    console.log(`approval_command: ${displayCommand(approveCommand)}`);
  } else {
    console.log("next_action: inspect run output before approval; approval ID was not detected");
  }
  printApprovalHandoff({
    phaseName: options.phase,
    phase,
    runId: summary.runId ?? "unknown",
    status: summary.status ?? "unknown",
    approvalId: summary.approvalId ?? "not_available",
    approvalCommand: approveCommand,
    presentationProof,
    workContext,
  });
  return 0;
}

function phaseWorkContext(options) {
  return {
    workSummary: options.workSummary ?? "<work-summary-required>",
    approvedScope: options.approvedScope ?? "<approved-scope-required>",
    strictNonGoals: options.strictNonGoals ?? phaseApprovalNonScope(options.phase),
    expectedTouchedSurfaces:
      options.expectedTouchedSurfaces ?? "<expected-touched-surfaces-required>",
    validationRequired: options.validationRequired ?? "<validation-required>",
    whyNow: options.whyNow ?? "<why-now-required>",
  };
}

function assertMaterialWorkContext(workContext) {
  const missing = Object.entries(workContext)
    .filter(([, value]) => /^<.*>$/.test(value))
    .map(([key]) => key);
  if (missing.length > 0) {
    throw helperError(
      helperErrors.workContextMissing,
      "material phase approval requires bounded work context before approval handoff",
    );
  }
}

function printApprovalHandoff({
  phaseName,
  phase,
  runId,
  status,
  approvalId,
  approvalCommand,
  presentationProof,
  workContext,
}) {
  const approvalAllows = `proceed with the ${phase.description} only`;
  const approvalNonScope = workContext.strictNonGoals;
  const nextAction = approvalCommand
    ? "run the explicit proof-enforced approval command, execute only the approved phase scope, run required validation, create or update the required report, and close the governed phase"
    : "run phase-start without --dry-run, review the printed scope, then run the explicit approval command before executing phase work";

  console.log("approval_handoff_required: true");
  console.log("approval_handoff:");
  console.log(`  workflow_id: ${phase.workflowId}`);
  console.log(`  phase: ${phaseName}`);
  console.log(`  run_id: ${redactSecretLike(runId)}`);
  console.log(`  approval_id: ${redactSecretLike(approvalId)}`);
  console.log(
    `  approval_presentation_proof: ${presentationProof ? "persisted" : "not_persisted"}`,
  );
  if (presentationProof?.presentationId) {
    console.log(`  presentation_id: ${redactSecretLike(presentationProof.presentationId)}`);
  }
  if (presentationProof?.contentHash) {
    console.log(`  presentation_content_hash: ${redactSecretLike(presentationProof.contentHash)}`);
  }
  console.log(`  status: ${redactSecretLike(status)}`);
  console.log(`  approval_reason: ${phase.approvalReason}`);
  console.log(`  work_summary: ${redactSecretLike(workContext.workSummary)}`);
  console.log(`  approved_scope: ${redactSecretLike(workContext.approvedScope)}`);
  console.log(`  strict_non_goals: ${redactSecretLike(workContext.strictNonGoals)}`);
  console.log(
    `  expected_touched_surfaces: ${redactSecretLike(workContext.expectedTouchedSurfaces)}`,
  );
  console.log(`  validation_required: ${redactSecretLike(workContext.validationRequired)}`);
  console.log(`  why_now: ${redactSecretLike(workContext.whyNow)}`);
  console.log(`  approval_allows: ${approvalAllows}`);
  console.log(`  approval_does_not_allow: ${approvalNonScope}`);
  console.log(`  next_action_after_approval: ${nextAction}`);
  console.log("  redaction_note: approval command display redacts the approval reason; do not paste secrets into approval metadata");
  if (approvalCommand) {
    console.log(`  approval_command: ${displayCommand(approvalCommand)}`);
  }
  console.log("  agent_instruction: relay this complete approval_handoff block to the maintainer before asking for approval");
  printCopySafeApprovalRequest({
    phaseName,
    phase,
    runId,
    status,
    approvalId,
    approvalCommand,
    presentationProof,
    workContext,
    approvalAllows,
    approvalNonScope,
    nextAction,
  });
}

function printCopySafeApprovalRequest({
  phaseName,
  phase,
  runId,
  status,
  approvalId,
  approvalCommand,
  presentationProof,
  workContext,
  approvalAllows,
  approvalNonScope,
  nextAction,
}) {
  console.log("copy_safe_approval_request_required: true");
  console.log("copy_safe_approval_request:");
  console.log("  begin: |");
  console.log("    Governed approval required before proceeding.");
  console.log("");
  console.log("    ```yaml");
  console.log("    approval_handoff:");
  console.log(`      workflow_id: ${phase.workflowId}`);
  console.log(`      phase: ${phaseName}`);
  console.log(`      run_id: ${redactSecretLike(runId)}`);
  console.log(`      approval_id: ${redactSecretLike(approvalId)}`);
  console.log(
    `      approval_presentation_proof: ${presentationProof ? "persisted" : "not_persisted"}`,
  );
  if (presentationProof?.presentationId) {
    console.log(`      presentation_id: ${redactSecretLike(presentationProof.presentationId)}`);
  }
  if (presentationProof?.contentHash) {
    console.log(
      `      presentation_content_hash: ${redactSecretLike(presentationProof.contentHash)}`,
    );
  }
  console.log(`      status: ${redactSecretLike(status)}`);
  console.log(`      approval_reason: ${phase.approvalReason}`);
  console.log(`      work_summary: ${redactSecretLike(workContext.workSummary)}`);
  console.log(`      approved_scope: ${redactSecretLike(workContext.approvedScope)}`);
  console.log(`      strict_non_goals: ${redactSecretLike(workContext.strictNonGoals)}`);
  console.log(
    `      expected_touched_surfaces: ${redactSecretLike(workContext.expectedTouchedSurfaces)}`,
  );
  console.log(`      validation_required: ${redactSecretLike(workContext.validationRequired)}`);
  console.log(`      why_now: ${redactSecretLike(workContext.whyNow)}`);
  console.log(`      approval_allows: ${approvalAllows}`);
  console.log(`      approval_does_not_allow: ${approvalNonScope}`);
  console.log(`      next_action_after_approval: ${nextAction}`);
  console.log("      redaction_note: approval command display redacts the approval reason; do not paste secrets into approval metadata");
  if (approvalCommand) {
    console.log(`      approval_command: ${displayCommand(approvalCommand)}`);
  }
  console.log("      agent_instruction: preserve this complete block in the final approval request; do not replace it with vague prose");
  console.log("    ```");
  console.log("");
  console.log("    Please approve this governed phase if you want me to proceed.");
  console.log("  end: copy_safe_approval_request");
}

function runPhaseClose(parsed) {
  const { options, positionals } = parsed;
  requirePositionals(positionals, 1, "phase-close requires <run-id>");
  const runId = positionals[0];
  const bin = ensureWorkflowOsBinary(options);
  const statusCommand = workflowBaseCommand(bin, options, true).concat("status", runId);
  const inspectCommand = workflowBaseCommand(bin, options, true).concat("inspect", runId);

  printBoundary(options);
  if (options.phase) {
    printPhaseBoundary(options.phase, phaseWorkflow(options.phase));
  }
  console.log(`run_id: ${runId}`);
  console.log(`status_command: ${displayCommand(statusCommand)}`);
  console.log(`inspect_command: ${displayCommand(inspectCommand)}`);
  if (options.dryRun) {
    console.log("dry_run: true");
    console.log("next_action: run without --dry-run after implementation/review work is complete");
    return 0;
  }

  const statusOutput = runCapturedCommand("status", statusCommand, { printOutput: false });
  const status = parseJsonOutput(statusOutput.stdout, "status");
  if (status.workflow_id === "dg/operator-receipt" && status.terminal !== true) {
    console.log("governed_phase_close_summary: false");
    console.log("phase_closed: false");
    console.log("blocks_other_work: false");
    console.log(`status: ${status.status}`);
    if (status.mode === "operator_receipt_wait") {
      console.log(`expected_manifest: ${status.expected_manifest}`);
      console.log(`expected_receipt: ${status.expected_receipt}`);
      console.log(`expected_helper_sha256: ${status.expected_helper_sha256}`);
      console.log(`next_action: ${status.next_action}`);
    } else {
      console.log("next_action: inspect next-action for the pending copy approval");
    }
    return 3;
  }
  const inspectOutput = runCapturedCommand("inspect", inspectCommand, { printOutput: false });
  const inspection = parseJsonOutput(inspectOutput.stdout, "inspect");
  const eventCounts = countEventsByKind(inspection.events ?? []);
  const presentationProof = discoverApprovalPresentationProof(options, runId, inspection);
  console.log("governed_phase_close_summary: true");
  console.log(`workflow_id: ${status.workflow_id ?? "not_available"}`);
  console.log(`status: ${status.status ?? inspection.status ?? "unknown"}`);
  console.log(`terminal: ${status.terminal === true ? "true" : "false"}`);
  console.log(`events_total: ${(inspection.events ?? []).length}`);
  console.log(`approvals: ${inspection.approvals ?? 0}`);
  console.log(`retries: ${inspection.retries ?? 0}`);
  console.log(`escalations: ${inspection.escalations ?? 0}`);
  console.log(`event_kinds: ${formatEventCounts(eventCounts)}`);
  console.log(`approval_presentation_enforcement: ${presentationProof.status}`);
  console.log(`approval_presentation_records: ${presentationProof.records}`);
  if (presentationProof.presentationId) {
    console.log(`approval_presentation_id: ${redactSecretLike(presentationProof.presentationId)}`);
  }
  if (presentationProof.contentHash) {
    console.log(
      `approval_presentation_content_hash: ${redactSecretLike(presentationProof.contentHash)}`,
    );
  }
  if (presentationProof.approvalId) {
    console.log(`approval_presentation_approval_id: ${redactSecretLike(presentationProof.approvalId)}`);
  }
  console.log(`approval_presentation_event_marker: ${presentationProof.eventMarker}`);
  console.log(`approval_presentation_note: ${presentationProof.note}`);
  console.log("phase_report_required: true");
  console.log("phase_report_fields: dogfood_workflow_id, run_id, approval_id, approval_outcome, event_summary, validation_summary, out_of_kernel_work");
  console.log("out_of_kernel_work_disclosure: disclose repo edits, shell commands, validation commands, skipped checks, git/PR actions, and report posture performed outside the kernel");
  console.log("missing_coverage_policy: disclose missing handler/check/report coverage; do not simulate it");
  return 0;
}

export function discoverApprovalPresentationProof(options, runId, inspection = {}) {
  const recordsDir = join(options.stateDir, "approval_presentations", "records");
  if (!existsSync(recordsDir)) {
    return {
      status: "no_proof_record_store",
      records: 0,
      eventMarker: "not_available",
      note: "approval presentation store is not present for this state directory",
    };
  }

  const loaded = readApprovalPresentationRecordsForRun(recordsDir, runId);
  if (loaded.error) {
    return {
      status: "proof_record_read_error",
      records: loaded.records.length,
      eventMarker: "not_available",
      note: "approval presentation records could not be read without expanding disclosure",
    };
  }

  const matching = loaded.records.filter((record) => record.run_id === runId);
  const eventMarker = approvalPresentationEventMarker(inspection.events ?? []);
  if (matching.length === 0) {
    return {
      status: "no_proof_record_found",
      records: 0,
      eventMarker,
      note: "no approval presentation proof record matched this governed run",
    };
  }
  if (matching.length > 1) {
    return {
      status: "proof_record_ambiguous",
      records: matching.length,
      eventMarker,
      note: "multiple approval presentation records matched this governed run",
    };
  }

  const record = matching[0];
  const grantedApprovalSeen = approvalGrantedSeen(inspection);
  const status =
    eventMarker === "present"
      ? "proof_enforced"
      : grantedApprovalSeen
        ? "proof_record_present_granted_approval_seen"
        : "proof_record_present_no_grant_seen";
  const note =
    eventMarker === "present"
      ? "approval event trail exposes a presentation proof marker"
      : "proof record matched the run; inspect output does not yet expose a presentation proof-use marker";
  return {
    status,
    records: 1,
    presentationId: safeDisclosureValue(record.presentation_id),
    contentHash: safeDisclosureValue(record.content_hash),
    approvalId: safeDisclosureValue(record.approval_id),
    eventMarker,
    note,
  };
}

function readApprovalPresentationRecordsForRun(recordsDir, runId) {
  const records = [];
  const runRecordsDir = join(recordsDir, encodeStateKey(runId));
  if (!existsSync(runRecordsDir)) {
    return { records, error: false };
  }
  try {
    for (const entry of readdirSync(runRecordsDir, { withFileTypes: true })) {
      if (!entry.isFile() || !entry.name.endsWith(".json")) {
        continue;
      }
      if (records.length >= maxApprovalPresentationRecordsPerRun) {
        return { records, error: true };
      }
      const parsed = JSON.parse(readFileSync(join(runRecordsDir, entry.name), "utf8"));
      records.push(parsed);
    }
    return { records, error: false };
  } catch {
    return { records, error: true };
  }
}

function encodeStateKey(value) {
  return createHash("sha256").update(value).digest("hex");
}

function approvalPresentationEventMarker(events) {
  return events.some((event) => event.approval_proof_marker?.status === "present")
    ? "present"
    : "not_available";
}

function approvalGrantedSeen(inspection) {
  if (Number(inspection.approvals ?? 0) > 0) {
    return true;
  }
  return (inspection.events ?? []).some((event) => event.kind === "ApprovalGranted");
}

function safeDisclosureValue(value) {
  if (typeof value !== "string" || !value || containsSecretLike(value)) {
    return undefined;
  }
  return value.length > 160 ? `${value.slice(0, 157)}...` : value;
}

function ensureWorkflowOsBinary(options, { requireCurrentCheckoutBuild = false } = {}) {
  const bin = workflowOsPath();
  if (options.dryRun) {
    return bin;
  }
  if (!requireCurrentCheckoutBuild && existsSync(bin)) {
    return bin;
  }
  if (options.noBuild) {
    if (requireCurrentCheckoutBuild) {
      throw helperError(
        helperErrors.kernelFreshnessRequired,
        "live material phase-start requires rebuilding workflow-os from the current checkout; remove --no-build",
      );
    }
    throw helperError(
      helperErrors.binaryMissing,
      "target/debug/workflow-os is missing; rerun without --no-build to build it",
    );
  }

  const cargo = cargoPath();
  const buildCommand = [cargo, "build", "-p", "workflow-cli", "--bin", "workflow-os"];
  console.log(`build: ${displayCommand(buildCommand)}`);
  const result = spawnSync(cargo, ["build", "-p", "workflow-cli", "--bin", "workflow-os"], {
    cwd: repoRoot,
    env: commandEnv(),
    stdio: "inherit",
  });
  if (result.status !== 0) {
    throw helperError(
      helperErrors.commandFailed,
      `workflow-os build failed with status ${result.status ?? "unknown"}`,
    );
  }
  return bin;
}

function printCommands() {
  console.log("Self-Governed Build Benchmark helper");
  console.log();
  console.log("Usage:");
  for (const [command, description] of Object.entries(commandSpecs)) {
    console.log(`  npm run dogfood:benchmark -- ${command.padEnd(8)} # ${description}`);
  }
  console.log();
  console.log("Examples:");
  console.log("  npm run dogfood:benchmark -- validate");
  console.log("  npm run dogfood:benchmark -- start --state-dir /tmp/workflow-os-self-governance-state");
  console.log("  npm run dogfood:benchmark -- phase-start --phase implementation");
  console.log("  npm run dogfood:benchmark -- phase-close <run-id> --phase implementation");
  console.log("  npm run dogfood:benchmark -- approve <run-id> <approval-id> --reason reviewed-governance-task");
  console.log("  npm run dogfood:benchmark -- inspect <run-id>");
  console.log("  npm run dogfood:benchmark -- next-action <run-id> --state-dir <state-dir>");
  console.log();
  console.log("Phase types:");
  for (const [phase, spec] of Object.entries(phaseWorkflowSpecs)) {
    console.log(`  ${phase.padEnd(28)} -> ${spec.workflowId.padEnd(30)} # ${spec.description}`);
  }
  console.log();
  console.log("Boundary: repo-local development helper only; no hidden approval, no automatic approval, local checks, reports, artifacts, writes, git operations, PR actions, shell execution, or schema changes.");
}

function printPrompt() {
  console.log("Use Workflow OS as the governing layer for this Workflow OS phase.");
  console.log();
  console.log("Agent executes. Workflow OS governs.");
  console.log();
  console.log("Before editing, read docs/ENGINEERING_STANDARD.md, ROADMAP.md, and the relevant plan/report/review docs.");
  console.log("Start or resume the governed dogfood workflow when this phase requires dogfooding.");
  console.log("Treat approval checkpoints as mandatory.");
  console.log("Run required validation outside the kernel unless a reviewed explicit handler exists.");
  console.log("Do not invent run IDs, approvals, evidence, local check results, reports, or command output.");
  console.log("Runbook: docs/user-guide/self-governed-build-benchmark.md");
}

function printBoundary(options) {
  console.log(`project_dir: ${relativeToRepo(dogfoodProject)}`);
  console.log(`state_dir: ${options.stateDir}`);
  console.log("helper_scope: repo-local development helper");
}

function printPhaseBoundary(phase, spec) {
  console.log(`phase: ${phase}`);
  console.log(`workflow_id: ${spec.workflowId}`);
  console.log(`phase_description: ${spec.description}`);
  console.log("approval_policy: explicit_human_approval_required");
  console.log("runner_boundary: governance coordination only");
}

function printNextStep(command) {
  if (command === "validate") {
    console.log("next: npm run dogfood:benchmark -- start");
  } else if (command === "start") {
    console.log("next: approve the printed approval_id only after reviewing scope");
  } else if (command === "approve") {
    console.log("next: npm run dogfood:benchmark -- inspect <run-id>");
  }
}

function readFlagValue(args, index, flag) {
  const value = args[index + 1];
  if (!value || value.startsWith("--")) {
    throw helperError(helperErrors.usage, `${flag} requires a value`);
  }
  return value;
}

function requirePositionals(positionals, count, message) {
  if (positionals.length < count) {
    throw helperError(helperErrors.usage, message);
  }
}

function workflowOsPath() {
  return join(repoRoot, "target", "debug", process.platform === "win32" ? "workflow-os.exe" : "workflow-os");
}

function workflowBaseCommand(workflowOsBin, options, forceJson) {
  const args = [
    workflowOsBin,
    "--project-dir",
    dogfoodProject,
    "--state-dir",
    options.stateDir,
  ];
  if (forceJson || options.json) {
    args.push("--json");
  }
  return args;
}

function cargoPath() {
  const localCargo = join(repoRoot, ".tools", "cargo", "bin", process.platform === "win32" ? "cargo.exe" : "cargo");
  return existsSync(localCargo) ? localCargo : "cargo";
}

function commandEnv() {
  const env = { ...process.env };
  const localCargoHome = join(repoRoot, ".tools", "cargo");
  const localRustupHome = join(repoRoot, ".tools", "rustup");
  const localCargoBin = join(localCargoHome, "bin");
  if (!env.CARGO_HOME && existsSync(localCargoHome)) {
    env.CARGO_HOME = localCargoHome;
  }
  if (!env.RUSTUP_HOME && existsSync(localRustupHome)) {
    env.RUSTUP_HOME = localRustupHome;
  }
  if (existsSync(localCargoBin)) {
    env.PATH = `${localCargoBin}:${env.PATH ?? ""}`;
  }
  return env;
}

function runCapturedCommand(label, command, { printOutput = true } = {}) {
  const [executable, ...args] = command;
  const result = spawnSync(executable, args, {
    cwd: repoRoot,
    env: commandEnv(),
    encoding: "utf8",
  });
  if (printOutput && result.stdout) {
    process.stdout.write(result.stdout);
  }
  if (printOutput && result.stderr) {
    process.stderr.write(result.stderr);
  }
  if (result.status !== 0) {
    throw helperError(
      helperErrors.commandFailed,
      `${label} failed with status ${result.status ?? "unknown"}`,
    );
  }
  return result;
}

function phaseWorkflow(phase) {
  if (!phase) {
    throw helperError(
      helperErrors.usage,
      `--phase is required; expected one of ${Object.keys(phaseWorkflowSpecs).join(", ")}`,
    );
  }
  const spec = phaseWorkflowSpecs[phase];
  if (!spec) {
    throw helperError(
      helperErrors.usage,
      `unsupported phase; expected one of ${Object.keys(phaseWorkflowSpecs).join(", ")}`,
    );
  }
  return spec;
}

function parseRunSummary(output) {
  return {
    runId: matchLine(output, /^run_id:\s*(.+)$/m),
    status: matchLine(output, /^status:\s*(.+)$/m),
    approvalId: matchLine(output, /^approval_id:\s*(.+)$/m),
  };
}

function parseApprovalPresentationPersistence(output) {
  if (!/^approval_presentation_persisted:\s*true$/m.test(output)) {
    throw helperError(
      helperErrors.commandFailed,
      "approval presentation persistence output did not confirm persisted proof",
    );
  }
  const presentationId = matchLine(output, /^presentation_id:\s*(.+)$/m);
  const contentHash = matchLine(output, /^presentation_content_hash:\s*(.+)$/m);
  if (!presentationId || !contentHash) {
    throw helperError(
      helperErrors.commandFailed,
      "approval presentation persistence output is missing bounded proof identifiers",
    );
  }
  return { presentationId, contentHash };
}

function matchLine(output, pattern) {
  const match = output.match(pattern);
  return match ? match[1].trim() : undefined;
}

function parseJsonOutput(output, label) {
  const trimmed = output.trim().split(/\r?\n/).filter(Boolean).at(-1) ?? "";
  try {
    return JSON.parse(trimmed);
  } catch {
    throw helperError(helperErrors.commandFailed, `${label} JSON output could not be parsed`);
  }
}

function countEventsByKind(events) {
  const counts = new Map();
  for (const event of events) {
    const kind = String(event.kind ?? "Unknown");
    counts.set(kind, (counts.get(kind) ?? 0) + 1);
  }
  return counts;
}

function formatEventCounts(counts) {
  if (counts.size === 0) {
    return "none";
  }
  return [...counts.entries()]
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([kind, count]) => `${kind}:${count}`)
    .join(",");
}

function shellQuote(value) {
  if (/^[A-Za-z0-9_./:=@+-]+$/.test(value)) {
    return value;
  }
  return `'${value.replaceAll("'", "'\\''")}'`;
}

function relativeToRepo(path) {
  if (path.startsWith(repoRoot)) {
    return path.slice(repoRoot.length + 1);
  }
  return basename(path);
}

function displayPath(value) {
  if (value === repoRoot) {
    return ".";
  }
  if (value.startsWith(`${repoRoot}/`)) {
    return `.${value.slice(repoRoot.length)}`;
  }
  return value;
}

function helperError(code, message) {
  return new HelperError(code, message);
}

class HelperError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

if (isEntrypoint()) {
  process.exitCode = main();
}

function isEntrypoint() {
  if (!process.argv[1]) {
    return false;
  }
  return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
}
