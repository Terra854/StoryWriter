/**
 * Renders the Working menu bar interface for the workspace feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { WorkingMenuBarStatus } from './working-menu-bar.types';

/**
 * Describes the Working Menu Bar View Props shape used by the Working menu bar workflow.
 */
interface WorkingMenuBarViewProps {
  status: WorkingMenuBarStatus;
}

/**
 * Renders or coordinates Working Menu Bar View for the Working menu bar UI flow.
 */
export function WorkingMenuBarView({ status }: WorkingMenuBarViewProps) {
  return (
    <div aria-label="Working menu bar">
      {status.commands.map((command) => (
        <div key={command.action} aria-disabled={!command.enabled}>
          <span>{command.menu}</span>
          <span>{command.label}</span>
          {!command.enabled && command.disabledReason ? (
            <span>{command.disabledReason}</span>
          ) : null}
        </div>
      ))}
    </div>
  );
}
