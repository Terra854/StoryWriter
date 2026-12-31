/**
 * Owns client-side state transitions for Command palette. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { create } from 'zustand';

import { shortcutLabel } from '../../shared/platformShortcuts';
import { getWorkingMenuCommandStatus } from './working-menu-bar.store';
import type {
  CommandPaletteContext,
  CommandPaletteItem,
  CommandPaletteResult,
} from './command-palette.types';

/**
 * Stores the command Seeds value used by the Command palette workflow.
 */
const commandSeeds: Array<Omit<CommandPaletteItem, 'enabled' | 'disabledReason'>> = [
  {
    id: 'project.open',
    group: 'Project',
    title: 'Open Project',
    action: 'openProject',
    shortcut: shortcutLabel('openProject'),
    keywords: 'folder workspace',
  },
  {
    id: 'project.recent.manage',
    group: 'Project',
    title: 'Manage Recent Projects',
    action: 'manageRecentProjects',
    keywords: 'history home recent projects remove',
  },
  {
    id: 'document.save',
    group: 'Document',
    title: 'Save Document',
    action: 'save',
    shortcut: shortcutLabel('save'),
    keywords: 'write manuscript file',
  },
  {
    id: 'document.saveAll',
    group: 'Document',
    title: 'Save All Documents',
    action: 'saveAll',
    shortcut: shortcutLabel('saveAll'),
    keywords: 'write all dirty modified files',
  },
  {
    id: 'document.nextTab',
    group: 'Document',
    title: 'Next Document Tab',
    action: 'nextTab',
    shortcut: shortcutLabel('nextTab'),
    keywords: 'switch tab',
  },
  {
    id: 'document.previousTab',
    group: 'Document',
    title: 'Previous Document Tab',
    action: 'prevTab',
    shortcut: shortcutLabel('previousTab'),
    keywords: 'switch tab',
  },
  {
    id: 'document.closeTab',
    group: 'Document',
    title: 'Close Document Tab',
    action: 'closeTab',
    shortcut: shortcutLabel('closeTab'),
    keywords: 'close tab',
  },
  {
    id: 'document.delete',
    group: 'Document',
    title: 'Delete Active Document',
    action: 'deleteDocument',
    keywords: 'remove destructive chapter manuscript',
  },
  {
    id: 'project.importContent',
    group: 'Project',
    title: 'Import Clean Files',
    action: 'importProjectContent',
    keywords: 'file import markdown text manuscript world entry folder docx package',
  },
  {
    id: 'project.compileManuscript',
    group: 'Project',
    title: 'Compile Manuscript',
    action: 'compileManuscript',
    keywords: 'file publish reading copy book word docx epub pdf markdown text',
  },
  {
    id: 'project.exportContent',
    group: 'Project',
    title: 'Export Project Content',
    action: 'exportProjectContent',
    keywords: 'file export markdown manuscript world entry portable',
  },
  {
    id: 'story.create',
    group: 'Story',
    title: 'Create Story',
    action: 'newStory',
    shortcut: shortcutLabel('newStory'),
    keywords: 'book novella short serial outline',
  },
  {
    id: 'story.editMetadata',
    group: 'Story',
    title: 'Edit Story Metadata',
    action: 'editStory',
    keywords: 'rename story title type status logline timeline',
  },
  {
    id: 'chapter.create',
    group: 'Document',
    title: 'Create Chapter',
    action: 'newChapter',
    shortcut: shortcutLabel('newChapter'),
    keywords: 'manuscript document scene',
  },
  {
    id: 'chapter.rename',
    group: 'Document',
    title: 'Rename Chapter',
    action: 'renameChapter',
    keywords: 'title document manuscript chapter',
  },
  {
    id: 'chapter.moveUp',
    group: 'Document',
    title: 'Move Chapter Up',
    action: 'moveChapterUp',
    keywords: 'reorder outline structure previous',
  },
  {
    id: 'chapter.moveDown',
    group: 'Document',
    title: 'Move Chapter Down',
    action: 'moveChapterDown',
    keywords: 'reorder outline structure next',
  },
  {
    id: 'world.categories.manage',
    group: 'World',
    title: 'Manage World Categories',
    action: 'manageCategories',
    keywords: 'lore category type',
  },
  {
    id: 'world.calendar.configure',
    group: 'World',
    title: 'Configure World Calendar',
    action: 'openCalendar',
    keywords: 'timeline year era calendar date',
  },
  {
    id: 'world.timeline.edit',
    group: 'World',
    title: 'Edit World Timeline',
    action: 'editTimeline',
    keywords: 'chronology event year calendar history',
  },
  {
    id: 'world.timeline.present',
    group: 'World',
    title: 'View Project Present',
    action: 'viewEra:present',
    keywords: 'timeline now current year',
  },
  {
    id: 'world.entry.create',
    group: 'World',
    title: 'Create World Entry',
    action: 'newEntry',
    keywords: 'lore character location faction artifact',
  },
  {
    id: 'world.entry.edit',
    group: 'World',
    title: 'Edit World Entry Details',
    action: 'editWorldEntry',
    keywords: 'lore name rename aliases category summary status draft proposed canon',
  },
  {
    id: 'world.entry.peek',
    group: 'World',
    title: 'Peek Selected World Entry',
    action: 'peekWorldEntry',
    keywords: 'lore preview peek card facts',
  },
  {
    id: 'story.delete',
    group: 'Story',
    title: 'Delete Active Story',
    action: 'deleteStory',
    keywords: 'remove destructive chapters manuscript',
  },
  {
    id: 'world.entry.delete',
    group: 'World',
    title: 'Delete Selected World Entry',
    action: 'deleteWorldEntry',
    keywords: 'remove lore destructive',
  },
  {
    id: 'context.pinSelected',
    group: 'Context',
    title: 'Pin Selected World Entry',
    action: 'pin',
    shortcut: shortcutLabel('pinContext'),
    keywords: 'ai context lore guaranteed',
  },
  {
    id: 'context.unpinSelected',
    group: 'Context',
    title: 'Unpin Selected World Entry',
    action: 'unpin',
    keywords: 'ai context lore remove',
  },
  {
    id: 'context.unpinAll',
    group: 'Context',
    title: 'Unpin All Context Entries',
    action: 'unpinAll',
    keywords: 'ai context lore clear',
  },
  {
    id: 'continuity.audit',
    group: 'Continuity',
    title: 'Run Continuity Audit',
    action: 'runAudit',
    shortcut: shortcutLabel('runAudit'),
    keywords: 'canon contradiction audit worldbuilding facts',
  },
  {
    id: 'continuity.warnings',
    group: 'Continuity',
    title: 'Show Continuity Warnings',
    action: 'showContinuity',
    keywords: 'inline warning canon contradiction audit findings',
  },
  {
    id: 'document.unsavedChanges',
    group: 'Document',
    title: 'Show Unsaved Change Status',
    action: 'showUnsavedChanges',
    keywords: 'dirty modified saved saving',
  },
  {
    id: 'document.metrics',
    group: 'Document',
    title: 'Show Manuscript Metrics',
    action: 'showDocumentMetrics',
    keywords: 'word count scene count line column status bar',
  },
  {
    id: 'document.outline',
    group: 'Document',
    title: 'Show Manuscript Outline',
    action: 'showOutline',
    keywords: 'headings scenes jump navigation structure',
  },
  {
    id: 'format.heading1',
    group: 'Format',
    title: 'Heading 1',
    action: 'format:heading1',
    keywords: 'markdown title section h1',
  },
  {
    id: 'format.heading2',
    group: 'Format',
    title: 'Heading 2',
    action: 'format:heading2',
    keywords: 'markdown title section h2',
  },
  {
    id: 'format.heading3',
    group: 'Format',
    title: 'Heading 3',
    action: 'format:heading3',
    keywords: 'markdown title section h3',
  },
  {
    id: 'format.heading4',
    group: 'Format',
    title: 'Heading 4',
    action: 'format:heading4',
    keywords: 'markdown title section h4',
  },
  {
    id: 'format.heading5',
    group: 'Format',
    title: 'Heading 5',
    action: 'format:heading5',
    keywords: 'markdown title section h5',
  },
  {
    id: 'format.heading6',
    group: 'Format',
    title: 'Heading 6',
    action: 'format:heading6',
    keywords: 'markdown title section h6',
  },
  {
    id: 'format.bold',
    group: 'Format',
    title: 'Bold',
    action: 'format:bold',
    keywords: 'markdown emphasis strong',
  },
  {
    id: 'format.italic',
    group: 'Format',
    title: 'Italic',
    action: 'format:italic',
    keywords: 'markdown emphasis',
  },
  {
    id: 'format.strikethrough',
    group: 'Format',
    title: 'Strikethrough',
    action: 'format:strikethrough',
    keywords: 'markdown strike delete',
  },
  {
    id: 'format.inlineCode',
    group: 'Format',
    title: 'Inline Code',
    action: 'format:inlineCode',
    keywords: 'markdown code monospace',
  },
  {
    id: 'format.bulletList',
    group: 'Format',
    title: 'Bullet List',
    action: 'format:bulletList',
    keywords: 'markdown list bullets',
  },
  {
    id: 'format.orderedList',
    group: 'Format',
    title: 'Ordered List',
    action: 'format:orderedList',
    keywords: 'markdown numbered list',
  },
  {
    id: 'format.taskList',
    group: 'Format',
    title: 'Task List',
    action: 'format:taskList',
    keywords: 'markdown checkbox list',
  },
  {
    id: 'format.quote',
    group: 'Format',
    title: 'Quote',
    action: 'format:quote',
    keywords: 'markdown blockquote',
  },
  {
    id: 'format.link',
    group: 'Format',
    title: 'Link',
    action: 'format:link',
    keywords: 'markdown url reference',
  },
  {
    id: 'format.codeBlock',
    group: 'Format',
    title: 'Code Block',
    action: 'format:codeBlock',
    keywords: 'markdown fenced code block',
  },
  {
    id: 'format.sceneBreak',
    group: 'Format',
    title: 'Scene Break',
    action: 'format:sceneBreak',
    keywords: 'markdown divider section break',
  },
  {
    id: 'search.findChapter',
    group: 'Search',
    title: 'Find In Chapter',
    action: 'find',
    shortcut: shortcutLabel('find'),
    keywords: 'search current manuscript text',
  },
  {
    id: 'search.findProject',
    group: 'Search',
    title: 'Find In Project',
    action: 'findProject',
    shortcut: shortcutLabel('findProject'),
    keywords: 'search manuscript workspace',
  },
  {
    id: 'view.toggleSidebar',
    group: 'View',
    title: 'Toggle Sidebar',
    action: 'toggleSidebar',
    shortcut: shortcutLabel('toggleSidebar'),
    keywords: 'files panel',
  },
  {
    id: 'activity.files',
    group: 'View',
    title: 'Show Stories Panel',
    action: 'showFiles',
    keywords: 'files tree sidebar',
  },
  {
    id: 'activity.search',
    group: 'View',
    title: 'Show Search Panel',
    action: 'findProject',
    shortcut: shortcutLabel('findProject'),
    keywords: 'search panel project',
  },
  {
    id: 'activity.ai',
    group: 'View',
    title: 'Show AI Panel',
    action: 'showAIContext',
    keywords: 'assistant context panel',
  },
  {
    id: 'activity.history',
    group: 'View',
    title: 'Show Revisions Panel',
    action: 'showRevisions',
    keywords: 'history changes',
  },
  {
    id: 'revision.attribution',
    group: 'Revisions',
    title: 'Show AI Change Attribution',
    action: 'showRevisions',
    keywords: 'history revision ai manual source authorship trust',
  },
  {
    id: 'activity.continuity',
    group: 'View',
    title: 'Show Continuity Panel',
    action: 'showContinuity',
    keywords: 'audit canon contradictions sidebar',
  },
  {
    id: 'view.toggleContext',
    group: 'View',
    title: 'Toggle Context Panel',
    action: 'toggleContext',
    keywords: 'ai pinned panel',
  },
  {
    id: 'view.resetPanels',
    group: 'View',
    title: 'Reset Workspace Panels',
    action: 'resetWorkspacePanels',
    keywords: 'responsive layout sidebar context panel restore',
  },
  {
    id: 'view.focusMode',
    group: 'View',
    title: 'Toggle Focus Mode',
    action: 'focusMode',
    shortcut: shortcutLabel('focusMode'),
    keywords: 'distraction free writing hide panels',
  },
  {
    id: 'settings.open',
    group: 'Settings',
    title: 'Open Settings',
    action: 'openSettings',
    shortcut: shortcutLabel('settings'),
    keywords: 'preferences',
  },
  {
    id: 'help.start',
    group: 'Help',
    title: 'Getting started',
    action: 'help:docs',
    keywords: 'offline guide draft backup planning review',
  },
  {
    id: 'help.about',
    group: 'Help',
    title: 'About StoryWriter',
    action: 'help:about',
    keywords: 'version preview license',
  },
  {
    id: 'help.release',
    group: 'Help',
    title: 'Release notes',
    action: 'help:release',
    keywords: 'changes new preview',
  },
  {
    id: 'help.issue',
    group: 'Help',
    title: 'Report an issue…',
    action: 'help:issue',
    keywords: 'support troubleshooting diagnostics bug',
  },
  {
    id: 'workspace.accessibilityBasics',
    group: 'Help',
    title: 'Accessibility Basics',
    action: 'showAccessibilityBasics',
    keywords: 'keyboard screen reader labels dialogs',
  },
  {
    id: 'story.planning',
    group: 'Project',
    title: 'Narrative Planning',
    action: 'openPlanning',
    keywords: 'plots arcs beats threads storyboard timeline relationships analytics series readers',
  },
  {
    id: 'editorial.notebook',
    group: 'Project',
    title: 'Editorial Workspace',
    action: 'openEditorial',
    keywords: 'annotation note comment highlight bookmark task pass revision',
  },
  {
    id: 'editorial.milestones',
    group: 'Project',
    title: 'Manuscript Milestones',
    action: 'openMilestones',
    keywords: 'snapshot draft compare restore',
  },
  {
    id: 'editorial.queue',
    group: 'Project',
    title: 'Review Queue',
    action: 'openReviewQueue',
    keywords: 'planned revisions editorial work suggestions',
  },
  {
    id: 'editorial.feedback',
    group: 'Project',
    title: 'Reader Feedback',
    action: 'openReaderFeedback',
    keywords: 'import docx word beta comments',
  },
  {
    id: 'editorial.readiness',
    group: 'Project',
    title: 'Publication Readiness',
    action: 'openReadiness',
    keywords: 'statistics counts activity analytics preflight',
  },
  {
    id: 'writing.craft',
    group: 'AI',
    title: 'Review Story Craft',
    action: 'craftReview',
    keywords: 'pacing repetition dialogue chapter manuscript offline',
  },
  {
    id: 'ai.custom',
    group: 'AI',
    title: 'Custom Revision',
    action: 'aiCustom',
    keywords: 'style dialogue atmosphere writing brief',
  },
  {
    id: 'ai.continue',
    group: 'AI',
    title: 'Continue From Cursor',
    action: 'aiContinue',
    shortcut: shortcutLabel('aiContinue'),
    keywords: 'generate write model',
  },
  {
    id: 'ai.selection.rewrite',
    group: 'AI',
    title: 'Rewrite Selection',
    action: 'aiRewrite',
    shortcut: shortcutLabel('aiRewrite'),
    keywords: 'selected text revise manuscript staged diff',
  },
  {
    id: 'ai.selection.expand',
    group: 'AI',
    title: 'Expand Selection',
    action: 'aiExpand',
    keywords: 'selected text add detail manuscript staged diff',
  },
  {
    id: 'ai.selection.condense',
    group: 'AI',
    title: 'Condense Selection',
    action: 'aiCondense',
    keywords: 'selected text tighten manuscript staged diff',
  },
  {
    id: 'ai.assistant.chat',
    group: 'AI',
    title: 'Ask Assistant',
    action: 'aiAsk',
    keywords: 'chat question manuscript context',
  },
  {
    id: 'ai.profiles.open',
    group: 'AI',
    title: 'Open Model Profiles',
    action: 'openModelProfiles',
    keywords: 'model endpoint profile connection api',
  },
  {
    id: 'project.close',
    group: 'Project',
    title: 'Close Project',
    action: 'closeProject',
    keywords: 'home',
  },
  {
    id: 'help.shortcuts',
    group: 'Help',
    title: 'Keyboard Shortcuts',
    action: 'help:shortcuts',
    shortcut: shortcutLabel('helpShortcuts'),
    keywords: 'keys commands',
  },
];

/**
 * Performs the build Command Palette Items operation used by the Command palette workflow.
 */
export function buildCommandPaletteItems(context: CommandPaletteContext): CommandPaletteItem[] {
  return commandSeeds.map((seed) => {
    const status = getWorkingMenuCommandStatus(seed.action, context);
    return {
      ...seed,
      enabled: status.enabled,
      disabledReason: status.disabledReason,
    };
  });
}

/**
 * Performs the search Command Palette Items operation used by the Command palette workflow.
 */
export function searchCommandPaletteItems(
  items: CommandPaletteItem[],
  query: string,
): CommandPaletteItem[] {
  const normalized = query.trim().toLowerCase();
  if (!normalized) return items;

  return items.filter((item) =>
    [item.title, item.group, item.action, item.keywords ?? '']
      .join(' ')
      .toLowerCase()
      .includes(normalized),
  );
}

/**
 * Describes the Command Palette Store shape used by the Command palette workflow.
 */
interface CommandPaletteStore {
  result: CommandPaletteResult;
  setItems: (items: CommandPaletteItem[]) => void;
}

/**
 * Exposes the Zustand state and actions for the Command palette workflow.
 */
export const useCommandPaletteStore = create<CommandPaletteStore>((set) => ({
  result: { items: [] },
  setItems: (items) => set({ result: { items } }),
}));
