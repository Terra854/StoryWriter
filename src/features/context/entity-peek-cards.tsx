/**
 * Renders the Entity peek cards interface for the context feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { EntityPeekCardData, EntityPeekCardPosition } from './entity-peek-cards.types';
import { clampEntityPeekPosition, entityPeekFactRows } from './entity-peek-cards.store';

/**
 * Describes the Entity Peek Card Props shape used by the Entity peek cards workflow.
 */
interface EntityPeekCardProps {
  card: EntityPeekCardData | null;
  position: EntityPeekCardPosition;
  loading?: boolean;
  error?: string | null;
  onOpenEntry?: (entryId: string) => void;
  onClose?: () => void;
}

/**
 * Renders or coordinates Entity Peek Card for the Entity peek cards UI flow.
 */
export function EntityPeekCard({
  card,
  position,
  loading = false,
  error = null,
  onOpenEntry,
  onClose,
}: EntityPeekCardProps) {
  const safePosition = clampEntityPeekPosition(position);
  const rows = entityPeekFactRows(card);
  const title = card?.name || 'Entity preview';

  return (
    <aside
      className="e-peek"
      style={{ left: safePosition.x, top: safePosition.y }}
      role="dialog"
      aria-label={`Entity peek: ${title}`}
    >
      <div className="e-peek-head">
        <span className="e-peek-cat" style={{ color: card?.category_accent || undefined }}>
          {card?.category_name || 'World entry'}
        </span>
        {card && <span className="e-peek-status">{card.status}</span>}
        {onClose && (
          <button type="button" className="e-peek-close" onClick={onClose} aria-label="Close peek">
            x
          </button>
        )}
      </div>

      {loading ? (
        <div className="e-peek-loading" role="status">
          Loading entry...
        </div>
      ) : error ? (
        <div className="e-peek-warn">{error}</div>
      ) : card ? (
        <>
          <div className="e-peek-name">{card.name}</div>
          <div className="e-peek-asof">{card.current_state}</div>
          {rows.length === 0 ? (
            <div className="e-peek-empty">No summary or key facts recorded yet.</div>
          ) : (
            <dl className="e-peek-facts">
              {rows.map((row) => (
                <FragmentRow key={`${row.label}:${row.value}`} row={row} />
              ))}
            </dl>
          )}
          <div className="e-peek-actions">
            <button type="button" onClick={() => onOpenEntry?.(card.entry_id)}>
              Open entry
            </button>
          </div>
        </>
      ) : (
        <div className="e-peek-empty">No linked entry selected.</div>
      )}
    </aside>
  );
}

/**
 * Renders or coordinates Fragment Row for the Entity peek cards UI flow.
 */
function FragmentRow({ row }: { row: { label: string; value: string; active: boolean } }) {
  return (
    <>
      <dt>{row.label}</dt>
      <dd className={row.active ? '' : 'is-inactive'}>{row.value}</dd>
    </>
  );
}
