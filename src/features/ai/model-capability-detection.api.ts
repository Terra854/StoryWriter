/**
 * Wraps Tauri command calls for Model capability detection. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ModelCapabilityDetectionResult } from './model-capability-detection.types';

/**
 * Performs the detect Model Capabilities operation used by the Model capability detection
 * workflow.
 */
export function detectModelCapabilities(
  profileId: string,
): Promise<ModelCapabilityDetectionResult> {
  return invokeCommand<ModelCapabilityDetectionResult>('detect_model_capabilities', {
    request: {
      profile_id: profileId,
      mock_models_response: null,
      mock_chat_response: null,
    },
  });
}
