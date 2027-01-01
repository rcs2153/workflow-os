import { readdir, readFile, stat } from "node:fs/promises";
import { join, relative } from "node:path";

import { productSurfacePaths, validateProductSurface } from "./check-product-surface.mjs";
import { loadPublishedPreview } from "./check-release-state.mjs";

const requiredFiles = [
  "README.md",
  "LICENSE",
  "CODE_OF_CONDUCT.md",
  "CONTRIBUTING.md",
  "SECURITY.md",
  "CHANGELOG.md",
  "MAINTAINERS.md",
  "MANIFESTO.md",
  "STRATEGY.md",
  "ROADMAP.md",
  "DELIVERY_HISTORY.md",
  "docs/ENGINEERING_STANDARD.md",
  "docs/PROJECT_CHARTER.md",
  "docs/release/SEMVER.md",
  "docs/release/RELEASE_PROCESS.md",
];

async function walk(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  const files = [];

  for (const entry of entries) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      if ([".git", ".tools", "node_modules", "target", "dist"].includes(entry.name)) {
        continue;
      }
      files.push(...await walk(path));
    } else {
      files.push(path);
    }
  }

  return files;
}

const root = new URL("..", import.meta.url).pathname;
const allFiles = await walk(root);
const relativeFiles = new Set(allFiles.map((file) => relative(root, file)));

const missing = requiredFiles.filter((file) => !relativeFiles.has(file));
if (missing.length > 0) {
  throw new Error(`Missing required documentation files: ${missing.join(", ")}`);
}

const productDocuments = new Map(await Promise.all(productSurfacePaths.map(async (path) => [
  path,
  await readFile(join(root, path), "utf8"),
])));
const releaseState = JSON.parse(await readFile(join(root, "docs/release/0.4.0-preview.1_RELEASE_STATE.json"), "utf8"));
const packageManifest = JSON.parse(await readFile(join(root, "package.json"), "utf8"));
validateProductSurface(productDocuments, await loadPublishedPreview(root, releaseState, packageManifest));

// Keep the link used by continuation and planning documents unambiguous.
for (const path of ["ROADMAP.md", "MANIFESTO.md", "STRATEGY.md", "DELIVERY_HISTORY.md"]) {
  const content = productDocuments.get(path) ?? await readFile(join(root, path), "utf8");
  const headings = content.match(/^#{1,6} +Active Delivery Queue *\r?$/gim) ?? [];
  const isRoadmap = path === "ROADMAP.md";
  if (headings.length !== (isRoadmap ? 1 : 0) ||
      (!isRoadmap && !content.includes("(ROADMAP.md#active-delivery-queue)"))) {
    throw new Error(`${path}: only ROADMAP.md may define the Active Delivery Queue; other strategy documents must link to it`);
  }
}

for (const file of allFiles) {
  if (!file.endsWith(".md")) {
    continue;
  }

  const content = await readFile(file, "utf8");
  const lines = content.split("\n");
  lines.forEach((line, index) => {
    if (/[ \t]$/.test(line)) {
      throw new Error(`${relative(root, file)}:${index + 1} has trailing whitespace`);
    }
  });

  const fileStat = await stat(file);
  if (fileStat.size === 0) {
    throw new Error(`${relative(root, file)} is empty`);
  }
}
