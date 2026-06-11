/**
 * Owns client-side state transitions for Entity peek cards. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import type { EntityPeekCardData, EntityPeekCardPosition } from './entity-peek-cards.types';

/**
 * Performs the entity Peek Fact Rows operation used by the Entity peek cards workflow.
 */
export function entityPeekFactRows(card: EntityPeekCardData | null | undefined) {
  if (!card) return [];
  const rows = [
    card.summary.trim() ? { label: 'Summary', value: card.summary.trim(), active: true } : null,
    ...card.facts.map((fact) => ({
      label: fact.predicate,
      value: fact.value,
      active: fact.active,
    })),
    card.notes_excerpt.trim()
      ? { label: 'Notes', value: card.notes_excerpt.trim(), active: true }
      : null,
  ];
  return rows.filter((row): row is { label: string; value: string; active: boolean } => !!row);
}

/**
 * Performs the clamp Entity Peek Position operation used by the Entity peek cards workflow.
 */
export function clampEntityPeekPosition(
  position: EntityPeekCardPosition,
  viewportWidth = globalThis.window?.innerWidth ?? 1280,
  viewportHeight = globalThis.window?.innerHeight ?? 720,
) {
  return {
    x: Math.max(8, Math.min(position.x, viewportWidth - 340)),
    y: Math.max(8, Math.min(position.y, viewportHeight - 260)),
  };
}
