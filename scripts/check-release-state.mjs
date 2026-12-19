import { access, readFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const releaseStatePath = "docs/release/0.4.0-preview.1_RELEASE_STATE.json";
const preparationPath = "docs/release/0.4.0-preview.2_CANDIDATE_PREPARATION.json";
const admissionPath = "docs/release/0.4.0-preview.2_ADMITTED_PAIR.json";
const publicationPath = "docs/release/0.4.0-preview.2_PUBLICATION_RECORD.json";
const checklistPath = "docs/release/0.4.0-preview.1_RELEASE_CHECKLIST.md";
const candidateReportPath = "docs/concepts/0.4.0-preview.1_NATIVE_CANDIDATE_PRODUCTION_REPORT.md";
const transferReportPath = "docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md";
const candidateTargets = new Set(["aarch64-apple-darwin", "x86_64-unknown-linux-musl"]);
const hostedArtifactLabels = new Map([
  ["aarch64-apple-darwin", "macos"],
  ["x86_64-unknown-linux-musl", "linux"],
]);
const hostedWorkflowPaths = new Map([
  ["aarch64-apple-darwin", ".github/workflows/final-candidate-macos.yml"],
  ["x86_64-unknown-linux-musl", ".github/workflows/final-candidate-linux.yml"],
]);
const hostedBinaryShapes = new Map([
  ["aarch64-apple-darwin", /Mach-O 64-bit executable arm64/],
  ["x86_64-unknown-linux-musl", /ELF 64-bit LSB .*x86-64.*static(?:-pie)? linked/],
]);

function isSha256(value) {
  return /^[0-9a-f]{64}$/.test(value ?? "");
}

function isExactCommit(value) {
  return /^[0-9a-f]{40}$/.test(value ?? "");
}

function isPositiveInteger(value) {
  return Number.isSafeInteger(value) && value > 0;
}

function isBoundedIdentifier(value) {
  return typeof value === "string" && value.length > 0 && value.length <= 128;
}

function fail(errors) {
  throw new Error(`Release state validation failed:\n- ${errors.join("\n- ")}`);
}

// A release's source ZIP/tar URLs and Actions artifacts are not release assets.
export function validatePublicReleaseDownloads({ state, release, tagCommit }) {
  if (release?.tag_name !== `v${state.version}` || release?.draft !== false ||
      release?.prerelease !== true || !isPositiveInteger(release?.id) ||
      !isExactCommit(tagCommit) || tagCommit !== state.candidate_source_commit) {
    fail(["the public prerelease and resolved tag must match the exact candidate"]);
  }
  if (!Array.isArray(release.assets) || release.assets.length !== candidateTargets.size * 2) {
    fail(["the public release must provide exactly two native archives and two attached checksums"]);
  }
  if (state.candidates?.length !== candidateTargets.size ||
      ![...candidateTargets].every((target) => state.candidates.some((candidate) =>
        candidate.target === target &&
        candidate.archive_name === `workflow-os-v${state.version}-${target}.tar.gz` &&
        isSha256(candidate.archive_sha256)))) {
    fail(["public download verification requires the complete candidate pair"]);
  }
  const assets = new Map(release.assets.map((asset) => [asset?.name, asset]));
  if (assets.size !== release.assets.length ||
      new Set(release.assets.map((asset) => asset?.id)).size !== release.assets.length) {
    fail(["duplicate attached release assets"]);
  }
  const errors = [];
  for (const candidate of state.candidates) {
    const archive = candidate.archive_name;
    const checksum = `${candidate.archive_sha256}  ${archive}\n`;
    const checksumDigest = createHash("sha256").update(checksum).digest("hex");
    for (const [name, digest, size] of [
      [archive, candidate.archive_sha256],
      [`${archive}.sha256`, checksumDigest, Buffer.byteLength(checksum)],
    ]) {
      const asset = assets.get(name);
    if (!isPositiveInteger(asset?.id) || asset?.state !== "uploaded" ||
          !isPositiveInteger(asset?.size) || (size !== undefined && asset.size !== size) ||
          asset.digest !== `sha256:${digest}`) {
        errors.push(`public release asset ${name} is missing, incomplete, or does not match the candidate`);
      }
    }
  }
  if (state.expected_assets !== undefined) {
    if (!Array.isArray(state.expected_assets) || state.expected_assets.length !== assets.size ||
        new Set(state.expected_assets.map((asset) => asset.name)).size !== assets.size) {
      errors.push("expected asset inventory must enumerate each attached asset exactly once");
    } else {
      for (const expected of state.expected_assets) {
        const actual = assets.get(expected.name);
        if (!actual || actual.size !== expected.size || actual.digest !== expected.digest) {
          errors.push(`public release asset ${expected.name} does not match the admitted size and digest`);
        }
      }
    }
  }
  if (errors.length > 0) {
    fail(errors);
  }
}

export function validateReleaseStateSnapshot({
  state,
  packageManifest,
  documents,
  existingPaths,
  isAncestor,
}) {
  const errors = [];

  if (state.schema_version !== "workflowos.dev/release-state/v1") {
    errors.push(`unsupported release-state schema ${state.schema_version ?? "missing"}`);
  }
  if (state.version !== packageManifest.version) {
    errors.push(`release-state version ${state.version} does not match package version ${packageManifest.version}`);
  }
  if (state.publication_authorized !== false) {
    errors.push("active release-state record must keep publication_authorized false before a separate decision");
  }

  if (!isExactCommit(state.candidate_source_commit)) {
    errors.push("candidate_source_commit must be an exact lowercase commit");
  } else if (!isAncestor(state.candidate_source_commit)) {
    errors.push("candidate_source_commit is not an ancestor of HEAD");
  }
  if (!isPositiveInteger(state.candidate_ci_run_id)) {
    errors.push("candidate_ci_run_id must be a positive integer");
  }

  const candidates = state.candidates ?? [];
  const targets = new Set(candidates.map((candidate) => candidate.target));
  if (candidates.length !== candidateTargets.size || targets.size !== candidateTargets.size ||
      [...candidateTargets].some((target) => !targets.has(target))) {
    errors.push("candidate evidence must contain exactly one record for each selected native target");
  }

  const hostedCandidates = candidates.filter(
    (candidate) => candidate.storage_posture === "bounded_actions_artifact",
  );
  const hostedTransfer = hostedCandidates.length === candidateTargets.size;
  if (hostedCandidates.length > 0 && !hostedTransfer) {
    errors.push("candidate transfer must not mix bounded Actions artifacts with another storage posture");
  }
  if (hostedTransfer && state.candidate_transfer_status !== "verified_bounded_actions_artifacts") {
    errors.push("symmetric hosted candidates require verified_bounded_actions_artifacts transfer status");
  }
  if (!hostedTransfer && state.candidate_transfer_status !== undefined) {
    errors.push("candidate_transfer_status is only valid for the symmetric hosted transfer posture");
  }

  if (hostedTransfer) {
    if (!isExactCommit(state.supersedes_candidate_source_commit) ||
        state.supersedes_candidate_source_commit === state.candidate_source_commit) {
      errors.push("hosted transfer must identify one distinct exact superseded candidate source commit");
    }
    if (state.candidate_evidence_report_path !== transferReportPath) {
      errors.push(`hosted transfer evidence report must be ${transferReportPath}`);
    }
    if (!(state.authority_paths ?? []).includes(transferReportPath)) {
      errors.push("hosted transfer evidence report must be an authority path");
    }
  }

  for (const candidate of candidates) {
    const prefix = `candidate ${candidate.target ?? "missing-target"}`;
    if (!candidateTargets.has(candidate.target)) {
      errors.push(`${prefix} is not a selected native target`);
    }
    if (candidate.source_commit !== state.candidate_source_commit) {
      errors.push(`${prefix} source commit does not match candidate_source_commit`);
    }
    if (candidate.posture !== "final_candidate") {
      errors.push(`${prefix} must use final_candidate posture`);
    }
    if (candidate.working_tree_clean !== true) {
      errors.push(`${prefix} must record a clean working tree`);
    }
    if (candidate.publication_authorized !== false) {
      errors.push(`${prefix} must keep publication_authorized false`);
    }
    if (!isSha256(candidate.archive_sha256) || !isSha256(candidate.binary_sha256)) {
      errors.push(`${prefix} must record lowercase SHA-256 archive and binary digests`);
    }
    const expectedArchive = `workflow-os-v${state.version}-${candidate.target}.tar.gz`;
    if (candidate.archive_name !== expectedArchive) {
      errors.push(`${prefix} archive name must be ${expectedArchive}`);
    }

    if (hostedTransfer) {
      if (candidate.workflow_definition_path !== hostedWorkflowPaths.get(candidate.target)) {
        errors.push(`${prefix} must record the exact target workflow definition path`);
      }
      if (candidate.workflow_definition_commit !== state.candidate_source_commit) {
        errors.push(`${prefix} workflow definition commit must equal candidate_source_commit`);
      }
      if (!isPositiveInteger(candidate.workflow_run_id) ||
          !isPositiveInteger(candidate.workflow_run_attempt) ||
          !isPositiveInteger(candidate.artifact_id) ||
          !isPositiveInteger(candidate.artifact_size_bytes)) {
        errors.push(`${prefix} must record positive workflow run and artifact identifiers`);
      }
      if (candidate.workflow_run_conclusion !== "success") {
        errors.push(`${prefix} workflow run must be terminal success`);
      }
      if (!isBoundedIdentifier(candidate.workflow_actor) ||
          Number.isNaN(Date.parse(candidate.workflow_run_created_at ?? ""))) {
        errors.push(`${prefix} must record the bounded workflow actor and run creation time`);
      }
      const expectedArtifact = `workflow-os-v${state.version}-${hostedArtifactLabels.get(candidate.target)}-${state.candidate_source_commit}`;
      if (candidate.storage_artifact_name !== expectedArtifact) {
        errors.push(`${prefix} artifact name must be ${expectedArtifact}`);
      }
      const createdAt = Date.parse(candidate.artifact_created_at ?? "");
      const expiresAt = Date.parse(candidate.expires_at ?? "");
      const sevenDaysMs = 7 * 24 * 60 * 60 * 1000;
      const retentionToleranceMs = 5 * 60 * 1000;
      if (candidate.retention_days !== 7 || Number.isNaN(createdAt) || Number.isNaN(expiresAt) ||
          Math.abs((expiresAt - createdAt) - sevenDaysMs) > retentionToleranceMs) {
        errors.push(`${prefix} must record the bounded seven-day artifact retention and expiry`);
      }
      if (candidate.candidate_evidence_schema_version !== "workflowos.dev/final-candidate-evidence/v1") {
        errors.push(`${prefix} must record the supported candidate-evidence schema`);
      }
      if (!isSha256(candidate.artifact_digest_sha256) || !isSha256(candidate.candidate_evidence_sha256)) {
        errors.push(`${prefix} must record artifact and candidate-evidence SHA-256 digests`);
      }
      if (candidate.native_version_output !== `workflow-os ${state.version}`) {
        errors.push(`${prefix} must record exact native version output`);
      }
      if (!hostedBinaryShapes.get(candidate.target)?.test(candidate.binary_shape ?? "")) {
        errors.push(`${prefix} must record the expected native binary shape`);
      }
    } else {
      if (candidate.target === "aarch64-apple-darwin" && candidate.storage_posture !== "local_ignored_dist") {
        errors.push(`${prefix} must disclose local_ignored_dist evidence storage`);
      }
      if (candidate.target === "x86_64-unknown-linux-musl") {
        if (candidate.workflow_definition_commit !== state.candidate_source_commit) {
          errors.push(`${prefix} workflow definition commit must equal candidate_source_commit`);
        }
        if (!isPositiveInteger(candidate.workflow_run_id) || !isPositiveInteger(candidate.artifact_id)) {
          errors.push(`${prefix} must record positive workflow run and artifact identifiers`);
        }
        const expectedArtifact = `workflow-os-v${state.version}-linux-${state.candidate_source_commit}`;
        if (candidate.storage_artifact_name !== expectedArtifact) {
          errors.push(`${prefix} artifact name must be ${expectedArtifact}`);
        }
        if (candidate.retention_days !== 7 || Number.isNaN(Date.parse(candidate.expires_at ?? ""))) {
          errors.push(`${prefix} must record the bounded seven-day artifact retention and expiry`);
        }
      }
    }
  }

  for (const path of state.authority_paths ?? []) {
    const content = documents.get(path);
    if (content === undefined) {
      errors.push(`missing authority document ${path}`);
      continue;
    }
    if (/merge pending/i.test(content)) {
      errors.push(`${path} contains transition-sensitive merge-pending language`);
    }
  }

  for (const transition of state.transitions ?? []) {
    if (transition.status !== "merged") {
      errors.push(`${transition.id} must be recorded as merged`);
    }
    if (!Number.isSafeInteger(transition.pull_request) || transition.pull_request <= 0) {
      errors.push(`${transition.id} has an invalid pull request number`);
    }
    if (!isExactCommit(transition.merge_commit)) {
      errors.push(`${transition.id} has an invalid merge commit`);
    } else if (!isAncestor(transition.merge_commit)) {
      errors.push(`${transition.id} merge commit is not an ancestor of HEAD`);
    }

    for (const path of transition.required_paths ?? []) {
      if (!existingPaths.has(path)) {
        errors.push(`${transition.id} is missing required implementation path ${path}`);
      }
    }

    for (const path of transition.required_mentions ?? []) {
      const content = documents.get(path);
      if (content === undefined) {
        errors.push(`${transition.id} is missing required authority document ${path}`);
        continue;
      }
      if (!content.includes(`PR #${transition.pull_request}`)) {
        errors.push(`${path} does not cite PR #${transition.pull_request}`);
      }
      if (!content.includes(transition.merge_commit)) {
        errors.push(`${path} does not cite merge commit ${transition.merge_commit}`);
      }
    }
  }

  const checklist = documents.get(checklistPath) ?? "";
  if (!/- \[x\] Exact-commit Linux candidate workflow is implemented, reviewed, and\s+merged before dispatch\./s.test(checklist)) {
    errors.push("active release checklist does not close the merged Linux candidate workflow gate");
  }

  const evidenceReportPath = hostedTransfer ? transferReportPath : candidateReportPath;
  const candidateReport = documents.get(evidenceReportPath) ?? "";
  for (const requiredFact of [
    state.candidate_source_commit,
    String(state.candidate_ci_run_id),
    hostedTransfer && state.supersedes_candidate_source_commit,
    ...candidates.flatMap((candidate) => [
      candidate.archive_sha256,
      candidate.binary_sha256,
      candidate.workflow_run_id && String(candidate.workflow_run_id),
      candidate.workflow_run_attempt && String(candidate.workflow_run_attempt),
      candidate.artifact_id && String(candidate.artifact_id),
      candidate.artifact_digest_sha256,
      candidate.candidate_evidence_sha256,
      candidate.storage_artifact_name,
    ]),
  ]) {
    if (requiredFact && !candidateReport.includes(requiredFact)) {
      errors.push(`${evidenceReportPath} does not cite candidate fact ${requiredFact}`);
    }
  }

  if (errors.length > 0) {
    fail(errors);
  }
  if (state.public_download_evidence !== undefined) {
    validateRecordedPublicDownloads(state);
  }
}

export function validateRecordedPublicDownloads(state) {
  const evidence = state?.public_download_evidence;
  if (typeof evidence?.observed_at !== "string" ||
      !Number.isFinite(Date.parse(evidence.observed_at))) {
    fail(["public download claim requires a dated observation"]);
  }
  validatePublicReleaseDownloads({ state, release: evidence.release, tagCommit: evidence.tag_commit });
}

export function prepareReleaseValidation({ state, packageManifest, preparation }) {
  if (preparation === null) return { historicalManifest: packageManifest };
  const expected = {
    schema_version: "workflowos.dev/candidate-preparation/v1",
    version: "0.4.0-preview.2",
    supersedes_public_version: "0.4.0-preview.1",
    supersedes_public_commit: "7c5e58012c5861637f0527716ecb358e83e7288b",
    posture: "preparation_only",
    publication_authorized: false,
  };
  if (!preparation || typeof preparation !== "object" ||
      Object.keys(preparation).length !== Object.keys(expected).length ||
      Object.entries(expected).some(([key, value]) => preparation[key] !== value)) {
    fail(["candidate preparation must bind the exact unpublished successor and historical source"]);
  }
  if (packageManifest.version !== expected.version) {
    fail(["candidate preparation version does not match package version"]);
  }
  if (state.version !== expected.supersedes_public_version ||
      state.candidate_source_commit !== expected.supersedes_public_commit) {
    fail(["candidate preparation does not match the historical published record"]);
  }
  validateRecordedPublicDownloads(state);
  return { historicalManifest: { version: expected.supersedes_public_version } };
}

export function validatePreviewPublication({ historicalState, packageManifest, admission, publication, isAncestor }) {
  if (admission?.record_kind !== "exact_pair_local_preview_admission" ||
      admission.version !== packageManifest.version ||
      admission.admission_decision?.decision !== "admitted_bounded_local_developer_preview" ||
      admission.admission_decision?.public_release_authority !== false ||
      admission.publication_authorized !== false ||
      !isExactCommit(admission.candidate_source_commit) ||
      !isAncestor(admission.candidate_source_commit) ||
      !Array.isArray(admission.candidates) ||
      admission.candidates?.length !== candidateTargets.size ||
      admission.candidates.some((candidate) => candidate.source_commit !== admission.candidate_source_commit)) {
    fail(["publication requires the admitted exact source and native pair without reusable publication authority"]);
  }
  if (publication?.source !== admission.candidate_source_commit ||
      publication.previous_tag_source !== historicalState.candidate_source_commit ||
      publication.publication_authorized !== false ||
      publication.release?.html_url !== `https://github.com/rcs2153/workflow-os/releases/tag/v${admission.version}` ||
      typeof publication.release?.published_at !== "string" ||
      !Number.isFinite(Date.parse(publication?.release?.published_at)) ||
      typeof publication.verified_at !== "string" ||
      !Number.isFinite(Date.parse(publication.verified_at)) ||
      Date.parse(publication.verified_at) < Date.parse(publication.release.published_at) ||
      !Array.isArray(admission.expected_assets) ||
      !Array.isArray(publication.downloads)) {
    fail(["publication record must bind the admitted source, previous tag, completed decision and dated verification"]);
  }
  const current = {
    ...admission,
    public_download_evidence: {
      tag_commit: publication.source,
      observed_at: publication.verified_at,
      release: publication.release,
    },
  };
  validateRecordedPublicDownloads(current);
  const downloads = new Map(publication.downloads.map((download) => [download.name, download]));
  if (downloads.size !== admission.expected_assets.length || downloads.size !== publication.downloads.length) {
    fail(["anonymous download evidence must enumerate each admitted asset exactly once"]);
  }
  for (const asset of admission.expected_assets) {
    const observed = downloads.get(asset.name);
    const url = `https://github.com/rcs2153/workflow-os/releases/download/v${admission.version}/${asset.name}`;
    if (!observed || observed.status !== 200 || observed.url !== url ||
        publication.release.assets.find((entry) => entry.name === asset.name)?.browser_download_url !== url ||
        observed.size !== asset.size || observed.digest !== asset.digest) {
      fail([`anonymous download ${asset.name} does not match the admitted asset`]);
    }
  }
  return current;
}

export async function loadPublishedPreview(root, historicalState, packageManifest) {
  const [admission, publication] = await Promise.all([admissionPath, publicationPath].map(async (path) =>
    JSON.parse(await readFile(resolve(root, path), "utf8")),
  ));
  return validatePreviewPublication({
    historicalState, packageManifest, admission, publication,
    isAncestor(commit) {
      return spawnSync("git", ["merge-base", "--is-ancestor", commit, "HEAD"], {
        cwd: root, stdio: "ignore",
      }).status === 0;
    },
  });
}

async function run() {
  const args = process.argv.slice(2);
  if (args.length !== 0 && (args.length !== 4 || args[0] !== "--public-release" ||
      args[2] !== "--tag-commit")) {
    throw new Error("Usage: node scripts/check-release-state.mjs [--public-release <json> --tag-commit <commit>]");
  }
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const state = JSON.parse(await readFile(resolve(root, releaseStatePath), "utf8"));
  const packageManifest = JSON.parse(await readFile(resolve(root, "package.json"), "utf8"));
  const preparation = await readFile(resolve(root, preparationPath), "utf8").then(
    JSON.parse,
    (error) => {
      if (error.code === "ENOENT") return null;
      throw error;
    },
  );
  const { historicalManifest } = prepareReleaseValidation({ state, packageManifest, preparation });
  const documents = new Map();
  const existingPaths = new Set();

  for (const path of new Set([
    ...(state.authority_paths ?? []),
    ...(state.transitions ?? []).flatMap((transition) => transition.required_mentions ?? []),
  ])) {
    documents.set(path, await readFile(resolve(root, path), "utf8"));
  }

  for (const path of (state.transitions ?? []).flatMap((transition) => transition.required_paths ?? [])) {
    await access(resolve(root, path));
    existingPaths.add(path);
  }

  validateReleaseStateSnapshot({
    state,
    packageManifest: historicalManifest,
    documents,
    existingPaths,
    isAncestor(commit) {
      const result = spawnSync("git", ["merge-base", "--is-ancestor", commit, "HEAD"], {
        cwd: root,
        stdio: "ignore",
      });
      return result.status === 0;
    },
  });

  console.log(`Release state is consistent for ${state.version}.`);
  const current = preparation === null ? state : await loadPublishedPreview(root, state, packageManifest);
  if (preparation !== null) {
    console.log(`Verified recorded public prerelease ${current.version}; no reusable publication authority.`);
  }
  if (args.length > 0) {
    const release = JSON.parse(await readFile(args[1], "utf8"));
    const target = release.tag_name === `v${state.version}` ? state : current;
    validatePublicReleaseDownloads({ state: target, release, tagCommit: args[3] });
    console.log(`Public release downloads match the exact native candidate pair for ${target.version}.`);
  }
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
  await run();
}
