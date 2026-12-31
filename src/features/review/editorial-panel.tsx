/** Host the author’s private review tools in the existing manuscript sidebar. */
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { ReviewLibrary, ReviewTarget } from './library';
import { Workbench } from './workbench';
import { ReviewQueue } from './queue';
import { FeedbackPanel } from '../feedback';
import { StoryPreflight } from '../preflight';
import './editorial-panel.css';

/** Keep per-project data above the tab switcher so every action shares its version. */
interface PanelProps {
  workspace: ProjectWorkspace;
  storyId: string;
  tab: OpenDocumentTab | null;
  library: ReviewLibrary;
  selection: ReviewTarget | null;
  loadedDocuments: SearchLoadedDocument[];
  view: 'notebook' | 'queue' | 'feedback' | 'readiness';
  focusItemId?: string | null;
  onView: (view: PanelProps['view']) => void;
  onOpenItem: (id: string, storyId?: string) => void;
  onOpenPlan?: (target: import('../planning/navigation').PlanningTarget) => void;
  onMilestones: () => void;
  onOpen: (anchor: EvidenceAnchor) => Promise<boolean>;
  onOpenDocument: (storyId: string, id: string) => void;
  onClose: () => void;
}

/** No model is needed to read the notebook, compare drafts or inspect feedback. */
export function EditorialPanel(props: PanelProps) {
  const { workspace, storyId, library, view, tab, loadedDocuments, onOpenItem } = props;
  const focusStory =
    view === 'notebook' && props.focusItemId
      ? library.data?.items.find((i) => i.id === props.focusItemId)?.story_id
      : null;
  const story = workspace.stories.find((s) => s.id === (focusStory ?? storyId));
  return (
    <aside className="sidebar mode-aside editorial-panel" aria-label="Editorial workspace">
      <header>
        <div>
          <strong>Editorial</strong>
          {view !== 'notebook' && <small>{story?.name}</small>}
        </div>
        <button type="button" onClick={props.onClose}>
          Close
        </button>
      </header>
      <nav aria-label="Editorial tools">
        <select
          aria-label="Editorial view"
          value={view}
          disabled={library.busy}
          onChange={(e) => props.onView(e.target.value as PanelProps['view'])}
        >
          <option value="notebook">Notebook</option>
          <option value="queue">Review queue</option>
          <option value="feedback">Reader feedback</option>
          <option value="readiness">Readiness & activity</option>
        </select>
        <button
          type="button"
          disabled={!tab || tab.kind !== 'manuscript' || tab.storyId !== story?.id}
          onClick={props.onMilestones}
        >
          Milestones
        </button>
      </nav>
      <div className="editorial-content">
        {!story ? (
          <p>Open a story to review its manuscript.</p>
        ) : (
          <>
            {view !== 'notebook' && library.error && (
              <p role="alert">
                {library.error}{' '}
                <button type="button" onClick={library.refresh} disabled={library.busy}>
                  Refresh notebook
                </button>
              </p>
            )}
            {view === 'notebook' && (
              <Workbench
                workspace={workspace}
                storyId={story.id}
                documentId={tab?.documentId ?? null}
                library={library}
                selection={props.selection}
                loadedDocuments={loadedDocuments}
                focusItemId={props.focusItemId}
                onOpenPlan={props.onOpenPlan}
                onOpen={async (a) => {
                  await props.onOpen(a);
                }}
                onClose={props.onClose}
              />
            )}
            {view === 'queue' && (
              <ReviewQueue {...{ library, workspace, storyId, loadedDocuments, onOpenItem }} onOpenPlan={props.onOpenPlan} />
            )}
            {view === 'feedback' && <FeedbackPanel {...{ workspace, tab, library }} />}
            {view === 'readiness' && (
              <StoryPreflight
                {...{ workspace, storyId, library, loadedDocuments, onOpenItem }}
                onOpenDocument={props.onOpenDocument}
              />
            )}
          </>
        )}
      </div>
    </aside>
  );
}
