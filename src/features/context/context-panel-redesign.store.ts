/**
 * Owns client-side state transitions for Context panel redesign. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import type { ContinuityIssue } from '../continuity/continuity-audit.types';
import type { AssistantActiveDocumentInput } from '../ai/assistant-chat.types';
import type {
  ProjectWorkspace,
  WorkspaceEntityLink,
  WorkspaceTimelineEvent,
  WorkspaceWorldCategory,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';
import type { ContextBudgetAwarenessResult } from './context-budget-awareness.types';
import type { PinContextCandidate } from './pin-context-entries.types';
import { buildInlineEntityLinks, resolveEntityMentions } from './inline-entity-links.store';
import type {
  DerivedContextPanelItem,
  DerivedContextPanelModel,
  DerivedContextPanelSection,
} from './context-panel-redesign.types';

/**
 * Describes the Build Context Panel Model Input shape used by the Context panel redesign
 * workflow.
 */
interface BuildContextPanelModelInput {
  workspace: ProjectWorkspace | null;
  activeDocument?: (AssistantActiveDocumentInput & { entity_links?: WorkspaceEntityLink[] }) | null;
  activeDocumentTitle?: string | null;
  activeDocumentContent?: string | null;
  documentDirty?: boolean;
  activeTab?: LiveContextTab | null;
  entry?: WorkspaceWorldEntry | null;
  category?: WorkspaceWorldCategory | null;
  details?: { entry?: WorkspaceWorldEntry | null; notes?: string | null } | null;
  loading?: boolean;
  error?: string | null;
  openDocumentTabs?: LiveContextTab[];
  automaticContextCandidates?: PinContextCandidate[];
  contextBudget?: ContextBudgetAwarenessResult | null;
  continuityIssues?: ContinuityIssue[];
  selectedContinuityIssueId?: string | null;
  viewYear?: number | null;
}

/**
 * Describes the Live Context Tab shape used by the Context panel redesign workflow.
 */
interface LiveContextTab {
  id?: string;
  kind?: string;
  story_id?: string;
  storyId?: string;
  document_id?: string;
  documentId?: string;
  entry_id?: string | null;
  entryId?: string | null;
  title?: string;
  content?: string;
  dirty?: boolean;
}

/**
 * Performs the build Derived Context Panel Model operation used by the Context panel redesign
 * workflow.
 */
export function buildDerivedContextPanelModel(
  input: BuildContextPanelModelInput,
): DerivedContextPanelModel {
  const workspace = input.workspace;
  const worldEntries = workspace?.world_entries ?? [];
  const categories = workspace?.world_categories ?? [];
  const isWorldEntry =
    !!input.entry ||
    input.activeTab?.kind === 'worldEntry' ||
    input.activeTab?.kind === 'world_entry' ||
    input.activeDocument?.story_id === 'world-entry';

  if (isWorldEntry) {
    return buildWorldEntryContextModel(
      { ...input, entry: input.entry ?? fallbackWorldEntry(input, workspace) },
      worldEntries,
      categories,
    );
  }

  if (input.activeDocument) {
    return buildManuscriptContextModel(input, worldEntries, categories);
  }

  return buildProjectContextModel(input, worldEntries, categories);
}

/**
 * Performs the fallback World Entry operation used by the Context panel redesign workflow.
 */
function fallbackWorldEntry(
  input: BuildContextPanelModelInput,
  workspace: ProjectWorkspace | null,
): WorkspaceWorldEntry {
  const entryId =
    input.activeTab?.entryId ||
    input.activeTab?.entry_id ||
    input.activeDocument?.document_id ||
    'world-entry';
  return {
    id: entryId,
    project_id: workspace?.project_id || '',
    category_id: input.category?.id || '',
    name:
      input.activeTab?.title ||
      input.activeDocumentTitle ||
      input.activeDocument?.title ||
      'World entry',
    aliases: [],
    status: 'draft',
    summary: '',
    notes_path: '',
    pinned: false,
  };
}

/**
 * Performs the build Manuscript Context Model operation used by the Context panel redesign
 * workflow.
 */
function buildManuscriptContextModel(
  input: BuildContextPanelModelInput,
  worldEntries: WorkspaceWorldEntry[],
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelModel {
  const document = input.activeDocument!;
  const story = input.workspace?.stories.find((item) => item.id === document.story_id) ?? null;
  const workspaceDocument =
    input.workspace?.documents.find(
      (item) => item.story_id === document.story_id && item.id === document.document_id,
    ) ?? null;
  const content = input.activeDocumentContent ?? document.content ?? '';
  const title =
    input.activeDocumentTitle || document.title || workspaceDocument?.title || 'Document';
  const mentionItems = uniqueMentionItems(
    buildInlineEntityLinks(
      content,
      worldEntries,
      document.document_id,
      document.entity_links ?? workspaceDocument?.entity_links ?? [],
    ),
    worldEntries,
    categories,
  );
  const storyUsage = storyPositionItems(
    input.workspace,
    document.story_id,
    document.document_id,
    title,
  );
  const continuityItems = continuityIssueItems(
    input.continuityIssues ?? [],
    worldEntries,
    input.selectedContinuityIssueId,
  );
  const contextCandidateItems = contextCandidatePanelItems(
    input.automaticContextCandidates ?? [],
    worldEntries,
  );

  return {
    mode: 'manuscript',
    title: 'Context',
    subtitle: `${story?.name || input.workspace?.project_name || 'Story'} manuscript`,
    hero: {
      id: document.document_id,
      title,
      subtitle: [
        story?.name || 'Story',
        workspaceDocument?.status || 'draft',
        input.documentDirty ? 'unsaved changes' : 'saved',
      ].join(' · '),
      icon: 'doc',
    },
    sections: [
      section('linked-mentions', 'Linked Mentions', mentionItems, {
        meta: `${mentionItems.length}`,
        empty: 'No linked world entries found in the active document.',
      }),
      section('continuity-findings', 'Continuity Findings', continuityItems, {
        meta: continuityItems.length ? `${continuityItems.length}` : undefined,
        empty: 'No continuity findings for this document.',
      }),
      section('story-usage', 'Story Position', storyUsage, {
        meta: storyUsage.length ? `${storyUsage.length}` : undefined,
        empty: 'No neighboring story documents found.',
      }),
      section(
        'timeline',
        'Timeline Context',
        timelineItems(input.workspace?.timeline_events ?? [], input.viewYear),
        {
          empty: 'No timeline events near the current view year.',
        },
      ),
      section('ai-context', 'AI Context Packet', contextCandidateItems, {
        meta: contextCandidateItems.length ? `${contextCandidateItems.length}` : undefined,
        empty: 'No automatic context candidates selected.',
        budget: input.contextBudget,
      }),
    ],
  };
}

/**
 * Performs the build World Entry Context Model operation used by the Context panel redesign
 * workflow.
 */
function buildWorldEntryContextModel(
  input: BuildContextPanelModelInput,
  worldEntries: WorkspaceWorldEntry[],
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelModel {
  const entry = input.entry!;
  const category =
    input.category ?? categories.find((item) => item.id === entry.category_id) ?? null;
  const relatedManuscripts = worldEntryUsageItems(input.workspace, entry);
  const relatedEntries = relatedEntryItems(entry, worldEntries, categories);
  const contextCandidateItems = contextCandidatePanelItems(
    input.automaticContextCandidates ?? [],
    worldEntries,
  );

  return {
    mode: 'world_entry',
    title: 'Context',
    subtitle: `${category?.name || 'World'} entry`,
    hero: {
      id: entry.id,
      title: input.details?.entry?.name || entry.name,
      subtitle: [
        category?.name || 'World',
        entry.status || 'draft',
        entry.pinned ? 'pinned' : 'not pinned',
      ].join(' · '),
      detail: input.error || (input.loading ? 'Loading saved entry details...' : entry.summary),
      icon: category?.icon_key || 'doc',
      accent: category?.accent_color,
      entryId: entry.id,
      actionLabel: entry.pinned ? 'Unpin context' : 'Pin context',
    },
    sections: [
      section('related-entries', 'Related Entries', relatedEntries, {
        empty: 'No related entries inferred yet.',
      }),
      section('story-usage', 'Scene And Story Usage', relatedManuscripts, {
        meta: relatedManuscripts.length ? `${relatedManuscripts.length}` : undefined,
        empty: 'No manuscript usage found for this entry.',
      }),
      section(
        'timeline',
        'Timeline Context',
        timelineItems(input.workspace?.timeline_events ?? [], input.viewYear),
        {
          empty: 'No timeline events near the current view year.',
        },
      ),
      section('ai-context', 'AI Context Packet', contextCandidateItems, {
        meta: contextCandidateItems.length ? `${contextCandidateItems.length}` : undefined,
        empty: 'No automatic context candidates selected.',
        budget: input.contextBudget,
      }),
    ],
  };
}

/**
 * Performs the build Project Context Model operation used by the Context panel redesign
 * workflow.
 */
function buildProjectContextModel(
  input: BuildContextPanelModelInput,
  worldEntries: WorkspaceWorldEntry[],
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelModel {
  const pinned = worldEntries
    .filter((entry) => entry.pinned)
    .slice(0, 8)
    .map((entry) => entryPanelItem(entry, categories));
  const contextCandidateItems = contextCandidatePanelItems(
    input.automaticContextCandidates ?? [],
    worldEntries,
  );

  return {
    mode: 'project',
    title: 'Context',
    subtitle: 'Project overview',
    hero: {
      id: input.workspace?.project_id || 'project',
      title: input.workspace?.project_name || 'No project open',
      subtitle: input.workspace ? 'Project context' : 'Open a project to build context.',
      icon: 'folder',
    },
    sections: [
      section('pinned-context', 'Pinned Context', pinned, {
        meta: pinned.length ? `${pinned.length}` : undefined,
        empty: 'No pinned world entries yet.',
      }),
      section('ai-context', 'AI Context Packet', contextCandidateItems, {
        meta: contextCandidateItems.length ? `${contextCandidateItems.length}` : undefined,
        empty: 'No automatic context candidates selected.',
        budget: input.contextBudget,
      }),
      section(
        'timeline',
        'Timeline Context',
        timelineItems(input.workspace?.timeline_events ?? [], input.viewYear),
        {
          empty: 'No timeline events near the current view year.',
        },
      ),
    ],
  };
}

/**
 * Performs the section operation used by the Context panel redesign workflow.
 */
function section(
  id: string,
  title: string,
  items: DerivedContextPanelItem[],
  options: Omit<DerivedContextPanelSection, 'id' | 'title' | 'items'> = {},
): DerivedContextPanelSection {
  return { id, title, items, ...options };
}

/**
 * Performs the unique Mention Items operation used by the Context panel redesign workflow.
 */
function uniqueMentionItems(
  links: Array<{ entry_id: string; text: string; range_start: number }>,
  entries: WorkspaceWorldEntry[],
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelItem[] {
  const seen = new Set<string>();
  const items: DerivedContextPanelItem[] = [];
  links.forEach((link) => {
    if (seen.has(link.entry_id)) return;
    seen.add(link.entry_id);
    const entry = entries.find((item) => item.id === link.entry_id);
    if (!entry) return;
    const category = categories.find((item) => item.id === entry.category_id);
    items.push({
      ...entryPanelItem(entry, categories),
      subtitle: `${category?.name || 'World'} · first mention near ${link.range_start}`,
    });
  });
  return items;
}

/**
 * Performs the entry Panel Item operation used by the Context panel redesign workflow.
 */
function entryPanelItem(
  entry: WorkspaceWorldEntry,
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelItem {
  const category = categories.find((item) => item.id === entry.category_id);
  return {
    id: entry.id,
    title: entry.name,
    subtitle: `${category?.name || 'World'} · ${entry.status || 'draft'}`,
    detail: entry.summary,
    icon: category?.icon_key || 'doc',
    accent: category?.accent_color,
    entryId: entry.id,
  };
}

/**
 * Performs the related Entry Items operation used by the Context panel redesign workflow.
 */
function relatedEntryItems(
  entry: WorkspaceWorldEntry,
  entries: WorkspaceWorldEntry[],
  categories: WorkspaceWorldCategory[],
): DerivedContextPanelItem[] {
  const text = [entry.name, ...(entry.aliases ?? []), entry.summary].join(' ');
  const mentions = new Set(resolveEntityMentions(text, entries).map((mention) => mention.entryId));
  return entries
    .filter((candidate) => candidate.id !== entry.id && mentions.has(candidate.id))
    .slice(0, 6)
    .map((candidate) => entryPanelItem(candidate, categories));
}

/**
 * Performs the world Entry Usage Items operation used by the Context panel redesign workflow.
 */
function worldEntryUsageItems(
  workspace: ProjectWorkspace | null | undefined,
  entry: WorkspaceWorldEntry,
): DerivedContextPanelItem[] {
  const documents = workspace?.documents ?? [];
  return documents
    .filter((document) =>
      (document.entity_links || []).some(
        (link) => link.status === 'verified' && link.entry_id === entry.id,
      ),
    )
    .slice(0, 8)
    .map((document) => ({
      id: `${document.story_id}:${document.id}`,
      title: document.title,
      subtitle: `${document.kind || 'document'} · ${document.status || 'draft'}`,
      detail: `${document.word_count || 0} words`,
      icon: 'doc',
      documentKey: `${document.story_id}:${document.id}`,
    }));
}

/**
 * Performs the story Position Items operation used by the Context panel redesign workflow.
 */
function storyPositionItems(
  workspace: ProjectWorkspace | null | undefined,
  storyId: string,
  documentId: string,
  liveTitle: string,
): DerivedContextPanelItem[] {
  const documents = (workspace?.documents ?? [])
    .filter((document) => document.story_id === storyId)
    .slice()
    .sort((left, right) => left.display_order - right.display_order);
  const activeIndex = documents.findIndex((document) => document.id === documentId);
  const visible =
    activeIndex >= 0
      ? documents.slice(Math.max(0, activeIndex - 1), activeIndex + 2)
      : documents.slice(0, 3);
  return visible.map((document) => ({
    id: `${document.story_id}:${document.id}`,
    title: document.id === documentId ? liveTitle : document.title,
    subtitle: `${document.status || 'draft'} · ${document.word_count || 0} words`,
    icon: 'doc',
    selected: document.id === documentId,
    documentKey: `${document.story_id}:${document.id}`,
  }));
}

/**
 * Performs the continuity Issue Items operation used by the Context panel redesign workflow.
 */
function continuityIssueItems(
  issues: ContinuityIssue[],
  entries: WorkspaceWorldEntry[],
  selectedIssueId: string | null | undefined,
): DerivedContextPanelItem[] {
  return issues
    .filter((issue) => String(issue.status || 'open').toLocaleLowerCase() === 'open')
    .map((issue) => {
      const related = (issue.related_entry_ids || [])
        .map((entryId) => entries.find((entry) => entry.id === entryId)?.name)
        .filter(Boolean)
        .join(', ');
      return {
        id: issue.id,
        title: issue.message,
        subtitle: related ? `Related: ${related}` : issue.severity,
        detail: issue.suggested_action || undefined,
        icon: 'shield',
        issueId: issue.id,
        severity: issue.severity,
        selected: issue.id === selectedIssueId,
      };
    });
}

/**
 * Performs the context Candidate Panel Items operation used by the Context panel redesign
 * workflow.
 */
function contextCandidatePanelItems(
  candidates: PinContextCandidate[],
  entries: WorkspaceWorldEntry[],
): DerivedContextPanelItem[] {
  return candidates.slice(0, 8).map((candidate) => {
    const entry = entries.find((item) => item.id === candidate.id);
    return {
      id: candidate.id,
      title: candidate.title,
      subtitle: `${candidate.source} · ${candidate.inclusion}`,
      detail: candidate.reason || entry?.summary || undefined,
      icon: entry ? 'pin-outline' : 'sparkles',
      entryId: candidate.id,
      selected: candidate.inclusion === 'guaranteed',
      actionLabel: candidate.source === 'automatic' ? 'Hide suggestion' : 'Unpin context',
    };
  });
}

/**
 * Performs the timeline Items operation used by the Context panel redesign workflow.
 */
function timelineItems(
  events: WorkspaceTimelineEvent[],
  viewYear: number | null | undefined,
): DerivedContextPanelItem[] {
  const finiteViewYear = Number.isFinite(viewYear) ? Number(viewYear) : null;
  return events
    .filter((event) => event.year != null)
    .slice()
    .sort((left, right) => {
      if (finiteViewYear == null) return (left.year ?? 0) - (right.year ?? 0);
      return (
        Math.abs((left.year ?? 0) - finiteViewYear) - Math.abs((right.year ?? 0) - finiteViewYear)
      );
    })
    .slice(0, 4)
    .map((event) => ({
      id: event.id,
      title: event.title,
      subtitle: event.year == null ? 'Undated' : `Year ${event.year}`,
      detail: event.description,
      icon: 'history',
    }));
}
