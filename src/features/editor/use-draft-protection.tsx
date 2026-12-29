// Serialize checkpoints by editing session and keep private copies separate from canonical saves.
import { useCallback, useEffect, useMemo, useState, type RefObject } from 'react';
import { useAppStore, type Project } from '../../store';
import { recoverEditorDraft, type EditorDraft } from './edit-manuscript-text.api';
import type { OpenDocumentTab as Tab } from './multiple-document-tabs.types';
import { DraftReviewDialog, type DraftReview } from './draft-review';
import { readWorldTab } from '../world/edit-world-entries.api';
import { getWorkspaceSummary, readProjectDocument } from '../workspace/projectWorkspace.api';
import { buildMergePlan, resolveMerge } from './conflict-merge';

/** Recheck the requested owner on both reads. Chapter IDs can recur in other stories. */
async function readConflictChapter(project: Project, tab: Tab): Promise<EditorDraft> {
  if (!tab.storyId || !tab.documentId) throw Error('The chapter is unavailable.');
  const saved = await readProjectDocument(project.path, tab.storyId, tab.documentId);
  if (saved.story_id !== tab.storyId || saved.document_id !== tab.documentId)
    throw Error('The saved chapter belongs to a different document. Compare again.');
  return {
    id: tab.id,
    title: saved.title,
    content: saved.content,
    entityLinks: saved.entity_links,
    diskVersion: saved.disk_version ?? null,
  };
}

/** Read just one entry. Confirmation includes the actual text that would replace the open
 * buffer, so a local edit to quoted notes cannot appear to be supported by the saved source. */
async function readConflictWorld(
  project: Project,
  tab: Tab,
  resolvedRoot?: string,
  approval?: { version: string; tabs: Tab[]; merged: { title: string; content: string } },
) {
  if (!tab.entryId) throw Error('The world entry is unavailable.');
  const saved = await readWorldTab(
    project.path,
    tab.entryId,
    project.id,
    resolvedRoot,
    approval
      ? {
          diskVersion: approval.version,
          loadedDocuments: approval.tabs.map((item) => ({
            storyId: item.kind === 'worldEntry' ? 'world-entry' : (item.storyId ?? ''),
            documentId: item.entryId ?? item.documentId ?? '',
            targetType: item.kind === 'worldEntry' ? 'world_entry' : 'manuscript',
            title: item === tab ? approval.merged.title : item.title,
            content: item === tab ? approval.merged.content : item.content,
          })),
        }
      : undefined,
  );
  if (saved.entry.project_id !== project.id || saved.entry.id !== tab.entryId)
    throw Error('The saved entry belongs to another document. Compare again.');
  return {
    saved: {
      id: tab.id,
      title: saved.entry.name,
      content: saved.notes,
      diskVersion: saved.disk_version,
      metadataVersion: saved.metadata_version,
      factsVersion: saved.facts_version,
    },
    world: { facts: saved.fact_count, citations: saved.citation_count },
  };
}

/** Each project load owns a fresh queue. A delayed acknowledgement cannot mutate a replacement. */
function createSession() {
  return {
    checked: new Set<string>(),
    sessions: new Map<string, string>(),
    pending: new Map<string, Promise<boolean>>(),
    // Cleared as soon as cleanup is queued, so a save and its ensuing render never race two clears.
    written: new Set<string>(),
    restored: new Map<string, EditorDraft>(),
    protected: new Map<string, number>(),
    protectedAt: new Map<string, number>(),
    failed: new Map<string, string>(),
    readErrors: new Map<string, string>(),
    deferred: [] as DraftReview[],
    active: null as DraftReview | null,
    /** Manage review choices separately from React's immutable tab snapshots. */
    show(review: DraftReview | null) {
      this.active = review;
    },
    forget(id: string) {
      if (this.active?.draft.id === id) this.active = null;
      this.deferred = this.deferred.filter((r) => r.draft.id !== id);
    },
    resume(review: DraftReview, tab: Tab | undefined) {
      this.deferred = this.deferred.filter((r) => r !== review);
      this.active = tab
        ? { ...review, saved: { ...tab, title: tab.savedTitle, content: tab.savedContent } }
        : null;
    },
  };
}

/** Keep the original version with a private copy, even when the on-disk document has moved on. */
export function useDraftProtection(
  project: Project | null,
  tabs: Tab[],
  latest: RefObject<Tab[]>,
  activeId: string | null,
  restore: (current: Tab, draft: EditorDraft, reload: boolean, baseline?: EditorDraft) => void,
  report: (message: string) => void,
  failures: RefObject<Map<string, string>>,
  resolvedRoot?: string,
) {
  const state = useMemo(() => ({ ...createSession(), project }), [project]);
  const [, render] = useState(0);
  const refresh = useCallback(() => {
    if (useAppStore.getState().project === project) render((v) => v + 1);
  }, [project]);

  const check = useCallback(
    async (tab: Tab) => {
      if (!project || state.checked.has(tab.id) || !tab.diskVersion) return;
      state.checked.add(tab.id);
      try {
        const found = await recoverEditorDraft(project.path, 'read', {
          ...tab,
          projectId: project.id,
        });
        if (
          useAppStore.getState().project !== project ||
          !latest.current.some((t) => t.id === tab.id)
        )
          return;
        state.readErrors.delete(tab.id);
        if (found) {
          if (found.recoveryWarning) report(found.recoveryWarning);
          for (const record of [found, ...(found.others ?? [])]) {
            if (
              record.id !== tab.id ||
              (record.session && record.session === state.sessions.get(tab.id)) ||
              (record.content === tab.savedContent && record.title === tab.savedTitle)
            )
              continue;
            const review = {
              draft: record,
              saved: { ...tab, title: tab.savedTitle, content: tab.savedContent },
            };
            if (!state.active) state.show(review);
            else state.deferred.push(review);
          }
        }
      } catch (error) {
        state.readErrors.set(tab.id, String(error));
        report('Could not read the private draft. ' + String(error));
      }
      refresh();
    },
    [project, state, latest, report, refresh],
  );

  useEffect(() => {
    const ids = new Set(tabs.map((t) => t.id));
    for (const id of state.checked)
      if (!ids.has(id)) {
        state.checked.delete(id);
        state.sessions.delete(id);
        state.written.delete(id);
        state.protected.delete(id);
        state.protectedAt.delete(id);
        state.restored.delete(id);
        state.readErrors.delete(id);
        state.failed.delete(id);
        state.forget(id);
      }
    for (const tab of tabs)
      if (!state.checked.has(tab.id)) void Promise.resolve().then(() => check(tab));
  }, [check, state, tabs]);

  // Save All and private checkpoints must identify the same editing session across retries.
  const sessionFor = useCallback(
    (id: string) => {
      const session = state.sessions.get(id) ?? window.crypto.randomUUID();
      state.sessions.set(id, session);
      return session;
    },
    [state],
  );

  const persist = useCallback(
    (tab: Tab, action: 'write' | 'clear') => {
      if (!project) return Promise.resolve(false);
      const id = tab.id;
      const session = sessionFor(id);
      if (action === 'write') state.written.add(id);
      else state.written.delete(id);
      const restored = state.restored.get(id);
      const work = (async () => {
        const prior = state.pending.get(id);
        if (prior) await prior;
        try {
          // Never let an older timer replace work typed while its request waited in the queue.
          const current = latest.current.find((t) => t.id === id);
          if (
            action === 'write' &&
            (useAppStore.getState().project !== project ||
              !current?.dirty ||
              current.generation !== tab.generation)
          )
            return false;
          await recoverEditorDraft(project.path, action, {
            ...tab,
            baselineVersion: tab.baselineVersion === null ? null : tab.diskVersion,
            savedContent: tab.mergeAncestor?.content ?? tab.savedContent,
            savedTitle: tab.mergeAncestor?.title ?? tab.savedTitle,
            projectId: project.id,
            session,
          });
          if (action === 'write') {
            state.protected.set(id, tab.generation);
            state.protectedAt.set(id, Date.now());
          } else {
            state.protected.delete(id);
            state.protectedAt.delete(id);
          }
          if (restored && state.restored.get(id) === restored && restored.token) {
            // A prior session is cleared only after its replacement became durable.
            await recoverEditorDraft(project.path, 'clear', { ...restored, projectId: project.id });
            state.restored.delete(id);
          }
          state.failed.delete(id);
          refresh();
          return true;
        } catch (error) {
          state.failed.set(id, String(error));
          if (useAppStore.getState().project === project)
            report(
              'Private draft ' +
                (action === 'write' ? 'checkpoint' : 'cleanup') +
                ' failed. ' +
                String(error),
            );
          refresh();
          return false;
        }
      })();
      state.pending.set(id, work);
      void work.then(() => {
        if (state.pending.get(id) === work) state.pending.delete(id);
      });
      return work;
    },
    [project, state, latest, report, refresh, sessionFor],
  );
  const checkpointTab = useCallback((tab: Tab) => persist(tab, 'write'), [persist]);
  const clearCheckpoint = useCallback((tab: Tab) => persist(tab, 'clear'), [persist]);

  // Undo can return to clean without a project save. Retire only this session's checkpoint.
  useEffect(() => {
    for (const tab of tabs) {
      if (tab.dirty || tab.saving || !state.written.has(tab.id)) continue;
      void Promise.resolve().then(() => {
        if (latest.current.find((t) => t.id === tab.id) === tab && state.written.has(tab.id))
          return clearCheckpoint(tab);
      });
    }
  }, [tabs, latest, state, clearCheckpoint]);

  const conflict = useCallback(
    async (tab: Tab) => {
      if (!project) return;
      let saved: EditorDraft | null = null;
      let readError: string | undefined;
      let world: DraftReview['world'];
      try {
        if (tab.kind === 'worldEntry' && tab.entryId) {
          ({ saved, world } = await readConflictWorld(project, tab, resolvedRoot));
        } else if (tab.storyId && tab.documentId) {
          saved = await readConflictChapter(project, tab);
        }
      } catch (error) {
        readError = String(error);
      }
      const current = latest.current.find((t) => t.id === tab.id);
      if (useAppStore.getState().project !== project || !current?.dirty) return;
      const plan = current === tab && saved ? buildMergePlan(current, saved) : null;
      state.show({ draft: current, saved, conflict: true, readError, plan, world });
      refresh();
    },
    [project, state, latest, refresh, resolvedRoot],
  );

  const selected = tabs.find((t) => t.id === activeId);
  const review = state.active;
  const owner = tabs.find((t) => t.id === review?.draft.id);
  const dialog =
    review && owner && project ? (
      <DraftReviewDialog
        key={review.draft.token ?? review.draft.id}
        review={review}
        projectPath={project.path}
        canRestore={
          !owner.dirty && !owner.saving && owner.diskVersion === review.saved?.diskVersion
        }
        onChoice={async (action, choices) => {
          const current = latest.current.find((t) => t.id === review.draft.id);
          if (!current || useAppStore.getState().project !== project) return;
          if (action === 'restore') {
            if (
              current.dirty ||
              current.saving ||
              current.diskVersion !== review.saved?.diskVersion
            )
              throw Error('The document changed. Reopen recovery to compare again.');
            state.restored.set(current.id, review.draft);
            restore(current, review.draft, false);
          } else if (action === 'merge' || action === 'reload') {
            if (
              !review.saved?.diskVersion ||
              current !== review.draft ||
              current.saving ||
              current.pendingClose
            )
              throw Error('The draft changed. Compare again.');
            const merged =
              action === 'merge' && review.plan ? resolveMerge(review.plan, choices ?? []) : null;
            if (action === 'merge' && !merged) throw Error('Review every changed passage first.');
            const compared = latest.current;
            let disk: EditorDraft;
            if (current.kind === 'worldEntry') {
              disk = (
                await readConflictWorld(
                  project,
                  current,
                  resolvedRoot,
                  merged
                    ? { version: review.saved.diskVersion, tabs: compared, merged }
                    : undefined,
                )
              ).saved;
            } else {
              // A different project can reuse both chapter and story IDs at the same path.
              const workspace = await getWorkspaceSummary(project.path);
              if (
                workspace.project_id !== project.id ||
                (resolvedRoot && workspace.resolved_root !== resolvedRoot) ||
                useAppStore.getState().project !== project
              )
                throw Error('The project changed. Reopen it before combining edits.');
              disk = await readConflictChapter(project, current);
            }
            // Recheck before adopting either choice, and before retiring any private copy.
            if (
              useAppStore.getState().project !== project ||
              state.active !== review ||
              latest.current.find((tab) => tab.id === current.id) !== current ||
              (merged && current.kind === 'worldEntry' && compared !== latest.current) ||
              disk.diskVersion !== review.saved.diskVersion ||
              disk.content !== review.saved.content ||
              disk.title !== review.saved.title ||
              disk.metadataVersion !== review.saved.metadataVersion ||
              disk.factsVersion !== review.saved.factsVersion ||
              JSON.stringify(disk.entityLinks ?? []) !==
                JSON.stringify(review.saved.entityLinks ?? [])
            )
              throw Error('The document changed. Close this review and compare again.');
            failures.current.delete(current.id);
            if (merged) {
              // The old checkpoint stays valid until the new dirty generation is protected.
              restore(
                current,
                { ...current, ...merged, diskVersion: disk.diskVersion },
                false,
                disk,
              );
            } else {
              restore(current, disk, true);
              const adopted = latest.current.find((item) => item.id === current.id);
              if (
                adopted &&
                !adopted.dirty &&
                adopted.generation === current.generation + 1 &&
                adopted.diskVersion === disk.diskVersion
              )
                void clearCheckpoint(current);
            }
          } else if (action === 'discard') {
            await recoverEditorDraft(project.path, 'clear', {
              ...review.draft,
              projectId: project.id,
            });
          } else if (!review.conflict) state.deferred.push(review);
          state.show(null);
          refresh();
        }}
      />
    ) : null;
  const pending = state.deferred.find((item) => item.draft.id === activeId) ?? state.deferred[0];
  const failed = selected && state.failed.get(selected.id);
  const unreadable = selected && state.readErrors.get(selected.id);
  const saveFailed = selected && failures.current.has(selected.id);
  const message = failed
    ? 'Retry recovery update'
    : unreadable
      ? 'Retry draft lookup'
      : saveFailed
        ? 'Compare with disk'
        : pending
          ? 'Review draft'
          : selected?.dirty
            ? state.protected.get(selected.id) === selected.generation
              ? 'Draft protected'
              : 'Protecting draft…'
            : '';
  const last = selected && state.protectedAt.get(selected.id);
  const checkpointInfo = last
    ? 'Last private checkpoint at ' +
      new Date(last).toLocaleTimeString() +
      '. Click to refresh or review.'
    : 'Private recovery on this device. Click to refresh or review.';
  // Calculate age on inspection without ticking the whole editor on every second.
  function inspectCheckpoint(event: { currentTarget: HTMLButtonElement }) {
    if (!last || failed || unreadable) return;
    const seconds = Math.max(0, Math.floor((Date.now() - last) / 1000));
    event.currentTarget.title = `Last private checkpoint acknowledged ${seconds}s ago. ${checkpointInfo}`;
  }
  const status = message ? (
    <button
      type="button"
      aria-live="polite"
      className={
        'draft-state' + (failed || unreadable || saveFailed || pending ? ' attention' : '')
      }
      title={failed || unreadable || checkpointInfo}
      onMouseEnter={inspectCheckpoint}
      onFocus={inspectCheckpoint}
      onClick={() => {
        if (selected && failed) void persist(selected, selected.dirty ? 'write' : 'clear');
        else if (selected && unreadable) {
          state.checked.delete(selected.id);
          void check(selected);
        } else if (selected && saveFailed) void conflict(selected);
        else if (pending) {
          state.resume(
            pending,
            tabs.find((t) => t.id === pending.draft.id),
          );
          refresh();
        } else if (selected?.dirty) void checkpointTab(selected);
      }}
    >
      {message}
    </button>
  ) : null;
  return { checkpointTab, clearCheckpoint, dialog, status, sessionFor };
}
