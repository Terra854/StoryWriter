/** Offline author guidance shared by Home and the open project. No command or project reads. */
import { APP_ABOUT_LABEL, SOURCE_CONFIG } from '../../app/sourceConfig';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { AccessibilityBasicsView } from './accessibility-basics';
import { guideTitles, type GuidePage } from './guide-pages';
import { composingKey, useDialogFocus } from './shortcut-boundary';
import { SupportSummary } from './support-summary';

/** Keep help usable before creating a project or configuring an optional model. */
export function AuthorGuide({
  page,
  onNavigate,
  onClose,
}: {
  page: GuidePage | null;
  onNavigate: (next: GuidePage) => void;
  onClose: () => void;
}) {
  const close = useDialogFocus<HTMLButtonElement>(!!page);
  if (!page) return null;
  return (
    <div className="modal-backdrop">
      <section
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="author-guide-title"
        style={{
          width: 'min(640px, 94vw)',
          maxHeight: '90vh',
          display: 'flex',
          flexDirection: 'column',
        }}
        onKeyDown={(event) => {
          if (event.key === 'Escape' && !composingKey(event.nativeEvent)) {
            event.stopPropagation();
            event.preventDefault();
            onClose();
          }
        }}
      >
        <header className="modal-head">
          <h2 id="author-guide-title">{guideTitles[page]}</h2>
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
          key={page}
          className="modal-body"
          tabIndex={0}
          role="region"
          aria-label="Guide contents"
          style={{ overflowY: 'auto', lineHeight: 1.6, gridTemplateColumns: 'minmax(0, 1fr)' }}
        >
          <GuideContents page={page} />
          <nav aria-label="More help" style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
            {(['start', 'about', 'release', 'issue'] as const).map((next) =>
              next === page ? null : (
                <button
                  key={next}
                  type="button"
                  className="btn-action"
                  onClick={() => {
                    // The current body is replaced. Keep the original dialog return target.
                    close.current?.focus();
                    onNavigate(next);
                  }}
                >
                  {guideTitles[next]}
                </button>
              ),
            )}
          </nav>
        </div>
      </section>
    </div>
  );
}

/** Each page ships with the renderer so an offline installation can explain its own controls. */
function GuideContents({ page }: { page: GuidePage }) {
  switch (page) {
    case 'start':
      return <GettingStarted />;
    case 'accessibility':
      return <AccessibilityBasicsView />;
    case 'issue':
      return <SupportSummary />;
    case 'about':
      return (
        <>
          <strong>{APP_ABOUT_LABEL}</strong>
          <p>
            Write, plan and revise books on your device. The desktop app saves project files in the
            folder you choose. Keep a separate backup before updating.
          </p>
          <p>
            AI tools are optional. Review Settings → Privacy and the destination before approving a
            request. You can write without connecting a model.
          </p>
          <p>Project format {SOURCE_CONFIG.projectFormat} · Apache License 2.0</p>
        </>
      );
    case 'release':
      return (
        <>
          <strong>{APP_ABOUT_LABEL}</strong>
          <p>
            Home now distinguishes an unreadable recent list from an empty library. Retry the list
            or use Open project to choose the saved folder directly.
          </p>
          <p>
            Help now includes offline release notes and a support summary you can inspect and copy
            before reporting an issue. No report is sent automatically.
          </p>
          <p>
            Project format {SOURCE_CONFIG.projectFormat} is unchanged. Before replacing an
            installation, save open drafts and use File → Back up or restore to make a separate
            copy.
          </p>
        </>
      );
    case 'markdown':
      return (
        <>
          <p>
            Use the formatting toolbar or switch to Markdown source to edit the markers directly.
          </p>
          <ul>
            <li>
              <code># Heading</code> starts a heading.
            </li>
            <li>
              <code>*Emphasis*</code> is italic. <code>**Strong**</code> is bold.
            </li>
            <li>
              <code>- Item</code> starts a list. <code>&gt; Text</code> starts a quotation.
            </li>
            <li>
              <code>***</code> on its own line divides scenes.
            </li>
          </ul>
        </>
      );
    case 'mentions':
      return (
        <>
          <p>
            Find an entry by name or alias in World. Save the chapter and choose Check usage in
            Context to review links and possible matches.
          </p>
          <p>
            If several entries share a name, open Unresolved mentions and choose the intended entry.
            Check the passage again after changing its wording.
          </p>
        </>
      );
  }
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
