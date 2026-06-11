/**
 * Renders the side-panel surface for Pin context entries. The panel presents derived project
 * state while persistence continues through feature APIs.
 */
import type { WorkspaceWorldEntry } from '../workspace/projectWorkspace.types';
import { PinContextEntriesView } from './pin-context-entries';
import type { PinContextCandidate } from './pin-context-entries.types';

/**
 * Describes the Pin Context Entries Panel Props shape used by the Pin context entries
 * workflow.
 */
interface PinContextEntriesPanelProps {
  entries: WorkspaceWorldEntry[];
  automaticCandidates?: PinContextCandidate[];
  onOpenEntry?: (entryId: string) => void;
  onSetEntryPinned?: (entryId: string, pinned: boolean) => void;
  onIgnoreAutomaticEntry?: (entryId: string) => void;
}

/**
 * Renders or coordinates Pin Context Entries Panel for the Pin context entries UI flow.
 */
export function PinContextEntriesPanel(props: PinContextEntriesPanelProps) {
  return <PinContextEntriesView {...props} />;
}
