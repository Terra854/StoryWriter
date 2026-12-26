/**
 * Wraps Tauri command calls for Model connection profiles. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ModelProfileDraft, ModelProfilesResult } from './model-connection-profiles.types';

/**
 * Performs the list Model Profiles operation used by the Model connection profiles workflow.
 */
export function listModelProfiles(): Promise<ModelProfilesResult> {
  return invokeCommand<ModelProfilesResult>('list_model_profiles', {
    request: {},
  });
}

/**
 * Performs the save Model Profile operation used by the Model connection profiles workflow.
 */
export function saveModelProfile(
  profile: ModelProfileDraft,
  makeActive = false,
): Promise<ModelProfilesResult> {
  // Keep UI-only instructions separate from the profile data and drop stale input.
  const { api_key, credentialAction = 'keep', sessionOnly = false, ...fields } = profile;
  return invokeCommand<ModelProfilesResult>('save_model_profile', {
    credentialAction,
    sessionOnly: credentialAction === 'replace' && sessionOnly,
    request: {
      profile: credentialAction === 'replace' ? { ...fields, api_key } : fields,
      make_active: makeActive,
    },
  });
}

/**
 * Performs the set Active Model Profile operation used by the Model connection profiles
 * workflow.
 */
export function setActiveModelProfile(profileId: string): Promise<ModelProfilesResult> {
  return invokeCommand<ModelProfilesResult>('set_active_model_profile', {
    request: {
      profile_id: profileId,
    },
  });
}

/**
 * Performs the delete Model Profile operation used by the Model connection profiles workflow.
 */
export function deleteModelProfile(profileId: string): Promise<ModelProfilesResult> {
  return invokeCommand<ModelProfilesResult>('delete_model_profile', {
    request: {
      profile_id: profileId,
    },
  });
}

/**
 * Performs the test Model Profile operation used by the Model connection profiles workflow.
 */
export function testModelProfile(profileId: string): Promise<ModelProfilesResult> {
  return invokeCommand<ModelProfilesResult>('test_model_profile', {
    request: {
      profile_id: profileId,
      profile: null,
      mock_response: null,
    },
  });
}
