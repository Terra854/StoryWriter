/**
 * Implements Command Catalog behavior for the application shell layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { shortcutLabel } from '../shared/platformShortcuts';

/**
 * Names the Command Availability contract so related code can share one typed shape.
 */
export type CommandAvailability = 'available' | 'disabled';

/**
 * Describes the App Command shape used by the Command Catalog workflow.
 */
export interface AppCommand {
  id: string;
  title: string;
  shortcut?: string;
  availability: CommandAvailability;
  disabledReason?: string;
}

/**
 * Stores the command Catalog value used by the Command Catalog workflow.
 */
export const commandCatalog: AppCommand[] = [
  {
    id: 'project.create',
    title: 'Create Project',
    shortcut: shortcutLabel('newStory'),
    availability: 'available',
  },
  {
    id: 'project.open',
    title: 'Open Project',
    shortcut: shortcutLabel('openProject'),
    availability: 'available',
  },
  {
    id: 'project.continue',
    title: 'Continue Recent Work',
    shortcut: shortcutLabel('aiContinue'),
    availability: 'available',
  },
  { id: 'project.recent.list', title: 'List Recent Projects', availability: 'available' },
  {
    id: 'project.recent.manage',
    title: 'Manage Recent Projects',
    availability: 'available',
  },
  {
    id: 'project.recent.remove',
    title: 'Remove Recent Project',
    availability: 'disabled',
    disabledReason: 'Use the remove button on a recent project card.',
  },
  { id: 'workspace.breadcrumbs', title: 'Show Project Breadcrumbs', availability: 'available' },
  { id: 'workspace.menuBar', title: 'Use Working Menu Bar', availability: 'available' },
  {
    id: 'workspace.commandPalette',
    title: 'Open Command Palette',
    shortcut: shortcutLabel('commandPalette'),
    availability: 'available',
  },
  {
    id: 'workspace.keyboardShortcuts',
    title: 'Show Keyboard Shortcuts',
    shortcut: shortcutLabel('helpShortcuts'),
    availability: 'available',
  },
  {
    id: 'workspace.focusMode',
    title: 'Toggle Focus Mode',
    shortcut: shortcutLabel('focusMode'),
    availability: 'available',
  },
  {
    id: 'workspace.resetPanels',
    title: 'Reset Workspace Panels',
    availability: 'available',
  },
  {
    id: 'workspace.feedback',
    title: 'Show Action Feedback',
    availability: 'available',
  },
  {
    id: 'story.create',
    title: 'Create Story',
    shortcut: shortcutLabel('newStory'),
    availability: 'available',
  },
  {
    id: 'story.editMetadata',
    title: 'Edit Story Metadata',
    availability: 'available',
  },
  {
    id: 'chapter.create',
    title: 'Create Chapter',
    shortcut: shortcutLabel('newChapter'),
    availability: 'available',
  },
  {
    id: 'chapter.rename',
    title: 'Rename Chapter',
    availability: 'available',
  },
  {
    id: 'chapter.moveUp',
    title: 'Move Chapter Up',
    availability: 'available',
  },
  {
    id: 'chapter.moveDown',
    title: 'Move Chapter Down',
    availability: 'available',
  },
  {
    id: 'project.clone',
    title: 'Clone Project',
    availability: 'disabled',
    disabledReason: 'Cloning is unavailable until a Git remote is configured.',
  },
  {
    id: 'document.save',
    title: 'Save Document',
    shortcut: shortcutLabel('save'),
    availability: 'available',
  },
  {
    id: 'document.saveAll',
    title: 'Save All Documents',
    shortcut: shortcutLabel('saveAll'),
    availability: 'available',
  },
  {
    id: 'document.nextTab',
    title: 'Next Document Tab',
    shortcut: shortcutLabel('nextTab'),
    availability: 'available',
  },
  {
    id: 'document.previousTab',
    title: 'Previous Document Tab',
    shortcut: shortcutLabel('previousTab'),
    availability: 'available',
  },
  {
    id: 'document.closeTab',
    title: 'Close Document Tab',
    shortcut: shortcutLabel('closeTab'),
    availability: 'available',
  },
  {
    id: 'document.delete',
    title: 'Delete Active Document',
    availability: 'available',
  },
  {
    id: 'document.unsavedChanges',
    title: 'Show Unsaved Change Status',
    availability: 'available',
  },
  {
    id: 'document.metrics',
    title: 'Show Manuscript Metrics',
    availability: 'available',
  },
  {
    id: 'document.outline',
    title: 'Show Manuscript Outline',
    availability: 'available',
  },
  { id: 'format.heading1', title: 'Format Heading 1', availability: 'available' },
  { id: 'format.heading2', title: 'Format Heading 2', availability: 'available' },
  { id: 'format.heading3', title: 'Format Heading 3', availability: 'available' },
  { id: 'format.heading4', title: 'Format Heading 4', availability: 'available' },
  { id: 'format.heading5', title: 'Format Heading 5', availability: 'available' },
  { id: 'format.heading6', title: 'Format Heading 6', availability: 'available' },
  { id: 'format.bold', title: 'Format Bold', availability: 'available' },
  { id: 'format.italic', title: 'Format Italic', availability: 'available' },
  { id: 'format.strikethrough', title: 'Format Strikethrough', availability: 'available' },
  { id: 'format.inlineCode', title: 'Format Inline Code', availability: 'available' },
  { id: 'format.bulletList', title: 'Format Bullet List', availability: 'available' },
  { id: 'format.orderedList', title: 'Format Ordered List', availability: 'available' },
  { id: 'format.taskList', title: 'Format Task List', availability: 'available' },
  { id: 'format.quote', title: 'Format Quote', availability: 'available' },
  { id: 'format.link', title: 'Format Link', availability: 'available' },
  { id: 'format.codeBlock', title: 'Format Code Block', availability: 'available' },
  { id: 'format.sceneBreak', title: 'Insert Scene Break', availability: 'available' },
  { id: 'format.markdownSource', title: 'Toggle Markdown Source View', availability: 'available' },
  {
    id: 'world.categories.manage',
    title: 'Manage World Categories',
    availability: 'available',
  },
  {
    id: 'world.entry.create',
    title: 'Create World Entry',
    availability: 'available',
  },
  {
    id: 'world.entry.edit',
    title: 'Edit Selected World Entry',
    availability: 'available',
  },
  {
    id: 'world.entry.proposeEdit',
    title: 'Ask AI To Propose World Entry Edits',
    availability: 'available',
  },
  {
    id: 'world.state.viewYear',
    title: 'View Inferred World State',
    availability: 'available',
  },
  {
    id: 'world.calendar.configure',
    title: 'Configure World Calendar',
    availability: 'available',
  },
  {
    id: 'world.timeline.edit',
    title: 'Edit World Timeline',
    availability: 'available',
  },
  {
    id: 'context.entityLinks',
    title: 'Show Inline Entity Links',
    availability: 'available',
  },
  {
    id: 'context.entityPeek',
    title: 'Peek Selected World Entry',
    availability: 'available',
  },
  {
    id: 'context.pin',
    title: 'Pin Selected World Entry',
    shortcut: shortcutLabel('pinContext'),
    availability: 'available',
  },
  {
    id: 'context.unpin',
    title: 'Unpin Selected World Entry',
    availability: 'available',
  },
  {
    id: 'context.unpinAll',
    title: 'Unpin All Context Entries',
    availability: 'available',
  },
  {
    id: 'context.automaticSuggestions',
    title: 'Show Automatic Context Suggestions',
    availability: 'available',
  },
  {
    id: 'context.budget',
    title: 'Show Context Budget',
    availability: 'available',
  },
  {
    id: 'continuity.audit',
    title: 'Run Continuity Audit',
    shortcut: shortcutLabel('runAudit'),
    availability: 'available',
  },
  {
    id: 'search.query',
    title: 'Find in Project',
    shortcut: shortcutLabel('findProject'),
    availability: 'available',
  },
  { id: 'activity.files', title: 'Show Stories Panel', availability: 'available' },
  {
    id: 'activity.search',
    title: 'Show Search Panel',
    shortcut: shortcutLabel('findProject'),
    availability: 'available',
  },
  {
    id: 'workspace.emptyStates',
    title: 'Show Empty Workspace Guidance',
    availability: 'available',
  },
  { id: 'workspace.errorRecovery', title: 'Show Recovery Guidance', availability: 'available' },
  {
    id: 'workspace.confirmDestructiveActions',
    title: 'Confirm Destructive Actions',
    availability: 'available',
  },
  {
    id: 'workspace.accessibilityBasics',
    title: 'Show Accessibility Basics',
    availability: 'available',
  },
  { id: 'activity.ai', title: 'Show AI Panel', availability: 'available' },
  { id: 'ai.assistant.chat', title: 'Ask Assistant', availability: 'available' },
  {
    id: 'ai.assistant.stageEdit',
    title: 'Stage Assistant Chat Edit',
    availability: 'available',
  },
  {
    id: 'ai.selection.rewrite',
    title: 'Rewrite Selection',
    shortcut: shortcutLabel('aiRewrite'),
    availability: 'available',
  },
  { id: 'ai.selection.expand', title: 'Expand Selection', availability: 'available' },
  { id: 'ai.selection.condense', title: 'Condense Selection', availability: 'available' },
  { id: 'ai.profiles.open', title: 'Open Model Profiles', availability: 'available' },
  { id: 'activity.history', title: 'Show Revisions Panel', availability: 'available' },
  { id: 'revision.attribution', title: 'Show AI Change Attribution', availability: 'available' },
  {
    id: 'settings.open',
    title: 'Open Settings',
    shortcut: shortcutLabel('settings'),
    availability: 'available',
  },
  {
    id: 'ai.workflow.continue',
    title: 'AI Continue Writing',
    availability: 'disabled',
    disabledReason: 'Configure and validate a model profile first.',
  },
];
