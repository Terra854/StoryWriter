/**
 * Tests Model capability detection behavior for the ai feature. The cases describe the
 * expected contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Model Capability Detection.
 */
import { expect, it } from 'vitest';

import {
  formatContextLimit,
  modelCapabilitySummary,
  modelCapabilityWarnings,
} from './model-capability-detection.store';
import type { ModelProfile } from './model-connection-profiles.types';

/**
 * Stores the profile value used by the Model capability detection workflow.
 */
const profile: ModelProfile = {
  id: 'profile-local',
  name: 'Local',
  model_service_address: 'http://localhost:1234/v1',
  model_name: 'local-model',
  request_mode: 'chat',
  context_limit: 65536,
  api_key: null,
  temperature_defaults: { drafting: 0.8, editing: 0.45, analysis: 0.2 },
  structured_output_reliability: 'high',
  long_form_suitability: 'good',
  capability_notes: [],
  compatibility_status: 'passed',
  created_at: '2026-05-17T00:00:00Z',
  updated_at: '2026-05-17T00:00:00Z',
  last_tested_at: '2026-05-17T00:00:00Z',
};

/**
 * Covers the behavior where the app summarizes model capabilities for profile cards.
 */
it('summarizes model capabilities for profile cards', () => {
  expect(formatContextLimit(65536)).toBe('66k');
  expect(modelCapabilitySummary(profile)).toBe('Context 66k · Structured high · Long-form good');
});

/**
 * Covers the behavior where the app shows unchecked state before capability detection.
 */
it('shows unchecked state before capability detection', () => {
  expect(
    modelCapabilitySummary({
      ...profile,
      context_limit: 32768,
      structured_output_reliability: 'unknown',
      long_form_suitability: 'unknown',
      last_tested_at: null,
    }),
  ).toBe('Capabilities not checked');
});

/**
 * Covers the behavior where the app returns persisted capability warning reasons.
 */
it('returns persisted capability warning reasons', () => {
  expect(
    modelCapabilityWarnings({
      ...profile,
      compatibility_status: 'warning',
      capability_warnings: ['Recovered capability JSON from extra model text.'],
    }),
  ).toEqual(['Recovered capability JSON from extra model text.']);
});

/**
 * Covers the behavior where the app explains legacy warning profiles that do not have persisted warning details.
 */
it('explains legacy warning profiles that do not have persisted warning details', () => {
  expect(
    modelCapabilityWarnings({
      ...profile,
      compatibility_status: 'warning',
      structured_output_reliability: 'medium',
    }),
  ).toEqual([
    'Structured output needed recovery or returned warnings during the capability check.',
  ]);
});
