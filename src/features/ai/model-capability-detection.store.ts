/**
 * Owns client-side state transitions for Model capability detection. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ModelProfile } from './model-connection-profiles.types';

/**
 * Performs the format Context Limit operation used by the Model capability detection workflow.
 */
export function formatContextLimit(limit: number): string {
  if (limit >= 1000) {
    return `${Math.round(limit / 1000)}k`;
  }
  return String(limit);
}

/**
 * Performs the model Capability Summary operation used by the Model capability detection
 * workflow.
 */
export function modelCapabilitySummary(profile: ModelProfile): string {
  if (!profile.last_tested_at && profile.structured_output_reliability === 'unknown') {
    return 'Capabilities not checked';
  }
  return [
    `Context ${formatContextLimit(profile.context_limit)}`,
    `Structured ${profile.structured_output_reliability}`,
    `Long-form ${profile.long_form_suitability}`,
  ].join(' · ');
}

/**
 * Performs the model Capability Warning Count operation used by the Model capability detection
 * workflow.
 */
export function modelCapabilityWarningCount(profile: ModelProfile): number {
  return modelCapabilityWarnings(profile).length;
}

/**
 * Performs the model Capability Warnings operation used by the Model capability detection
 * workflow.
 */
export function modelCapabilityWarnings(profile: ModelProfile): string[] {
  const warnings = profile.capability_warnings ?? [];
  if (warnings.length > 0 || profile.compatibility_status !== 'warning') {
    return warnings;
  }
  if (profile.structured_output_reliability === 'medium') {
    return ['Structured output needed recovery or returned warnings during the capability check.'];
  }
  if (profile.structured_output_reliability === 'low') {
    return ['The model did not return parseable capability JSON.'];
  }
  if (profile.context_limit < 8192) {
    return ['Configured context is small for long-form writing workflows.'];
  }
  return ['Run the capability check again to refresh warning details.'];
}
