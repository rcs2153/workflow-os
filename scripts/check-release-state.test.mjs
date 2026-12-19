import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";

import { prepareReleaseValidation, validatePreviewPublication, validatePublicReleaseDownloads, validateReleaseStateSnapshot } from "./check-release-state.mjs";
import { productSurfacePaths, validateProductSurface } from "./check-product-surface.mjs";

const finalCommit = "0d5a9c2ae26f42fc4efa907942a66e49a9e41c59";
const workflowCommit = "b0bbb4994c8b6b9816e43e38eae8cd17005e908a";
const candidateCommit = "33a77cb27fb989cb4e1695788df5eee591695aa6";
const checklistPath = "docs/release/0.4.0-preview.1_RELEASE_CHECKLIST.md";
const candidateReportPath = "docs/concepts/0.4.0-preview.1_NATIVE_CANDIDATE_PRODUCTION_REPORT.md";
const transferReportPath = "docs/concepts/0.4.0-preview.1_SCOPED_CANDIDATE_TRANSFER_REPORT.md";

function publicDownloadsFixture() {
  const { state } = fixture();
  const assets = state.candidates.flatMap((candidate, index) => {
    const archive = candidate.archive_name;
    const checksum = `${candidate.archive_sha256}  ${archive}\n`;
    return [
      { id: index * 2 + 1, name: archive, state: "uploaded", size: 4096, digest: `sha256:${candidate.archive_sha256}` },
      { id: index * 2 + 2, name: `${archive}.sha256`, state: "uploaded", size: Buffer.byteLength(checksum), digest: `sha256:${createHash("sha256").update(checksum).digest("hex")}` },
    ];
  });
  return {
    state,
    tagCommit: state.candidate_source_commit,
    release: { id: 123, tag_name: `v${state.version}`, draft: false, prerelease: true, assets },
  };
}

test("validates observed native release assets and exact checksum text", () => {
  assert.doesNotThrow(() => validatePublicReleaseDownloads(publicDownloadsFixture()));
});

test("source URLs, Actions output, and incomplete uploads cannot stand in for release assets", () => {
  const input = publicDownloadsFixture();
  input.release.tarball_url = "https://api.github.com/repos/rcs2153/workflow-os/tarball/example";
  input.release.assets = [];
  assert.throws(() => validatePublicReleaseDownloads(input), /exactly two native archives/);
  const incomplete = publicDownloadsFixture();
  incomplete.release.assets[0].state = "starter";
  assert.throws(() => validatePublicReleaseDownloads(incomplete), /asset .*incomplete/);
});

test("rejects publication with wrong archive or checksum digest and missing checksum metadata", () => {
  for (const index of [0, 1]) {
    const input = publicDownloadsFixture();
    input.release.assets[index].digest = `sha256:${"f".repeat(64)}`;
    assert.throws(() => validatePublicReleaseDownloads(input), /does not match the candidate/);
  }
  const missing = publicDownloadsFixture();
  delete missing.release.assets[1].digest;
  assert.throws(() => validatePublicReleaseDownloads(missing), /does not match the candidate/);
});

test("rejects draft releases, tag drift, and ambiguous or missing asset inventory", () => {
  for (const mutate of [
    (input) => { input.release.draft = true; },
    (input) => { input.tagCommit = "f".repeat(40); },
    (input) => { input.release.tag_name = "v0.3.0-preview.1"; },
    (input) => { input.release.assets.push(input.release.assets[0]); },
    (input) => { delete input.release.assets; },
  ]) {
    const input = publicDownloadsFixture();
    mutate(input);
    assert.throws(() => validatePublicReleaseDownloads(input), /Release state validation failed/);
  }
});

async function previewPublicationFixture() {
  const load = async (name) => JSON.parse(await readFile(new URL(`../docs/release/${name}`, import.meta.url), "utf8"));
  return {
    historicalState: await load("0.4.0-preview.1_RELEASE_STATE.json"),
    packageManifest: { version: "0.4.0-preview.2" },
    admission: await load("0.4.0-preview.2_ADMITTED_PAIR.json"),
    publication: await load("0.4.0-preview.2_PUBLICATION_RECORD.json"),
    isAncestor: (commit) => commit === "52528f2ac34a2f9da322680276a83722a1ce5071",
  };
}

test("recorded patched preview is published only against its admitted exact source and assets", async () => {
  const input = await previewPublicationFixture();
  const current = validatePreviewPublication(input);
  assert.equal(current.version, "0.4.0-preview.2");
  assert.equal(current.publication_authorized, false);
  assert.equal(current.public_download_evidence.release.id, 488891899);
  for (const mutate of [
    (x) => { x.admission.admission_decision.decision = "denied"; },
    (x) => { x.admission.admission_decision.public_release_authority = true; },
    (x) => { x.admission.candidates[0].source_commit = "f".repeat(40); },
    (x) => { x.admission.expected_assets.pop(); },
    (x) => { x.publication.source = "f".repeat(40); },
    (x) => { x.publication.previous_tag_source = "f".repeat(40); },
    (x) => { x.publication.publication_authorized = true; },
    (x) => { x.publication.release.draft = true; },
    (x) => { x.publication.release.prerelease = false; },
    (x) => { x.publication.release.tag_name = "v0.4.0-preview.1"; },
    (x) => { x.publication.release.html_url = "https://example.com/release"; },
    (x) => { x.publication.release.assets[0].browser_download_url = "https://example.com/archive"; },
    (x) => { x.publication.release.assets[0].size += 1; },
    (x) => { x.publication.release.assets[0].digest = "sha256:" + "f".repeat(64); },
    (x) => { x.publication.verified_at = "2020-01-01T00:00:00Z"; },
    (x) => { x.publication.downloads[0].status = 404; },
    (x) => { x.publication.downloads[0].url = "https://example.com/archive"; },
    (x) => { x.publication.downloads[0].size += 1; },
    (x) => { x.publication.downloads[0].digest = "sha256:" + "f".repeat(64); },
    (x) => { x.publication.downloads.push(x.publication.downloads[0]); },
    (x) => { x.publication.downloads.pop(); },
    (x) => { x.isAncestor = () => false; },
  ]) {
    const changed = await previewPublicationFixture();
    mutate(changed);
    assert.throws(() => validatePreviewPublication(changed), /Release state validation failed/);
  }
  assert.throws(() => validatePreviewPublication({ ...input, publication: null }), /Release state validation failed/);
});

test("product docs reject categorical capability drift and unsupported native-download claims", async () => {
  const docs = new Map(await Promise.all(productSurfacePaths.map(async (path) => [
    path,
    await readFile(new URL(`../${path}`, import.meta.url), "utf8"),
  ])));
  const state = validatePreviewPublication(await previewPublicationFixture());
  assert.doesNotThrow(() => validateProductSurface(docs, state));
  const stale = new Map(docs);
  stale.set("AGENTS.md", `${docs.get("AGENTS.md")}\n- hosted/distributed runtime;\n`);
  assert.throws(() => validateProductSurface(stale), /categorically excludes/);
  const broadened = new Map(docs);
  const path = "docs/user-guide/current-product-contract.md";
  broadened.set(path, docs.get(path).replace("single-tenant no-write alpha", "production multi-tenant runtime"));
  assert.throws(() => validateProductSurface(broadened), /bounded product capability summary/);
  assert.throws(() => validateProductSurface(docs), /requires a dated observation/);
  const wrongTag = structuredClone(state);
  wrongTag.public_download_evidence.tag_commit = "0".repeat(40);
  assert.throws(() => validateProductSurface(docs, wrongTag), /resolved tag must match/);
  const wrongAsset = structuredClone(state);
  wrongAsset.public_download_evidence.release.assets[0].digest = "sha256:" + "0".repeat(64);
  assert.throws(() => validateProductSurface(docs, wrongAsset), /does not match the candidate/);
  const missingLink = new Map(docs);
  missingLink.set("README.md", docs.get("README.md").replaceAll(
    "https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.2",
    "https://github.com/rcs2153/workflow-os/releases",
  ));
  assert.throws(() => validateProductSurface(missingLink, state), /link the native downloads/);
  for (const path of ["README.md", "docs/user-guide/README.md", "docs/user-guide/current-product-contract.md"]) {
    const staleLink = new Map(docs);
    staleLink.set(path, docs.get(path).replace(
      "https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.2",
      "https://github.com/rcs2153/workflow-os/releases/tag/v0.4.0-preview.1",
    ));
    assert.throws(() => validateProductSurface(staleLink, state), /current release summary|current verified prerelease/);
  }
  for (const [file, heading, stale] of [
    ["ROADMAP.md", "## Roadmap At A Glance", "The replacement is not admitted or published."],
    ["ROADMAP.md", "### Separate Release Lane", "| P0 preview publication | **Blocked.** |"],
    [path, "## Maturity", "Publication is still unauthorized and separate."],
  ]) {
    const contradiction = new Map(docs);
    contradiction.set(file, docs.get(file).replace(`${heading}\n`, `${heading}\n\n${stale}\n`));
    assert.throws(() => validateProductSurface(contradiction, state), /current release summary must agree/);
  }
});

function fixture() {
  const finalReport = "Merged through PR #712 at 0d5a9c2ae26f42fc4efa907942a66e49a9e41c59.";
  const workflowReport = "Merged through PR #713 at b0bbb4994c8b6b9816e43e38eae8cd17005e908a.";
  const sharedAuthority = `${finalReport}\n${workflowReport}`;
  const macArchive = "a".repeat(64);
  const macBinary = "b".repeat(64);
  const linuxArchive = "c".repeat(64);
  const linuxBinary = "d".repeat(64);
  const linuxArtifact = `workflow-os-v0.4.0-preview.1-linux-${candidateCommit}`;
  const candidateReport = [
    candidateCommit,
    "41896138868",
    macArchive,
    macBinary,
    linuxArchive,
    linuxBinary,
    "41903586104",
    "13358439075",
    linuxArtifact,
  ].join("\n");
  return {
    state: {
      schema_version: "workflowos.dev/release-state/v1",
      version: "0.4.0-preview.1",
      publication_authorized: false,
      authority_paths: ["ROADMAP.md", "final.md", "workflow.md", "plan.md", checklistPath, candidateReportPath],
      candidate_source_commit: candidateCommit,
      candidate_ci_run_id: 41896138868,
      candidates: [
        {
          target: "aarch64-apple-darwin",
          source_commit: candidateCommit,
          archive_name: "workflow-os-v0.4.0-preview.1-aarch64-apple-darwin.tar.gz",
          archive_sha256: macArchive,
          binary_sha256: macBinary,
          posture: "final_candidate",
          working_tree_clean: true,
          storage_posture: "local_ignored_dist",
          publication_authorized: false,
        },
        {
          target: "x86_64-unknown-linux-musl",
          source_commit: candidateCommit,
          workflow_definition_commit: candidateCommit,
          workflow_run_id: 41903586104,
          artifact_id: 13358439075,
          storage_artifact_name: linuxArtifact,
          archive_name: "workflow-os-v0.4.0-preview.1-x86_64-unknown-linux-musl.tar.gz",
          archive_sha256: linuxArchive,
          binary_sha256: linuxBinary,
          posture: "final_candidate",
          working_tree_clean: true,
          retention_days: 7,
          expires_at: "2026-11-11T20:11:42Z",
          publication_authorized: false,
        },
      ],
      transitions: [
        {
          id: "final_packaging_implementation",
          status: "merged",
          pull_request: 712,
          merge_commit: finalCommit,
          required_paths: ["scripts/package-release.mjs"],
          required_mentions: ["final.md", "plan.md", "ROADMAP.md"],
        },
        {
          id: "linux_candidate_workflow",
          status: "merged",
          pull_request: 713,
          merge_commit: workflowCommit,
          required_paths: [".github/workflows/final-candidate-linux.yml"],
          required_mentions: ["workflow.md", "plan.md", "ROADMAP.md"],
        },
      ],
    },
    packageManifest: { version: "0.4.0-preview.1" },
    documents: new Map([
      ["ROADMAP.md", sharedAuthority],
      ["final.md", finalReport],
      ["workflow.md", workflowReport],
      ["plan.md", sharedAuthority],
      [checklistPath, "- [x] Exact-commit Linux candidate workflow is implemented, reviewed, and\n  merged before dispatch."],
      [candidateReportPath, candidateReport],
    ]),
    existingPaths: new Set([
      "scripts/package-release.mjs",
      ".github/workflows/final-candidate-linux.yml",
    ]),
    isAncestor: () => true,
  };
}

function hostedTransferFixture() {
  const input = fixture();
  const priorCommit = input.state.candidate_source_commit;
  const transferCommit = "e".repeat(40);
  const reportFacts = [transferCommit, priorCommit, "41896139999"];

  input.state.candidate_source_commit = transferCommit;
  input.state.candidate_ci_run_id = 41896139999;
  input.state.candidate_transfer_status = "verified_bounded_actions_artifacts";
  input.state.supersedes_candidate_source_commit = priorCommit;
  input.state.candidate_evidence_report_path = transferReportPath;
  input.state.authority_paths.push(transferReportPath);
  input.state.candidates = [
    {
      target: "aarch64-apple-darwin",
      source_commit: transferCommit,
      workflow_definition_path: ".github/workflows/final-candidate-macos.yml",
      workflow_definition_commit: transferCommit,
      workflow_run_id: 41945942592,
      workflow_run_attempt: 1,
      workflow_run_conclusion: "success",
      workflow_actor: "maintainer",
      workflow_run_created_at: "2030-11-05T01:01:00Z",
      artifact_id: 13378129896,
      artifact_size_bytes: 5213240,
      artifact_created_at: "2030-11-05T01:08:56Z",
      storage_artifact_name: `workflow-os-v0.4.0-preview.1-macos-${transferCommit}`,
      storage_posture: "bounded_actions_artifact",
      archive_name: "workflow-os-v0.4.0-preview.1-aarch64-apple-darwin.tar.gz",
      archive_sha256: "1".repeat(64),
      binary_sha256: "2".repeat(64),
      artifact_digest_sha256: "3".repeat(64),
      candidate_evidence_schema_version: "workflowos.dev/final-candidate-evidence/v1",
      candidate_evidence_sha256: "4".repeat(64),
      binary_shape: "Mach-O 64-bit executable arm64",
      native_version_output: "workflow-os 0.4.0-preview.1",
      posture: "final_candidate",
      working_tree_clean: true,
      retention_days: 7,
      expires_at: "2030-11-12T01:08:56Z",
      publication_authorized: false,
    },
    {
      target: "x86_64-unknown-linux-musl",
      source_commit: transferCommit,
      workflow_definition_path: ".github/workflows/final-candidate-linux.yml",
      workflow_definition_commit: transferCommit,
      workflow_run_id: 41945946070,
      workflow_run_attempt: 1,
      workflow_run_conclusion: "success",
      workflow_actor: "maintainer",
      workflow_run_created_at: "2030-11-05T01:01:30Z",
      artifact_id: 13379065507,
      artifact_size_bytes: 5765457,
      artifact_created_at: "2030-11-05T01:08:12Z",
      storage_artifact_name: `workflow-os-v0.4.0-preview.1-linux-${transferCommit}`,
      storage_posture: "bounded_actions_artifact",
      archive_name: "workflow-os-v0.4.0-preview.1-x86_64-unknown-linux-musl.tar.gz",
      archive_sha256: "5".repeat(64),
      binary_sha256: "6".repeat(64),
      artifact_digest_sha256: "7".repeat(64),
      candidate_evidence_schema_version: "workflowos.dev/final-candidate-evidence/v1",
      candidate_evidence_sha256: "8".repeat(64),
      binary_shape: "ELF 64-bit LSB pie executable, x86-64, static-pie linked",
      native_version_output: "workflow-os 0.4.0-preview.1",
      posture: "final_candidate",
      working_tree_clean: true,
      retention_days: 7,
      expires_at: "2030-11-12T01:08:12Z",
      publication_authorized: false,
    },
  ];

  for (const candidate of input.state.candidates) {
    reportFacts.push(
      candidate.archive_sha256,
      candidate.binary_sha256,
      String(candidate.workflow_run_id),
      String(candidate.workflow_run_attempt),
      String(candidate.artifact_id),
      candidate.artifact_digest_sha256,
      candidate.candidate_evidence_sha256,
      candidate.storage_artifact_name,
    );
  }
  input.documents.set(transferReportPath, reportFacts.join("\n"));
  return input;
}

test("accepts exact merged release-state authority", () => {
  assert.doesNotThrow(() => validateReleaseStateSnapshot(fixture()));
});

test("accepts symmetric exact-source bounded Actions candidate transfer evidence", () => {
  assert.doesNotThrow(() => validateReleaseStateSnapshot(hostedTransferFixture()));
});

test("rejects mixed hosted and local candidate storage", () => {
  const input = hostedTransferFixture();
  input.state.candidates[0].storage_posture = "local_ignored_dist";
  assert.throws(() => validateReleaseStateSnapshot(input), /must not mix bounded Actions artifacts/);
});

test("rejects hosted transfer without explicit verified status", () => {
  const input = hostedTransferFixture();
  delete input.state.candidate_transfer_status;
  assert.throws(() => validateReleaseStateSnapshot(input), /require verified_bounded_actions_artifacts/);
});

test("rejects hosted transfer without a distinct superseded source", () => {
  const input = hostedTransferFixture();
  input.state.supersedes_candidate_source_commit = input.state.candidate_source_commit;
  assert.throws(() => validateReleaseStateSnapshot(input), /distinct exact superseded candidate source/);
});

test("rejects nonterminal hosted workflow evidence", () => {
  const input = hostedTransferFixture();
  input.state.candidates[1].workflow_run_conclusion = "failure";
  assert.throws(() => validateReleaseStateSnapshot(input), /workflow run must be terminal success/);
});

test("rejects incomplete hosted workflow identity", () => {
  const input = hostedTransferFixture();
  input.state.candidates[0].workflow_definition_path = ".github/workflows/final-candidate-linux.yml";
  delete input.state.candidates[1].workflow_actor;
  assert.throws(
    () => validateReleaseStateSnapshot(input),
    /exact target workflow definition path[\s\S]*bounded workflow actor and run creation time/,
  );
});

test("rejects incomplete hosted artifact metadata", () => {
  const input = hostedTransferFixture();
  delete input.state.candidates[0].artifact_digest_sha256;
  input.state.candidates[1].expires_at = "2030-11-06T01:08:12Z";
  delete input.state.candidates[1].candidate_evidence_schema_version;
  assert.throws(
    () => validateReleaseStateSnapshot(input),
    /artifact and candidate-evidence SHA-256[\s\S]*bounded seven-day artifact retention[\s\S]*supported candidate-evidence schema/,
  );
});

test("rejects hosted artifact identity or binary-shape drift", () => {
  const input = hostedTransferFixture();
  input.state.candidates[0].storage_artifact_name = "workflow-os-v0.4.0-preview.1-macos-wrong";
  input.state.candidates[1].binary_shape = "ELF 64-bit ARM";
  assert.throws(
    () => validateReleaseStateSnapshot(input),
    /artifact name must be[\s\S]*expected native binary shape/,
  );
});

test("rejects transition-sensitive merge-pending language", () => {
  const input = fixture();
  input.documents.set("ROADMAP.md", `${input.documents.get("ROADMAP.md")}\nmerge pending`);
  assert.throws(() => validateReleaseStateSnapshot(input), /transition-sensitive merge-pending language/);
});

test("rejects an unchecked merged-workflow gate", () => {
  const input = fixture();
  input.documents.set(checklistPath, "- [ ] Exact-commit Linux candidate workflow is implemented, reviewed, and\n  merged before dispatch.");
  assert.throws(() => validateReleaseStateSnapshot(input), /does not close the merged Linux candidate workflow gate/);
});

test("rejects a merge commit outside current history", () => {
  const input = fixture();
  input.isAncestor = (commit) => commit !== workflowCommit;
  assert.throws(() => validateReleaseStateSnapshot(input), /linux_candidate_workflow merge commit is not an ancestor of HEAD/);
});

test("rejects publication authority without a separate decision", () => {
  const input = fixture();
  input.state.publication_authorized = true;
  assert.throws(() => validateReleaseStateSnapshot(input), /must keep publication_authorized false/);
});

test("rejects active release version drift", () => {
  const input = fixture();
  input.packageManifest.version = "0.4.0-preview.2";
  assert.throws(() => validateReleaseStateSnapshot(input), /does not match package version/);
});

test("preparation preserves the published pair and grants no publication", async () => {
  const load = async (name) => JSON.parse(await readFile(new URL(`../docs/release/${name}`, import.meta.url), "utf8"));
  const input = {
    state: await load("0.4.0-preview.1_RELEASE_STATE.json"),
    packageManifest: { version: "0.4.0-preview.2" },
    preparation: await load("0.4.0-preview.2_CANDIDATE_PREPARATION.json"),
  };
  assert.deepEqual(prepareReleaseValidation(input), { historicalManifest: { version: "0.4.0-preview.1" } });
  assert.throws(() => prepareReleaseValidation({ ...input, packageManifest: { version: "0.4.0-preview.3" } }),
    /does not match package version/);
  assert.throws(() => prepareReleaseValidation({ ...input, preparation: { ...input.preparation, publication_authorized: true } }),
    /exact unpublished successor/);
  assert.throws(() => prepareReleaseValidation({ ...input, state: { ...input.state, public_download_evidence: undefined } }),
    /dated observation/);
  assert.throws(() => prepareReleaseValidation({ ...input, state: { ...input.state, candidate_source_commit: candidateCommit } }),
    /historical published record/);
  assert.throws(() => prepareReleaseValidation({ ...input, preparation: { ...input.preparation, artifacts: [] } }),
    /exact unpublished successor/);
});

test("rejects missing or duplicate native candidate targets", () => {
  const input = fixture();
  input.state.candidates[1] = { ...input.state.candidates[0] };
  assert.throws(() => validateReleaseStateSnapshot(input), /exactly one record for each selected native target/);
});

test("rejects candidate source drift", () => {
  const input = fixture();
  input.state.candidates[0].source_commit = finalCommit;
  assert.throws(() => validateReleaseStateSnapshot(input), /source commit does not match candidate_source_commit/);
});

test("rejects invalid candidate checksums", () => {
  const input = fixture();
  input.state.candidates[0].archive_sha256 = "not-a-checksum";
  assert.throws(() => validateReleaseStateSnapshot(input), /must record lowercase SHA-256/);
});

test("rejects candidate publication authority", () => {
  const input = fixture();
  input.state.candidates[1].publication_authorized = true;
  assert.throws(() => validateReleaseStateSnapshot(input), /must keep publication_authorized false/);
});

test("rejects Linux workflow or retention drift", () => {
  const input = fixture();
  input.state.candidates[1].workflow_definition_commit = workflowCommit;
  input.state.candidates[1].retention_days = 30;
  assert.throws(
    () => validateReleaseStateSnapshot(input),
    /workflow definition commit must equal candidate_source_commit[\s\S]*bounded seven-day artifact retention/,
  );
});

test("rejects Linux artifact identity drift", () => {
  const input = fixture();
  input.state.candidates[1].storage_artifact_name = "workflow-os-v0.4.0-preview.1-linux-wrong";
  assert.throws(() => validateReleaseStateSnapshot(input), /artifact name must be/);
});

test("rejects a candidate source outside current history", () => {
  const input = fixture();
  input.isAncestor = (commit) => commit !== candidateCommit;
  assert.throws(() => validateReleaseStateSnapshot(input), /candidate_source_commit is not an ancestor of HEAD/);
});

test("rejects candidate evidence omitted from the production report", () => {
  const input = fixture();
  input.documents.set(candidateReportPath, candidateCommit);
  assert.throws(() => validateReleaseStateSnapshot(input), /does not cite candidate fact/);
});

test("CI gives the release-state documentation check complete Git history", async () => {
  const workflow = await readFile(".github/workflows/ci.yml", "utf8");
  const typescriptJob = workflow.match(/\n  typescript:\n(?<body>[\s\S]*?)(?=\n  [a-z][a-z0-9_-]*:\n|$)/)?.groups?.body;

  assert.ok(typescriptJob, "TypeScript And Docs job must exist");
  assert.match(
    typescriptJob,
    /- name: Checkout\n\s+uses: actions\/checkout@v4\n\s+with:\n\s+fetch-depth: 0/,
    "the ancestry-sensitive documentation job must fetch the complete commit graph",
  );
  assert.match(typescriptJob, /- name: Documentation checks\n\s+run: npm run check:docs/);
});
