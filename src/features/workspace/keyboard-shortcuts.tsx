/**
 * Renders the Keyboard shortcuts interface for the workspace feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { WorkingMenuContext } from './working-menu-bar.types';
import { listKeyboardShortcuts } from './keyboard-shortcuts.store';
import type { KeyboardShortcutSurface } from './keyboard-shortcuts.types';

/**
 * Describes the Keyboard Shortcuts View Props shape used by the Keyboard shortcuts workflow.
 */
interface KeyboardShortcutsViewProps {
  context: WorkingMenuContext;
  surface?: Exclude<KeyboardShortcutSurface, 'all'>;
}

/**
 * Renders or coordinates Keyboard Shortcuts View for the Keyboard shortcuts UI flow.
 */
export function KeyboardShortcutsView({
  context,
  surface = 'workspace',
}: KeyboardShortcutsViewProps) {
  const shortcuts = listKeyboardShortcuts({ context, surface });

  return (
    <div className="settings-list" aria-label="Keyboard shortcuts">
      {shortcuts.map((shortcut) => (
        <div key={shortcut.id} className="settings-row">
          <div>
            <strong>{shortcut.title}</strong>
            {shortcut.disabledReason && <p>{shortcut.disabledReason}</p>}
          </div>
          <span className="kbd">{shortcut.shortcut}</span>
        </div>
      ))}
    </div>
  );
}
