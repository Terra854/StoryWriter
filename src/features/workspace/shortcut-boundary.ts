/** Keep application-level shortcuts out of native dialogs and React modal surfaces. */
import { useLayoutEffect, useRef } from 'react';
import {
  keyboardEventMatchesShortcut,
  keyboardShortcutDefinitions,
} from './keyboard-shortcuts.store';

const modalSelector = '[aria-modal="true"][role="dialog"], [aria-modal="true"][role="alertdialog"]';
const controls =
  'button, input, textarea, select, summary, a[href], [contenteditable="true"], [tabindex]';

/** IME candidate confirmation and cancellation belong to the input method. */
export function composingKey(event: globalThis.KeyboardEvent): boolean {
  return event.isComposing || event.keyCode === 229 || event.key === 'Process';
}

/** Avoid disabled and hidden controls. Some test hosts have no layout engine. */
function visible(node: HTMLElement) {
  return (
    !node.closest('[hidden], [inert], [aria-hidden="true"]') &&
    (node.checkVisibility?.({ visibilityProperty: true }) ?? true)
  );
}

/** A native modal supersedes the regular DOM even when it is mounted earlier. The browser
 * moves focus to its top layer. Nested React confirmations can narrow that scope again. */
function activeSurface(): HTMLElement | undefined {
  const native =
    document.activeElement?.closest<HTMLElement>('dialog[open]') ??
    Array.from(document.querySelectorAll<HTMLElement>('dialog[open]')).filter(visible).pop();
  const root = native ?? document;
  const inner = Array.from(
    root.querySelectorAll<HTMLElement>(
      native ? modalSelector + ', [data-plan-focus]' : modalSelector,
    ),
  )
    .filter(visible)
    .pop();
  return inner ?? native;
}

/** Keep both Tab directions inside the foremost prompt, including single-input palettes. */
function containTab(event: globalThis.KeyboardEvent, surface: HTMLElement) {
  const available = Array.from(surface.querySelectorAll<HTMLElement>(controls)).filter(
    (node) => node.tabIndex >= 0 && !node.matches(':disabled') && visible(node),
  );
  const first = available[0];
  const last = available[available.length - 1];
  const current = event.target instanceof HTMLElement ? event.target : null;
  if (!current || !available.includes(current) || current === (event.shiftKey ? first : last)) {
    event.preventDefault();
    (event.shiftKey ? last : first)?.focus();
  }
}

/** Called from window capture, before any workspace dispatch or local bubbling handlers.
 * Returning true reserves the event for the foreground surface. Ordinary editing keys,
 * native cancellation, and input navigation are left to its own controls. */
export function routeModalKey(event: globalThis.KeyboardEvent): boolean {
  if (event.defaultPrevented || composingKey(event)) return true;
  const surface = activeSurface();
  if (!surface) return false;
  if (event.key === 'Tab' && !event.ctrlKey && !event.metaKey && !event.altKey) {
    containTab(event, surface);
    return true;
  }
  const targetInside = event.target instanceof globalThis.Node && surface.contains(event.target);
  if (!targetInside) {
    // Focus may temporarily remain behind a just-mounted ARIA prompt. Never deliver that
    // keystroke to a hidden manuscript input, even while the prompt is acquiring focus.
    event.preventDefault();
    event.stopPropagation();
    surface.querySelector<HTMLElement>(controls)?.focus();
    return true;
  }
  if (event.ctrlKey || event.metaKey || event.altKey) {
    const shortcut = keyboardShortcutDefinitions.find((item) =>
      keyboardEventMatchesShortcut(event, item.labelId),
    );
    if (shortcut) {
      event.preventDefault();
      // Local handlers may explain Save. The shell and browser must not execute it.
      if (shortcut.id !== 'save' && shortcut.id !== 'saveAll') event.stopPropagation();
    }
  }
  return true;
}

/** Focus an ARIA dialog as soon as it mounts. Restore the invoker on dismissal unless a
 * command already placed focus in a different destination, such as a Find input. */
export function useDialogFocus<T extends HTMLElement>(open: boolean) {
  const first = useRef<T>(null);
  useLayoutEffect(() => {
    if (!open || !first.current) return;
    const previous = document.activeElement;
    const surface = first.current.closest(modalSelector);
    first.current.focus();
    return () => {
      if (
        previous instanceof HTMLElement &&
        previous.isConnected &&
        (surface?.contains(document.activeElement) || document.activeElement === document.body)
      ) {
        previous.focus({ preventScroll: true });
      }
    };
  }, [open]);
  return first;
}
