/** Project-local operation controls for the tabs outside the visible assistant conversation. */
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { AiProgress, AiWorkflow } from './ai-operation';
import './operation-controls.css';

const workflow: Record<AiWorkflow, string> = {
  chat: 'Chat',
  rewrite: 'Rewrite',
  continue: 'Continue',
  expand: 'Expand',
  condense: 'Condense',
  continuity: 'Continuity audit',
};

/** The session key and operation ID together prevent late clicks from stopping a replacement. */
interface ControlsProps {
  progress: ReadonlyMap<string, AiProgress>;
  visibleConversation: string | null;
  tabs: OpenDocumentTab[];
  onStop: (key: string, operationId: string) => void;
  onReturn: (tabId: string, workflow: AiWorkflow) => void;
}

/** Keep tab titles and compact status visible, never another chapter's draft or prompt. */
export function OperationControls({
  progress,
  visibleConversation,
  tabs,
  onStop,
  onReturn,
}: ControlsProps) {
  const rows = [...progress].filter(([key, item]) => key !== visibleConversation && !item.terminal);
  if (!rows.length) return null;
  return (
    <section className="ai-operation-stop ai-server-queue" aria-label="Background AI requests">
      {rows.map(([key, item]) => {
        const tab = tabs.find((candidate) =>
          candidate.kind === 'worldEntry'
            ? item.storyId === 'world-entry' && candidate.entryId === item.targetId
            : candidate.storyId === item.storyId && candidate.documentId === item.targetId,
        );
        const title = tab?.title || item.documentTitle || 'Untitled';
        return (
          <div className="ai-server-row" key={item.operationId}>
            <div>
              <strong title={title}>{title}</strong>
              <span role="status">
                {workflow[item.workflow]} · {item.phase}
                {!!item.attempt && ' · Attempt ' + item.attempt}
              </span>
              {item.warning && <span role="alert">{item.warning}</span>}
            </div>
            {tab && (
              <button
                type="button"
                className="btn-ghost"
                aria-label={'Return to ' + title}
                onClick={() => onReturn(tab.id, item.workflow)}
              >
                Return
              </button>
            )}
            <button
              type="button"
              className="btn-danger"
              aria-label={'Stop ' + title}
              onClick={() => onStop(key, item.operationId)}
            >
              Stop
            </button>
          </div>
        );
      })}
    </section>
  );
}
