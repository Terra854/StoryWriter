/**
 * Tests Harness observability behavior for the stress feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app stress harness frontend behavior for Harness Observability.
 */
import { fireEvent, render, screen } from '@testing-library/react';
import { expect, it, vi } from 'vitest';

import { HarnessObservabilityView } from './harness-observability';
import {
  diagnosticSeverityCounts,
  summarizeHarnessObservability,
} from './harness-observability.store';
import type {
  HarnessObservabilityReport,
  HarnessObservabilityReportRequest,
} from './harness-observability.types';

/**
 * Stores the report value used by the Harness observability workflow.
 */
const report: HarnessObservabilityReport = {
  status: 'ready',
  run_id: 'sample-observability-run',
  event_count: 3,
  workflows: ['assistant_chat'],
  phase_counts: [
    { phase: 'context_selection', count: 1 },
    { phase: 'response_parsing', count: 1 },
  ],
  events: [
    {
      id: 'event-1',
      run_id: 'sample-observability-run',
      sequence: 1,
      workflow: 'assistant_chat',
      phase: 'context_selection',
      status: 'completed',
      summary: 'Selected context.',
      elapsed_ms: 120,
      artifact_path: null,
      diagnostic_tags: ['context_selection'],
      metadata: {},
    },
  ],
  diagnostics: [
    {
      severity: 'Warning',
      category: 'response_recovery',
      message: 'Response parser recovered malformed model output.',
      event_id: 'event-2',
    },
  ],
  trace_path: '/tmp/storywriter-us77/runs/harness-observability/trace.jsonl',
  report_path: '/tmp/storywriter-us77/reports/harness-observability.json',
  warnings: [],
};

/**
 * Covers the behavior where the app summarizes harness observability reports for the internal view.
 */
it('summarizes harness observability reports for the internal view', () => {
  expect(diagnosticSeverityCounts(report.diagnostics)).toEqual({ Warning: 1 });
  expect(summarizeHarnessObservability(report)).toMatchObject({
    statusLabel: 'ready',
    eventLabel: '3 events',
    phaseLabel: '2 phases',
    diagnosticLabel: '1 diagnostic',
    reportLabel: '/tmp/storywriter-us77/reports/harness-observability.json',
  });
});

/**
 * Covers the behavior where the app renders an internal observability view and builds reports through the injected
 * action.
 */
it('renders an internal observability view and builds reports through the injected action', async () => {
  const request: HarnessObservabilityReportRequest = {
    output_dir: '/tmp/storywriter-us77',
    trace_path: null,
    include_samples: true,
  };
  const onBuild = vi.fn().mockResolvedValue(report);

  render(<HarnessObservabilityView request={request} onBuild={onBuild} />);

  expect(screen.getByRole('complementary', { name: 'Harness observability' })).toBeInTheDocument();
  expect(screen.getByText('0 events')).toBeInTheDocument();

  fireEvent.click(screen.getByRole('button', { name: 'Build report' }));

  expect(onBuild).toHaveBeenCalledWith(request);
  expect(await screen.findByText('context_selection')).toBeInTheDocument();
  expect(screen.getByText('Response parser recovered malformed model output.')).toBeInTheDocument();
});
