/**
 * Renders the Activity bar modes interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ActivityModeState } from './activity-bar-modes.types';

/**
 * Describes the Activity Bar Modes View Props shape used by the Activity bar modes workflow.
 */
interface ActivityBarModesViewProps {
  modes: ActivityModeState[];
  activeMode: string;
  onSelectMode: (mode: string) => void;
}

/**
 * Renders or coordinates Activity Bar Modes View for the Activity bar modes UI flow.
 */
export function ActivityBarModesView({
  modes,
  activeMode,
  onSelectMode,
}: ActivityBarModesViewProps) {
  return (
    <div role="tablist" aria-label="Activity modes">
      {modes.map((mode) => (
        <button
          key={mode.id}
          type="button"
          role="tab"
          aria-selected={mode.id === activeMode}
          onClick={() => onSelectMode(mode.id)}
        >
          {mode.title}
        </button>
      ))}
    </div>
  );
}
