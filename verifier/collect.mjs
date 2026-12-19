import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";

const expected = JSON.parse(await readFile(new URL("./expected-pair.json", import.meta.url), "utf8"));
const base = "https://api.github.com/repos/rcs2153/workflow-os";
function requireMatch(condition, label) {
  if (!condition) throw new Error(label);
}
async function bounded(response, limit) {
  const chunks = [];
  let size = 0;
  for await (const chunk of response.body) {
    size += chunk.length;
    requireMatch(size <= limit, "response_scope");
    chunks.push(chunk);
  }
  return Buffer.concat(chunks);
}
async function collect() {
  const value = process.env.GH_SOURCE_READ_TOKEN;
  requireMatch(typeof value === "string" && value.length > 0, "repository_access");
  const headers = { authorization: `Bearer ${value}`, accept: "application/vnd.github+json", "x-github-api-version": "2026-03-10" };
  async function readJson(path) {
    const res = await fetch(base + path, { headers, redirect: "error", signal: AbortSignal.timeout(30_000) });
    requireMatch(res.status === 200, "read_metadata");
    return JSON.parse(await bounded(res, 512 * 1024));
  }
  for (const item of expected.pair) {
    const r = await readJson(`/actions/runs/${item.run}`);
    const a = await readJson(`/actions/artifacts/${item.artifact}`);
    requireMatch(r.id === item.run && r.head_sha === expected.source && r.head_branch === "main" &&
      r.path === `.github/workflows/final-candidate-${item.os}.yml` && r.event === "workflow_dispatch" &&
      r.run_attempt === 1 && r.status === "completed" && r.conclusion === "success", "run_identity");
    requireMatch(a.id === item.artifact && a.name === item.name && a.size_in_bytes === item.size &&
      a.digest === `sha256:${item.zip}` && a.expires_at === item.expires_at && a.expired === false &&
      Date.parse(a.expires_at) > Date.now() && a.workflow_run?.id === item.run &&
      a.workflow_run?.head_sha === expected.source && a.workflow_run?.head_branch === "main" &&
      a.workflow_run?.repository_id === expected.repository_id &&
      a.workflow_run?.head_repository_id === expected.repository_id, "artifact_identity");
    const response = await fetch(`${base}/actions/artifacts/${item.artifact}/zip`, {
      headers, redirect: "manual", signal: AbortSignal.timeout(30_000),
    });
    requireMatch(response.status === 302 && response.headers.get("location"), "artifact_redirect");
    const url = new URL(response.headers.get("location"));
    requireMatch(url.protocol === "https:" && url.hostname.endsWith(".blob.core.windows.net") &&
      !url.port && !url.username && !url.password, "artifact_origin");
    const downloaded = await fetch(url, { redirect: "error", signal: AbortSignal.timeout(60_000) });
    requireMatch(downloaded.status === 200, "artifact_read");
    const bytes = await bounded(downloaded, item.size);
    requireMatch(bytes.length === item.size && createHash("sha256").update(bytes).digest("hex") === item.zip, "artifact_bytes");
    await mkdir(new URL("./out/", import.meta.url), { mode: 0o700 });
    const destination = new URL(`./out/${item.target}/`, import.meta.url);
    await mkdir(destination, { mode: 0o700 });
    await writeFile(new URL("artifact.zip", destination), bytes, { mode: 0o600, flag: "wx" });
    console.log(`${item.target} ${item.artifact} transfer verified`);
  }
}
try {
  await collect();
} catch {
  console.error("Exact artifact transfer failed closed; verify retained files and metadata before continuing.");
  process.exitCode = 1;
}
