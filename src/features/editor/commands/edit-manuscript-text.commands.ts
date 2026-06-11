/**
 * Registers command-palette metadata for Edit manuscript text. The shell reads this
 * declarative list to keep menu and keyboard workflows consistent.
 */
import { shortcutLabel } from '../../../shared/platformShortcuts';

/**
 * Stores the edit Manuscript Text Commands value used by the Edit manuscript text workflow.
 */
export const editManuscriptTextCommands = [
  {
    id: 'document.save',
    title: 'Save Document',
    shortcut: shortcutLabel('save'),
    action: 'save',
  },
];
