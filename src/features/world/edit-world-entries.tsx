/**
 * Renders the Edit world entries interface for the world feature. Components here translate
 * props and store state into author-facing controls.
 */
import { EditManuscriptTextView } from '../editor/edit-manuscript-text';
import { UnsavedChangeIndicatorView } from '../editor/unsaved-change-indicators';
import { buildUnsavedChangeIndicator } from '../editor/unsaved-change-indicators.store';

/**
 * Describes the Edit World Entries View Props shape used by the Edit world entries workflow.
 */
interface EditWorldEntriesViewProps {
  entryId: string | null;
  title: string;
  content: string;
  dirty?: boolean;
  saving?: boolean;
  wordCount?: number;
  onTitleChange: (title: string) => void;
  onContentChange: (content: string) => void;
  onCursorPositionChange?: (position: { line: number; column: number }) => void;
}

/**
 * Renders or coordinates Edit World Entries View for the Edit world entries UI flow.
 */
export function EditWorldEntriesView({
  entryId,
  title,
  content,
  dirty = false,
  saving = false,
  wordCount = 0,
  onTitleChange,
  onContentChange,
  onCursorPositionChange,
}: EditWorldEntriesViewProps) {
  const indicator = buildUnsavedChangeIndicator({
    documentId: entryId,
    title,
    dirty,
    saving,
    wordCount,
  });

  return (
    <section className="paper-wrap world-entry-document" aria-label="World entry document">
      <div className="paper project-paper">
        <div className="prose real-prose">
          <div className="functional-editor-head">
            <input
              aria-label="Document title"
              className="functional-title-input"
              value={title}
              onChange={(event) => onTitleChange(event.target.value)}
              spellCheck
            />
            <div className="h1-sub">
              <UnsavedChangeIndicatorView indicator={indicator} showClean />
              <span className="h1-sub-separator" aria-hidden="true">
                ·
              </span>
              <span>{wordCount} words</span>
            </div>
          </div>
          <EditManuscriptTextView
            value={content}
            onChange={onContentChange}
            onCursorPositionChange={onCursorPositionChange}
          />
        </div>
      </div>
    </section>
  );
}
