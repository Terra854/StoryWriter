/**
 * Owns client-side state transitions for Working menu bar. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import type {
  WorkingMenuBarStatus,
  WorkingMenuCommandStatus,
  WorkingMenuContext,
} from './working-menu-bar.types';

/**
 * Stores the unsupported Reasons value used by the Working menu bar workflow.
 */
const unsupportedReasons = new Map<string, string>([
  ['clearRecent', 'Bulk recent-project clearing is not implemented yet.'],
  ['revert', 'Document snapshots are not implemented yet.'],
  ['replace', 'Replace is not implemented until editor search lands.'],
  ['splitEditor', 'Split editor is not implemented yet.'],
  ['toggleLineNumbers', 'Editor display preferences are not persisted yet.'],
  ['toggleSceneMarkers', 'Scene marker preferences are not persisted yet.'],
  ['toggleInvisibles', 'Invisible-character rendering is not implemented yet.'],
  ['typewriter', 'Typewriter scrolling is not implemented yet.'],
  ['selectSentence', 'Sentence-aware selection is not implemented yet.'],
  ['selectParagraph', 'Paragraph-aware selection is not implemented yet.'],
  ['selectScene', 'Scene-aware selection is not implemented yet.'],
  ['expandSelection', 'Selection expansion is not implemented yet.'],
  ['shrinkSelection', 'Selection shrinking is not implemented yet.'],
  ['moveLineUp', 'Line movement is not implemented yet.'],
  ['moveLineDown', 'Line movement is not implemented yet.'],
  ['promoteCanon', 'Canon promotion is not implemented for prose world entries yet.'],
  ['demoteDraft', 'Canon demotion is not implemented for prose world entries yet.'],
  ['markProposed', 'Proposed state changes are not implemented for prose world entries yet.'],
  ['extractEntities', 'Entity extraction requires the AI workflow.'],
  ['sceneSummary', 'Scene summaries require the AI workflow.'],
  ['minimize', 'Native window commands are not wired in this phase.'],
  ['zoom', 'Native window commands are not wired in this phase.'],
  ['bringToFront', 'Native window commands are not wired in this phase.'],
  ['cloneGit', 'Cloning is unavailable until Git remotes are configured.'],
]);

/**
 * Performs the get Working Menu Command Status operation used by the Working menu bar
 * workflow.
 */
export function getWorkingMenuCommandStatus(
  action: string | undefined,
  context: WorkingMenuContext,
): Pick<WorkingMenuCommandStatus, 'enabled' | 'disabledReason'> {
  if (!action) return { enabled: true };

  const [key] = action.split(':');
  const exactReason = unsupportedReasons.get(key);
  if (exactReason) return { enabled: false, disabledReason: exactReason };

  if (
    (key === 'save' ||
      key === 'saveAll' ||
      key === 'showUnsavedChanges' ||
      key === 'showDocumentMetrics' ||
      key === 'showOutline' ||
      key === 'deleteDocument' ||
      key === 'renameChapter' ||
      key === 'moveChapterUp' ||
      key === 'moveChapterDown' ||
      key === 'format') &&
    !context.activeDocument
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project document before using document commands.',
    };
  }

  if (
    [
      'openPlanning',
      'openEditorial',
      'openReviewQueue',
      'openReadiness',
      'openReaderFeedback',
      'openMilestones',
    ].includes(key)
  ) {
    if (!context.projectOpen)
      return { enabled: false, disabledReason: 'Open a project to review editorial work.' };
    if (
      ['openReaderFeedback', 'openMilestones'].includes(key) &&
      (!context.activeDocument || context.activeManuscript === false)
    )
      return { enabled: false, disabledReason: 'Open a manuscript chapter first.' };
    return { enabled: true };
  }

  if (key === 'showOutline' && context.activeManuscript === false) {
    return {
      enabled: false,
      disabledReason: 'Open a manuscript document before using outline navigation.',
    };
  }

  if (key === 'saveAll' && !context.unsavedChanges) {
    return {
      enabled: false,
      disabledReason: 'There are no unsaved document changes.',
    };
  }

  if (key === 'closeProject' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'There is no project open.',
    };
  }

  if (
    ['importProjectContent', 'exportProjectContent', 'compileManuscript'].includes(key) &&
    !context.projectOpen
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project before importing, exporting or compiling content.',
    };
  }

  if (
    (key === 'toggleSidebar' ||
      key === 'toggleContext' ||
      key === 'resetWorkspacePanels' ||
      key === 'showFiles' ||
      key === 'showContinuity' ||
      key === 'showAIContext' ||
      key === 'showRevisions' ||
      key === 'focusMode') &&
    !context.projectOpen
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project before changing workspace panels.',
    };
  }

  if (key === 'find' && context.projectOpen && !(context.activeManuscript ?? context.activeDocument)) {
    return { enabled: false, disabledReason: 'Open a manuscript chapter to find text.' };
  }

  if ((key === 'find' || key === 'findProject') && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before searching it.',
    };
  }

  if (
    (key === 'openCalendar' || key === 'editTimeline' || key === 'viewEra') &&
    !context.projectOpen
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project before editing calendar or timeline settings.',
    };
  }

  if (key === 'runAudit' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before running continuity audit.',
    };
  }

  if (key === 'runAudit' && !context.activeDocument) {
    return {
      enabled: false,
      disabledReason: 'Open a manuscript document before running continuity audit.',
    };
  }

  if (key === 'runAudit' && !context.aiConfigured) {
    return {
      enabled: false,
      disabledReason: 'Configure and validate a model profile before running continuity audit.',
    };
  }

  if ((key === 'manageCategories' || key === 'newEntry') && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before editing worldbuilding content.',
    };
  }

  if (
    (key === 'editWorldEntry' || key === 'peekWorldEntry' || key === 'proposeWorldEntryEdit') &&
    !context.projectOpen
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project before editing worldbuilding content.',
    };
  }

  if (key === 'deleteStory' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before deleting stories.',
    };
  }

  if (key === 'editStory' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before editing stories.',
    };
  }

  if (
    (key === 'editWorldEntry' ||
      key === 'peekWorldEntry' ||
      key === 'proposeWorldEntryEdit' ||
      key === 'deleteWorldEntry') &&
    !context.projectOpen
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a project before editing worldbuilding content.',
    };
  }

  if (
    (key === 'editWorldEntry' ||
      key === 'peekWorldEntry' ||
      key === 'proposeWorldEntryEdit' ||
      key === 'deleteWorldEntry') &&
    !context.activeWorldEntry
  ) {
    return {
      enabled: false,
      disabledReason:
        key === 'deleteWorldEntry'
          ? 'Select a world entry before deleting it.'
          : key === 'peekWorldEntry'
            ? 'Select a world entry before previewing it.'
            : 'Select a world entry before editing it.',
    };
  }

  if ((key === 'pin' || key === 'unpin') && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before updating context pins.',
    };
  }

  if ((key === 'pin' || key === 'unpin') && !context.activeWorldEntry) {
    return {
      enabled: false,
      disabledReason: 'Select a world entry before updating context pins.',
    };
  }

  if (key === 'pin' && context.activeWorldEntryPinned) {
    return {
      enabled: false,
      disabledReason: 'The selected world entry is already pinned.',
    };
  }

  if (key === 'unpin' && !context.activeWorldEntryPinned) {
    return {
      enabled: false,
      disabledReason: 'The selected world entry is not pinned.',
    };
  }

  if (key === 'unpinAll' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before updating context pins.',
    };
  }

  if (key === 'unpinAll' && (context.pinnedContextEntryCount ?? 0) < 1) {
    return {
      enabled: false,
      disabledReason: 'There are no pinned context entries.',
    };
  }

  if (key === 'newEntry' && (context.worldCategoryCount ?? 0) < 1) {
    return {
      enabled: false,
      disabledReason: 'Create a world category before adding entries.',
    };
  }

  if (key === 'openRecent' && context.recentProjectCount === 0) {
    return {
      enabled: false,
      disabledReason: 'No recent projects are available.',
    };
  }

  if (key === 'focusTab' && !context.activeDocument) {
    return {
      enabled: false,
      disabledReason: 'Open a project document before switching tabs.',
    };
  }

  if ((key === 'nextTab' || key === 'prevTab') && (context.alternateDocumentCount ?? 0) < 2) {
    return {
      enabled: false,
      disabledReason: 'There is no other document tab to switch to.',
    };
  }

  if (key === 'closeTab' && context.projectOpen && (context.openDocumentCount ?? 0) < 1) {
    return {
      enabled: false,
      disabledReason: 'There is no open document tab to close.',
    };
  }

  if (key === 'aiAsk' && !context.projectOpen) {
    return {
      enabled: false,
      disabledReason: 'Open a project before asking the assistant.',
    };
  }

  if (
    ['aiContinue', 'aiCustom', 'craftReview'].includes(key) &&
    (!context.activeDocument || context.activeManuscript === false)
  ) {
    return { enabled: false, disabledReason: 'Open a manuscript chapter first.' };
  }

  if (key === 'aiAsk' && !context.activeDocument) {
    return {
      enabled: false,
      disabledReason: 'Open a document before asking the assistant.',
    };
  }

  if (
    (key === 'aiContinue' || key === 'aiRewrite' || key === 'aiExpand' || key === 'aiCondense') &&
    !context.activeDocument
  ) {
    return {
      enabled: false,
      disabledReason: 'Open a document before running AI commands.',
    };
  }

  if (key.startsWith('ai') && key !== 'aiAsk' && !context.aiConfigured) {
    return {
      enabled: false,
      disabledReason: 'Configure and validate a model profile before running AI commands.',
    };
  }

  if (key === 'help' && !['help:shortcuts', 'help:about', 'help:docs'].includes(action)) {
    return {
      enabled: false,
      disabledReason: 'This resource is unavailable in the offline guide.',
    };
  }

  return { enabled: true };
}

/**
 * Performs the build Working Menu Bar Status operation used by the Working menu bar workflow.
 */
export function buildWorkingMenuBarStatus(context: WorkingMenuContext): WorkingMenuBarStatus {
  const commands: WorkingMenuCommandStatus[] = [
    { menu: 'File', action: 'openProject', label: 'Open project', enabled: true },
    {
      menu: 'File',
      action: 'save',
      label: 'Save',
      ...getWorkingMenuCommandStatus('save', context),
    },
    {
      menu: 'File',
      action: 'saveAll',
      label: 'Save all',
      ...getWorkingMenuCommandStatus('saveAll', context),
    },
    {
      menu: 'View',
      action: 'openPalette',
      label: 'Command palette',
      ...getWorkingMenuCommandStatus('openPalette', context),
    },
    {
      menu: 'View',
      action: 'resetWorkspacePanels',
      label: 'Reset workspace panels',
      ...getWorkingMenuCommandStatus('resetWorkspacePanels', context),
    },
    {
      menu: 'AI',
      action: 'aiContinue',
      label: 'Continue from cursor',
      ...getWorkingMenuCommandStatus('aiContinue', context),
    },
  ];
  return { commands };
}

/**
 * Describes the Working Menu Bar Store shape used by the Working menu bar workflow.
 */
interface WorkingMenuBarStore {
  status: WorkingMenuBarStatus | null;
  setStatus: (status: WorkingMenuBarStatus | null) => void;
}

/**
 * Exposes the Zustand state and actions for the Working menu bar workflow.
 */
export const useWorkingMenuBarStore = create<WorkingMenuBarStore>((set) => ({
  status: null,
  setStatus: (status) => set({ status }),
}));
