/** Resolve the exact approval destination independently of whether it can run each task. */
import type { ModelProfile } from './model-connection-profiles.types';

/** Local evidence only. A saved test cannot guarantee a live connection or valid model output. */
export type ModelReadinessStatus =
  | 'passed'
  | 'warning'
  | 'failed'
  | 'untested'
  | 'missing'
  | 'unavailable';

/** Explain both enabled and disabled commands without using another profile's evidence. */
export interface ModelEligibility {
  allowed: boolean;
  reason: string;
}

/** Keep an unresolved requested ID so callers cannot silently rebind a stale selection. */
export interface ModelReadiness {
  profileId: string | null;
  profile: ModelProfile | null;
  label: string;
  status: ModelReadinessStatus;
  chat: ModelEligibility;
  structured: ModelEligibility;
}

/** API keys that cannot be resolved prevent even a previously tested profile from running. */
function connectionStatus(profile: ModelProfile): ModelReadinessStatus {
  if (
    profile.credential_storage === 'unavailable' ||
    profile.credential_storage === 'migration_pending'
  ) {
    return 'unavailable';
  }
  switch (profile.compatibility_status?.toLowerCase()) {
    case 'passed':
      return profile.capability_warnings?.length ? 'warning' : 'passed';
    case 'warning':
      return 'warning';
    case 'failed':
      return 'failed';
    default:
      return 'untested';
  }
}

/** Only a genuinely unselected, single-profile setup has an unambiguous implicit choice.
 * A missing explicit selection is a stop, even when the app has a different active model.
 */
export function modelReadiness(
  profiles: readonly ModelProfile[],
  selectedId?: string | null,
  activeId?: string | null,
): ModelReadiness {
  const profileId = selectedId ?? activeId ?? (profiles.length === 1 ? profiles[0].id : null);
  const profile = profiles.find((candidate) => candidate.id === profileId) ?? null;
  const status = profile ? connectionStatus(profile) : 'missing';
  const label = profile
    ? `${profile.name} · ${profile.model_name}`
    : profileId !== null
      ? 'Selected profile unavailable'
      : profiles.length
        ? 'Choose a model profile'
        : 'No model profile';
  const choice = { profile, profileId, label, status };
  if (!profile || status === 'failed' || status === 'unavailable') {
    const reason = !profile
      ? profiles.length
        ? 'Select a model in the Assistant.'
        : 'Add a model profile in Settings.'
      : status === 'failed'
        ? 'Last test failed. Check the connection and test again in Settings.'
        : 'API key unavailable. Unlock storage or update the key in Settings.';
    const blocked = { allowed: false, reason };
    return { ...choice, chat: blocked, structured: blocked };
  }
  if (status === 'untested') {
    return {
      ...choice,
      chat: { allowed: true, reason: 'Untested. Chat is available with approval.' },
      structured: {
        allowed: false,
        reason: 'Test this profile in Settings before running Continuity. It requires JSON output.',
      },
    };
  }
  // The native client can ask for JSON in the prompt without a response_format parameter.
  // A single capability trial cannot guarantee the structure of a future audit.
  const json =
    profile.supports_json_response_format === false
      ? 'Continuity requests JSON through the prompt. Native JSON mode is off.'
      : profile.structured_output_reliability === 'not_demonstrated'
        ? 'Continuity requires JSON output. The last check did not demonstrate it.'
        : 'Continuity requires JSON output. Each audit response is checked separately.';
  return {
    ...choice,
    chat: {
      allowed: true,
      reason:
        status === 'warning'
          ? 'Chat available with warnings. Review this profile in Settings.'
          : 'Connection test passed. Chat is available with approval.',
    },
    structured: { allowed: true, reason: json },
  };
}
