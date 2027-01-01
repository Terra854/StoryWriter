/** Private author annotations, revision passes and tasks. No manuscript or AI commands are issued. */
import { useEffect, useMemo, useState } from 'react';
import { validateStoryEvidence } from '../search/project-search.api';
import { reviewProvenance } from '../continuity/continuity-proof';
import { PlanningSourceButton } from '../planning/source-button';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor, EvidenceValidation } from '../search/story-memory.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { usePrivateDraft } from '../workspace/private-drafts';
import {
  isReviewClosed,
  newReviewItem,
  type ReviewData,
  type ReviewItem,
  type ReviewLibrary,
  type ReviewPass,
  type ReviewTarget,
} from './library';
import './workbench.css';

/** The host captures raw UTF-16 positions and owns navigation, focus and panel visibility. */
export interface WorkbenchProps {
  workspace: ProjectWorkspace;
  storyId?: string | null;
  documentId?: string | null;
  selection?: ReviewTarget | null;
  loadedDocuments: SearchLoadedDocument[];
  library: ReviewLibrary;
  onOpen: (anchor: EvidenceAnchor) => void | Promise<unknown>;
  onOpenPlan?: (target: import('../planning/navigation').PlanningTarget) => void;
  onClose?: () => void;
  focusItemId?: string | null;
}

type Page = 'notes' | 'tasks' | 'passes';
type Draft =
  | { kind: 'item'; item: ReviewItem; target: ReviewTarget | null; baseline?: ReviewItem }
  | { kind: 'pass'; pass: ReviewPass; baseline?: ReviewPass };
type EntryStatus = EvidenceValidation['results'][number]['status'] | 'unavailable';

const passKinds: Record<string, string> = {
  developmental: 'Developmental editing',
  line_edit: 'Line editing',
  copyedit: 'Copyediting',
  proofread: 'Proofreading',
};
const statuses: Record<ReviewItem['status'], string> = {
  open: 'Open',
  in_progress: 'In progress',
  deferred: 'Deferred',
  reopened: 'Reopened',
  resolved: 'Resolved',
  done: 'Done',
  dismissed: 'Dismissed',
};
const notes = { note: 'Note', comment: 'Comment', bookmark: 'Bookmark', highlight: 'Highlight' };
const locationLabels: Record<EntryStatus, string> = {
  current: 'Current passage',
  relocated: 'Source changed · matching passage found, original reference kept',
  changed: 'Passage changed',
  ambiguous: 'Multiple possible passages',
  missing: 'Source missing',
  unavailable: 'Could not check this passage',
};
const priorities = { high: 0, normal: 1, low: 2 };
const initialFilters = {
  text: '',
  status: '',
  priority: '',
  category: '',
  pass: '',
  due: '',
  chapter: '',
  kind: '',
};
const perPage = 8;

/** Keep less frequent filters compact without hiding the active pass or search term. */
function Filters({
  tab,
  filters,
  filter,
  passes,
  docs,
  available,
  reset,
}: {
  tab: Page;
  filters: typeof initialFilters;
  filter: (key: keyof typeof initialFilters, value: string) => void;
  passes: ReviewPass[];
  docs: ProjectWorkspace['documents'];
  available: ReviewItem[];
  reset: () => void;
}) {
  // Keep thousands of chapter and category choices out of the closed sidebar controls.
  const [more, setMore] = useState(false);
  const categories = useMemo(
    () =>
      more ? Array.from(new Set(available.map((i) => i.category).filter(Boolean))).sort() : [],
    [available, more],
  );
  return (
    <div className="review-stack">
      <label>
        Find {tab}
        <input
          type="search"
          value={filters.text}
          onChange={(e) => filter('text', e.target.value)}
        />
      </label>
      <label>
        Filter by pass
        <select value={filters.pass} onChange={(e) => filter('pass', e.target.value)}>
          <option value="">All passes</option>
          <option value="none">Unassigned</option>
          {passes.map((pass) => (
            <option value={pass.id} key={pass.id}>
              {pass.name}
            </option>
          ))}
        </select>
      </label>
      <button type="button" aria-expanded={more} onClick={() => setMore(!more)}>
        More filters · {Object.values(filters).filter(Boolean).length} active
      </button>
      {more && (
        <div className="review-stack">
          <label>
            Filter by status
            <select value={filters.status} onChange={(e) => filter('status', e.target.value)}>
              <option value="">Any status</option>
              <option value="outstanding">Outstanding</option>
              {Object.entries(statuses).map(([id, name]) => (
                <option value={id} key={id}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label>
            Filter by priority
            <select value={filters.priority} onChange={(e) => filter('priority', e.target.value)}>
              <option value="">Any priority</option>
              <option value="high">High</option>
              <option value="normal">Normal</option>
              <option value="low">Low</option>
            </select>
          </label>
          <label>
            Filter by category
            <select value={filters.category} onChange={(e) => filter('category', e.target.value)}>
              <option value="">Any category</option>
              {categories.map((c) => (
                <option key={c}>{c}</option>
              ))}
            </select>
          </label>
          <label>
            Filter by due date
            <select value={filters.due} onChange={(e) => filter('due', e.target.value)}>
              <option value="">Any date</option>
              <option value="overdue">Overdue</option>
              <option value="today">Due today</option>
              <option value="upcoming">Upcoming</option>
              <option value="none">No due date</option>
            </select>
          </label>
          <label>
            Filter by chapter
            <select value={filters.chapter} onChange={(e) => filter('chapter', e.target.value)}>
              <option value="">Any chapter</option>
              {docs.map((d) => (
                <option value={d.id} key={d.id}>
                  {d.title}
                </option>
              ))}
            </select>
          </label>
          {tab === 'notes' && (
            <label>
              Filter by type
              <select value={filters.kind} onChange={(e) => filter('kind', e.target.value)}>
                <option value="">Any type</option>
                {Object.entries(notes).map(([id, name]) => (
                  <option value={id} key={id}>
                    {name}
                  </option>
                ))}
                <option value="feedback">Reader feedback</option>
              </select>
            </label>
          )}
        </div>
      )}
      {Object.values(filters).some(Boolean) && <button onClick={reset}>Clear filters</button>}
    </div>
  );
}

/** The author sees old and new quotations before submitting a changed reference.
 * A refresh must not overwrite another window's newer record with a stale local form. */
function EditForm({
  draft,
  setDraft,
  data,
  passes,
  library,
  target,
  onSaved,
}: {
  draft: Draft;
  setDraft: (draft: Draft | null) => void;
  data: ReviewData;
  passes: ReviewPass[];
  library: ReviewLibrary;
  target: ReviewTarget | null;
  onSaved: (tab: Page) => void;
}) {
  const item = draft.kind === 'item' ? draft.item : null;
  const pass = draft.kind === 'pass' ? draft.pass : null;
  const attachment = draft.kind === 'item' ? draft.target : null;
  const baseline = draft.baseline;
  const latest =
    baseline &&
    ('name' in baseline ? data.passes : data.items).find((record) => record.id === baseline.id);
  const conflict = !!baseline && JSON.stringify(latest) !== JSON.stringify(baseline);
  const stale = !!attachment && !sameTarget(attachment, target);
  const missingPass = item?.pass_id && !passes.some((p) => p.id === item.pass_id);
  const title = pass?.name ?? item?.title ?? '';
  const valid =
    !!title.trim() &&
    !conflict &&
    !stale &&
    !missingPass &&
    (item?.kind !== 'annotation' || !!item.anchor || !!attachment);
  const updateItem = (patch: Partial<ReviewItem>) => {
    if (draft.kind === 'item') setDraft({ ...draft, item: { ...draft.item, ...patch } });
  };
  const updatePass = (patch: Partial<ReviewPass>) => {
    if (draft.kind === 'pass') setDraft({ ...draft, pass: { ...draft.pass, ...patch } });
  };
  const save = async () => {
    if (!valid || library.busy) return;
    if (pass) {
      if (await library.save({ action: 'save_pass', pass: { ...pass, name: pass.name.trim() } }))
        onSaved('passes');
    } else if (item) {
      const record = {
        ...item,
        title: item.title.trim(),
        category: item.category.trim(),
        document_id: attachment?.document_id ?? item.document_id,
        // Preserve the original selected quotation even after explicit reattachment.
        source_quote: !item.id && attachment ? attachment.quote : item.source_quote,
      };
      if (
        await library.save({
          action: 'save_item',
          item: record,
          ...(attachment ? { target: attachment } : {}),
        })
      ) {
        onSaved(item.kind === 'task' ? 'tasks' : 'notes');
      }
    }
  };
  const label = pass
    ? 'pass'
    : item?.kind === 'task'
      ? 'task'
      : item?.kind === 'feedback'
        ? 'feedback'
        : 'annotation';
  return (
    <form
      className="review-stack"
      onSubmit={(e) => {
        e.preventDefault();
        void save();
      }}
    >
      <strong>
        {baseline ? 'Edit' : 'New'} {label}
      </strong>
      {conflict && (
        <p role="alert">
          This record changed elsewhere. Copy your edits before cancelling and reopening it.
        </p>
      )}
      {stale && (
        <p role="alert">
          The selected passage changed. Review and attach a current selection before saving.
        </p>
      )}
      {missingPass && (
        <p role="alert">The assigned pass is no longer available. Choose another pass.</p>
      )}
      <fieldset disabled={library.busy} className="review-stack">
        {pass && (
          <>
            <label>
              Pass name
              <input
                required
                maxLength={200}
                value={pass.name}
                onChange={(e) => updatePass({ name: e.target.value })}
              />
            </label>
            <label>
              Pass type
              <select value={pass.kind} onChange={(e) => updatePass({ kind: e.target.value })}>
                {!Object.prototype.hasOwnProperty.call(passKinds, pass.kind) && (
                  <option value={pass.kind}>{pass.kind}</option>
                )}
                {Object.entries(passKinds).map(([id, name]) => (
                  <option value={id} key={id}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Pass description
              <textarea
                maxLength={16000}
                value={pass.description}
                onChange={(e) => updatePass({ description: e.target.value })}
              />
            </label>
            <label>
              Pass status
              <select
                value={pass.status}
                onChange={(e) => updatePass({ status: e.target.value as ReviewPass['status'] })}
              >
                <option value="planned">Planned</option>
                <option value="active">Active</option>
                <option value="paused">Paused</option>
                <option value="complete">Complete</option>
                <option value="archived">Archived</option>
              </select>
            </label>
            {pass.status === 'complete' && (
              <small>Completing a pass leaves its linked tasks and notes unchanged.</small>
            )}
          </>
        )}
        {item && draft.kind === 'item' && (
          <>
            {item.kind === 'annotation' && (
              <label>
                Annotation type
                <select
                  value={item.annotation_type ?? 'note'}
                  onChange={(e) =>
                    updateItem({ annotation_type: e.target.value as ReviewItem['annotation_type'] })
                  }
                >
                  {Object.entries(notes).map(([id, name]) => (
                    <option key={id} value={id}>
                      {name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            <label>
              Title
              <input
                required
                maxLength={200}
                value={item.title}
                onChange={(e) => updateItem({ title: e.target.value })}
              />
            </label>
            <label>
              Details
              <textarea
                maxLength={16000}
                value={item.body}
                onChange={(e) => updateItem({ body: e.target.value })}
              />
            </label>
            {item.anchor && (
              <div>
                <small>Current reference · {item.anchor.title}</small>
                <blockquote>{item.anchor.quote}</blockquote>
              </div>
            )}
            {attachment && (
              <div>
                <small>
                  {item.anchor ? 'Replacement passage' : 'Selected passage'} · {attachment.start}–
                  {attachment.end}
                </small>
                <blockquote>{attachment.quote}</blockquote>
                <small>
                  The quote and nearby context are stored privately in this project, including
                  selected draft text.
                </small>
              </div>
            )}
            {!baseline && item.origin === 'annotation' ? (
              <small>This task will keep the annotation’s original passage.</small>
            ) : (
              !attachment &&
              !target && (
                <small>
                  Select text in a chapter to{' '}
                  {item.anchor ? 'reattach this reference.' : 'attach a passage.'}
                </small>
              )
            )}
            {(baseline || item.origin !== 'annotation') &&
              target &&
              !sameTarget(target, attachment) && (
                <button type="button" onClick={() => setDraft({ ...draft, target })}>
                  {item.anchor ? 'Reattach to selection' : 'Attach selection'}
                </button>
              )}
            {attachment && (item.anchor || item.kind !== 'annotation') && (
              <button type="button" onClick={() => setDraft({ ...draft, target: null })}>
                {item.anchor ? 'Keep original reference' : 'Remove proposed attachment'}
              </button>
            )}
            <label>
              Revision pass
              <select
                value={item.pass_id ?? ''}
                onChange={(e) => updateItem({ pass_id: e.target.value || null })}
              >
                <option value="">Unassigned</option>
                {passes.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Status
              <select
                value={item.status}
                onChange={(e) => updateItem({ status: e.target.value as ReviewItem['status'] })}
              >
                {Object.entries(statuses).map(([id, name]) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Priority
              <select
                value={item.priority}
                onChange={(e) => updateItem({ priority: e.target.value as ReviewItem['priority'] })}
              >
                <option value="high">High</option>
                <option value="normal">Normal</option>
                <option value="low">Low</option>
              </select>
            </label>
            <label>
              Category
              <input
                maxLength={100}
                value={item.category}
                onChange={(e) => updateItem({ category: e.target.value })}
              />
            </label>
          </>
        )}
        <label>
          Due date
          <input
            type="date"
            min="0001-01-01"
            max="9999-12-31"
            value={pass?.due_date ?? item?.due_date ?? ''}
            onChange={(e) =>
              pass
                ? updatePass({ due_date: e.target.value || null })
                : updateItem({ due_date: e.target.value || null })
            }
          />
        </label>
        <div className="review-actions">
          <button type="submit" disabled={!valid} className="review-primary">
            Save {label}
          </button>
          <button type="button" onClick={() => setDraft(null)}>
            Cancel
          </button>
        </div>
      </fieldset>
    </form>
  );
}

/** Treat due dates as calendar days on the author's machine, not UTC timestamps. */
function localDay() {
  const date = new Date();
  return [date.getFullYear(), date.getMonth() + 1, date.getDate()]
    .map((n) => String(n).padStart(2, '0'))
    .join('-');
}

/** Filter before paging, without allowing filters to alter progress for the linked pass. */
function matches(item: ReviewItem, f: typeof initialFilters, today: string) {
  if (f.status === 'outstanding' ? isReviewClosed(item) : f.status && item.status !== f.status)
    return false;
  if (
    (f.priority && item.priority !== f.priority) ||
    (f.category && item.category !== f.category) ||
    (f.chapter && item.document_id !== f.chapter) ||
    (f.kind && (item.annotation_type ?? item.kind) !== f.kind)
  )
    return false;
  if (f.pass === 'none' ? !!item.pass_id : f.pass && item.pass_id !== f.pass) return false;
  if (
    (f.due === 'none' && item.due_date) ||
    (f.due === 'today' && item.due_date !== today) ||
    (f.due === 'upcoming' && (!item.due_date || item.due_date <= today || isReviewClosed(item))) ||
    (f.due === 'overdue' && (!item.due_date || item.due_date >= today || isReviewClosed(item)))
  )
    return false;
  const query = f.text.trim().toLocaleLowerCase();
  return (
    !query ||
    [item.title, item.body, item.anchor?.quote, item.reviewer, item.category].some((value) =>
      value?.toLocaleLowerCase().includes(query),
    )
  );
}

/** The editor may move while a form stays open. Never attach the current selection
 * in place of the exact quote that the author started reviewing. */
function verifiedTarget(props: WorkbenchProps, story: string) {
  const { selection: t, workspace, loadedDocuments } = props;
  if (
    !t ||
    t.story_id !== story ||
    t.document_id !== props.documentId ||
    !t.disk_version ||
    !t.quote.trim() ||
    t.quote.length > 4000 ||
    !Number.isSafeInteger(t.start) ||
    t.start < 0 ||
    t.end !== t.start + t.quote.length ||
    workspace.documents.filter((d) => d.story_id === story && d.id === t.document_id).length !== 1
  )
    return null;
  const tabs = loadedDocuments.filter(
    (d) =>
      d.storyId === story &&
      d.documentId === t.document_id &&
      (!d.targetType || d.targetType === 'manuscript'),
  );
  if (tabs.length > 1 || (tabs.length && t.content != null && tabs[0].content !== t.content))
    return null;
  const source = t.content ?? tabs[0]?.content;
  if (source == null || source.slice(t.start, t.end) !== t.quote) return null;
  return t;
}

/** Keep any unsaved draft paired to its original selection and disk guard. */
function sameTarget(a: ReviewTarget, b: ReviewTarget | null) {
  return (
    !!b &&
    a.story_id === b.story_id &&
    a.document_id === b.document_id &&
    a.disk_version === b.disk_version &&
    a.start === b.start &&
    a.end === b.end &&
    a.quote === b.quote &&
    a.content === b.content
  );
}

/** Validate at most a visible page. A stale reply must never label a new draft current.
 * The shell independently rechecks before it opens a passage. */
function useLocations(path: string, items: ReviewItem[], loaded: SearchLoadedDocument[]) {
  const query = useMemo(
    () => ({ path, loaded, items: items.filter((i) => i.anchor) }),
    [items, path, loaded],
  );
  const [result, setResult] = useState<{ query: typeof query; values: Map<string, EntryStatus> }>();
  useEffect(() => {
    if (!query.items.length) return;
    let active = true;
    const timer = window.setTimeout(() => {
      const finish = (validation?: EvidenceValidation) => {
        if (!active) return;
        const values = new Map<string, EntryStatus>();
        query.items.forEach((item, index) =>
          values.set(item.id, validation?.results[index]?.status ?? 'unavailable'),
        );
        setResult({ query, values });
      };
      // Only these visible manuscript owners need overlays. In particular, a large
      // unrelated draft must not be copied into IPC on each debounced notebook check.
      const overlays = loaded.filter(
        (doc) =>
          (!doc.targetType || doc.targetType === 'manuscript') &&
          query.items.some(
            (item) => item.story_id === doc.storyId && item.document_id === doc.documentId,
          ),
      );
      void validateStoryEvidence(
        path,
        query.items.map((item) => item.anchor!),
        [],
        overlays,
      )
        .then(finish)
        .catch(() => finish());
    }, 180);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [query, loaded, path]);
  return result?.query === query ? result.values : null;
}

/** A queue link can refer to a different story. Keep it scoped to that story and
 * reset the form whenever the project, owning story or requested item changes. */
export function Workbench(props: WorkbenchProps) {
  const { workspace, storyId, focusItemId, library } = props;
  const requested = focusItemId ? library.data?.items.find((i) => i.id === focusItemId) : null;
  const story = requested?.story_id ?? storyId ?? workspace.active_story_id;
  const owner = workspace.stories.filter(
    (s) => s.id === story && s.project_id === workspace.project_id,
  );
  if (!story || owner.length !== 1)
    return <p>Open a story to review its notes and revision tasks.</p>;
  if (!library.data)
    return (
      <div className="review-notebook">
        {library.busy && <p role="status">Opening notebook…</p>}
        {library.error && <p role="alert">{library.error}</p>}
        {!library.busy && <button onClick={library.refresh}>Refresh</button>}
      </div>
    );
  return (
    <Notebook
      key={JSON.stringify([
        workspace.project_id,
        workspace.root_path,
        workspace.resolved_root,
        story,
        focusItemId,
      ])}
      {...props}
      story={story}
      name={owner[0].name}
      initial={requested?.kind === 'task' ? 'tasks' : 'notes'}
    />
  );
}

/** Keep the pass and its unfiltered totals visible even when a query has no results. */
function Progress({ items }: { items: ReviewItem[] }) {
  const closed = items.filter(isReviewClosed).length;
  if (!items.length) return <p>No linked work yet.</p>;
  return (
    <div className="review-progress">
      <progress value={closed} max={items.length} aria-label="Linked work closed" />
      <small>
        {closed} of {items.length} closed · {items.length - closed} outstanding
      </small>
    </div>
  );
}

/** A read failure leaves the previous snapshot visible but never substitutes an empty notebook. */
function Notebook(props: WorkbenchProps & { story: string; name: string; initial: Page }) {
  const { workspace, library, story, name, loadedDocuments } = props;
  const { data, busy, error } = library;
  const [tab, setTab] = useState<Page>(props.initial);
  const [focus, setFocus] = useState(props.focusItemId);
  const [filters, setFilters] = useState(initialFilters);
  const [page, setPage] = useState(0);
  const [draft, setDraft, clearSubmitted] = usePrivateDraft<Draft>(
    JSON.stringify(['notebook', workspace.project_id, workspace.resolved_root, workspace.root_path, story]),
    'Editorial notebook',
  );
  const [deleting, setDeleting] = useState<ReviewItem | ReviewPass | null>(null);
  const [today, setToday] = useState(localDay);
  useEffect(() => {
    const timer = window.setInterval(() => setToday(localDay()), 60000);
    return () => window.clearInterval(timer);
  }, []);
  const items = useMemo(() => data?.items.filter((i) => i.story_id === story) ?? [], [data, story]);
  const passes = useMemo(
    () => data?.passes.filter((p) => p.story_id === story) ?? [],
    [data, story],
  );
  const linkedWork = useMemo(() => {
    const linked = new Map<string, ReviewItem[]>();
    for (const item of items) {
      if (!item.pass_id) continue;
      const group = linked.get(item.pass_id);
      if (group) group.push(item);
      else linked.set(item.pass_id, [item]);
    }
    return linked;
  }, [items]);
  const docs = useMemo(
    () => workspace.documents.filter((d) => d.story_id === story),
    [workspace, story],
  );
  const target = verifiedTarget(props, story);
  const available = useMemo(
    () => items.filter((i) => (tab === 'tasks' ? i.kind === 'task' : i.kind !== 'task')),
    [items, tab],
  );
  const filtered = useMemo(
    () =>
      available
        .filter((i) => (focus ? i.id === focus : matches(i, filters, today)))
        .sort(
          (a, b) =>
            Number(isReviewClosed(a)) - Number(isReviewClosed(b)) ||
            priorities[a.priority] - priorities[b.priority] ||
            (a.due_date ?? '9999').localeCompare(b.due_date ?? '9999') ||
            b.updated_at.localeCompare(a.updated_at),
        ),
    [available, focus, filters, today],
  );
  const last = Math.max(0, Math.ceil(filtered.length / perPage) - 1);
  const current = Math.min(page, last);
  const shown = useMemo(
    () =>
      tab === 'passes' || draft ? [] : filtered.slice(current * perPage, (current + 1) * perPage),
    [filtered, current, tab, draft],
  );
  const locations = useLocations(workspace.root_path, shown, loadedDocuments);
  const activePass = passes.find((p) => p.id === filters.pass);
  const [notice, setNotice] = useState('');

  /** Switch lists only on a direct choice, preserving the notebook when a write fails. */
  const switchTab = (next: Page, pass = '') => {
    setTab(next);
    setFocus(null);
    setFilters({ ...initialFilters, pass });
    setPage(0);
    setDeleting(null);
    setNotice('');
  };
  const filter = (key: keyof typeof filters, value: string) => {
    setFilters({ ...filters, [key]: value });
    setPage(0);
    setDeleting(null);
  };
  const startItem = (kind: 'annotation' | 'task', source?: ReviewItem) => {
    const item = newReviewItem(story, kind);
    item.pass_id = activePass?.id ?? null;
    if (source) {
      Object.assign(item, {
        title: source.title,
        body: source.body,
        pass_id: source.pass_id,
        document_id: source.document_id,
        category: source.category,
        origin: 'annotation',
        origin_key: source.id,
        priority: source.priority,
      });
    }
    setDraft({ kind: 'item', item, target: kind === 'annotation' ? target : null });
    setDeleting(null);
    setNotice('');
  };
  const startPass = () => {
    setDraft({
      kind: 'pass',
      pass: {
        id: '',
        story_id: story,
        name: '',
        kind: 'developmental',
        description: '',
        due_date: null,
        status: 'planned',
        created_at: '',
        updated_at: '',
      },
    });
    setDeleting(null);
    setNotice('');
  };
  const status = async (item: ReviewItem, next: ReviewItem['status']) => {
    if (await library.save({ action: 'save_item', item: { ...item, status: next } }))
      setNotice(`${item.title} · ${statuses[next]}`);
  };
  const remove = async (record: ReviewItem | ReviewPass) => {
    if (
      await library.save({
        action: 'name' in record ? 'delete_pass' : 'delete_item',
        id: record.id,
      })
    ) {
      setDeleting(null);
      setFocus(null);
      setNotice('Removed from the notebook.');
      if ('name' in record && record.id === filters.pass) filter('pass', '');
    }
  };
  const removeButton = (record: ReviewItem | ReviewPass, linked = false) =>
    deleting === record ? (
      <div className="review-stack">
        <p>Delete “{'name' in record ? record.name : record.title}” from the notebook?</p>
        <div className="review-actions">
          <button disabled={busy} onClick={() => void remove(record)}>
            Confirm delete
          </button>
          <button onClick={() => setDeleting(null)}>Cancel</button>
        </div>
      </div>
    ) : linked ? (
      <small>Reassign linked work before deleting this pass.</small>
    ) : (
      <button disabled={busy} onClick={() => setDeleting(record)}>
        Delete
      </button>
    );

  return (
    <div className="review-notebook">
      <div className="review-actions">
        <strong>{name}</strong>
        <button disabled={busy} onClick={library.refresh}>
          Refresh
        </button>
      </div>
      {error && <p role="alert">{error}</p>}
      {busy && <p role="status">Updating notebook…</p>}
      {notice && !error && <p role="status">{notice}</p>}
      {!data ? null : draft ? (
        <EditForm
          {...{ draft, setDraft, data, passes, target }}
          library={{
            ...library,
            save: (change) => library.saveDraft?.(change, clearSubmitted) ?? library.save(change),
          }}
          onSaved={(page) => {
            clearSubmitted();
            switchTab(page);
            setNotice('Saved to the private notebook.');
          }}
        />
      ) : (
        <>
          <div className="review-actions" role="group" aria-label="Notebook lists">
            {(['notes', 'tasks', 'passes'] as const).map((key) => (
              <button key={key} aria-pressed={tab === key} onClick={() => switchTab(key)}>
                {key === 'notes' ? 'Notes' : key === 'tasks' ? 'Tasks' : 'Passes'}
              </button>
            ))}
          </div>
          <small>Private project notes stay out of the manuscript and published text.</small>
          {tab === 'passes' ? (
            <>
              <button className="review-primary" disabled={busy} onClick={startPass}>
                New pass
              </button>
              {!passes.length && <p>No revision passes yet.</p>}
              {passes.map((pass) => {
                const linked = linkedWork.get(pass.id) ?? [];
                return (
                  <article key={pass.id} aria-label={pass.name}>
                    <strong>{pass.name}</strong>
                    <small>
                      {passKinds[pass.kind] ?? pass.kind} · {pass.status}
                      {pass.due_date && ` · Due ${pass.due_date}`}
                    </small>
                    {pass.description && <p className="review-copy">{pass.description}</p>}
                    <Progress items={linked} />
                    <div className="review-actions">
                      <button onClick={() => switchTab('tasks', pass.id)}>View tasks</button>
                      <button onClick={() => switchTab('notes', pass.id)}>View notes</button>
                      <button
                        disabled={busy}
                        onClick={() => setDraft({ kind: 'pass', pass, baseline: pass })}
                      >
                        Edit pass
                      </button>
                      {removeButton(pass, !!linked.length)}
                    </div>
                  </article>
                );
              })}
            </>
          ) : (
            <>
              <button
                className="review-primary"
                disabled={busy || (tab === 'notes' && !target)}
                onClick={() => startItem(tab === 'notes' ? 'annotation' : 'task')}
              >
                {tab === 'notes' ? 'New annotation' : 'New task'}
              </button>
              {tab === 'notes' && !target && (
                <small>
                  Select up to 4,000 characters in a manuscript chapter to add a private annotation.
                </small>
              )}
              {focus ? (
                <button onClick={() => setFocus(null)}>Show all {tab}</button>
              ) : (
                <Filters
                  {...{ tab, filters, filter, passes, docs, available }}
                  reset={() => {
                    setFilters(initialFilters);
                    setPage(0);
                  }}
                />
              )}
              {activePass && (
                <div>
                  <strong>{activePass.name}</strong>
                  <Progress items={linkedWork.get(activePass.id) ?? []} />
                </div>
              )}
              <small>
                {filtered.length} of {available.length} {tab}
              </small>
              {!shown.length && (
                <p>{focus ? 'This item is unavailable.' : `No matching ${tab}.`}</p>
              )}
              {shown.map((item) => {
                const chapter = docs.find((d) => d.id === item.document_id);
                const location = locations?.get(item.id);
                const task = item.kind === 'task';
                const followUp = items.find(
                  (i) => i.origin === 'annotation' && i.origin_key === item.id,
                );
                return (
                  <article key={item.id} aria-label={item.title}>
                    <small>
                      {item.annotation_type
                        ? notes[item.annotation_type]
                        : task
                          ? 'Task'
                          : 'Reader feedback'}{' '}
                      · {statuses[item.status]} · {item.priority} priority
                    </small>
                    <strong>{item.title}</strong>
                    {item.document_id && <small>{chapter?.title ?? 'Chapter unavailable'}</small>}
                    {item.pass_id && (
                      <small>
                        Pass · {passes.find((p) => p.id === item.pass_id)?.name ?? 'Unavailable'}
                      </small>
                    )}
                    {item.category && <small>{item.category}</small>}
                    {item.due_date && (
                      <small>
                        {!isReviewClosed(item) && item.due_date < today ? 'Overdue' : 'Due'} ·{' '}
                        {item.due_date}
                      </small>
                    )}
                    {item.body && <p className="review-copy">{item.body}</p>}
                    <PlanningSourceButton workspace={props.workspace} item={item} onOpenPlan={props.onOpenPlan} />
                    {(item.reviewer || item.provenance || item.source_date) && (
                      <small>
                        {[item.reviewer, item.source_date, reviewProvenance(item)]
                          .filter(Boolean)
                          .join(' · ')}
                      </small>
                    )}
                    {item.source_quote && item.source_quote !== item.anchor?.quote && (
                      <details>
                        <summary>Original quotation</summary>
                        <blockquote>{item.source_quote}</blockquote>
                      </details>
                    )}
                    {item.anchor && (
                      <>
                        <blockquote>{item.anchor.quote}</blockquote>
                        <small>{location ? locationLabels[location] : 'Checking passage…'}</small>
                        {location && location !== 'current' && (
                          <small>
                            Select a new passage and choose Edit to review a new reference.
                          </small>
                        )}
                        <button
                          disabled={
                            busy ||
                            (!!location && location !== 'current' && location !== 'relocated')
                          }
                          onClick={() => void props.onOpen(item.anchor!)}
                        >
                          Open passage
                        </button>
                      </>
                    )}
                    <div className="review-actions">
                      <button
                        disabled={busy}
                        onClick={() =>
                          setDraft({ kind: 'item', item, target: null, baseline: item })
                        }
                      >
                        Edit
                      </button>
                      {isReviewClosed(item) ? (
                        <button disabled={busy} onClick={() => void status(item, 'reopened')}>
                          Reopen
                        </button>
                      ) : (
                        <>
                          <button
                            disabled={busy}
                            onClick={() => void status(item, task ? 'done' : 'resolved')}
                          >
                            {task ? 'Finish' : 'Resolve'}
                          </button>
                          {task && item.status !== 'deferred' && (
                            <button disabled={busy} onClick={() => void status(item, 'deferred')}>
                              Defer
                            </button>
                          )}
                        </>
                      )}
                      {item.kind === 'annotation' &&
                        (followUp ? (
                          <button
                            onClick={() => {
                              switchTab('tasks');
                              setFocus(followUp.id);
                            }}
                          >
                            View task
                          </button>
                        ) : (
                          <button disabled={busy} onClick={() => startItem('task', item)}>
                            Create task
                          </button>
                        ))}
                      {removeButton(item)}
                    </div>
                  </article>
                );
              })}
              {last > 0 && (
                <div className="review-actions">
                  <button disabled={!current} onClick={() => setPage(current - 1)}>
                    Previous
                  </button>
                  <small>
                    {current + 1} / {last + 1}
                  </small>
                  <button disabled={current === last} onClick={() => setPage(current + 1)}>
                    Next
                  </button>
                </div>
              )}
            </>
          )}
        </>
      )}
    </div>
  );
}
