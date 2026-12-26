// Run named offline integration targets and reject silently empty Cargo selections.
import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import process from 'node:process';

const targets = [
  'harness_foundation',
  'reference_runtime', 'harness_replay',
  'ai_disclosure', 'ai_budget_integration',
  'ai_operation', 'ai_transport',
  'ai_harness_instruction', 'assistant_chat', 'context_assembly',
  'context_suggestions_budget', 'context', 'continuity_audit',
  'inline_continuity_warnings', 'long_form_generation_harness', 'model_capability_detection',
  'model_connection_profiles', 'model_neutral_output_contracts', 'pin_context_entries',
  'prompt_library_management', 'rewrite_selection', 'stress_batch',
  'stress_context_refinement', 'external_agent_entry_points', 'harness_observability',
  'profile_routed_decomposition', 'story_quality_evaluation', 'tool_action_parsing',
  'edit_world_entries', 'revision_attribution', 'revision_history',
  'ai_save_recovery', 'edit_manuscript_text',
  'save_and_save_all', 'multiple_document_tabs', 'close_project_safely',
];

/** Cargo can exit successfully even when every test is ignored or filtered. */
export function checkResults(status, output, count) {
  const summaries = [...output.matchAll(/^test result: ok\. (\d+) passed;/gm)];
  if (status !== 0 || !count || summaries.length !== count || summaries.some(m => Number(m[1]) === 0)) {
    throw new Error(`Cargo exited ${status}, expected ${count} nonempty targets, got ${summaries.length} summaries`);
  }
  return summaries.reduce((sum, m) => sum + Number(m[1]), 0);
}

/** Keep profile data disposable, including when a test or the compiler fails. */
function run() {
  const scratch = mkdtempSync(join(tmpdir(), 'storywriter-harness-'));
  try {
    const args = ['test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '-j', '1', '--no-fail-fast',
      ...targets.flatMap(name => ['--test', name + '_tests'])];
    const result = spawnSync('cargo', args, {
      env: { ...process.env, STORYWRITER_APP_DATA_DIR: scratch },
      stdio: ['ignore', 'pipe', 'inherit'], encoding: 'utf8', maxBuffer: 64 * 1024 * 1024,
    });
    if (result.error) throw result.error;
    process.stdout.write(result.stdout);
    const count = checkResults(result.status, result.stdout, targets.length);
    process.stdout.write(`Harness: ${count} tests passed across ${targets.length} targets\n`);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) run();
