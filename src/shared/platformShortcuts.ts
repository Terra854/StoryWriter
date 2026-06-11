/**
 * Implements Platform Shortcuts behavior for the shared frontend layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
export type ShortcutPlatform = 'mac' | 'windows' | 'linux';

/**
 * Names the Shortcut Labels contract so related code can share one typed shape.
 */
type ShortcutLabels = {
  mac: string;
  windows: string;
  linux: string;
};

/**
 * Stores the SHORTCUT LABELS value used by the Platform Shortcuts workflow.
 */
const SHORTCUT_LABELS: Record<string, ShortcutLabels> = {
  accept: { mac: '⌘↵', windows: 'Ctrl+Enter', linux: 'Ctrl+Enter' },
  aiContinue: { mac: '⌘↵', windows: 'Ctrl+Enter', linux: 'Ctrl+Enter' },
  aiRewrite: { mac: '⌘R', windows: 'Ctrl+R', linux: 'Ctrl+R' },
  closeTab: { mac: '⌘W', windows: 'Ctrl+W', linux: 'Ctrl+W' },
  commandPalette: { mac: '⌘K', windows: 'Ctrl+K', linux: 'Ctrl+K' },
  copy: { mac: '⌘C', windows: 'Ctrl+C', linux: 'Ctrl+C' },
  cut: { mac: '⌘X', windows: 'Ctrl+X', linux: 'Ctrl+X' },
  expandSelection: {
    mac: '⌃⇧→',
    windows: 'Ctrl+Shift+Right',
    linux: 'Ctrl+Shift+Right',
  },
  find: { mac: '⌘F', windows: 'Ctrl+F', linux: 'Ctrl+F' },
  findProject: { mac: '⌘⇧F', windows: 'Ctrl+Shift+F', linux: 'Ctrl+Shift+F' },
  focusMode: { mac: '⌘.', windows: 'Ctrl+.', linux: 'Ctrl+.' },
  helpShortcuts: { mac: '⌘/', windows: 'Ctrl+/', linux: 'Ctrl+/' },
  minimize: { mac: '⌘M', windows: 'Win+Down', linux: 'Super+H' },
  moveLineDown: { mac: '⌥↓', windows: 'Alt+Down', linux: 'Alt+Down' },
  moveLineUp: { mac: '⌥↑', windows: 'Alt+Up', linux: 'Alt+Up' },
  newChapter: { mac: '⌘⇧N', windows: 'Ctrl+Shift+N', linux: 'Ctrl+Shift+N' },
  newStory: { mac: '⌘N', windows: 'Ctrl+N', linux: 'Ctrl+N' },
  nextTab: { mac: '⌃Tab', windows: 'Ctrl+Tab', linux: 'Ctrl+Tab' },
  openProject: { mac: '⌘O', windows: 'Ctrl+O', linux: 'Ctrl+O' },
  paste: { mac: '⌘V', windows: 'Ctrl+V', linux: 'Ctrl+V' },
  pasteMatch: {
    mac: '⌘⇧V',
    windows: 'Ctrl+Shift+V',
    linux: 'Ctrl+Shift+V',
  },
  pinContext: { mac: '⌘P', windows: 'Ctrl+P', linux: 'Ctrl+P' },
  previousTab: {
    mac: '⌃⇧Tab',
    windows: 'Ctrl+Shift+Tab',
    linux: 'Ctrl+Shift+Tab',
  },
  quit: { mac: '⌘Q', windows: 'Alt+F4', linux: 'Ctrl+Q' },
  redo: { mac: '⌘⇧Z', windows: 'Ctrl+Y', linux: 'Ctrl+Shift+Z' },
  reject: { mac: '⌘⌫', windows: 'Ctrl+Backspace', linux: 'Ctrl+Backspace' },
  replace: { mac: '⌘⌥F', windows: 'Ctrl+H', linux: 'Ctrl+H' },
  runAudit: { mac: '⌘⇧A', windows: 'Ctrl+Shift+A', linux: 'Ctrl+Shift+A' },
  save: { mac: '⌘S', windows: 'Ctrl+S', linux: 'Ctrl+S' },
  saveAll: { mac: '⌘⇧S', windows: 'Ctrl+Shift+S', linux: 'Ctrl+Shift+S' },
  selectAll: { mac: '⌘A', windows: 'Ctrl+A', linux: 'Ctrl+A' },
  selectParagraph: {
    mac: '⌘⇧P',
    windows: 'Ctrl+Shift+P',
    linux: 'Ctrl+Shift+P',
  },
  selectSentence: {
    mac: '⌘⇧L',
    windows: 'Ctrl+Shift+L',
    linux: 'Ctrl+Shift+L',
  },
  settings: { mac: '⌘,', windows: 'Ctrl+,', linux: 'Ctrl+,' },
  shrinkSelection: {
    mac: '⌃⇧←',
    windows: 'Ctrl+Shift+Left',
    linux: 'Ctrl+Shift+Left',
  },
  splitEditor: { mac: '⌘\\', windows: 'Ctrl+\\', linux: 'Ctrl+\\' },
  toggleContext: { mac: '⌘⌥B', windows: 'Ctrl+Alt+B', linux: 'Ctrl+Alt+B' },
  toggleSidebar: { mac: '⌘B', windows: 'Ctrl+B', linux: 'Ctrl+B' },
  undo: { mac: '⌘Z', windows: 'Ctrl+Z', linux: 'Ctrl+Z' },
};

/**
 * Performs the get Shortcut Platform operation used by the Platform Shortcuts workflow.
 */
export function getShortcutPlatform(): ShortcutPlatform {
  if (typeof globalThis.navigator === 'undefined') return 'linux';

  const nav = globalThis.navigator as {
    userAgentData?: {
      platform?: string;
    };
    platform?: string;
    userAgent?: string;
  };
  const platform = `${nav.userAgentData?.platform ?? ''} ${nav.platform ?? ''} ${
    nav.userAgent ?? ''
  }`;

  if (/mac|iphone|ipad|ipod/i.test(platform)) return 'mac';
  if (/win/i.test(platform)) return 'windows';
  return 'linux';
}

/**
 * Performs the shortcut Label operation used by the Platform Shortcuts workflow.
 */
export function shortcutLabel(
  id: string,
  platform: ShortcutPlatform = getShortcutPlatform(),
): string {
  const labels = SHORTCUT_LABELS[id];
  return labels?.[platform] ?? '';
}
