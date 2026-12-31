/** Bind a selective chapter restore to the verified comparison and exact clean editor lifetime. */
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import {
  revisionPreviewInlineSuggestion,
  revisionSplice,
  type ReviewedSplice,
} from '../revisions/revision-history.store';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import {
  inspectMilestone,
  type Inspection,
  type MilestoneOwner,
  type MilestoneSummary,
} from './milestone-api';

/** Keep the original comparison guard through the shell's asynchronous inline review. */
export type MilestoneSuggestion = ReviewedSplice & {
  milestone: {
    owner: MilestoneOwner;
    from: string;
    token: string;
    documentId: string;
    generation: number;
    diskVersion: string;
    lifetime?: number;
    reloadEpoch?: number;
  };
};

/** Refuse background or dirty drafts, title-only changes, replaced files and absent chapters. */
export function canStageMilestone(
  storyId: string,
  tab: OpenDocumentTab | null,
  inspection: Inspection,
): tab is OpenDocumentTab & { documentId: string; diskVersion: string } {
  const { before, after } = inspection;
  return Boolean(
    tab &&
    before &&
    after &&
    inspection.token &&
    !tab.dirty &&
    !tab.saving &&
    !tab.pendingClose &&
    tab.kind === 'manuscript' &&
    tab.storyId === storyId &&
    tab.documentId &&
    before.id === tab.documentId &&
    after.id === tab.documentId &&
    tab.diskVersion &&
    tab.diskVersion === after.disk_version &&
    tab.content === after.content &&
    tab.title === after.title &&
    before.content !== after.content,
  );
}

/** Select only prose. The existing revision splice handles blank, mixed-ending and emoji edits. */
export function milestoneSuggestion(
  owner: MilestoneOwner,
  from: MilestoneSummary,
  inspection: Inspection,
  tab: OpenDocumentTab,
): MilestoneSuggestion | null {
  if (!canStageMilestone(owner.story_id, tab, inspection) || !inspection.before) return null;
  const title = 'Restore from ' + from.name;
  const exact = revisionPreviewInlineSuggestion(tab.content, inspection.before.content, {
    id: 'milestone_' + from.id + '_' + tab.documentId,
    summary: title,
  });
  if (!exact) return null;
  return {
    ...exact,
    title,
    milestone: {
      owner,
      from: from.id,
      token: inspection.token,
      documentId: tab.documentId,
      generation: tab.generation,
      diskVersion: tab.diskVersion,
      lifetime: tab.undoLifetime,
      reloadEpoch: tab.reloadEpoch,
    },
  };
}

/** Verify before staging and again at acceptance. Never trust a cached text preview after a save. */
export async function verifyMilestoneRestore(
  suggestion: MilestoneSuggestion,
  workspace: ProjectWorkspace | null,
  tab: OpenDocumentTab | null,
): Promise<boolean> {
  const proof = suggestion.milestone;
  const splice = suggestion[revisionSplice];
  if (
    !proof ||
    !splice ||
    !workspace ||
    !tab ||
    proof.owner.project_id !== workspace.project_id ||
    proof.owner.project_path !== workspace.root_path ||
    proof.owner.resolved_root !== workspace.resolved_root ||
    tab.documentId !== proof.documentId ||
    tab.storyId !== proof.owner.story_id ||
    tab.generation !== proof.generation ||
    tab.undoLifetime !== proof.lifetime ||
    tab.reloadEpoch !== proof.reloadEpoch ||
    tab.diskVersion !== proof.diskVersion ||
    tab.content !== splice.before ||
    tab.dirty ||
    tab.saving ||
    tab.pendingClose
  )
    return false;
  try {
    const fresh = await inspectMilestone(
      proof.owner,
      proof.from,
      null,
      proof.token,
      proof.documentId,
    );
    return (
      fresh.token === proof.token &&
      canStageMilestone(proof.owner.story_id, tab, fresh) &&
      fresh.before?.content === splice.after
    );
  } catch {
    return false;
  }
}
