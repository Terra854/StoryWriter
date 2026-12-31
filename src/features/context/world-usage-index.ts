/** Find saved manuscript references with the same explicit-choice and longest-label rules as the editor. */
import type { EvidenceAnchor } from '../search/story-memory.types';
import type {
  ProjectDocumentContent,
  ProjectWorkspace,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';
import { resolveEntityMentions, linksForSource } from './inline-entity-links.store';

/** A chapter's saved version also covers link metadata, which can change without changing prose. */
export interface UsageHit {
  explicit: boolean;
  diskVersion: string;
  anchor: EvidenceAnchor;
}

/** Keep the number of rendered quotes bounded even for chapters with thousands of hits. */
export interface UsageReport {
  hits: UsageHit[];
  explicit: number;
  inferred: number;
  ambiguous: number;
  unresolved: number;
}

/** The worker sees only the display labels and identities used by the existing resolver. */
export function usageCatalog(workspace: ProjectWorkspace, entryId: string) {
  const ids = new Set<string>();
  let labels = 0,
    units = 0;
  const entries = (workspace.world_entries ?? []).map((entry) => {
    if (!entry.id || ids.has(entry.id) || entry.project_id !== workspace.project_id)
      throw new Error('Reload the project to verify world entry identities.');
    ids.add(entry.id);
    const aliases = entry.aliases ?? [];
    labels += aliases.length + 1;
    units += entry.name.length + aliases.reduce((n, label) => n + label.length, 0);
    if (labels > 25000 || units > 2000000)
      throw new Error(
        'Usage requires at most 25,000 names and aliases and two million label characters.',
      );
    return {
      id: entry.id,
      name: entry.name,
      aliases,
      project_id: workspace.project_id,
      category_id: '',
      summary: '',
      notes_path: '',
      status: '',
      pinned: false,
    };
  });
  if (!ids.has(entryId)) throw new Error('Reload the project to verify this entry.');
  // Creation and metadata receipts can arrive in a different order than the disk inventory.
  // A reorder alone cannot change the set of matching names or the owner of a link.
  return entries.sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
}

/** The identity and version are checked again by the shell before activating any saved result. */
export async function usageInChapter(
  catalog: WorkspaceWorldEntry[],
  entryId: string,
  doc: ProjectDocumentContent,
  storyName: string | null,
): Promise<UsageReport> {
  const text = doc.content;
  const links = doc.entity_links ?? [];
  if (!doc.disk_version || text.length > 1_100_000 || links.length > 2000)
    throw new Error('Chapter exceeds usage limits or has no saved version.');
  const projectId = catalog.find((entry) => entry.id === entryId)?.project_id;
  if (!projectId) throw new Error('Missing entry owner.');
  const report: UsageReport = {
    hits: [],
    explicit: 0,
    inferred: 0,
    ambiguous: 0,
    unresolved: links.filter((link) => link.entry_id === entryId && link.status !== 'verified')
      .length,
  };
  const mentions = resolveEntityMentions(text, catalog, linksForSource(links, text));
  const bytes = new globalThis.TextEncoder().encode(text);
  const digest = await globalThis.crypto.subtle.digest('SHA-256', bytes);
  const version = Array.from(new Uint8Array(digest), (n) => n.toString(16).padStart(2, '0')).join(
    '',
  );
  for (const mention of mentions) {
    if (mention.entryId !== entryId) {
      if (!mention.entryId && mention.candidates.includes(entryId) && !mention.unresolved)
        report.ambiguous++;
      continue;
    }
    if (mention.explicit) report.explicit++;
    else report.inferred++;
    if (report.hits.length >= 8 || mention.text.length > 512) continue;
    const { start, end } = mention;
    report.hits.push({
      explicit: mention.explicit,
      diskVersion: doc.disk_version,
      anchor: {
        source: {
          kind: 'manuscript',
          project_id: projectId,
          story_id: doc.story_id,
          document_id: doc.document_id,
        },
        field: 'body',
        version,
        start,
        end,
        quote: mention.text,
        title: doc.title,
        story_name: storyName,
        before: Array.from(text.slice(Math.max(0, start - 48), start))
          .slice(-24)
          .join(''),
        after: Array.from(text.slice(end, end + 48))
          .slice(0, 24)
          .join(''),
      },
    });
  }
  return report;
}
