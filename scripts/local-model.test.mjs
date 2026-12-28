/** Offline launcher tests use inert files, a simulated process and in-memory metadata.
 * No server, model, network connection or application profile is required. */
import { strict as assert } from 'node:assert';
import { createHash } from 'node:crypto';
import { EventEmitter } from 'node:events';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { prepare, serverArgs, supervise } from './local-model.mjs';

/** Only the file preflight reads these synthetic bytes. They are never executed. */
async function fixture(t) {
  const root = await mkdtemp(join(tmpdir(), 'local model test-'));
  t.after(() => rm(root, { recursive: true, force: true }));
  const server = join(root, 'llama-server.exe');
  const weights = join(root, 'local model.gguf');
  const manifest = join(root, 'reference.json');
  await writeFile(server, 'inert');
  await writeFile(weights, 'GGUF synthetic weights');
  const reference = {
    schema_version: 1,
    runtime: 'llama.cpp',
    build_info: 'sample',
    base_url: 'http://127.0.0.1:8080/v1',
    model_alias: 'storywriter-gemma4-12b',
    repository: 'sample',
    quantization: 'Q4_0',
    revision: 'a'.repeat(40),
    filename: 'local model.gguf',
    total_slots: 1,
    context_per_slot: 32768,
    sha256: createHash('sha256').update('GGUF synthetic weights').digest('hex'),
  };
  await writeFile(manifest, JSON.stringify(reference));
  return { args: ['--server', server, '--weights', weights], weights, manifest };
}

test('preflight preserves paths with spaces, fixes loopback and rejects unapproved flags', async (t) => {
  const { args, weights } = await fixture(t);
  const config = await prepare(['check', ...args]);
  const options = serverArgs(config);
  assert.equal(options[options.indexOf('-m') + 1], weights);
  assert.equal(options[options.indexOf('--host') + 1], '127.0.0.1');
  assert.equal(options[options.indexOf('--parallel') + 1], '1');
  assert.ok(options.includes('--offline') && options.includes('--no-ui'));
  await assert.rejects(
    supervise(config, { available: () => assert.fail('unexpected network') }),
    /Use start/,
  );
  for (const extra of [
    ['--port', '0'],
    ['--context', '33'],
    ['--alias', '-x'],
    ['--host', '0.0.0.0'],
    ['--api-key', 'secret'],
  ]) {
    await assert.rejects(prepare(['check', ...args, ...extra]));
  }
});

test('optional operator manifest binds the selected configuration and exact model bytes', async (t) => {
  const { args, manifest, weights } = await fixture(t);
  const command = ['check', ...args, '--manifest', manifest];
  assert.equal((await prepare(command)).build, 'sample');
  await assert.rejects(prepare([...command, '--port', '8081']), /Reference manifest/);
  await writeFile(weights, 'GGUF different weights');
  await assert.rejects(prepare(command), /checksum mismatch/);
});

test('a download placeholder fails locally before any launch', async (t) => {
  const { args, weights } = await fixture(t);
  await writeFile(weights, 'version https://git-lfs.github.com/spec/v1');
  await assert.rejects(prepare(['start', ...args]), /GGUF header/);
});

/** Exercise shutdown using a child handle only. All networking and spawning are replaced. */
function simulation() {
  const child = new EventEmitter();
  const signals = new EventEmitter();
  const sent = [];
  const messages = [];
  child.kill = (signal) => {
    sent.push(signal);
    child.emit('exit');
  };
  const config = {
    mode: 'start',
    port: 8080,
    weights: 'mock.gguf',
    alias: 'local',
    context: 2048,
    build: 'test',
  };
  const props = {
    model_path: config.weights,
    model_alias: config.alias,
    total_slots: 1,
    default_generation_settings: { n_ctx: config.context },
    build_info: config.build,
  };
  const options = {
    available: async () => {},
    start: () => child,
    signals,
    log: (message) => messages.push(message),
    inspect: async () => props,
  };
  return { child, signals, sent, messages, config, props, options };
}

test('an occupied port cannot start, inspect or stop any process', async () => {
  const { config, options, sent } = simulation();
  options.available = async () => {
    throw new Error('occupied');
  };
  options.start = () => assert.fail('unexpected start');
  options.inspect = () => assert.fail('unexpected inspection');
  await assert.rejects(supervise(config, options), /occupied/);
  assert.deepEqual(sent, []);
});

test('Ctrl+C stops only the owned child and removes signal listeners', async () => {
  const { config, options, signals, sent, messages } = simulation();
  options.log = (message) => {
    messages.push(message);
    if (message.startsWith('Ready')) signals.emit('SIGINT');
  };
  await supervise(config, options);
  assert.equal(messages.length, 2);
  assert.deepEqual(sent, ['SIGTERM']);
  assert.deepEqual(signals.eventNames(), []);
});

test('unexpected identity, context or slot counts terminate the launch before reporting ready', async () => {
  for (const change of [
    { model_alias: 'other' },
    { model_path: 'other.gguf' },
    { build_info: 'other' },
    { total_slots: 2 },
    { default_generation_settings: { n_ctx: 512 } },
  ]) {
    const { config, options, props, sent, messages } = simulation();
    options.inspect = async () => ({ ...props, ...change });
    await assert.rejects(supervise(config, options), /identity or capacity/);
    assert.deepEqual(sent, ['SIGTERM']);
    assert.equal(messages.length, 1);
  }
});

test('a stalled startup is stopped and an already exited child is never killed again', async () => {
  const { config, options, child, sent } = simulation();
  options.inspect = async () => null;
  await assert.rejects(supervise(config, { ...options, timeout: 1 }), /timeout/);
  assert.deepEqual(sent, ['SIGTERM']);
  options.inspect = async () => {
    child.emit('exit');
    return null;
  };
  await assert.rejects(supervise(config, options), /Server exited/);
  assert.deepEqual(sent, ['SIGTERM']);
});
