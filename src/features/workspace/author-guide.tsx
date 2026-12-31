/** Offline author guidance shared by Home and the open project. No command or project reads. */
import { shortcutLabel } from '../../shared/platformShortcuts';
import { AccessibilityBasicsView } from './accessibility-basics';
import { composingKey, useDialogFocus } from './shortcut-boundary';

type GuidePage = 'start' | 'accessibility';

/** Keep help usable before creating a project or configuring an optional model. */
export function AuthorGuide({ page, onClose }: { page: GuidePage | null; onClose: () => void }) {
  const close = useDialogFocus<HTMLButtonElement>(!!page);
  if (!page) return null;
  return (
    <div className="modal-backdrop">
      <section
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="author-guide-title"
        style={{ width: 'min(640px, 94vw)', maxHeight: '90vh' }}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && !composingKey(event.nativeEvent)) {
            event.stopPropagation();
            event.preventDefault();
            onClose();
          }
        }}
      >
        <header className="modal-head">
          <h2 id="author-guide-title">
            {page === 'start' ? 'Getting started' : 'Accessibility basics'}
          </h2>
          <button
            ref={close}
            type="button"
            className="modal-x"
            aria-label="Close guide"
            onClick={onClose}
          >
            ×
          </button>
        </header>
        <div
          className="modal-body"
          tabIndex={0}
          role="region"
          aria-label="Guide contents"
          style={{ overflowY: 'auto', lineHeight: 1.6 }}
        >
          {page === 'accessibility' ? <AccessibilityBasicsView /> : <GettingStarted />}
        </div>
      </section>
    </div>
  );
}

/** Explain which operations are independent so a saved chapter is never mistaken for a saved plan. */
function GettingStarted() {
  return (
    <>
      <p>You can draft, plan and review a book offline. No AI model is required.</p>
      <section>
        <h3>Start a draft</h3>
        <p>
          Create a project on Home or open an existing project folder. Choose a chapter in Stories
          and start writing. Press <kbd>{shortcutLabel('save')}</kbd> to save that document. Check
          the save status before closing.
        </p>
      </section>
      <section>
        <h3>Make a backup</h3>
        <p>
          Save the changes you want to keep. In File, choose Back up or restore and select a
          separate location for the saved project copy. Restore into a new folder so you can check
          it before replacing any work.
        </p>
      </section>
      <section>
        <h3>Plan the story</h3>
        <p>
          Open Narrative planning. Write down a thread, add beats and link them to scenes when you
          are ready. Use the Save button in the form you are editing. The manuscript shortcut is
          paused while planning is open.
        </p>
      </section>
      <section>
        <h3>Review a passage</h3>
        <p>
          Select text in a chapter and open the Editorial workspace to record a note or a revision
          task. If you use optional AI tools, inspect the context before sending and review proposed
          changes before accepting them.
        </p>
      </section>
      <p>
        Use <kbd>{shortcutLabel('commandPalette')}</kbd> to look up a command or{' '}
        <kbd>{shortcutLabel('helpShortcuts')}</kbd> to view keyboard shortcuts.
      </p>
    </>
  );
}
