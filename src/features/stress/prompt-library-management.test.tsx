/**
 * Tests Prompt library management behavior for the stress feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Prompt Library Management.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { PromptLibraryManagementView } from './prompt-library-management';
import {
  promptLibraryHasWorkflow,
  summarizePromptLibrary,
} from './prompt-library-management.store';
import type {
  PromptLibraryListRequest,
  PromptLibraryListResult,
  PromptLibraryReport,
  PromptLibraryTemplateSummary,
} from './prompt-library-management.types';

/**
 * Stores the templates value used by the Prompt library management workflow.
 */
const templates: PromptLibraryTemplateSummary[] = [
  {
    id: 'quality-evaluation-v1',
    workflow: 'quality_evaluation',
    version: '1.0.0',
    title: 'Quality evaluation',
    purpose: 'Evaluate prose quality and storytelling craft.',
    template_path: 'prompts/evaluation/quality-evaluation.md',
    expected_response_contract_id: 'quality-evaluation-response-v1',
    category: 'evaluation',
    model_notes: ['Return rubric findings as metadata.'],
    body_preview: 'You are StoryWriter prose quality evaluator.',
  },
  {
    id: 'long-form-generation-v1',
    workflow: 'stress_test',
    version: '1.0.0',
    title: 'Long-form generation',
    purpose: 'Generate traceable stress-test prose.',
    template_path: 'prompts/stress/long-form-generation.md',
    expected_response_contract_id: 'stress-test-response-v1',
    category: 'stress',
    model_notes: ['Output remains traceable.'],
    body_preview: 'You are StoryWriter long-form stress generation engine.',
  },
];

/**
 * Stores the report value used by the Prompt library management workflow.
 */
const report: PromptLibraryReport = {
  status: 'ready',
  template_count: 2,
  categories: ['evaluation', 'stress'],
  templates,
  validation_issues: [],
  report_path: '/tmp/storywriter-us74/reports/prompt-library.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes prompt library templates and detects workflow coverage.
 */
it('summarizes prompt library templates and detects workflow coverage', () => {
  expect(promptLibraryHasWorkflow(templates, 'quality_evaluation')).toBe(true);
  expect(promptLibraryHasWorkflow(templates, 'continuity_audit')).toBe(false);
  expect(summarizePromptLibrary(templates, report)).toMatchObject({
    statusLabel: 'ready',
    templateLabel: '2 templates',
    categoryLabel: '2 categories',
    reportLabel: '/tmp/storywriter-us74/reports/prompt-library.json',
  });
});

/**
 * Covers the behavior where the app renders an internal prompt-library view and loads templates through the injected
 * action.
 */
it('renders an internal prompt-library view and loads templates through the injected action', async () => {
  const request: PromptLibraryListRequest = { category: 'evaluation' };
  const onLoad = vi.fn().mockResolvedValue({ templates } satisfies PromptLibraryListResult);

  render(<PromptLibraryManagementView request={request} onLoad={onLoad} />);

  expect(screen.getByRole('complementary', { name: 'Prompt library' })).toBeInTheDocument();
  expect(screen.getByText('0 templates')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Load templates' }));

  expect(onLoad).toHaveBeenCalledWith(request);
  expect(await screen.findByText('Quality evaluation')).toBeInTheDocument();
  expect(
    screen.getByText('quality_evaluation · 1.0.0 · quality-evaluation-response-v1'),
  ).toBeInTheDocument();
});
