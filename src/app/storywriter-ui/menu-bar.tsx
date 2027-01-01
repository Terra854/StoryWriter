/** Build Home and project menus from the same command context as the palette and shortcuts. */
import { useEffect, useRef, useState } from 'react';
import { guidePageFor } from '../../features/workspace/guide-pages';
import { getWorkingMenuCommandStatus } from '../../features/workspace/working-menu-bar.store';
import type { WorkingMenuContext } from '../../features/workspace/working-menu-bar.types';
import type { OpenDocumentTab } from '../../features/editor/multiple-document-tabs.types';
import type { StartFromHomeRecentProject } from '../../features/home/start-from-home.types';
import type {
  ProjectWorkspace,
  ProjectDocumentContent,
} from '../../features/workspace/projectWorkspace.types';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { documentTabId, worldEntryTabId } from '../../features/editor/multiple-document-tabs.store';
import { Icon } from './icons';

/** Dynamic placeholders expand to the current project inventory before display. */
interface MenuEntry {
  role?: 'recentProjects' | 'workspaceTabs' | 'worldCategories';
  divider?: boolean;
  action?: string;
  label?: string;
  shortcut?: string;
  icon?: string;
  check?: boolean;
  disabledReason?: string;
  disabled?: boolean;
  sub?: MenuEntry[];
}

/** A top-level menu is addressable independently of its displayed label. */
interface Menu {
  id: string;
  label: string;
  items: MenuEntry[];
}

/** The shell resolves the active document and model exactly once per render. */
interface MenuContext {
  recentProjects: StartFromHomeRecentProject[];
  recentProjectsError?: boolean;
  workspace?: ProjectWorkspace | null;
  activeDocument?: ProjectDocumentContent | null;
  openDocumentTabs?: OpenDocumentTab[];
  menuContext: WorkingMenuContext;
}

/** Menu navigation belongs to the bar. The shell owns all mutations and dialogs. */
interface MenuActions {
  onAction: (action: string) => void;
  onDisabled?: (message: string) => void;
}

/** Workspace menu entries only advertise implemented commands. */
const MENUS: Menu[] = [
  {
    id: 'file',
    label: 'File',
    items: [
      {
        label: 'New story…',
        shortcut: shortcutLabel('newStory'),
        icon: 'book',
        action: 'newStory',
      },
      {
        label: 'New chapter',
        shortcut: shortcutLabel('newChapter'),
        icon: 'new-file',
        action: 'newChapter',
      },
      {
        label: 'New world entry',
        icon: 'plus',
        sub: [
          { role: 'worldCategories' },
          { divider: true },
          { label: 'Manage categories…', icon: 'folder', action: 'manageCategories' },
        ],
      },
      { divider: true },
      {
        label: 'Open project…',
        shortcut: shortcutLabel('openProject'),
        icon: 'folder',
        action: 'openProject',
      },
      { label: 'Open recent', icon: 'history', sub: [{ role: 'recentProjects' }] },
      { divider: true },
      { label: 'Save', shortcut: shortcutLabel('save'), icon: 'check', action: 'save' },
      { label: 'Save all', shortcut: shortcutLabel('saveAll'), action: 'saveAll' },
      { label: 'Revision history…', icon: 'history', action: 'showRevisions' },
      { label: 'Delete document…', icon: 'x', action: 'deleteDocument' },
      { divider: true },
      {
        label: 'Import clean files…',
        icon: 'files',
        action: 'importProjectContent',
      },
      { label: 'Back up or restore…', icon: 'folder', action: 'projectBackup' },
      { label: 'Compile manuscript…', icon: 'doc', action: 'compileManuscript' },
      {
        label: 'Export project content…',
        icon: 'doc',
        action: 'exportProjectContent',
      },
      { divider: true },
      { label: 'Close project', action: 'closeProject' },
      { divider: true },
      {
        label: 'Settings…',
        shortcut: shortcutLabel('settings'),
        icon: 'gear',
        action: 'openSettings',
      },
      { label: 'Quit StoryWriter', shortcut: shortcutLabel('quit'), action: 'quit' },
    ],
  },
  {
    id: 'edit',
    label: 'Edit',
    items: [
      { label: 'Undo', shortcut: shortcutLabel('undo'), action: 'undo' },
      { label: 'Redo', shortcut: shortcutLabel('redo'), action: 'redo' },
      { divider: true },
      { label: 'Cut', shortcut: shortcutLabel('cut'), action: 'cut' },
      { label: 'Copy', shortcut: shortcutLabel('copy'), action: 'copy' },
      { label: 'Paste', shortcut: shortcutLabel('paste'), action: 'paste' },
      { label: 'Paste & match style', shortcut: shortcutLabel('pasteMatch'), action: 'pasteMatch' },
      { divider: true },
      { label: 'Find in chapter', shortcut: shortcutLabel('find'), icon: 'search', action: 'find' },
      { label: 'Find in project', shortcut: shortcutLabel('findProject'), action: 'findProject' },
      { divider: true },
      { label: 'Smart quotes', check: true, action: 'toggleSmartQuotes' },
      { label: "Em-dash on '--'", check: true, action: 'toggleEmDash' },
      { label: 'Auto-link [[wiki]]', check: true, action: 'toggleAutoLink' },
    ],
  },
  {
    id: 'view',
    label: 'View',
    items: [
      {
        label: 'Command palette…',
        shortcut: shortcutLabel('commandPalette'),
        icon: 'command',
        action: 'openPalette',
      },
      { divider: true },
      {
        label: 'Toggle sidebar',
        shortcut: shortcutLabel('toggleSidebar'),
        icon: 'files',
        action: 'toggleSidebar',
      },
      {
        label: 'Toggle context panel',
        shortcut: shortcutLabel('toggleContext'),
        action: 'toggleContext',
      },
      { label: 'Reset workspace panels', action: 'resetWorkspacePanels' },
      { label: 'Toggle status bar', action: 'toggleStatusBar' },
      { divider: true },
      { label: 'Show manuscript outline', icon: 'doc', action: 'showOutline' },
      {
        label: 'Focus mode',
        shortcut: shortcutLabel('focusMode'),
        icon: 'feather',
        action: 'focusMode',
      },
      { divider: true },
      {
        label: 'Appearance…',
        icon: 'gear',
        sub: [
          { label: 'Light theme', action: 'theme:light' },
          { label: 'Dark theme', check: true, action: 'theme:dark' },
          { label: 'Match system', action: 'theme:system' },
          { divider: true },
          { label: 'Compact density', action: 'density:compact' },
          { label: 'Comfortable density', check: true, action: 'density:comfortable' },
          { label: 'Spacious density', action: 'density:spacious' },
        ],
      },
    ],
  },
  {
    id: 'selection',
    label: 'Selection',
    items: [{ label: 'Select all', shortcut: shortcutLabel('selectAll'), action: 'selectAll' }],
  },
  {
    id: 'story',
    label: 'Story',
    items: [
      { label: 'Edit story metadata…', icon: 'edit', action: 'editStory' },
      { label: 'Rename chapter…', icon: 'edit', action: 'renameChapter' },
      { label: 'Move chapter up', icon: 'move-up', action: 'moveChapterUp' },
      { label: 'Move chapter down', icon: 'move-down', action: 'moveChapterDown' },
      { divider: true },
      {
        label: 'Pin selected entry to AI context',
        shortcut: shortcutLabel('pinContext'),
        icon: 'pin-outline',
        action: 'pin',
      },
      { label: 'Unpin selected entry', icon: 'pin', action: 'unpin' },
      { label: 'Unpin all', icon: 'pin', action: 'unpinAll' },
      { divider: true },
      {
        label: 'View world as of…',
        icon: 'timeline',
        sub: [
          { label: "Active story's era", check: true, action: 'viewEra:active' },
          { divider: true },
          { label: 'Project start', action: 'viewEra:start' },
          { label: 'Project present', action: 'viewEra:present' },
          { divider: true },
          { label: 'Custom year…', action: 'viewEra:custom' },
        ],
      },
      { label: 'Edit world timeline…', icon: 'timeline', action: 'editTimeline' },
      { label: 'Manage categories…', icon: 'folder', action: 'manageCategories' },
      { label: 'Peek selected world entry', icon: 'search', action: 'peekWorldEntry' },
      { label: 'Edit world entry details…', icon: 'doc', action: 'editWorldEntry' },
      { label: 'Delete selected world entry…', icon: 'x', action: 'deleteWorldEntry' },
      { label: 'Delete active story…', icon: 'x', action: 'deleteStory' },
      { label: 'Narrative planning…', icon: 'book', action: 'openPlanning' },
      { label: 'Editorial workspace', icon: 'feather', action: 'openEditorial' },
      { label: 'Manuscript milestones…', icon: 'history', action: 'openMilestones' },
      { label: 'Restore deleted work…', icon: 'history', action: 'restoreDeletedWork' },
      { label: 'Calendar settings…', icon: 'globe', action: 'openCalendar' },
      { divider: true },
      {
        label: 'Run continuity audit',
        shortcut: shortcutLabel('runAudit'),
        icon: 'shield',
        action: 'runAudit',
      },
    ],
  },
  {
    id: 'ai',
    label: 'AI',
    items: [
      { label: 'Ask assistant...', icon: 'sparkles', action: 'aiAsk' },
      { label: 'Review story craft…', action: 'craftReview', icon: 'feather' },
      { label: 'Custom revision…', action: 'aiCustom', icon: 'sparkles' },
      {
        label: 'Continue from cursor',
        shortcut: shortcutLabel('aiContinue'),
        icon: 'sparkles',
        action: 'aiContinue',
      },
      { label: 'Rewrite selection…', shortcut: shortcutLabel('aiRewrite'), action: 'aiRewrite' },
      { label: 'Expand selection', icon: 'plus', action: 'aiExpand' },
      { label: 'Condense selection', icon: 'min', action: 'aiCondense' },
      { divider: true },
      { label: 'Model profiles…', icon: 'sparkles', action: 'openModelProfiles' },
    ],
  },
  {
    id: 'window',
    label: 'Window',
    items: [
      { label: 'Next tab', shortcut: shortcutLabel('nextTab'), action: 'nextTab' },
      { label: 'Previous tab', shortcut: shortcutLabel('previousTab'), action: 'prevTab' },
      { label: 'Close tab', shortcut: shortcutLabel('closeTab'), action: 'closeTab' },
      { divider: true },
      { role: 'workspaceTabs' },
    ],
  },
  {
    id: 'help',
    label: 'Help',
    items: [
      { label: 'Getting started', icon: 'book', action: 'help:docs' },
      {
        label: 'Keyboard shortcuts',
        shortcut: shortcutLabel('helpShortcuts'),
        action: 'help:shortcuts',
      },
      { label: 'Accessibility basics', icon: 'info', action: 'showAccessibilityBasics' },
      { label: 'Markdown cheatsheet', action: 'help:markdown' },
      { label: 'World entry links', action: 'help:mentions' },
      { divider: true },
      { label: 'Release notes', action: 'help:release' },
      { label: 'Report an issue…', action: 'help:issue' },
      { divider: true },
      { label: 'About StoryWriter', action: 'help:about' },
    ],
  },
];

/** Route keyboard and pointer actions through the same eligibility check. */
function MenuItem({
  item,
  onClose,
  onAction,
  onDisabled,
}: MenuActions & { item: MenuEntry; onClose: () => void }) {
  const [subOpen, setSubOpen] = useState(false);
  if (item.divider) return <div className="mbar-divider" role="separator" />;
  const hasSub = !!item.sub;
  const disabled = !!item.disabled || !!item.disabledReason;
  const activateItem = (element: HTMLElement) => {
    if (disabled) {
      if (item.disabledReason) onDisabled?.(item.disabledReason);
      return;
    }
    if (!hasSub) {
      // The submenu disappears before a dialog captures its return target.
      // Use the stable Help trigger for pointer and keyboard activation.
      if (guidePageFor(item.action || '')) element.closest<HTMLElement>('.mbar-root')?.focus();
      if (item.action) onAction(item.action);
      onClose();
    } else {
      setSubOpen(true);
    }
  };
  return (
    <div
      className={'mbar-item' + (subOpen ? ' hover' : '') + (disabled ? ' disabled' : '')}
      role="menuitem"
      aria-disabled={disabled ? 'true' : 'false'}
      aria-haspopup={hasSub ? 'menu' : undefined}
      aria-expanded={hasSub ? subOpen : undefined}
      tabIndex={disabled ? -1 : 0}
      title={item.disabledReason || item.label}
      onMouseEnter={() => setSubOpen(true)}
      onMouseLeave={() => setSubOpen(false)}
      onClick={(e) => {
        e.stopPropagation();
        activateItem(e.currentTarget);
      }}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          activateItem(e.currentTarget);
        } else if (e.key === 'ArrowRight' && hasSub) {
          e.preventDefault();
          setSubOpen(true);
        } else if (e.key === 'Escape') {
          e.preventDefault();
          setSubOpen(false);
          onClose();
        }
      }}
    >
      <span className="mbar-check">{item.check && <Icon name="check" size={11} />}</span>
      <span className="mbar-icon">{item.icon && <Icon name={item.icon} size={12} />}</span>
      <span className="mbar-label">{item.label}</span>
      {item.shortcut && <span className="mbar-shortcut">{item.shortcut}</span>}
      {!item.shortcut && item.disabledReason && <span className="mbar-shortcut">Unavailable</span>}
      {hasSub && (
        <span className="mbar-arrow">
          <Icon name="chevron" size={10} style={{ transform: 'rotate(-90deg)' }} />
        </span>
      )}
      {hasSub && subOpen && (
        <div className="mbar-dropdown mbar-submenu" role="menu" aria-label={item.label}>
          {item.sub?.map((it, i) => (
            <MenuItem
              key={i}
              item={it}
              onClose={onClose}
              onAction={onAction}
              onDisabled={onDisabled}
            />
          ))}
        </div>
      )}
    </div>
  );
}

/** Use the menu root as the focus return point for keyboard-opened dialogs. */
export function MenuBar({
  onAction,
  onDisabled,
  mode,
  ...context
}: MenuActions & MenuContext & { mode?: 'home' }) {
  const [openId, setOpenId] = useState<string | null>(null);
  const ref = useRef<HTMLElement>(null);
  const menus = buildMenus(mode === 'home' ? HOME_MENUS : MENUS, context);
  useEffect(() => {
    const onDown = (e: globalThis.MouseEvent) => {
      if (ref.current && e.target instanceof window.Node && !ref.current.contains(e.target))
        setOpenId(null);
    };
    document.addEventListener('mousedown', onDown);
    return () => document.removeEventListener('mousedown', onDown);
  }, []);
  return (
    <nav className="mbar" ref={ref} role="menubar" aria-label="Application menu">
      {menus.map((m, menuIndex) => (
        <div
          key={m.id}
          className={'mbar-root' + (openId === m.id ? ' on' : '')}
          role="menuitem"
          tabIndex={0}
          aria-haspopup="menu"
          aria-expanded={openId === m.id}
          onClick={() => setOpenId((o) => (o === m.id ? null : m.id))}
          onMouseEnter={() => {
            if (openId) setOpenId(m.id);
          }}
          onKeyDown={(e) => {
            // A submenu command already handled Enter. Do not reopen its menu behind a dialog.
            if (e.defaultPrevented) return;
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              setOpenId((o) => (o === m.id ? null : m.id));
            } else if (e.key === 'ArrowRight') {
              e.preventDefault();
              setOpenId(menus[(menuIndex + 1) % menus.length].id);
            } else if (e.key === 'ArrowLeft') {
              e.preventDefault();
              setOpenId(menus[(menuIndex - 1 + menus.length) % menus.length].id);
            } else if (e.key === 'Escape') {
              e.preventDefault();
              setOpenId(null);
            }
          }}
        >
          <span className="mbar-root-label">{m.label}</span>
          {openId === m.id && (
            <div className="mbar-dropdown" role="menu" aria-label={m.label}>
              {m.items.map((it, i) => (
                <MenuItem
                  key={i}
                  item={it}
                  onClose={() => setOpenId(null)}
                  onAction={onAction}
                  onDisabled={onDisabled}
                />
              ))}
            </div>
          )}
        </div>
      ))}
    </nav>
  );
}

/** Home has no editor commands or open project assumptions. */
const HOME_MENUS: Menu[] = [
  {
    id: 'file',
    label: 'File',
    items: [
      {
        label: 'New story…',
        shortcut: shortcutLabel('newStory'),
        icon: 'book',
        action: 'newStory',
      },
      {
        label: 'Open project…',
        shortcut: shortcutLabel('openProject'),
        icon: 'folder',
        action: 'openProject',
      },
      { label: 'Open recent', icon: 'history', sub: [{ role: 'recentProjects' }] },
      { label: 'Restore project backup…', icon: 'folder', action: 'restoreProjectBackup' },
      { divider: true },
      {
        label: 'Settings…',
        shortcut: shortcutLabel('settings'),
        icon: 'gear',
        action: 'openSettings',
      },
      { label: 'Quit StoryWriter', shortcut: shortcutLabel('quit'), action: 'quit' },
    ],
  },
  {
    id: 'view',
    label: 'View',
    items: [
      {
        label: 'Command palette…',
        shortcut: shortcutLabel('commandPalette'),
        icon: 'command',
        action: 'openPalette',
      },
      { divider: true },
      {
        label: 'Appearance…',
        icon: 'gear',
        sub: [
          { label: 'Light theme', action: 'theme:light' },
          { label: 'Dark theme', check: true, action: 'theme:dark' },
          { label: 'Match system', action: 'theme:system' },
        ],
      },
    ],
  },
  {
    id: 'help',
    label: 'Help',
    items: [
      { label: 'Getting started', icon: 'book', action: 'help:docs' },
      {
        label: 'Keyboard shortcuts',
        shortcut: shortcutLabel('helpShortcuts'),
        action: 'help:shortcuts',
      },
      { label: 'Accessibility basics', icon: 'info', action: 'showAccessibilityBasics' },
      { label: 'Markdown cheatsheet', action: 'help:markdown' },
      { divider: true },
      { label: 'Release notes', action: 'help:release' },
      { label: 'Report an issue…', action: 'help:issue' },
      { divider: true },
      { label: 'About StoryWriter', action: 'help:about' },
    ],
  },
];

/** Rebuild the visible inventory from the current snapshot. */
function buildMenus(menus: Menu[], context: MenuContext): Menu[] {
  return menus.map((menu) => ({
    ...menu,
    items: buildMenuItems(menu.items, context),
  }));
}

/** Resolve nested placeholders and conditional reasons before rendering. */
function buildMenuItems(items: MenuEntry[], context: MenuContext): MenuEntry[] {
  return items.flatMap((item) => {
    if (item.role === 'recentProjects') {
      return buildMenuItems(
        buildRecentProjectItems(context.recentProjects, context.recentProjectsError),
        context,
      );
    }
    if (item.role === 'workspaceTabs') {
      return buildMenuItems(
        buildWorkspaceTabItems(context.workspace, context.activeDocument, context.openDocumentTabs),
        context,
      );
    }
    if (item.role === 'worldCategories') {
      return buildMenuItems(buildWorldCategoryMenuItems(context.workspace), context);
    }
    if (item.divider) return [item];

    const next = { ...item };
    if (next.sub) next.sub = buildMenuItems(next.sub, context);
    if (next.action) {
      const status = getWorkingMenuCommandStatus(next.action, context.menuContext);
      const disabledReason = next.disabledReason || status.disabledReason;
      next.disabledReason = disabledReason;
      next.disabled = next.disabled || status.enabled === false || !!disabledReason;
    }
    return [next];
  });
}

/** Missing folders stay manageable on Home, outside the quick-open list. */
function buildRecentProjectItems(
  recentProjects: StartFromHomeRecentProject[],
  recentProjectsError?: boolean,
): MenuEntry[] {
  const recents = (recentProjects || []).filter((project) => !project.missing).slice(0, 8);
  if (recents.length === 0) {
    if (recentProjectsError) {
      return [
        {
          label: 'Recent list unavailable',
          disabledReason: 'Retry recent projects on Home or open a folder directly.',
        },
      ];
    }
    return [{ label: 'No recent projects', action: 'openRecent:none' }];
  }

  return [
    ...recents.map((project) => ({
      label: project.name || project.root_path,
      icon: 'folder',
      action: 'openRecent:' + project.root_path,
      disabledReason: project.missing ? 'Project folder is missing.' : undefined,
    })),
  ];
}

/** Use qualified tab identities even for chapters with identical names. */
function buildWorkspaceTabItems(
  workspace: MenuContext['workspace'],
  activeDocument: MenuContext['activeDocument'],
  openDocumentTabs: OpenDocumentTab[] = [],
): MenuEntry[] {
  const activeKey = activeDocument
    ? activeDocument.story_id === 'world-entry'
      ? worldEntryTabId(activeDocument.document_id)
      : documentTabId(activeDocument.story_id, activeDocument.document_id)
    : null;
  const documents =
    openDocumentTabs.length > 0
      ? openDocumentTabs.map((tab) => ({
          key: tab.id,
          kind: tab.kind,
          story_id: tab.storyId,
          id: tab.documentId,
          title: tab.title + (tab.dirty ? ' *' : ''),
        }))
      : (workspace?.documents || []).map((document) => ({
          ...document,
          key: documentTabId(document.story_id, document.id),
          kind: 'manuscript',
        }));
  if (documents.length === 0) {
    return [{ label: 'No open documents', action: 'focusTab:none' }];
  }

  return documents.map((document) => ({
    label: document.title,
    icon: 'doc',
    check: document.key === activeKey,
    action: 'focusTab:' + document.key,
  }));
}

/** Offer category setup when the project has no categories. */
function buildWorldCategoryMenuItems(workspace: MenuContext['workspace']): MenuEntry[] {
  const categories = workspace?.world_categories || [];
  if (categories.length === 0) {
    return [{ label: 'Create category first…', icon: 'folder', action: 'manageCategories' }];
  }

  return categories.map((category) => ({
    label: category.name,
    icon: category.icon_key || 'folder',
    action: 'newEntry:' + category.id,
  }));
}
