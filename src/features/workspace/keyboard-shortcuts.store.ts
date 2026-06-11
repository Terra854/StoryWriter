/**
 * Owns client-side state transitions for Keyboard shortcuts. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { getShortcutPlatform, shortcutLabel } from '../../shared/platformShortcuts';
import type { ShortcutPlatform } from '../../shared/platformShortcuts';
import { getWorkingMenuCommandStatus } from './working-menu-bar.store';
import type {
  KeyboardShortcutDefinition,
  KeyboardShortcutLookupInput,
  KeyboardShortcutMatch,
  KeyboardShortcutViewModel,
} from './keyboard-shortcuts.types';

/**
 * Describes the Shortcut Event shape used by the Keyboard shortcuts workflow.
 */
interface ShortcutEvent {
  altKey: boolean;
  code?: string;
  ctrlKey: boolean;
  key: string;
  metaKey: boolean;
  shiftKey: boolean;
  target?: unknown;
}

/**
 * Names the Shortcut Key Event contract so related code can share one typed shape.
 */
type ShortcutKeyEvent = Omit<ShortcutEvent, 'target'>;

/**
 * Stores the keyboard Shortcut Definitions value used by the Keyboard shortcuts workflow.
 */
export const keyboardShortcutDefinitions: KeyboardShortcutDefinition[] = [
  {
    id: 'commandPalette',
    commandId: 'workspace.commandPalette',
    action: 'openPalette',
    labelId: 'commandPalette',
    title: 'Command palette',
    surface: 'all',
    allowInEditable: true,
  },
  {
    id: 'settings',
    commandId: 'settings.open',
    action: 'openSettings',
    labelId: 'settings',
    title: 'Open settings',
    surface: 'all',
    allowInEditable: true,
  },
  {
    id: 'openProject',
    commandId: 'project.open',
    action: 'openProject',
    labelId: 'openProject',
    title: 'Open project',
    surface: 'all',
    allowInEditable: true,
  },
  {
    id: 'newStory',
    commandId: 'story.create',
    action: 'newStory',
    labelId: 'newStory',
    title: 'Create story',
    surface: 'all',
    allowInEditable: true,
  },
  {
    id: 'newChapter',
    commandId: 'chapter.create',
    action: 'newChapter',
    labelId: 'newChapter',
    title: 'Create chapter',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'save',
    commandId: 'document.save',
    action: 'save',
    labelId: 'save',
    title: 'Save document',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'saveAll',
    commandId: 'document.saveAll',
    action: 'saveAll',
    labelId: 'saveAll',
    title: 'Save all documents',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'find',
    commandId: 'document.find',
    action: 'find',
    labelId: 'find',
    title: 'Find in chapter',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'findProject',
    commandId: 'search.query',
    action: 'findProject',
    labelId: 'findProject',
    title: 'Find in project',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'nextTab',
    commandId: 'document.nextTab',
    action: 'nextTab',
    labelId: 'nextTab',
    title: 'Next document tab',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'previousTab',
    commandId: 'document.previousTab',
    action: 'prevTab',
    labelId: 'previousTab',
    title: 'Previous document tab',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'closeTab',
    commandId: 'document.closeTab',
    action: 'closeTab',
    labelId: 'closeTab',
    title: 'Close document tab',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'focusMode',
    commandId: 'workspace.focusMode',
    action: 'focusMode',
    labelId: 'focusMode',
    title: 'Focus mode',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'runAudit',
    commandId: 'continuity.audit',
    action: 'runAudit',
    labelId: 'runAudit',
    title: 'Run continuity audit',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'pinContext',
    commandId: 'context.pin',
    action: 'pin',
    labelId: 'pinContext',
    title: 'Pin selected world entry',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'aiContinue',
    commandId: 'ai.assistant.continue',
    action: 'aiContinue',
    labelId: 'aiContinue',
    title: 'Continue from cursor',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'aiRewrite',
    commandId: 'ai.selection.rewrite',
    action: 'aiRewrite',
    labelId: 'aiRewrite',
    title: 'Rewrite selection',
    surface: 'workspace',
    allowInEditable: true,
  },
  {
    id: 'toggleSidebar',
    commandId: 'workspace.toggleSidebar',
    action: 'toggleSidebar',
    labelId: 'toggleSidebar',
    title: 'Toggle sidebar',
    surface: 'workspace',
  },
  {
    id: 'toggleContext',
    commandId: 'workspace.toggleContext',
    action: 'toggleContext',
    labelId: 'toggleContext',
    title: 'Toggle context panel',
    surface: 'workspace',
  },
  {
    id: 'helpShortcuts',
    commandId: 'help.shortcuts',
    action: 'help:shortcuts',
    labelId: 'helpShortcuts',
    title: 'Keyboard shortcuts',
    surface: 'all',
    allowInEditable: true,
  },
  {
    id: 'quit',
    commandId: 'app.quit',
    action: 'quit',
    labelId: 'quit',
    title: 'Quit StoryWriter',
    surface: 'all',
    allowInEditable: true,
  },
];

/**
 * Performs the list Keyboard Shortcuts operation used by the Keyboard shortcuts workflow.
 */
export function listKeyboardShortcuts({
  context,
  surface = 'workspace',
  platform = getShortcutPlatform(),
}: KeyboardShortcutLookupInput): KeyboardShortcutViewModel[] {
  return keyboardShortcutDefinitions
    .filter((definition) => definition.surface === 'all' || definition.surface === surface)
    .map((definition) => {
      const status = getWorkingMenuCommandStatus(definition.action, context);
      return {
        ...definition,
        shortcut: shortcutLabel(definition.labelId, platform),
        enabled: status.enabled !== false && !status.disabledReason,
        disabledReason: status.disabledReason,
      };
    });
}

/**
 * Performs the find Keyboard Shortcut Match operation used by the Keyboard shortcuts workflow.
 */
export function findKeyboardShortcutMatch(
  event: ShortcutEvent,
  { context, surface = 'workspace', platform = getShortcutPlatform() }: KeyboardShortcutLookupInput,
): KeyboardShortcutMatch | null {
  const editableTarget = isEditableShortcutTarget(event.target);
  const definition = keyboardShortcutDefinitions.find(
    (candidate) =>
      (candidate.surface === 'all' || candidate.surface === surface) &&
      (candidate.allowInEditable || !editableTarget) &&
      keyboardEventMatchesShortcut(event, candidate.labelId, platform),
  );

  if (!definition) return null;

  const status = getWorkingMenuCommandStatus(definition.action, context);
  return {
    definition,
    enabled: status.enabled !== false && !status.disabledReason,
    disabledReason: status.disabledReason,
  };
}

/**
 * Performs the keyboard Event Matches Shortcut operation used by the Keyboard shortcuts
 * workflow.
 */
export function keyboardEventMatchesShortcut(
  event: ShortcutKeyEvent,
  labelId: string,
  platform: ShortcutPlatform = getShortcutPlatform(),
): boolean {
  switch (labelId) {
    case 'commandPalette':
      return matchPrimary(event, platform, 'k');
    case 'settings':
      return matchPrimary(event, platform, ',');
    case 'openProject':
      return matchPrimary(event, platform, 'o');
    case 'newStory':
      return matchPrimary(event, platform, 'n');
    case 'newChapter':
      return matchPrimary(event, platform, 'n', { shift: true });
    case 'save':
      return matchPrimary(event, platform, 's');
    case 'saveAll':
      return matchPrimary(event, platform, 's', { shift: true });
    case 'find':
      return matchPrimary(event, platform, 'f');
    case 'findProject':
      return matchPrimary(event, platform, 'f', { shift: true });
    case 'focusMode':
      return matchPrimary(event, platform, '.');
    case 'runAudit':
      return matchPrimary(event, platform, 'a', { shift: true });
    case 'pinContext':
      return matchPrimary(event, platform, 'p');
    case 'aiContinue':
      return matchPrimary(event, platform, 'enter');
    case 'aiRewrite':
      return matchPrimary(event, platform, 'r');
    case 'toggleSidebar':
      return matchPrimary(event, platform, 'b');
    case 'toggleContext':
      return matchPrimary(event, platform, 'b', { alt: true });
    case 'helpShortcuts':
      return matchPrimary(event, platform, '/');
    case 'quit':
      if (platform === 'windows') return matchExact(event, 'f4', { alt: true });
      return matchPrimary(event, platform, 'q');
    case 'nextTab':
      return matchNextTab(event);
    case 'previousTab':
      return matchPreviousTab(event);
    case 'closeTab':
      return matchPrimary(event, platform, 'w');
    default:
      return false;
  }
}

/**
 * Performs the is Editable Shortcut Target operation used by the Keyboard shortcuts workflow.
 */
export function isEditableShortcutTarget(target: unknown): boolean {
  const ElementConstructor = (globalThis as { Element?: new (...args: unknown[]) => object })
    .Element;
  if (!ElementConstructor || !(target instanceof ElementConstructor)) return false;
  const element = (target as { closest: (selector: string) => unknown }).closest(
    'input, textarea, select, [contenteditable="true"], [role="textbox"]',
  );
  return !!element;
}

/**
 * Performs the match Primary operation used by the Keyboard shortcuts workflow.
 */
function matchPrimary(
  event: ShortcutKeyEvent,
  platform: ShortcutPlatform,
  key: string,
  options: { alt?: boolean; shift?: boolean } = {},
) {
  const primaryPressed =
    platform === 'mac' ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

  return (
    primaryPressed &&
    !extraModifier(event.altKey, options.alt) &&
    !extraModifier(event.shiftKey, options.shift) &&
    keyEquals(event.key, key, event.code)
  );
}

/**
 * Performs the match Exact operation used by the Keyboard shortcuts workflow.
 */
function matchExact(
  event: ShortcutKeyEvent,
  key: string,
  options: { alt?: boolean; ctrl?: boolean; meta?: boolean; shift?: boolean } = {},
) {
  return (
    !extraModifier(event.altKey, options.alt) &&
    !extraModifier(event.ctrlKey, options.ctrl) &&
    !extraModifier(event.metaKey, options.meta) &&
    !extraModifier(event.shiftKey, options.shift) &&
    keyEquals(event.key, key, event.code)
  );
}

/**
 * Performs the match Previous Tab operation used by the Keyboard shortcuts workflow.
 */
function matchPreviousTab(event: ShortcutKeyEvent) {
  const normalized = event.key.toLowerCase();
  const normalizedCode = (event.code || '').toLowerCase();
  return (
    event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    (normalized === 'iso_left_tab' ||
      ((normalized === 'tab' || normalizedCode === 'tab') && event.shiftKey))
  );
}

/**
 * Performs the match Next Tab operation used by the Keyboard shortcuts workflow.
 */
function matchNextTab(event: ShortcutKeyEvent) {
  const normalized = event.key.toLowerCase();
  const normalizedCode = (event.code || '').toLowerCase();
  return (
    event.ctrlKey &&
    !event.metaKey &&
    !event.altKey &&
    !event.shiftKey &&
    normalized !== 'iso_left_tab' &&
    (normalized === 'tab' || normalizedCode === 'tab')
  );
}

/**
 * Performs the extra Modifier operation used by the Keyboard shortcuts workflow.
 */
function extraModifier(actual: boolean, expected = false) {
  return !!actual !== expected;
}

/**
 * Performs the key Equals operation used by the Keyboard shortcuts workflow.
 */
function keyEquals(actual: string, expected: string, code?: string) {
  const normalized = actual.toLowerCase();
  const normalizedCode = (code || '').toLowerCase();
  const target = expected.toLowerCase();
  if (target === 'enter') return normalized === 'enter';
  if (target === 'tab') return normalized === 'tab' || normalizedCode === 'tab';
  if (target === 'f4') return normalized === 'f4';
  return normalized === target;
}
