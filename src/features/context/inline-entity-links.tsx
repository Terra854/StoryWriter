/**
 * Renders the Inline entity links interface for the context feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { InlineEntityLink } from './inline-entity-links.types';

/**
 * Describes the Inline Entity Links View Props shape used by the Inline entity links workflow.
 */
interface InlineEntityLinksViewProps {
  links: InlineEntityLink[];
}

/**
 * Renders or coordinates Inline Entity Links View for the Inline entity links UI flow.
 */
export function InlineEntityLinksView({ links }: InlineEntityLinksViewProps) {
  if (links.length === 0) {
    return <div data-testid="inline-entity-links">No linked entries.</div>;
  }

  return (
    <ul data-testid="inline-entity-links">
      {links.map((link) => (
        <li key={link.id}>
          {link.text} {'->'} {link.entry_id}
        </li>
      ))}
    </ul>
  );
}
