/**
 * Renders the side-panel surface for Entity peek cards. The panel presents derived project
 * state while persistence continues through feature APIs.
 */
import { EntityPeekCard } from './entity-peek-cards';
import type { EntityPeekCardData, EntityPeekCardPosition } from './entity-peek-cards.types';

/**
 * Describes the Entity Peek Cards Panel Props shape used by the Entity peek cards workflow.
 */
interface EntityPeekCardsPanelProps {
  card: EntityPeekCardData | null;
  position?: EntityPeekCardPosition;
  loading?: boolean;
  error?: string | null;
  onOpenEntry?: (entryId: string) => void;
  onClose?: () => void;
}

/**
 * Renders or coordinates Entity Peek Cards Panel for the Entity peek cards UI flow.
 */
export function EntityPeekCardsPanel({
  card,
  position = { x: 24, y: 24 },
  loading = false,
  error = null,
  onOpenEntry,
  onClose,
}: EntityPeekCardsPanelProps) {
  return (
    <EntityPeekCard
      card={card}
      position={position}
      loading={loading}
      error={error}
      onOpenEntry={onOpenEntry}
      onClose={onClose}
    />
  );
}
