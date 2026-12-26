/**
 * Owns client-side state transitions for Model connection profiles. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type {
  ModelProfile,
  ModelProfileDraft,
  TemperatureDefaults,
} from './model-connection-profiles.types';

/**
 * Stores the USABLE MODEL PROFILE STATUSES value used by the Model connection profiles
 * workflow.
 */
const USABLE_MODEL_PROFILE_STATUSES = new Set(['passed', 'warning']);

/**
 * Performs the create Default Model Profile Draft operation used by the Model connection
 * profiles workflow.
 */
export function createDefaultModelProfileDraft(): ModelProfileDraft {
  return {
    id: null,
    name: '',
    model_service_address: '',
    model_name: '',
    request_mode: 'chat',
    context_limit: 32768,
    credentialAction: 'keep',
    sessionOnly: false,
    temperature_defaults: defaultTemperatureDefaults(),
    decomposition_enabled: false,
    supports_json_response_format: true,
  };
}

/**
 * Performs the draft From Profile operation used by the Model connection profiles workflow.
 */
export function draftFromProfile(profile: ModelProfile): ModelProfileDraft {
  return {
    id: profile.id,
    name: profile.name,
    model_service_address: profile.model_service_address,
    model_name: profile.model_name,
    request_mode: profile.request_mode || 'chat',
    context_limit: profile.context_limit || 32768,
    // Never hydrate a saved key, including one from a legacy desktop response.
    credentialAction: 'keep',
    sessionOnly: false,
    temperature_defaults: normalizeTemperatureDefaults(profile.temperature_defaults),
    decomposition_enabled:
      !!profile.decomposition_enabled || profile.broad_rewrite_strategy === 'decomposed_sections',
    supports_json_response_format: profile.supports_json_response_format !== false,
  };
}

/**
 * Performs the normalize Model Profile Draft operation used by the Model connection profiles
 * workflow.
 */
export function normalizeModelProfileDraft(draft: ModelProfileDraft): ModelProfileDraft {
  return {
    ...draft,
    id: draft.id || null,
    name: draft.name.trim(),
    model_service_address: draft.model_service_address.trim().replace(/\/+$/, ''),
    model_name: draft.model_name.trim(),
    request_mode: draft.request_mode.trim() || 'chat',
    context_limit: Math.max(1024, Math.round(Number(draft.context_limit) || 32768)),
    api_key: draft.credentialAction === 'replace' ? draft.api_key?.trim() || null : null,
    sessionOnly: draft.credentialAction === 'replace' && !!draft.sessionOnly,
    temperature_defaults: normalizeTemperatureDefaults(draft.temperature_defaults),
    decomposition_enabled: !!draft.decomposition_enabled,
    supports_json_response_format: draft.supports_json_response_format !== false,
  };
}

/**
 * Performs the model Profile Can Be Saved operation used by the Model connection profiles
 * workflow.
 */
export function modelProfileCanBeSaved(draft: ModelProfileDraft): boolean {
  const normalized = normalizeModelProfileDraft(draft);
  return Boolean(
    normalized.name &&
    normalized.model_service_address &&
    normalized.model_name &&
    normalized.context_limit >= 1024 &&
    (normalized.credentialAction !== 'replace' || normalized.api_key),
  );
}

/**
 * Performs the model Profile Status Label operation used by the Model connection profiles
 * workflow.
 */
export function modelProfileStatusLabel(profile: ModelProfile): string {
  return profile.compatibility_status || 'untested';
}

/**
 * Performs the active Model Profile operation used by the Model connection profiles workflow.
 */
export function activeModelProfile(
  profiles: ModelProfile[],
  activeProfileId: string | null | undefined,
): ModelProfile | null {
  if (!activeProfileId) return null;
  return profiles.find((profile) => profile.id === activeProfileId) ?? null;
}

/**
 * Performs the model Profile Is Usable operation used by the Model connection profiles
 * workflow.
 */
export function modelProfileIsUsable(profile: ModelProfile | null | undefined): boolean {
  return USABLE_MODEL_PROFILE_STATUSES.has(
    String(profile?.compatibility_status ?? '').toLowerCase(),
  );
}

/**
 * Performs the has Usable Model Profile operation used by the Model connection profiles
 * workflow.
 */
export function hasUsableModelProfile(
  profiles: ModelProfile[],
  activeProfileId: string | null | undefined,
): boolean {
  void activeProfileId;
  return profiles.some(modelProfileIsUsable);
}

/**
 * Performs the default Temperature Defaults operation used by the Model connection profiles
 * workflow.
 */
export function defaultTemperatureDefaults(): TemperatureDefaults {
  return {
    drafting: 0.8,
    editing: 0.45,
    analysis: 0.2,
  };
}

/**
 * Performs the normalize Temperature Defaults operation used by the Model connection profiles
 * workflow.
 */
export function normalizeTemperatureDefaults(
  defaults: Partial<TemperatureDefaults> | null | undefined,
): TemperatureDefaults {
  const fallback = defaultTemperatureDefaults();
  return {
    drafting: clampTemperature(defaults?.drafting, fallback.drafting),
    editing: clampTemperature(defaults?.editing, fallback.editing),
    analysis: clampTemperature(defaults?.analysis, fallback.analysis),
  };
}

/**
 * Performs the clamp Temperature operation used by the Model connection profiles workflow.
 */
function clampTemperature(value: unknown, fallback: number): number {
  const parsed = Number(value);
  if (!Number.isFinite(parsed)) return fallback;
  return Math.min(2, Math.max(0, Math.round(parsed * 100) / 100));
}
