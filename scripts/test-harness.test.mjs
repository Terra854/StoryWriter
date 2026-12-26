// Verify the Cargo selection guard without starting a compiler or a model.
import test from 'node:test';
import assert from 'node:assert/strict';
import { checkResults } from './test-harness.mjs';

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
