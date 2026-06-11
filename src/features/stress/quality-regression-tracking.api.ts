/**
 * Wraps Tauri command calls for Quality regression tracking. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  QualityRegressionTrackingRequest,
  QualityRegressionTrackingResult,
} from './quality-regression-tracking.types';

/**
 * Performs the compare Quality Regression operation used by the Quality regression tracking
 * workflow.
 */
export function compareQualityRegression(
  request: QualityRegressionTrackingRequest,
): Promise<QualityRegressionTrackingResult> {
  return invokeCommand<QualityRegressionTrackingResult>('compare_quality_regression', { request });
}
