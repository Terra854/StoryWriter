/** Keep private writing directions in memory only, scoped to the open project and chapter. */
import { useState } from 'react';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';

/** This intentionally excludes selected prose, guide selection, approval and context scope. */
export interface WritingDraft {
  brief: string;
  intent: string;
  limit: string;
  preset: 'rewrite' | 'dialogue' | 'atmosphere' | 'expand' | 'condense';
}

/** A check mark is an author's planning decision, independent of any model response or edit. */
export interface WritingStep {
  id: string;
  draft: WritingDraft;
  done: boolean;
}

/** Saved only while the project is open. Unadded directions also survive closing the step dialog. */
export interface ChapterDirections {
  pending: string;
  steps: WritingStep[];
  continuation?: WritingDraft;
  revision?: WritingDraft;
}

const empty: ChapterDirections = { pending: '', steps: [] };
/** Default author inputs for a new, unapproved continuation or revision. */
export const freshWritingDraft: WritingDraft = {
  brief: '',
  intent: '',
  limit: '120',
  preset: 'rewrite',
};

/** Each callback is pinned to its original chapter. Completing a request must not clear a newer draft. */
export function useWritingDrafts(
  workspace: ProjectWorkspace | null | undefined,
  session: string,
  storyId: string | undefined,
  documentId: string | undefined,
) {
  const project = JSON.stringify([
    session,
    workspace?.project_id,
    workspace?.root_path,
    workspace?.resolved_root,
  ]);
  const chapter = storyId && documentId ? JSON.stringify([storyId, documentId]) : '';
  const [state, setState] = useState(() => ({
    project,
    chapters: new Map<string, ChapterDirections>(),
    open: '',
  }));
  // Never expose a same-named chapter's drafts after changing projects, even on the first render.
  if (state.project !== project) setState({ project, chapters: new Map(), open: '' });
  else if (state.open && state.open !== chapter) setState({ ...state, open: '' });
  const value = (state.project === project && state.chapters.get(chapter)) || empty;

  /** Retain only local author inputs. Do not hand an entire sequence to the approval path. */
  function update(change: (current: ChapterDirections) => ChapterDirections) {
    if (!chapter) return;
    setState((old) => {
      if (old.project !== project) return old;
      const chapters = new Map(old.chapters);
      chapters.set(chapter, change(chapters.get(chapter) ?? empty));
      return { ...old, chapters };
    });
  }

  /** A reopened step always uses the current editable copy, never a previous model disclosure. */
  function draft(continuing: boolean, stepId?: string) {
    return stepId
      ? value.steps.find((step) => step.id === stepId && !step.done)?.draft
      : value[continuing ? 'continuation' : 'revision'];
  }
  /** Unsent and cancelled edits stay attached to their original step even after tab switches. */
  function edit(continuing: boolean, stepId: string | undefined, draft: WritingDraft) {
    update((current) =>
      stepId
        ? {
            ...current,
            steps: current.steps.map((step) => (step.id === stepId ? { ...step, draft } : step)),
          }
        : { ...current, [continuing ? 'continuation' : 'revision']: draft },
    );
  }
  /** Reset successful standalone briefs only. Step drafts are retained until the author removes them. */
  function finish(continuing: boolean, submitted: WritingDraft | undefined) {
    const slot = continuing ? 'continuation' : 'revision';
    update((current) =>
      current[slot] === submitted ? { ...current, [slot]: undefined } : current,
    );
  }
  return {
    value,
    draft,
    edit,
    finish,
    update,
    open: !!chapter && state.open === chapter && state.project === project,
    show: (open: boolean) =>
      setState((old) => (old.project === project ? { ...old, open: open ? chapter : '' } : old)),
  };
}
