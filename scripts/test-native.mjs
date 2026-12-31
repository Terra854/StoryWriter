// Run the standard native suites with locked dependencies and disposable application state.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

/** Keep compiler, cache and offline settings intact. Never inherit a live model or vault opt-in. */
export function testEnvironment(source, scratch) {
  const inherited = Object.entries(source).filter(
    ([name]) => !/^(STORYWRITER_|LLAMA_ARG_|OPENAI_|ANTHROPIC_)/i.test(name),
  );
  return {
    ...Object.fromEntries(inherited),
    STORYWRITER_APP_DATA_DIR: scratch,
    // Integration binaries can link the non-test library. Give it a missing model directory
    // instead of relying on cfg(test) to prevent discovery of a real user installation.
    STORYWRITER_SEMANTIC_MODEL_DIR: join(scratch, 'missing-model'),
  };
}

/** Only the harness captures stdout to check test counts. Preserve normal Cargo diagnostics. */
export function runNativeTests(args, capture = false, spawn = spawnSync) {
  const scratch = mkdtempSync(join(tmpdir(), 'storywriter-tests-'));
  try {
    const result = spawn(
      'cargo',
      ['test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', ...args],
      {
        env: testEnvironment(process.env, scratch),
        stdio: capture ? ['ignore', 'pipe', 'inherit'] : 'inherit',
        encoding: 'utf8',
        maxBuffer: 64 * 1024 * 1024,
      },
    );
    if (result.error) throw result.error;
    return result;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  process.exitCode = runNativeTests(process.argv.slice(2)).status ?? 1;
}
