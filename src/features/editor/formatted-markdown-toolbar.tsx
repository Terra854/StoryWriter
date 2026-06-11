/**
 * Renders the Formatted markdown toolbar interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { EditorView } from '@codemirror/view';
import type { ReactNode } from 'react';

import { runMarkdownFormattingCommand } from './formatted-markdown-editing.commands';
import type { MarkdownFormattingCommand } from './formatted-markdown-editing.types';

/**
 * Describes the Toolbar Action shape used by the Formatted markdown toolbar workflow.
 */
interface ToolbarAction {
  id: MarkdownFormattingCommand;
  icon: ReactNode;
  title: string;
  className?: string;
}

/**
 * Stores the ACTION GROUPS value used by the Formatted markdown toolbar workflow.
 */
const ACTION_GROUPS: ToolbarAction[][] = [
  [
    { id: 'heading1', icon: <span className="md-toolbar-text-icon">H1</span>, title: 'Heading 1' },
    { id: 'heading2', icon: <span className="md-toolbar-text-icon">H2</span>, title: 'Heading 2' },
    { id: 'heading3', icon: <span className="md-toolbar-text-icon">H3</span>, title: 'Heading 3' },
    { id: 'heading4', icon: <span className="md-toolbar-text-icon">H4</span>, title: 'Heading 4' },
    { id: 'heading5', icon: <span className="md-toolbar-text-icon">H5</span>, title: 'Heading 5' },
    { id: 'heading6', icon: <span className="md-toolbar-text-icon">H6</span>, title: 'Heading 6' },
  ],
  [
    { id: 'bold', icon: <span className="md-toolbar-text-icon strong">B</span>, title: 'Bold' },
    { id: 'italic', icon: <span className="md-toolbar-text-icon em">I</span>, title: 'Italic' },
    {
      id: 'strikethrough',
      icon: <span className="md-toolbar-text-icon strike">S</span>,
      title: 'Strikethrough',
    },
    {
      id: 'inlineCode',
      icon: <span className="md-toolbar-text-icon code">`</span>,
      title: 'Inline code',
    },
  ],
  [
    { id: 'bulletList', icon: <ListIcon />, title: 'Bullet list' },
    { id: 'orderedList', icon: <OrderedListIcon />, title: 'Ordered list' },
    { id: 'taskList', icon: <TaskListIcon />, title: 'Task list' },
    { id: 'quote', icon: <QuoteIcon />, title: 'Quote' },
    { id: 'link', icon: <LinkIcon />, title: 'Link' },
    {
      id: 'codeBlock',
      icon: <span className="md-toolbar-text-icon code-block">{'{ }'}</span>,
      title: 'Code block',
    },
    { id: 'sceneBreak', icon: <SceneBreakIcon />, title: 'Scene break' },
  ],
];

/**
 * Describes the Formatted Markdown Toolbar Props shape used by the Formatted markdown toolbar
 * workflow.
 */
interface FormattedMarkdownToolbarProps {
  editorView: EditorView | null;
  sourceMode: boolean;
  onSourceModeChange: (enabled: boolean) => void;
}

/**
 * Renders or coordinates Formatted Markdown Toolbar for the Formatted markdown toolbar UI
 * flow.
 */
export function FormattedMarkdownToolbar({
  editorView,
  sourceMode,
  onSourceModeChange,
}: FormattedMarkdownToolbarProps) {
  const runCommand = (command: MarkdownFormattingCommand) => {
    runMarkdownFormattingCommand(editorView, command);
  };

  return (
    <div
      className={
        'formatted-markdown-toolbar-shell ' + (sourceMode ? 'is-source-mode' : 'is-formatted-mode')
      }
      data-mode={sourceMode ? 'markdown' : 'formatted'}
    >
      <div className="formatted-markdown-toolbar" role="toolbar" aria-label="Markdown formatting">
        {ACTION_GROUPS.map((group, groupIndex) => (
          <div key={`format-group-${groupIndex}`} className="formatted-markdown-toolbar-group">
            {group.map((action) => (
              <ToolbarButton
                key={action.id}
                title={action.title}
                disabled={!editorView}
                className={action.className}
                onClick={() => runCommand(action.id)}
              >
                {action.icon}
              </ToolbarButton>
            ))}
          </div>
        ))}
        <button
          type="button"
          className={sourceMode ? 'source active' : 'source'}
          title={sourceMode ? 'Switch to formatted text' : 'Show Markdown source'}
          aria-label={sourceMode ? 'Switch to formatted text' : 'Show Markdown source'}
          aria-pressed={sourceMode}
          onMouseDown={(event) => event.preventDefault()}
          onClick={() => onSourceModeChange(!sourceMode)}
        >
          <span className="md-source-mode-main">{sourceMode ? 'MD' : 'Aa'}</span>
          <span className="md-source-mode-label">{sourceMode ? 'Markdown' : 'Formatted'}</span>
        </button>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Toolbar Button for the Formatted markdown toolbar UI flow.
 */
function ToolbarButton({
  title,
  disabled,
  className,
  onClick,
  children,
}: {
  title: string;
  disabled?: boolean;
  className?: string;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className={className}
      title={title}
      aria-label={title}
      disabled={disabled}
      onMouseDown={(event) => event.preventDefault()}
      onClick={onClick}
    >
      {children}
    </button>
  );
}

/**
 * Renders or coordinates List Icon for the Formatted markdown toolbar UI flow.
 */
function ListIcon() {
  return (
    <span className="md-toolbar-list-icon" aria-hidden="true">
      <i />
      <i />
      <i />
    </span>
  );
}

/**
 * Renders or coordinates Ordered List Icon for the Formatted markdown toolbar UI flow.
 */
function OrderedListIcon() {
  return (
    <span className="md-toolbar-ordered-icon" aria-hidden="true">
      <b>1</b>
      <b>2</b>
      <i />
      <i />
    </span>
  );
}

/**
 * Renders or coordinates Task List Icon for the Formatted markdown toolbar UI flow.
 */
function TaskListIcon() {
  return (
    <span className="md-toolbar-task-icon" aria-hidden="true">
      <b />
      <b />
      <i />
      <i />
    </span>
  );
}

/**
 * Renders or coordinates Quote Icon for the Formatted markdown toolbar UI flow.
 */
function QuoteIcon() {
  return (
    <span className="md-toolbar-quote-icon" aria-hidden="true">
      <i />
    </span>
  );
}

/**
 * Renders or coordinates Link Icon for the Formatted markdown toolbar UI flow.
 */
function LinkIcon() {
  return (
    <span className="md-toolbar-link-icon" aria-hidden="true">
      <i />
      <i />
    </span>
  );
}

/**
 * Renders or coordinates Scene Break Icon for the Formatted markdown toolbar UI flow.
 */
function SceneBreakIcon() {
  return <span className="md-toolbar-scene-icon" aria-hidden="true" />;
}
