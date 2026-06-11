/**
 * Renders the Command palette interface for the workspace feature. Components here translate
 * props and store state into author-facing controls.
 */
import { searchCommandPaletteItems } from './command-palette.store';
import type { CommandPaletteItem } from './command-palette.types';

/**
 * Describes the Command Palette View Props shape used by the Command palette workflow.
 */
interface CommandPaletteViewProps {
  items: CommandPaletteItem[];
  query: string;
}

/**
 * Renders or coordinates Command Palette View for the Command palette UI flow.
 */
export function CommandPaletteView({ items, query }: CommandPaletteViewProps) {
  const visibleItems = searchCommandPaletteItems(items, query);

  return (
    <div aria-label="Command palette results">
      {visibleItems.map((item) => (
        <div key={item.id} aria-disabled={!item.enabled}>
          <span>{item.group}</span>
          <span>{item.title}</span>
          {item.shortcut ? <span>{item.shortcut}</span> : null}
          {item.disabledReason ? <span>{item.disabledReason}</span> : null}
        </div>
      ))}
    </div>
  );
}
