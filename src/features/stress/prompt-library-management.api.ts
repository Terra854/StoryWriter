/**
 * Wraps Tauri command calls for Prompt library management. Keeping backend invocations here
 * makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  PromptLibraryListRequest,
  PromptLibraryListResult,
  PromptLibraryReport,
  PromptLibraryReportRequest,
  PromptLibraryTemplateDetail,
  PromptLibraryTemplateRequest,
} from './prompt-library-management.types';

/**
 * Performs the list Prompt Library Templates operation used by the Prompt library management
 * workflow.
 */
export function listPromptLibraryTemplates(
  request: PromptLibraryListRequest = {},
): Promise<PromptLibraryListResult> {
  return invokeCommand<PromptLibraryListResult>('list_prompt_library_templates', {
    request,
  });
}

/**
 * Performs the get Prompt Library Template operation used by the Prompt library management
 * workflow.
 */
export function getPromptLibraryTemplate(
  request: PromptLibraryTemplateRequest,
): Promise<PromptLibraryTemplateDetail> {
  return invokeCommand<PromptLibraryTemplateDetail>('get_prompt_library_template', {
    request,
  });
}

/**
 * Performs the export Prompt Library Report operation used by the Prompt library management
 * workflow.
 */
export function exportPromptLibraryReport(
  request: PromptLibraryReportRequest,
): Promise<PromptLibraryReport> {
  return invokeCommand<PromptLibraryReport>('export_prompt_library_report', {
    request,
  });
}
