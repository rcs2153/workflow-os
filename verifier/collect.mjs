import { createHash } from 'node:crypto';
import { mkdir, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { readFileSync } from 'node:fs';

export const expected = Object.freeze(JSON.parse(readFileSync(new URL('./candidate.json', import.meta.url), 'utf8')));
export const sha = bytes => createHash('sha256').update(bytes).digest('hex');
export function requireValue(value, code) { if (!value) throw new Error(code); }
export function assertNative(platform, architecture) {
  requireValue(platform === 'linux' && architecture === 'x64', 'native_linux_x64_required');
}
export function validateMetadata(a, r, now = Date.now()) {
  requireValue(a.id === expected.artifact && a.size_in_bytes === expected.size, 'artifact_identity');
  requireValue(a.name === `workflow-os-v${expected.version}-linux-${expected.source}`, 'artifact_name');
  requireValue(a.expired === false && Number.isFinite(Date.parse(a.expires_at)) && Date.parse(a.expires_at) > now, 'artifact_expiry');
  requireValue(a.digest === `sha256:${expected.zip}`, 'artifact_digest');
  requireValue(a.workflow_run?.id === expected.run && a.workflow_run?.head_sha === expected.source, 'artifact_binding');
  requireValue(a.workflow_run?.repository_id === expected.repository_id && a.workflow_run?.head_repository_id === expected.repository_id, 'artifact_repository');
  requireValue(r.id === expected.run && r.head_sha === expected.source && r.head_branch === 'main', 'run_identity');
  requireValue(r.path === '.github/workflows/final-candidate-linux.yml' && r.event === 'workflow_dispatch' && r.run_attempt === 1, 'workflow_identity');
  requireValue(r.status === 'completed' && r.conclusion === 'success', 'run_success');
}
export async function boundedBody(response, maximum) {
  const chunks = []; let size = 0;
  for await (const chunk of response.body) {
    size += chunk.length;
    requireValue(size <= maximum, 'response_too_large');
    chunks.push(chunk);
  }
  return Buffer.concat(chunks);
}
export async function retrieve(token, { fetchImpl = fetch, now = Date.now() } = {}) {
  requireValue(typeof token === 'string' && token.length > 0, 'source_read_input_missing');
  const base = `https://api.github.com/repos/${expected.repository}`;
  const headers = { authorization: `Bearer ${token}`, accept: 'application/vnd.github+json', 'x-github-api-version': '2026-03-10' };
  async function json(path) {
    const r = await fetchImpl(base + path, { headers, redirect: 'error', signal: AbortSignal.timeout(30000) });
    requireValue(r.status === 200, 'metadata_read_failed');
    return JSON.parse(await boundedBody(r, 256 * 1024));
  }
  const a = await json(`/actions/artifacts/${expected.artifact}`);
  const r = await json(`/actions/runs/${expected.run}`);
  validateMetadata(a, r, now);
  const redirect = await fetchImpl(`${base}/actions/artifacts/${expected.artifact}/zip`, { headers, redirect: 'manual', signal: AbortSignal.timeout(30000) });
  requireValue(redirect.status === 302, 'artifact_redirect_required');
  const location = new URL(redirect.headers.get('location'));
  requireValue(location.protocol === 'https:' && location.hostname.endsWith('.blob.core.windows.net') && !location.username && !location.password, 'artifact_storage_origin');
  const downloaded = await fetchImpl(location, { redirect: 'error', signal: AbortSignal.timeout(60000) });
  requireValue(downloaded.status === 200, 'artifact_read_failed');
  const bytes = await boundedBody(downloaded, expected.size);
  requireValue(bytes.length === expected.size && sha(bytes) === expected.zip, 'artifact_bytes_mismatch');
  return { bytes, receipt: { ...expected, retrieved_at: new Date(now).toISOString(), expires_at: a.expires_at, publication_authorized: false, native_tested: false } };
}
async function main() {
  requireValue(process.argv.length === 2, 'arguments_not_supported');
  assertNative(process.platform, process.arch);
  const result = await retrieve(process.env.GH_SOURCE_READ_TOKEN);
  await mkdir('out', { recursive: true, mode: 0o700 });
  await mkdir('out/linux-review', { recursive: false, mode: 0o700 });
  await writeFile('out/linux-review/artifact.zip', result.bytes, { flag: 'wx', mode: 0o600 });
  await writeFile('out/linux-review/transport.json', JSON.stringify(result.receipt, null, 2), { flag: 'wx', mode: 0o600 });
  console.log('exact_artifact_transport_verified');
}
if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  main().catch(() => { console.error('linux_review_transport_failed_closed'); process.exitCode = 1; });
}
