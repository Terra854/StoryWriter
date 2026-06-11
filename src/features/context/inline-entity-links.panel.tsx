/**
 * Renders the side-panel surface for Inline entity links. The panel presents derived project
 * state while persistence continues through feature APIs.
 */
import type { InlineEntityLink } from './inline-entity-links.types';

/**
 * Describes the Inline Entity Links Panel Props shape used by the Inline entity links
 * workflow.
 */
interface InlineEntityLinksPanelProps {
  links: InlineEntityLink[];
}

/**
 * Renders or coordinates Inline Entity Links Panel for the Inline entity links UI flow.
 */
export function InlineEntityLinksPanel({ links }: InlineEntityLinksPanelProps) {
  return (
    <aside data-testid="inline-entity-links-panel">
      {links.length} linked mention{links.length === 1 ? '' : 's'}
    </aside>
  );
}
