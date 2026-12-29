/** Two real source identities for exercising verification through the desktop command boundary. */
import { createHash } from 'node:crypto';
import { vi } from 'vitest';
import * as desktop from '../../src/shared/api/tauriClient';
import type {
  EvidenceAnchor,
  SourceDependency,
} from '../../src/features/search/story-memory.types';

/** Match the desktop version convention for this ASCII fixture's exact body. */
function version(text: string) {
  return createHash('sha256').update(text, 'utf8').digest('hex');
}

/** Build the same claim from each fixture's own text and the supplied world note. */
export function verifiedContinuity(
  workspace: {
    project_id: string;
    root_path: string;
    stories: { name: string }[];
    world_entries: { id: string; name: string; summary: string }[];
  },
  document: { story_id: string; document_id: string; title: string; content: string },
) {
  const project_id = workspace.project_id;
  const entry = workspace.world_entries[0];
  const quote = 'Lyra leaves the Citadel';
  const start = document.content.indexOf(quote);
  if (start < 0) throw new Error('Missing manuscript quote in continuity fixture');
  const end = start + quote.length;
  const manuscript: EvidenceAnchor = {
    source: {
      project_id,
      kind: 'manuscript',
      story_id: document.story_id,
      document_id: document.document_id,
    },
    version: version(document.content),
    field: 'body',
    start,
    end,
    quote,
    before: document.content.slice(Math.max(0, start - 24), start),
    after: document.content.slice(end, end + 24),
    title: document.title,
    story_name: workspace.stories[0].name,
  };
  const world: EvidenceAnchor = {
    source: { project_id, kind: 'world_entry', story_id: null, document_id: entry.id },
    version: version(entry.summary),
    field: 'body',
    start: 0,
    end: entry.summary.length,
    quote: entry.summary,
    before: '',
    after: '',
    title: entry.name,
    story_name: null,
  };
  const evidence = [manuscript, world];
  const finding = {
    story_id: document.story_id,
    verification: 'verified' as const,
    claim_kind: 'record_conflict' as const,
    interpretation: version('research'),
    range: { start, end },
    evidence,
    dependencies: evidence.map(({ source, version, field }) => ({ source, version, field })),
  };
  // Only replace the desktop boundary. The real adapters, action guard and navigation run.
  let note = entry.summary;
  const invoke = desktop.invokeCommand;
  const bridge = vi.spyOn(desktop, 'invokeCommand').mockImplementation(async (command, args) => {
    if (command !== 'validate_story_evidence') return invoke(command, args);
    const request = args?.request as {
      project_path: string;
      anchors: EvidenceAnchor[];
      dependencies: SourceDependency[];
      loaded_documents: Array<{ story_id: string; document_id: string; content: string }>;
    };
    if (request.project_path !== workspace.root_path) throw new Error('Wrong project');
    const current = ({ source, field, version: expected }: SourceDependency) => {
      if (source.project_id !== project_id || field !== 'body') return false;
      if (source.kind === 'world_entry')
        return source.document_id === entry.id && version(note) === expected;
      const overlay = request.loaded_documents.find(
        (d) => d.story_id === source.story_id && d.document_id === source.document_id,
      );
      return (
        source.kind === 'manuscript' &&
        source.story_id === document.story_id &&
        source.document_id === document.document_id &&
        !!overlay &&
        version(overlay.content) === expected
      );
    };
    return {
      dependencies_current: request.dependencies.every(current),
      results: request.anchors.map((anchor) =>
        current(anchor) ? { status: 'current', anchor } : { status: 'changed', anchor: null },
      ),
    };
  });
  return {
    finding,
    manuscript,
    bridge,
    changeNote() {
      note = 'Lyra now travels widely.';
    },
  };
}
