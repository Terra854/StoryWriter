/**
 * Tests Generated test project fixtures behavior for the stress feature. The cases describe
 * the expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Generated Test Project Fixtures.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { GeneratedTestProjectFixturesView } from './generated-test-project-fixtures';
import {
  generatedFixtureCanRun,
  summarizeGeneratedFixture,
} from './generated-test-project-fixtures.store';
import type {
  GeneratedTestProjectFixtureRequest,
  GeneratedTestProjectFixtureResult,
} from './generated-test-project-fixtures.types';

/**
 * Stores the request value used by the Generated test project fixtures workflow.
 */
const request: GeneratedTestProjectFixtureRequest = {
  scenario_path: 'tests/fixtures/stress/generated-test-project-fixtures.scenario.json',
  output_dir: '/tmp/storywriter-us71',
  model_service_address: 'mock://fixture',
  max_chapters: 2,
  max_words: 360,
};

/**
 * Stores the result value used by the Generated test project fixtures workflow.
 */
const result: GeneratedTestProjectFixtureResult = {
  status: 'completed',
  scenario_id: 'fixture-ui',
  project_path: '/tmp/storywriter-us71/fixtures/fixture-ui',
  story_count: 1,
  document_count: 2,
  world_category_count: 2,
  world_entry_count: 2,
  run_report_path: '/tmp/storywriter-us71/reports/fixture-ui-run.json',
  trace_path: '/tmp/storywriter-us71/runs/fixture-ui/trace.jsonl',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes generated fixture artifacts and run readiness.
 */
it('summarizes generated fixture artifacts and run readiness', () => {
  expect(generatedFixtureCanRun(request)).toBe(true);
  expect(generatedFixtureCanRun({ output_dir: '/tmp/storywriter-us71' })).toBe(false);
  expect(summarizeGeneratedFixture(result)).toMatchObject({
    statusLabel: 'completed · fixture-ui',
    contentLabel: '1 stories · 2 documents · 2 world entries',
  });
});

/**
 * Covers the behavior where the app renders generated fixture view and calls the injected generator.
 */
it('renders generated fixture view and calls the injected generator', async () => {
  const onGenerate = vi.fn().mockResolvedValue(result);

  render(<GeneratedTestProjectFixturesView request={request} onGenerate={onGenerate} />);

  expect(
    screen.getByRole('complementary', { name: 'Generated test project fixtures' }),
  ).toBeInTheDocument();
  fireEvent.click(screen.getByRole('button', { name: 'Generate fixture' }));

  expect(onGenerate).toHaveBeenCalledWith(request);
  expect(await screen.findByText('completed · fixture-ui')).toBeInTheDocument();
  expect(screen.getByText('/tmp/storywriter-us71/reports/fixture-ui-run.json')).toBeInTheDocument();
});
