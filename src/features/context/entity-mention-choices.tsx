/** Let an author resolve a shared name without opening or overwriting a manuscript draft. */
import { useState } from 'react';
import './entity-mention-choices.css';
import type {
  ProjectDocumentContent,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';
import { bindEntityLink } from './inline-entity-links.api';
import { resolveEntityMentions, type EntityMention } from './inline-entity-links.store';
import type { BoundEntityLinks, LinkReviewOwner } from './inline-entity-links.types';

/** The shell owns open documents. Only a refreshed link list and disk version flow back. */
interface EntityMentionChoicesProps {
  projectPath: string;
  owner: LinkReviewOwner;
  document: ProjectDocumentContent;
  text: string;
  dirty?: boolean;
  entries: WorkspaceWorldEntry[];
  onSaved: (result: BoundEntityLinks) => void;
}

/** Isolate in-flight status by owner. A later tab must not inherit a previous choice or alert. */
export function EntityMentionChoices(props: EntityMentionChoicesProps) {
  const { projectPath, document } = props;
  if (!document || document.story_id === 'world-entry') return null;
  return (
    <Choices
      key={JSON.stringify([
        projectPath,
        props.owner.project_id,
        props.owner.resolved_root,
        document.story_id,
        document.document_id,
      ])}
      {...props}
    />
  );
}

/** Show the actual surrounding prose so repeated names can be disambiguated by occurrence. */
function Choices({
  projectPath,
  owner,
  document,
  text,
  entries,
  dirty,
  onSaved,
}: EntityMentionChoicesProps) {
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const [limit, setLimit] = useState(3);
  const links = document.entity_links ?? [];
  const mentions = resolveEntityMentions(text, entries, links);
  const ambiguous = mentions.filter((m) => !m.entryId && m.candidates.length);
  const missing = links.filter(
    (link) =>
      !text.includes(link.text) ||
      (!entries.some((entry) => entry.id === link.entry_id) &&
        !mentions.some((m) => m.text === link.text && m.candidates.length)),
  );
  if (!ambiguous.length && !missing.length) return null;
  const unsaved =
    dirty ||
    !document.disk_version ||
    text !== document.content ||
    !owner.resolved_root ||
    !owner.project_id;
  const byId = new Map(entries.map((entry) => [entry.id, entry]));

  /** The desktop rechecks both quote and version inside the editor save lock. */
  async function choose(mention: EntityMention, entryId: string) {
    if (pending || unsaved || !document.disk_version) return;
    setPending(true);
    setError('');
    try {
      const response = await bindEntityLink(projectPath, {
        owner,
        storyId: document.story_id,
        documentId: document.document_id,
        entryId,
        rangeStart: mention.start,
        rangeEnd: mention.end,
        text: mention.text,
        expectedDiskVersion: document.disk_version,
        replaceLinkId: mention.replaceLinkId,
      });
      onSaved(response);
    } catch {
      setError(
        'Could not save this link. Keep your draft and reload the saved document to check for changes.',
      );
    } finally {
      setPending(false);
    }
  }

  return (
    <section aria-label="Unresolved mentions" className="entity-mention-choices">
      <strong>Unresolved mentions</strong>
      {unsaved && <p>Save the document before linking a mention.</p>}
      {error && <p role="alert">{error}</p>}
      {pending && <span role="status">Saving link…</span>}
      {missing.map((link) => (
        <p key={link.id}>
          {link.text} ·{' '}
          {entries.some((entry) => entry.id === link.entry_id) ? 'Text changed' : 'Entry missing'}
        </p>
      ))}
      {ambiguous.slice(0, limit).map((m) => (
        <div key={`${m.start}:${m.end}`}>
          <p>
            {m.unresolved && <span>Check previous link · </span>}
            {/* Two UTF-16 units per scalar are enough to retain the 22 nearest characters. */}
            {Array.from(text.slice(Math.max(0, m.start - 44), m.start))
              .slice(-22)
              .join('')}
            <strong>{m.text}</strong>
            {Array.from(text.slice(m.end, m.end + 44))
              .slice(0, 22)
              .join('')}
          </p>
          <div role="group" aria-label={`Link ${m.text} at position ${m.start + 1}`}>
            {m.candidates.map((id) => {
              const entry = byId.get(id)!;
              const sameName = m.candidates.some(
                (other) => other !== id && byId.get(other)?.name === entry.name,
              );
              return (
                <button
                  key={id}
                  type="button"
                  disabled={pending || unsaved}
                  onClick={() => void choose(m, id)}
                >
                  {entry.name}
                  {sameName ? ` · ${entry.category_id} · ${id}` : ''}
                </button>
              );
            })}
          </div>
        </div>
      ))}
      {ambiguous.length > limit && (
        <button type="button" onClick={() => setLimit(limit + 3)}>
          Show more mentions
        </button>
      )}
    </section>
  );
}
