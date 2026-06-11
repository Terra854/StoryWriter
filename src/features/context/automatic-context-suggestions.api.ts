/**
 * Wraps Tauri command calls for Automatic context suggestions. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  AutomaticContextSuggestionsInput,
  AutomaticContextSuggestionsResult,
} from './automatic-context-suggestions.types';

/**
 * Performs the suggest Automatic Context Entries operation used by the Automatic context
 * suggestions workflow.
 */
export function suggestAutomaticContextEntries(
  projectPath: string,
  input: AutomaticContextSuggestionsInput,
): Promise<AutomaticContextSuggestionsResult> {
  return invokeCommand<AutomaticContextSuggestionsResult>('suggest_automatic_context_entries', {
    request: {
      project_path: projectPath,
      active_text: input.activeText,
      selection_text: input.selectionText ?? '',
      question: input.question ?? '',
      ignored_entry_ids: input.ignoredEntryIds ?? [],
    },
  });
}
