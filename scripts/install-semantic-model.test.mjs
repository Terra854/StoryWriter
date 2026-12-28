/** Offline installer tests use tiny synthetic payloads and never reach a model service. */
import { strict as assert } from 'node:assert';
import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';
import { mkdtemp, readFile, readdir, rm, symlink, unlink, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, URL } from 'node:url';
import { test } from 'node:test';
import { install } from './install-semantic-model.mjs';

/** Count simulated requests and preserve the expected hash independently of each response. */
async function fixture(t) {
  const parent = await mkdtemp(join(tmpdir(), 'semantic-install-'));
  t.after(() => rm(parent, { recursive: true, force: true }));
  const root = join(parent, 'revision');
  const files = { 'tokenizer.json': '{}', 'model.safetensors': 'test bytes' };
  const bundle = {
    revision: 'abc123',
    repository: 'owner/model',
    files: Object.fromEntries(
      Object.entries(files).map(([name, data]) => [
        name,
        { bytes: data.length, sha256: createHash('sha256').update(data).digest('hex') },
      ]),
    ),
  };
  const requested = [];
  const request = (url) => {
    requested.push(url.href);
    return [Buffer.from(files[url.pathname.split('/').pop()])];
  };
  return { parent, root, files, requested, options: { bundle, request } };
}

test('checks are offline and a verified copy is reused without another download', async (t) => {
  const { root, options, requested } = await fixture(t);
  await assert.rejects(install(root, { ...options, check: true }), /unavailable/);
  assert.deepEqual(requested, []);
  await install(root, options);
  await install(root, { ...options, check: true });
  await install(root, options);
  assert.deepEqual(requested, [
    'https://huggingface.co/owner/model/resolve/abc123/tokenizer.json',
    'https://huggingface.co/owner/model/resolve/abc123/model.safetensors',
  ]);
  assert.equal(await readFile(join(root, 'model.safetensors'), 'utf8'), 'test bytes');
});

test('a truncated, changed or oversized response leaves no installation or scratch files', async (t) => {
  const { root, parent, files, options } = await fixture(t);
  for (const response of ['short', 'test bYtes', 'oversize payload']) {
    files['model.safetensors'] = response;
    await assert.rejects(install(root, options), /verification failed|exceeded/);
    assert.deepEqual(await readdir(parent), []);
  }
});

test('an existing damaged file is reported and preserved even when install is requested', async (t) => {
  const { root, requested, options } = await fixture(t);
  await install(root, options);
  const target = join(root, 'tokenizer.json');
  await writeFile(target, '[]');
  await assert.rejects(install(root, options), /verification failed/);
  assert.equal(requested.length, 2);
  assert.equal(await readFile(target, 'utf8'), '[]');
});

test('relative paths and repository-local destinations fail before a request', async (t) => {
  const { parent, options, requested } = await fixture(t);
  const repository = fileURLToPath(new URL('../', import.meta.url));
  await assert.rejects(install('relative', options), /absolute/);
  await assert.rejects(install(join(repository, 'models'), options), /outside the repository/);
  const link = join(parent, 'alias');
  await symlink(repository, link, 'junction');
  try {
    await assert.rejects(
      install(join(link, 'models'), { ...options, check: true }),
      /outside the repository/,
    );
  } finally {
    await unlink(link);
  }
  assert.deepEqual(requested, []);
});
