/** Pointer-only shortcut for the same guarded move review offered by the Organize form. */
import { useEffect, useRef, type PointerEvent as ReactPointerEvent } from 'react';

/** The gesture lives only in this outline. Never put prose or paths on the OS dragboard. */
interface Gesture {
  pointer: number;
  handle: HTMLElement;
  list: HTMLElement;
  source: string;
  index: number;
  marker?: HTMLElement;
  frame?: number;
}

/** Resolve the row under a captured pointer. The native move slot is measured after removal. */
function locate(drag: Gesture, x: number, y: number) {
  drag.marker?.removeAttribute('data-scene-drop');
  drag.marker = undefined;
  const row = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-scene-owner]');
  const destination = row?.dataset.sceneOwner;
  if (!row || !destination || !drag.list.contains(row)) return;
  const bounds = row.getBoundingClientRect();
  const append = row.dataset.sceneEnd !== undefined;
  const after = !append && y >= bounds.top + bounds.height / 2;
  const slot = Number(row.dataset.sceneSlot) + Number(after);
  const same = drag.source === destination;
  const to = slot - Number(same && drag.index < slot);
  if (same && to === drag.index) return;
  row.dataset.sceneDrop = append ? 'append' : after ? 'after' : 'before';
  drag.marker = row;
  return { ids: same ? [drag.source] : [drag.source, destination], to };
}

/** Scrolling stays inside the current page, and stops at the page edge or on cancellation. */
function track(drag: Gesture, x: number, y: number) {
  if (drag.frame !== undefined) window.cancelAnimationFrame(drag.frame);
  locate(drag, x, y);
  const box = drag.list.getBoundingClientRect();
  if (x < box.left || x > box.right || y < box.top || y > box.bottom) return;
  const step = y < box.top + 30 ? -9 : y > box.bottom - 30 ? 9 : 0;
  if (!step || drag.list.scrollHeight <= drag.list.clientHeight) return;
  drag.frame = window.requestAnimationFrame(() => {
    const before = drag.list.scrollTop;
    drag.list.scrollTop += step;
    if (before !== drag.list.scrollTop) track(drag, x, y);
  });
}

/** Abandon a gesture when its page, loaded owners or editing state changes. Pointer capture
 * avoids a native file drag, which can otherwise be intercepted by desktop file-drop handling. */
export function useSceneDrag(
  snapshot: object | null,
  page: number,
  enabled: boolean,
  review: (ids: string[], move: { kind: 'move'; index: number; to: number }) => void,
) {
  const active = useRef<Gesture | null>(null);

  /** Clear transient feedback even when focus leaves the application or capture is lost. */
  function cancel() {
    const drag = active.current;
    if (!drag) return false;
    active.current = null;
    if (drag.frame !== undefined) window.cancelAnimationFrame(drag.frame);
    drag.marker?.removeAttribute('data-scene-drop');
    drag.handle.removeAttribute('data-dragging');
    if (drag.handle.hasPointerCapture?.(drag.pointer))
      drag.handle.releasePointerCapture(drag.pointer);
    return true;
  }

  useEffect(() => {
    window.addEventListener('blur', cancel);
    return () => {
      window.removeEventListener('blur', cancel);
      cancel();
    };
  }, [snapshot, page, enabled]);

  /** The adjacent Organize button remains the keyboard and cross-page alternative. */
  function handle(source: string, index: number) {
    return {
      onPointerDown(event: ReactPointerEvent<HTMLElement>) {
        if (!enabled || active.current || event.button !== 0 || !event.isPrimary) return;
        const grip = event.currentTarget;
        const list = grip.closest<HTMLElement>('.story-outline-list');
        if (!list) return;
        event.preventDefault();
        grip.setPointerCapture(event.pointerId);
        grip.dataset.dragging = 'true';
        active.current = { pointer: event.pointerId, handle: grip, source, index, list };
      },
      onPointerMove(event: ReactPointerEvent<HTMLElement>) {
        const drag = active.current;
        if (drag && drag.pointer === event.pointerId) track(drag, event.clientX, event.clientY);
      },
      onPointerUp(event: ReactPointerEvent<HTMLElement>) {
        const drag = active.current;
        if (!drag || drag.pointer !== event.pointerId) return;
        const drop = locate(drag, event.clientX, event.clientY);
        cancel();
        if (enabled && drop && drag.handle === event.currentTarget)
          review(drop.ids, { kind: 'move', index: drag.index, to: drop.to });
      },
      onPointerCancel: cancel,
      onLostPointerCapture: cancel,
    };
  }

  return { handle, cancel };
}
