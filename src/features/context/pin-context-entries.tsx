/**
 * Renders the Pin context entries interface for the context feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import { mergePinnedAndAutomaticContextCandidates } from './pin-context-entries.store';
import type { PinContextCandidate } from './pin-context-entries.types';

/**
 * Describes the Pin Context Entries View Props shape used by the Pin context entries workflow.
 */
interface PinContextEntriesViewProps {
  entries: WorkspaceWorldEntry[];
  automaticCandidates?: PinContextCandidate[];
  onOpenEntry?: (entryId: string) => void;
  onSetEntryPinned?: (entryId: string, pinned: boolean) => void;
  onIgnoreAutomaticEntry?: (entryId: string) => void;
}

/**
 * Renders or coordinates Pin Context Entries View for the Pin context entries UI flow.
 */
export function PinContextEntriesView({
  entries,
  automaticCandidates = [],
  onOpenEntry,
  onSetEntryPinned,
  onIgnoreAutomaticEntry,
}: PinContextEntriesViewProps) {
  const candidates = mergePinnedAndAutomaticContextCandidates(entries, automaticCandidates);
  const pinnedCandidates = candidates.filter((candidate) => candidate.source === 'pinned');
  const automatic = candidates.filter((candidate) => candidate.source === 'automatic');

  return (
    <section className="pin-context-section" data-testid="pin-context-entries">
      <div className="ctx-section-head">
        <span>Guaranteed context candidates</span>
        <span>{pinnedCandidates.length}</span>
      </div>
      {pinnedCandidates.length === 0 ? (
        <div className="world-entry-note">No pinned entries.</div>
      ) : (
        <div className="pin-context-list">
          {pinnedCandidates.map((candidate) => (
            <div key={candidate.id} className="pin-context-row">
              <button
                type="button"
                className="pin-context-main"
                onClick={() => onOpenEntry?.(candidate.id)}
              >
                <strong>{candidate.title}</strong>
                <span>{candidate.content || candidate.reason}</span>
              </button>
              {onSetEntryPinned && (
                <button
                  type="button"
                  className="pin-context-action"
                  aria-label={`Unpin ${candidate.title}`}
                  onClick={() => onSetEntryPinned(candidate.id, false)}
                >
                  Unpin
                </button>
              )}
            </div>
          ))}
        </div>
      )}

      {automatic.length > 0 && (
        <>
          <div className="ctx-section-head pin-context-subhead">
            <span>Automatically selected</span>
            <span>{automatic.length}</span>
          </div>
          <div className="pin-context-list">
            {automatic.map((candidate) => (
              <div
                key={`${candidate.source}:${candidate.id}`}
                className="pin-context-row automatic"
              >
                <button
                  type="button"
                  className="pin-context-main"
                  onClick={() => onOpenEntry?.(candidate.id)}
                >
                  <strong>{candidate.title}</strong>
                  <span>{candidate.reason}</span>
                </button>
                {onSetEntryPinned && (
                  <button
                    type="button"
                    className="pin-context-action"
                    aria-label={`Pin ${candidate.title}`}
                    onClick={() => onSetEntryPinned(candidate.id, true)}
                  >
                    Pin
                  </button>
                )}
                {onIgnoreAutomaticEntry && (
                  <button
                    type="button"
                    className="pin-context-action muted"
                    aria-label={`Hide suggestion for ${candidate.title}`}
                    title="To prevent sending, exclude the source in the request preview."
                    onClick={() => onIgnoreAutomaticEntry(candidate.id)}
                  >
                    Hide suggestion
                  </button>
                )}
              </div>
            ))}
          </div>
        </>
      )}
    </section>
  );
}
