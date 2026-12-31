// Verify the Cargo selection guard without starting a compiler or a model.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { checkResults } from './test-harness.mjs';
import { runNativeTests, testEnvironment } from './test-native.mjs';

const ok = 'test result: ok. 1 passed; 0 failed; 0 ignored';
test('requires one nonempty summary per target', () => {
  assert.equal(checkResults(0, ok + '\n' + ok, 2), 2);
  assert.throws(() => checkResults(0, ok, 2));
  assert.throws(() => checkResults(0, '', 0));
  assert.throws(() => checkResults(0, 'test result: ok. 0 passed; 0 failed; 2 ignored', 1));
  assert.throws(() => checkResults(0, 'test result: FAILED. 0 passed; 1 failed', 1));
  assert.throws(() => checkResults(1, ok, 1));
  assert.throws(() => checkResults(null, ok, 1));
});

// A locally configured model or manual keyring probe must never become a CI prerequisite.
test('native suites replace private app state and remove opt-ins without mutating the parent', () => {
  const source = {
    PATH: 'toolchain',
    CARGO_NET_OFFLINE: 'true',
    STORYWRITER_APP_DATA_DIR: 'private',
    STORYWRITER_TEST_SEMANTIC_MODEL: '1',
    storywriter_manual_vault: 'disposable',
    STORYWRITER_SEMANTIC_MODEL_DIR: 'real-weights',
    OPENAI_API_KEY: 'secret',
    LLAMA_ARG_HOST: 'remote',
  };
  assert.deepEqual(testEnvironment(source, 'scratch'), {
    PATH: 'toolchain',
    CARGO_NET_OFFLINE: 'true',
    STORYWRITER_APP_DATA_DIR: 'scratch',
    STORYWRITER_SEMANTIC_MODEL_DIR: join('scratch', 'missing-model'),
  });
  assert.equal(source.STORYWRITER_APP_DATA_DIR, 'private');
});

// Inject a synchronous child so these checks cannot launch a compiler, model or installer.
test('native wrapper forwards locked filters and removes each private root even on spawn failure', () => {
  const roots = [];
  const fake = (program, args, options) => {
    assert.equal(program, 'cargo');
    assert.deepEqual(args, ['test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '--lib']);
    roots.push(options.env.STORYWRITER_APP_DATA_DIR);
    assert.equal(existsSync(roots.at(-1)), true);
    assert.equal(existsSync(options.env.STORYWRITER_SEMANTIC_MODEL_DIR), false);
    if (options.stdio === 'inherit') return { status: 7 };
    assert.deepEqual(options.stdio, ['ignore', 'pipe', 'inherit']);
    return { error: new Error('missing compiler') };
  };
  assert.equal(runNativeTests(['--lib'], false, fake).status, 7);
  assert.throws(() => runNativeTests(['--lib'], true, fake), /missing compiler/);
  assert.equal(new Set(roots).size, 2);
  for (const root of roots) assert.equal(existsSync(root), false);
});
