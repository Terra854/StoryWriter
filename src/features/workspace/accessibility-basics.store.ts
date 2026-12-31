/** Practical checks an author can try locally. These are instructions, never audit results. */
import { shortcutLabel } from '../../shared/platformShortcuts';
import type { AccessibilityWorkflow } from './accessibility-basics.types';

/** The checks apply to the writer's current display, keyboard and assistive technology. */
export const accessibilityGuidance: ReadonlyArray<{
  workflow: AccessibilityWorkflow;
  label: string;
}> = [
  {
    workflow: 'create',
    label:
      'Use Tab and Shift+Tab in a new project dialog. Check that you can see which control has focus before entering a title.',
  },
  {
    workflow: 'open',
    label: `Open the command palette with ${shortcutLabel('commandPalette')}. Browse with the arrow keys and press Escape to return.`,
  },
  {
    workflow: 'edit',
    label:
      'In a chapter, check that your screen reader identifies the manuscript editor and reads back your selection.',
  },
  {
    workflow: 'save',
    label:
      'After saving a change, check the written save status. If saving fails, keep the draft open while you review the message.',
  },
  {
    workflow: 'search',
    label: `Try ${shortcutLabel('findProject')} in a project. Confirm that the search field has focus before typing and that you can reach a result.`,
  },
  {
    workflow: 'settings',
    label:
      'In Settings, try a different theme or interface scale. Adjust manuscript text size separately under Editor.',
  },
];
