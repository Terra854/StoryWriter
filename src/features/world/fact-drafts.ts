/** Local, unsubmitted world review inputs. A stored draft never grants permission to write. */
import type { EvidenceAnchor } from '../search/story-memory.types';
import type { FactStoryContext } from './edit-world-entries.types';

/** Preserve typed boundaries independently, including intentionally empty fields. */
export interface DateInputs {
  from: string;
  fromOrder: string;
  to: string;
  toOrder: string;
}

/** An attached quotation stays with the draft even after following a different result. */
export interface ProposalInputs extends DateInputs {
  predicate: string;
  value: string;
  source: string;
  attached: EvidenceAnchor | null;
}

/** Restore changes only against the identity and version the author began reviewing. */
export interface FactEdit {
  id: string;
  version: string;
  kind: 'context' | 'timing';
  dates?: DateInputs;
  connections?: FactStoryContext;
}

/** Do not coerce an empty or intermediate date into a valid year while typing. */
export function dateInputs(data: InstanceType<typeof window.FormData>): DateInputs {
  return {
    from: String(data.get('from') ?? ''),
    fromOrder: String(data.get('fromOrder') ?? ''),
    to: String(data.get('to') ?? ''),
    toOrder: String(data.get('toOrder') ?? ''),
  };
}

/** A changed project record must not implicitly transplant an old edit onto the new fact. */
export function describeFactEdit(edit: FactEdit): string {
  if (edit.dates) {
    const { from, fromOrder, to, toOrder } = edit.dates;
    return (
      'From ' +
      (from || 'undated') +
      ' · order ' +
      (fromOrder || 'unknown') +
      ' through ' +
      (to || 'undated') +
      ' · order ' +
      (toOrder || 'unknown')
    );
  }
  const links = edit.connections;
  if (!links) return 'No fields changed.';
  return (
    [
      ...links.known_by.map(
        (row) =>
          row.entry_id +
          ' learned in ' +
          row.learned_year +
          ' · order ' +
          (row.learned_order ?? 'unknown'),
      ),
      ...links.relationships.map((row) => row.entry_id + ' · ' + row.label),
      ...links.caused_by.map((row) => 'Cause · ' + row.entry_id + ' / ' + row.fact_id),
    ].join(' • ') || 'Clear all connections'
  );
}

/** A reopened project has a fresh session. Include both the display path and resolved owner
 * so a draft cannot be reassigned by switching between copies or redirected folders. */
export function factDraftIdentity(
  path: string,
  owner: { project_id: string; resolved_root?: string } | null | undefined,
  entryId: string,
) {
  return JSON.stringify([path, owner?.project_id, owner?.resolved_root, entryId]);
}

/** Deleting the owner would leave no panel from which to recover or discard the private form. */
export function requireFinishedFactDrafts(
  session: import('../workspace/private-drafts').DraftSession,
  identity: string,
) {
  if (session.read('proposal:' + identity) || session.read('fact-edit:' + identity))
    throw new Error(
      'Finish or discard the unfinished World facts draft before deleting this entry.',
    );
}
