/** Convert private reading observations into explicit tasks. Never carry approval or correction data. */
import type { ContinuityIssue, ContinuityIssueState } from '../continuity/continuity-audit.types';
import {
  continuityReviewNote,
  hasContinuityProof,
  manuscriptLocations,
} from '../continuity/continuity-proof';
import type { Finding } from '../editorial/craft-index';
import { validateStoryEvidence } from '../search/project-search.api';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor, SourceDependency } from '../search/story-memory.types';
import type { ProjectWorkspace, ProjectDocumentContent } from '../workspace/projectWorkspace.types';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ReviewItem, ReviewTarget } from './library';
import type { QueueCandidate, ReviewImports } from './queue-types';

/** The earliest example identifies a craft signal. Later occurrences are supporting snapshots. */
export function craftCandidate(finding: Finding, coverage: string): QueueCandidate {
  const [first, ...others] = finding.passages;
  const { anchor } = first;
  return {
    origin: 'craft',
    originKey: [finding.kind, anchor.version, anchor.start, anchor.end].join(':'),
    title: finding.title,
    body: finding.detail,
    priority: 'normal',
    category: 'Craft',
    provenance: 'Local craft review · ' + coverage,
    anchor,
    evidence: others.map((p) => p.anchor),
    dependencies: [],
  };
}

/** Select the affected manuscript range, even when an independent account appears first. */
export function continuityCandidate(issue: ContinuityIssue): QueueCandidate | null {
  if (
    !issue.id ||
    !hasContinuityProof(issue) ||
    // A verified label alone cannot substitute for the original versioned evidence.
    issue.evidence?.some(
      (a) =>
        !issue.dependencies?.some(
          (d) =>
            d.field === a.field &&
            d.version === a.version &&
            d.source.project_id === a.source.project_id &&
            d.source.kind === a.source.kind &&
            d.source.story_id === a.source.story_id &&
            d.source.document_id === a.source.document_id,
        ),
    ) ||
    !['open', 'planned_revision'].includes(issue.status)
  )
    return null;
  const anchor = manuscriptLocations(issue).find(
    (a) => a.start === issue.range?.start && a.end === issue.range.end,
  );
  if (!anchor) return null;
  return {
    origin: 'continuity',
    originKey: issue.id,
    title: 'Check continuity in ' + anchor.title,
    body: continuityReviewNote(issue),
    category: 'Continuity',
    // The model may rank a compatible pair High. Only the author can promote a task.
    priority: 'normal',
    provenance: 'Continuity review · Quotations matched · Model interpretation',
    anchor,
    evidence: issue.evidence!.filter((a) => a !== anchor),
    dependencies: issue.dependencies ?? [],
  };
}

/** Resolve both qualified and older unqualified decisions in one pass over the catalog.
 * A missing key or more than one possible owner keeps the plan out of the import controls. */
export function resolvePlans(plans: ContinuityIssueState[], workspace: ProjectWorkspace) {
  type Story = ProjectWorkspace['stories'][number];
  type Chapter = ProjectWorkspace['documents'][number];
  const stories = new Map<string, Story | null>();
  const chapters = new Map<string, Chapter | null>();
  for (const story of workspace.stories)
    stories.set(story.id, stories.has(story.id) ? null : story);
  for (const chapter of workspace.documents) {
    for (const id of [chapter.story_id, null]) {
      const key = JSON.stringify([id, chapter.id]);
      chapters.set(key, chapters.has(key) ? null : chapter);
    }
  }
  const seen = new Set<string>(),
    duplicate = new Set<string>();
  for (const plan of plans) {
    if (!plan.plan_key) continue;
    if (seen.has(plan.plan_key)) duplicate.add(plan.plan_key);
    seen.add(plan.plan_key);
  }
  const resolved: Array<{ plan: ContinuityIssueState; story: Story; chapter: Chapter }> = [];
  let unidentified = 0;
  for (const plan of plans) {
    if (plan.status !== 'planned_revision') continue;
    const source = plan.source;
    const chapter = chapters.get(JSON.stringify([source?.story_id ?? null, plan.document_id]));
    const story = chapter && stories.get(chapter.story_id);
    if (
      !chapter ||
      !story ||
      story.project_id !== workspace.project_id ||
      (!source && plan.decision_key) ||
      (source &&
        (source.project_id !== workspace.project_id ||
          source.kind !== 'manuscript' ||
          source.document_id !== plan.document_id ||
          !source.story_id)) ||
      !plan.plan_key ||
      duplicate.has(plan.plan_key) ||
      !plan.issue_id
    ) {
      unidentified++;
      continue;
    }
    resolved.push({ plan, story, chapter });
  }
  return { resolved, unidentified };
}

/** Closed tasks are still linked. Reopening a finding cannot silently multiply work. */
export function existingTask(
  items: ReviewItem[],
  story: string,
  id: string,
  origin: string,
  key: string,
) {
  return items.find(
    (i) =>
      i.story_id === story && i.document_id === id && i.origin === origin && i.origin_key === key,
  );
}

/** Only send drafts belonging to observed sources, including deliberately empty documents. */
export async function currentQueueEvidence(
  workspace: ProjectWorkspace,
  documents: SearchLoadedDocument[],
  anchors: EvidenceAnchor[],
  dependencies: SourceDependency[],
) {
  const sources = [...anchors, ...dependencies].map((e) => e.source);
  if (!anchors.length || sources.some((s) => s.project_id !== workspace.project_id)) return false;
  const relevant = documents.filter((d) =>
    sources.some(
      (s) =>
        s.document_id === d.documentId &&
        (s.kind === 'manuscript'
          ? s.story_id === d.storyId && (!d.targetType || d.targetType === 'manuscript')
          : (s.kind === 'world_entry' || s.kind === 'world_fact') && d.storyId === 'world-entry'),
    ),
  );
  const keys = new Set(relevant.map((d) => JSON.stringify([d.storyId, d.documentId])));
  if (keys.size !== relevant.length) return false;
  const check = await validateStoryEvidence(workspace.root_path, anchors, dependencies, relevant);
  return (
    check.dependencies_current &&
    check.results.length === anchors.length &&
    check.results.every((row, i) => {
      const a = anchors[i],
        b = row.anchor;
      return (
        row.status === 'current' &&
        !!b &&
        a.version === b.version &&
        a.field === b.field &&
        a.start === b.start &&
        a.end === b.end &&
        a.quote === b.quote &&
        a.source.kind === b.source.kind &&
        a.source.project_id === b.source.project_id &&
        a.source.story_id === b.source.story_id &&
        a.source.document_id === b.source.document_id
      );
    })
  );
}

/** Native persistence creates a new anchor from these coordinates and the checked disk baseline.
 * Open text is transient. Never send a disk fallback for a different or unidentified draft. */
export async function queueTarget(
  review: ReviewImports,
  candidate: QueueCandidate,
): Promise<ReviewTarget | null> {
  const { workspace, loadedDocuments, tabs } = review;
  const { anchor, evidence, dependencies } = candidate;
  const { start, end, quote, source } = anchor;
  const { story_id, document_id } = source;
  if (
    !story_id ||
    source.project_id !== workspace.project_id ||
    source.kind !== 'manuscript' ||
    anchor.field !== 'body' ||
    workspace.documents.filter((d) => d.story_id === story_id && d.id === document_id).length !== 1
  )
    return null;
  const drafts = tabs.filter(
    (t) => t.kind === 'manuscript' && t.storyId === story_id && t.documentId === document_id,
  );
  const overlays = loadedDocuments.filter(
    (d) => d.storyId === story_id && d.documentId === document_id,
  );
  if (drafts.length > 1 || drafts.length !== overlays.length) return null;
  const tab = drafts[0];
  let disk_version = tab?.diskVersion;
  let raw = tab?.content;
  if (tab) {
    if (tab.saving || tab.pendingClose || overlays[0].content !== raw) return null;
  } else {
    if (!workspace.resolved_root) return null;
    const doc = await invokeCommand<ProjectDocumentContent>('read_craft_chapter', {
      path: workspace.root_path,
      project: workspace.project_id,
      resolvedRoot: workspace.resolved_root,
      story: story_id,
      id: document_id,
    });
    if (doc.story_id !== story_id || doc.document_id !== document_id) return null;
    disk_version = doc.disk_version ?? null;
    raw = doc.content;
  }
  if (
    !disk_version ||
    !quote ||
    start < 0 ||
    end - start !== quote.length ||
    raw.slice(start, end) !== quote ||
    !raw.slice(0, start).endsWith(anchor.before) ||
    !raw.slice(end).startsWith(anchor.after)
  )
    return null;
  if (
    !(await currentQueueEvidence(workspace, loadedDocuments, [anchor, ...evidence], dependencies))
  )
    return null;
  return {
    story_id,
    document_id,
    disk_version,
    start,
    end,
    quote,
    ...(tab ? { content: raw } : {}),
  };
}
