/**
 * Wraps Tauri command calls for Assistant chat. Keeping backend invocations here makes payload
 * changes visible and keeps React components free of command names.
 */
import { invokeReviewed } from './ai-operation';
import type {
  AssistantChatInput,
  AssistantChatProgressEvent,
  AssistantChatResponse,
} from './assistant-chat.types';

/**
 * Performs the ask Assistant Chat operation used by the Assistant chat workflow.
 */
export function askAssistantChat(
  projectPath: string,
  input: AssistantChatInput,
): Promise<AssistantChatResponse> {
  const attachment = input.selectionAttachment;
  return invokeReviewed<AssistantChatResponse>(
    input.aiOperation,
    'chat',
    'ask_assistant_chat_with_progress',
    {
      request: {
        project_path: projectPath,
        story_id: input.storyId,
        document_id: input.documentId,
        ...(attachment && {
          selection_attachment: {
            project_id: attachment.projectId,
            story_id: attachment.storyId,
            document_id: attachment.documentId,
            generation: attachment.generation,
            start: attachment.start,
            end: attachment.end,
            text: attachment.text,
            scope: attachment.scope,
          },
        }),
        question: input.question,
        ...(input.creative && {
          creative: attachment ? { action: 'ask', focus: 'general' } : input.creative,
        }),
        model_profile_id: input.modelProfileId ?? null,
        sampling_mode: input.samplingMode ?? null,
        conversation_turns: (attachment || input.creative?.reuse
          ? []
          : (input.conversationTurns ?? [])
        ).map((turn) => ({
          role: turn.role,
          text: turn.text,
        })),
        model_response: input.modelResponse ?? null,
        model_responses: input.modelResponses ?? [],
        loaded_document: input.loadedDocument
          ? {
              story_id: input.loadedDocument.storyId,
              document_id: input.loadedDocument.documentId,
              title: input.loadedDocument.title,
              content: input.loadedDocument.content,
              word_count: input.loadedDocument.wordCount,
              scene_count: input.loadedDocument.sceneCount,
            }
          : null,
        loaded_context_documents: (attachment ? [] : (input.loadedContextDocuments ?? [])).map(
          (document) => ({
            story_id: document.storyId,
            document_id: document.documentId,
            title: document.title,
            content: document.content,
            word_count: document.wordCount,
            scene_count: document.sceneCount,
          }),
        ),
        context_documents: (input.contextDocuments ?? []).map((document) => ({
          story_id: document.storyId,
          document_id: document.documentId,
          source: document.source ?? null,
          reason: document.reason ?? null,
          priority: document.priority ?? null,
        })),
      },
    },
  );
}

/** Calls the backend command that performs the listen for assistant chat progress workflow. */
export async function listenForAssistantChatProgress(
  handler: (event: AssistantChatProgressEvent) => void,
): Promise<() => void> {
  const tauriWindow = window as typeof window & { __TAURI_INTERNALS__?: unknown };
  if (!tauriWindow.__TAURI_INTERNALS__) {
    return () => {};
  }

  const { listen } = await import('@tauri-apps/api/event');
  return listen<AssistantChatProgressEvent>('storywriter://assistant-chat-progress', (event) =>
    handler(event.payload),
  );
}
