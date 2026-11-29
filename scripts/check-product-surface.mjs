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

export function validateProductSurface(documents) {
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
  if (!/GitHub-generated source archives only\. The published previews have\s+no attached native binaries or checksum files\./.test(readme) ||
      /Published preview archives and checksums are available/i.test(readme)) {
    throw new Error("README.md must disclose the currently verified source-only release downloads");
  }
  if (!readme.includes("docs/release/RELEASE_PROCESS.md#public-download-evidence")) {
    throw new Error("README.md must link to public download verification");
  }
}
