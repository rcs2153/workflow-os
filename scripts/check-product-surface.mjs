import { validateRecordedPublicDownloads } from "./check-release-state.mjs";

const boundary = [
  "The strongest supported path is local governed execution with durable evidence and WorkReports.",
  "The hosted API/worker is a single-tenant no-write alpha, not production hosting.",
  "External writes are limited to explicit GitHub sandbox paths for PR comments and managed draft PRs.",
  "Side-effect governance is implemented on documented paths; it is not general provider automation.",
].join("\n");

export const productBoundaryPaths = [
  "AGENTS.md",
  "README.md",
  "docs/user-guide/current-product-contract.md",
];

export const productSurfacePaths = [...productBoundaryPaths, "ROADMAP.md"];

function checkPublishedSummary(documents, path, heading, evidenceLink, level = 2) {
  const headingLine = `${"#".repeat(level)} ${heading}`;
  const sectionBreak = new RegExp(`\\r?\\n(?=#{1,${level}} )`);
  const section = (documents.get(path) ?? "").split(sectionBreak)
    .find((part) => part.startsWith(`${headingLine}\n`) || part.startsWith(`${headingLine}\r\n`)) ?? "";
  const stale = /\b(?:not (?:yet |admitted or )?published|neither admitted nor published|publication\s+(?:\|\s*)?\**(?:(?:is|remains)\s+)?(?:still\s+)?(?:unauthorized|not authorized|blocked|pending))\b/i;
  if (!section.includes(evidenceLink) || !/\bpublished\b/i.test(section) || stale.test(section)) {
    throw new Error(`${path} current release summary must agree with the verified published prerelease`);
  }
}

export function validateProductSurface(documents, releaseState) {
  for (const path of productBoundaryPaths) {
    const content = documents.get(path) ?? "";
    if (!content.replaceAll("\r\n", "\n").includes(boundary)) {
      throw new Error(`${path} must contain the current bounded product capability summary`);
    }
    if (/^\s*-\s+(?:hosted\/distributed runtime|write-capable adapters|side-effect boundary implementation)[.;]?\s*$/m.test(content)) {
      throw new Error(`${path} categorically excludes an implemented bounded capability`);
    }
  }
  const readme = documents.get("README.md");
  const claimsNative = /Published preview archives and checksums are available/i.test(readme);
  if (claimsNative || releaseState?.public_download_evidence !== undefined) {
    validateRecordedPublicDownloads(releaseState);
    if (!claimsNative || !readme.includes(
      `https://github.com/rcs2153/workflow-os/releases/tag/v${releaseState.version}`,
    )) {
      throw new Error("README.md must link the native downloads to the verified prerelease");
    }
    checkPublishedSummary(documents, "ROADMAP.md", "Roadmap At A Glance", "#verified-public-downloads");
    checkPublishedSummary(documents, "ROADMAP.md", "Separate Release Lane", "#verified-public-downloads", 3);
    checkPublishedSummary(
      documents, "docs/user-guide/current-product-contract.md", "Maturity",
      `https://github.com/rcs2153/workflow-os/releases/tag/v${releaseState.version}`,
    );
  } else if (!/GitHub-generated source archives only\. The published previews have\s+no attached native binaries or checksum files\./.test(readme)) {
    throw new Error("README.md must disclose the currently verified source-only release downloads");
  }
  if (!readme.includes("docs/release/RELEASE_PROCESS.md#public-download-evidence")) {
    throw new Error("README.md must link to public download verification");
  }
}
