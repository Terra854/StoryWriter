/**
 * Renders the Story Writer UI interface for the application shell feature. Components here
 * translate props and store state into author-facing controls.
 */
/* eslint-disable */
// @ts-nocheck
import { useOpenEditorHistory, undoScope } from '../shared/components/editor-state-cache';
import * as React from 'react';
import './theme.css';
import { ownedSceneReferences, storyAnchorYear } from '../features/editor/scene-time';
import { useSceneDefaults } from '../features/editor/scene-defaults';
import { StoryOutline } from '../features/editor/story-outline';
import { WorldLibrary } from '../features/context/world-library';
import { WorldUsage } from '../features/context/world-usage';
import { EntityMentionChoices } from '../features/context/entity-mention-choices';
import { WorldFactReview } from '../features/world/world-fact-review';
import { WorldMetadataDialog } from '../features/world/world-metadata';
import { TimelineDiagnostics } from '../features/world/timeline-events';
import type { TimelineModeProps } from '../features/world/timeline-events.types';
import { WorldStateLanes } from '../features/world/world-state-lanes';
import { FocusedEvidence } from './story-evidence';
import { useEvidenceNavigation } from './use-evidence-navigation';
import { bindEditEvidence, checkEditEvidence } from './edit-evidence';
import { useAuditFreshness } from './use-audit-freshness';
import { EditorView } from '@codemirror/view';
import { getWorkingMenuCommandStatus } from '../features/workspace/working-menu-bar.store';
import {
  buildCommandPaletteItems,
  searchCommandPaletteItems,
} from '../features/workspace/command-palette.store';
import { findKeyboardShortcutMatch } from '../features/workspace/keyboard-shortcuts.store';
import { useWorkspaceFeedback } from '../features/workspace/use-workspace-feedback';
import { FeedbackTray } from '../features/workspace/feedback-tray';
import { EditManuscriptTextView } from '../features/editor/edit-manuscript-text';
import { FormattedMarkdownToolbar } from '../features/editor/formatted-markdown-toolbar';
import { runMarkdownFormattingCommand } from '../features/editor/formatted-markdown-editing.commands';
import { activeDocumentTabAttribute } from '../features/editor/editorExtensions/multiple-document-tabs';
import { editorOffset, sourceOffset } from '../features/editor/scene-boundaries';
import { jumpToOutlineNavigationItem } from '../features/editor/editorExtensions/outline-navigation';
import { focusModeEditorAttribute } from '../features/editor/editorExtensions/focus-mode';
import { responsiveWorkspacePanelsEditorAttribute } from '../features/editor/editorExtensions/responsive-workspace-panels';
import { OutlineNavigationView } from '../features/editor/outline-navigation';
import {
  buildOutlineNavigationModel,
  outlineNavigationFeedback,
} from '../features/editor/outline-navigation.store';
import { useWorkspacePanels } from '../features/editor/use-workspace-panels';
import { buildFocusModeState } from '../features/editor/focus-mode.store';
import {
  reconcileResponsiveWorkspacePanels,
  responsivePanelModeFromWindow,
} from '../features/editor/responsive-workspace-panels.store';
import { inlineEntityLinksExtension } from '../features/context/inline-entity-links.extension';
import { EntityPeekCard } from '../features/context/entity-peek-cards';
import { buildContextBudgetAwareness } from '../features/context/context-budget-awareness.store';
import { DerivedContextPanelView } from '../features/context/context-panel-redesign';
import { buildDerivedContextPanelModel } from '../features/context/context-panel-redesign.store';
import { AssistantChatView } from '../features/ai/assistant-chat';
import { AiOperationSession, AiOperationStopped, AiPreviewCancelled } from '../features/ai/ai-operation';
import { AiOperationReview } from '../features/ai/context-selection-transparency';
import { OperationControls } from '../features/ai/operation-controls';
import { assistantAskSelectionExtension } from '../features/ai/assistant-ask-selection.extension';
import {
  askSelectionCurrent,
  askSelectionHighlight,
  captureAskSelection,
} from '../features/ai/assistant-ask-selection';
import {
  assistantErrorMessage,
  assistantConversationKey,
  assistantConversationTurnsForRequest,
  buildAssistantContextCandidates,
} from '../features/ai/assistant-chat.store';
import { InlineSelectionToolbar } from '../features/ai/inline-selection-toolbar';
import { WritingBrief } from '../features/ai/writing-brief';
import { WritingSequence } from '../features/ai/writing-sequence';
import { useWritingDrafts } from '../features/ai/writing-drafts';
import { WritingGuidePicker } from '../features/ai/writing-guides';
import { PlanningContext } from '../features/planning/context';
import { PlanningWorkspace } from '../features/planning';
import { EditorialPanel } from '../features/review/editorial-panel';
import { useReviewLibrary } from '../features/review/library';
import { reviewTarget } from '../features/review/review-target';
import { ProposalTask } from '../features/review/proposal-task';
import { useAnnotationMarks } from '../features/review/annotation-marks';
import { ManuscriptMilestones } from '../features/milestones/ManuscriptMilestones';
import { verifyMilestoneRestore } from '../features/milestones/milestone-restore';
import { CraftReview } from '../features/editorial/craft-review';
import { bindCursorInsertion } from '../features/ai/inline-suggestion-review.store';
import { inlineSuggestionReviewExtension } from '../features/ai/inline-suggestion-review.extension';
import { ReplacementReview } from '../features/ai/replacement-review';
import { joinedReview } from '../features/ai/replacement-joins';
import { bindReviewOrigin, ReviewProgress } from '../features/ai/inline-suggestion-review.progress';
import { insertionCursor } from '../features/ai/inline-suggestion-review.cursor';
import {
  reviewInlineAcceptance,
  reviewInlineRejection,
  reviseInlineProposal,
  stageInlineReview,
  resolveInlineSuggestionReview,
} from '../features/ai/inline-suggestion-review.store';
import { ContinuityAuditView } from '../features/continuity/continuity-audit';
import {
  activeContinuityIssues as activeContinuityIssuesForDisplay,
  buildContinuityAuditInput,
  continuityAuditIssueCounts,
  continuityIssuesFromResponse,
} from '../features/continuity/continuity-audit.store';
import {
  buildInlineContinuityWarnings,
  inlineContinuityWarningByIssueId,
} from '../features/continuity/inline-continuity-warnings.store';
import { inlineContinuityWarningsExtension } from '../features/continuity/inline-continuity-warnings.extension';
import { InlineContinuityWarningSummary } from '../features/continuity/inline-continuity-warnings';
import { RevisionHistoryView } from '../features/revisions/revision-history';
import {
  revisionPreviewInlineSuggestion,
  revisionTargetFromDocument,
} from '../features/revisions/revision-history.store';
import { ScenePolicyFields } from '../features/search/scene-policy';
import { TimeOrderField } from '../features/world/time-order-field';
import { validOrder } from '../features/world/chronology';
import { responseEvidence } from '../features/search/story-memory.types';
import { EditorPositionScope } from '../shared/components/editor-position';
import { useActivity } from '../features/workspace/activity';
import { ChapterFind } from '../features/search/chapter-find';
import { ProjectSearchPanel } from '../features/search/project-search';
import {
  defaultSelectionInstruction,
  sourceSelectionRange,
  selectionHasText,
  suggestionFromResponse,
} from '../features/ai/selection-ai-actions.store';
import { UnsavedChangeIndicatorView } from '../features/editor/unsaved-change-indicators';
import { DeletedWorkDialog } from '../features/editor/deleted-work';
import { deletionBlocked, deletionWarning } from '../features/editor/deleted-work.store';
import { buildUnsavedChangeIndicator } from '../features/editor/unsaved-change-indicators.store';
import { shortcutLabel } from '../shared/platformShortcuts';
import { Icon } from './storywriter-ui/icons';
import { HomeScreen } from './storywriter-ui/home';
import { guidePageFor } from '../features/workspace/guide-pages';
import {
  TweakButton,
  TweakColor,
  TweakNumber,
  TweakRadio,
  TweakRow,
  TweakSection,
  TweakSelect,
  TweakSlider,
  TweakText,
  TweakToggle,
  TweaksPanel,
  useTweaks,
} from './storywriter-ui/tweaks';
import {
  SettingsModal,
  applySettingsValues,
  loadSettingsValues,
  tweaksFromSettings,
  updateStoredSettingsValues,
} from './storywriter-ui/settings';
import { ACCENT_OPTIONS, PALETTE_OPTIONS, applyTweaks } from './storywriter-ui/workspaceTheme';
import {
  hasUsableModelProfile,
  modelProfileIsUsable,
} from '../features/ai/model-connection-profiles.store';
import {
  ProjectContentExportDialog,
  ProjectContentImportDialog,
} from '../features/import-export/project-content';
import { CompileManuscriptDialog } from '../features/import-export/compile-manuscript';
import { ProjectBackupDialog } from '../features/workspace/project-backup';
import { useDailyBackup } from '../features/workspace/daily-backup';
import { buildDestructiveActionConfirmation } from '../features/workspace/confirm-destructive-actions.store';
import { formatRecoverableError } from '../features/workspace/error-recovery.store';
import { workspaceEmptyState } from '../features/workspace/empty-states.store';
import { AuthorGuide } from '../features/workspace/author-guide';
import { composingKey, routeModalKey, useDialogFocus } from '../features/workspace/shortcut-boundary';
import {
  DEFAULT_CALENDAR_CONFIGURATION,
  calendarPreviewLabel,
  formatCalendarYear,
  normalizeCalendarConfiguration,
} from '../features/world/calendar-configuration.store';
import { reviewedLibrary } from '../features/world/library-guard';
import {
  normalizeTimelineEventDraft,
  sortTimelineEvents,
} from '../features/world/timeline-events.store';

const { useState, useEffect, useRef, useMemo } = React;
/**
 * Stores the EMPTY WORLD ENTRIES value used by the Story Writer UI workflow.
 */
const EMPTY_WORLD_ENTRIES = [];
/**
 * Stores the EMPTY CATEGORIES value used by the Story Writer UI workflow.
 */
const EMPTY_CATEGORIES = [];
/**
 * Stores the EMPTY PROJECT STORIES value used by the Story Writer UI workflow.
 */
const EMPTY_PROJECT_STORIES = [];
/**
 * Stores the EMPTY WORLD TIMELINE value used by the Story Writer UI workflow.
 */
const EMPTY_WORLD_TIMELINE = [];
/**
 * Stores the EMPTY OUTLINE value used by the Story Writer UI workflow.
 */
const EMPTY_OUTLINE = [];
/**
 * Stores the EMPTY PINNED ENTRIES value used by the Story Writer UI workflow.
 */
const EMPTY_PINNED_ENTRIES = [];
/**
 * Stores the EMPTY WARNINGS value used by the Story Writer UI workflow.
 */
const EMPTY_WARNINGS = [];
/**
 * Stores the EMPTY CHAT value used by the Story Writer UI workflow.
 */
const EMPTY_CHAT = [];
/**
 * Stores the EMPTY ENTRY BY ID value used by the Story Writer UI workflow.
 */
const EMPTY_ENTRY_BY_ID = {};
/**
 * Stores the DEFAULT PROJECT value used by the Story Writer UI workflow.
 */
const DEFAULT_PROJECT = {
  name: 'No project',
  calendar: {
    eraName: 'Default era',
    yearPrefix: 'Year',
    yearSuffix: '',
    daysPerYear: 365,
    monthsPerYear: 12,
    monthNames: ['January'],
    presentYear: new Date().getFullYear(),
  },
};
/**
 * Stores the CATEGORIES value used by the Story Writer UI workflow.
 */
const CATEGORIES = EMPTY_CATEGORIES;
/**
 * Stores the CHAT value used by the Story Writer UI workflow.
 */
const CHAT = EMPTY_CHAT;
/**
 * Stores the ENTRIES value used by the Story Writer UI workflow.
 */
const ENTRIES = EMPTY_WORLD_ENTRIES;
/**
 * Stores the ENTRY BY ID value used by the Story Writer UI workflow.
 */
const ENTRY_BY_ID = EMPTY_ENTRY_BY_ID;
/**
 * Stores the OUTLINE value used by the Story Writer UI workflow.
 */
const OUTLINE = EMPTY_OUTLINE;
/**
 * Stores the PINNED ENTRIES value used by the Story Writer UI workflow.
 */
const PINNED_ENTRIES = EMPTY_PINNED_ENTRIES;
/**
 * Stores the PROJECT value used by the Story Writer UI workflow.
 */
const PROJECT = DEFAULT_PROJECT;
/**
 * Stores the STORIES value used by the Story Writer UI workflow.
 */
const STORIES = EMPTY_PROJECT_STORIES;
/**
 * Stores the WARNINGS value used by the Story Writer UI workflow.
 */
const WARNINGS = EMPTY_WARNINGS;
/**
 * Stores the WORLD TIMELINE value used by the Story Writer UI workflow.
 */
const WORLD_TIMELINE = EMPTY_WORLD_TIMELINE;
/**
 * Stores the EMPTY ASSISTANT MESSAGES value used by the Story Writer UI workflow.
 */
const EMPTY_ASSISTANT_MESSAGES = [];
/**
 * Stores the EMPTY ASSISTANT RETRIEVAL STEPS value used by the Story Writer UI workflow.
 */
const EMPTY_ASSISTANT_RETRIEVAL_STEPS = [];
/**
 * Stores the EMPTY ASSISTANT PROGRESS EVENTS value used by the Story Writer UI workflow.
 */
const EMPTY_ASSISTANT_PROGRESS_EVENTS = [];
/**
 * Stores the EMPTY ASSISTANT SESSION value used by the Story Writer UI workflow.
 */
const EMPTY_ASSISTANT_SESSION = {
  messages: EMPTY_ASSISTANT_MESSAGES,
  contextPlan: null,
  retrievalSteps: EMPTY_ASSISTANT_RETRIEVAL_STEPS,
  decomposedRewrite: null,
  progressEvents: EMPTY_ASSISTANT_PROGRESS_EVENTS,
  stagedEditsByMessageKey: {},
  modelProfileId: null,
  loading: false,
  error: null,
};

/**
 * Renders or coordinates entry Cat for the Story Writer UI UI flow.
 */
function entryCat() {
  return null;
}

/**
 * Renders or coordinates entity Warning for the Story Writer UI UI flow.
 */
function entityWarning() {
  return null;
}


/**
 * Renders or coordinates exists At for the Story Writer UI UI flow.
 */
function existsAt(entry) {
  return Boolean(entry);
}

/**
 * Renders or coordinates is Alive At for the Story Writer UI UI flow.
 */
function isAliveAt(entry) {
  return Boolean(entry);
}

/**
 * Renders or coordinates state At for the Story Writer UI UI flow.
 */
function stateAt(entry) {
  return entry?.base || {};
}

// ----- Inline entity pill -----
function EntityPill({ id, year, children, onOpenEntry, onPin }) {
  const entry = ENTRY_BY_ID[id];
  const cat = entryCat(id);
  const [peekOpen, setPeekOpen] = useState(false);
  const [peekPos, setPeekPos] = useState({ x: 0, y: 0 });
  const ref = useRef(null);
  const closeTimer = useRef(null);
  const warn = entityWarning(entry, year);

  const openPeek = () => {
    clearTimeout(closeTimer.current);
    if (!ref.current) return;
    const r = ref.current.getBoundingClientRect();
    setPeekPos({ x: r.left, y: r.bottom + 6 });
    setPeekOpen(true);
  };
  const schedClose = () => {
    closeTimer.current = setTimeout(() => setPeekOpen(false), 180);
  };

  return (
    <React.Fragment>
      <span
        ref={ref}
        className={
          'e-pill' + (warn ? ' has-warn warn-' + warn.kind : '') + (entry?.pinned ? ' pinned' : '')
        }
        onMouseEnter={openPeek}
        onMouseLeave={schedClose}
        onClick={(e) => {
          e.stopPropagation();
          openPeek();
        }}
      >
        <span className="e-pill-dot" style={{ background: cat?.accent || 'var(--accent)' }} />
        <span className="e-pill-label">{children}</span>
        {entry?.pinned && (
          <span className="e-pill-pin">
            <Icon name="pin" size={9} />
          </span>
        )}
        {warn && <span className="e-pill-warn">!</span>}
      </span>
      {peekOpen && entry && (
        <EntityPeek
          entry={entry}
          cat={cat}
          year={year}
          warn={warn}
          x={peekPos.x}
          y={peekPos.y}
          onMouseEnter={() => clearTimeout(closeTimer.current)}
          onMouseLeave={schedClose}
          onOpenEntry={() => {
            setPeekOpen(false);
            onOpenEntry && onOpenEntry(id);
          }}
          onPin={() => onPin && onPin(id)}
        />
      )}
    </React.Fragment>
  );
}

// ----- Peek card -----
function EntityPeek({
  entry,
  cat,
  year,
  warn,
  x,
  y,
  onMouseEnter,
  onMouseLeave,
  onOpenEntry,
  onPin,
}) {
  const state = stateAt(entry, year);
  const facts = Object.entries(state).filter(([k]) => k !== 'alive');
  return (
    <div
      className="e-peek"
      style={{ left: x, top: y }}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
    >
      <div className="e-peek-head">
        <span className="e-peek-cat" style={{ color: cat?.accent }}>
          <Icon name={cat?.icon} size={11} />
          {cat?.name}
        </span>
        <span className="e-peek-status">{entry.status}</span>
      </div>
      <div className="e-peek-name">{entry.name}</div>
      <div className="e-peek-asof">
        Canon state as of Yr {year}
        {entry.born != null ? ` · age ${year - entry.born}` : ''}
      </div>
      {warn && (
        <div className={'e-peek-warn ' + warn.kind}>
          <Icon name="info" size={11} /> {warn.message}
        </div>
      )}
      <dl className="e-peek-facts">
        {facts.map(([k, v]) => (
          <React.Fragment key={k}>
            <dt>{k}</dt>
            <dd>{String(v)}</dd>
          </React.Fragment>
        ))}
      </dl>
      <div className="e-peek-actions">
        <button onClick={onOpenEntry}>
          <Icon name="doc" size={11} /> Open entry
        </button>
        <button onClick={onPin}>
          <Icon name={entry.pinned ? 'pin' : 'pin-outline'} size={11} />{' '}
          {entry.pinned ? 'Pinned' : 'Pin to AI'}
        </button>
        <button>
          <Icon name="timeline" size={11} /> Timeline
        </button>
      </div>
    </div>
  );
}

// ----- Timeline gutter (vertical track left of manuscript) -----
function TimelineGutter({ year, scenes }) {
  const ticks = WORLD_TIMELINE;
  if (ticks.length === 0) {
    return (
      <div className="tg">
        <div className="tg-track" />
      </div>
    );
  }
  const minY = Math.min(...ticks.map((t) => t.year)) - 10;
  const maxY = Math.max(year + 5, ...ticks.map((t) => t.year));
  const range = maxY - minY;
  const pos = (y) => ((y - minY) / range) * 100;
  const nowPct = pos(year);
  return (
    <div className="tg">
      <div className="tg-track" />
      {ticks.map((t) => {
        const past = t.year < year;
        return (
          <div
            key={t.year}
            className={'tg-tick' + (past ? ' past' : ' future')}
            style={{ top: pos(t.year) + '%' }}
            title={t.label}
          >
            <span className="tg-tick-dot" />
            <span className="tg-tick-year">{t.year}</span>
            <span className="tg-tick-tip">{t.label}</span>
          </div>
        );
      })}
      <div className="tg-now" style={{ top: nowPct + '%' }}>
        <span className="tg-now-line" />
        <span className="tg-now-label">{year}</span>
      </div>
    </div>
  );
}

// ----- Status-bar continuity badge -----
function ContinuityBadge({ count, onClick }) {
  if (count === 0) {
    return (
      <button className="sb-cont ok" onClick={onClick} title="Continuity audit clean">
        <Icon name="shield" size={11} /> Canon OK
      </button>
    );
  }
  return (
    <button className="sb-cont warn" onClick={onClick} title="Continuity issues">
      <Icon name="shield" size={11} /> {count} issue{count === 1 ? '' : 's'}
    </button>
  );
}

// ----- sidebar.jsx -----
function ActivityBar({ active, onChange, warningCount, onOpenSettings, panelOpen = true }) {
  const items = [
    { id: 'files', icon: 'files', label: 'Stories' },
    { id: 'search', icon: 'search', label: 'Search' },
    {
      id: 'continuity',
      icon: 'shield',
      label: 'Continuity',
      badge: warningCount > 0 ? warningCount : null,
    },
    { id: 'timeline', icon: 'timeline', label: 'Timeline' },
    { id: 'history', icon: 'history', label: 'Revisions' },
    { id: 'planning', icon: 'book', label: 'Narrative planning' },
    { id: 'editorial', icon: 'feather', label: 'Editorial workspace' },
  ];
  return (
    <div className="activity">
      {items.map((it) => (
        <button
          key={it.id}
          className={'ab-btn' + (active === it.id ? ' active' : '')}
          onClick={() => onChange(it.id)}
          title={it.label}
          aria-label={it.label}
          aria-pressed={active === it.id}
          aria-expanded={active === it.id ? panelOpen : false}
        >
          <Icon name={it.icon} size={20} />
          {it.badge ? <span className="badge">{it.badge}</span> : null}
        </button>
      ))}
      <div className="ab-spacer" />
      <button
        className="ab-btn"
        title={`Settings (${shortcutLabel('settings')})`}
        onClick={onOpenSettings}
      >
        <Icon name="gear" size={20} />
      </button>
    </div>
  );
}

/**
 * Renders or coordinates Status Pill for the Story Writer UI UI flow.
 */
function StatusPill({ status }) {
  const cls = 'status-pill pill-' + (status === 'outline' ? 'wip' : status);
  const label =
    status === 'canon'
      ? 'Canon'
      : status === 'proposed'
        ? 'Prop'
        : status === 'draft'
          ? 'Draft'
          : status === 'outline'
            ? 'Outline'
            : status;
  return <span className={cls}>{label}</span>;
}

/**
 * Renders or coordinates Chapter Row for the Story Writer UI UI flow.
 */
function ChapterRow({
  row,
  activeId,
  onActivate,
  onDelete,
  onRename,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  depth = 2,
}) {
  const isActive = row.id === activeId;
  return (
    <div
      className={
        'tree-row' +
        (isActive ? ' active' : '') +
        (row.modified ? ' dirty' : '') +
        (row.dragging ? ' dragging' : '') +
        (row.dragOver ? ' drag-over' : '')
      }
      style={{ paddingLeft: 16 + depth * 12 }}
      draggable
      data-document-row-id={row.id}
      aria-label={`Drag ${row.name}`}
      onClick={() => onActivate(row.id)}
      onDragStart={(event) => onDragStart?.(event, row)}
      onDragOver={(event) => onDragOver?.(event, row)}
      onDrop={(event) => onDrop?.(event, row)}
      onDragEnd={(event) => onDragEnd?.(event, row)}
    >
      <span className="tree-row-drag-handle" title={`Drag ${row.name} to reorder`}>
        <Icon name="grip" size={12} />
      </span>
      <Icon name="doc" size={13} />
      <button type="button" className="filename chapter-open" aria-label={`Open ${row.name}`} aria-current={isActive ? 'page' : undefined}
        onClick={(event) => {event.stopPropagation();onActivate(row.id);}}>{row.name}</button>
      {row.pinned && (
        <span className="pin-dot">
          <Icon name="pin" size={12} />
        </span>
      )}
      {row.modified && (
        <span className="modified-dot" title="Unsaved changes" aria-label="Unsaved changes" />
      )}
      {row.status && <StatusPill status={row.status} />}
      <span className="tree-row-actions">
        {onRename && (
          <button
            type="button"
            className="tree-row-action"
            title={`Rename ${row.name}`}
            aria-label={`Rename ${row.name}`}
            onClick={(event) => {
              event.stopPropagation();
              onRename(row);
            }}
          >
            <Icon name="edit" size={11} />
          </button>
        )}
      </span>
      {onDelete && (
        <button
          type="button"
          className="tree-row-delete"
          title={`Delete ${row.name}`}
          aria-label={`Delete ${row.name}`}
          onClick={(event) => {
            event.stopPropagation();
            onDelete(row);
          }}
        >
          <Icon name="x" size={11} />
        </button>
      )}
    </div>
  );
}

/**
 * Renders or coordinates anchor Label for the Story Writer UI UI flow.
 */
function anchorLabel(a, cal) {
  if (a.mode === 'unknown') return { yr: '—', rel: a.note || 'unknown era' };
  if (a.mode === 'vague') return { yr: a.era || '~', rel: a.note || 'vague' };
  if (a.mode === 'relative') return { yr: fmtYear(a.year, cal), rel: a.relative };
  return {
    yr: fmtYear(a.year, cal),
    rel: a.relative,
  };
}

/**
 * Renders or coordinates Story Folder for the Story Writer UI UI flow.
 */
function StoryFolder({
  story,
  expanded,
  onToggle,
  activeId,
  onOpenChapter,
  onShowMeta,
  isViewedAs,
}) {
  const lbl = anchorLabel(story.anchor || { mode: 'unknown' }, PROJECT.calendar);
  return (
    <div className="story-folder">
      <div
        className={'story-head' + (story.active ? ' active' : '') + (isViewedAs ? ' viewing' : '')}
        onClick={onToggle}
      >
        <span className={'chev' + (expanded ? '' : ' rot')}>
          <Icon name="chevron" size={11} />
        </span>
        <Icon name="book" size={13} />
        <div className="story-meta">
          <div className="story-name">
            {story.name}
            {isViewedAs && (
              <span className="viewing-tag" title="World shown as of this story's era">
                viewing
              </span>
            )}
          </div>
          <div className="story-sub">
            <span className="kind">{story.kind}</span>
            <span className="dot-sep">·</span>
            <span className={'anchor mode-' + story.anchor.mode}>
              <Icon name={story.anchor.mode === 'unknown' ? 'info' : 'timeline'} size={9} />
              <span>{lbl.yr}</span>
              <span className="rel">{lbl.rel}</span>
            </span>
          </div>
        </div>
        <button
          className="story-meta-btn"
          onClick={(e) => {
            e.stopPropagation();
            onShowMeta(story.id);
          }}
          title="Story settings"
        >
          <Icon name="more" size={13} />
        </button>
      </div>
      {expanded &&
        story.chapters.map((ch) => (
          <ChapterRow key={ch.id} row={ch} activeId={activeId} onActivate={onOpenChapter} />
        ))}
    </div>
  );
}

/**
 * Renders or coordinates Tree Section for the Story Writer UI UI flow.
 */
function TreeSection({ title, count, children, defaultOpen = true, accent, action }) {
  const [open, setOpen] = useState(defaultOpen);
  const toggleOpen = () => setOpen((o) => !o);

  return (
    <div className="tree-section">
      <div
        className={'tree-section-head' + (open ? '' : ' collapsed')}
      >
        <button type="button" className="tree-disclosure"
          aria-expanded={open}
          onClick={toggleOpen}
        >
          <span className="chev">
            <Icon name="chevron" size={12} />
          </span>
          {accent && <span className="cat-swatch" style={{ background: accent }} />}
          <span>{title}</span>
          <span className="count">{count}</span>
        </button>
        {action && (
          <button
            className="section-action"
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              action.onClick();
            }}
            title={action.title}
            aria-label={action.title}
          >
            <Icon name={action.icon || 'plus'} size={11} />
          </button>
        )}
      </div>
      {open && <div>{children}</div>}
    </div>
  );
}

/**
 * Renders or coordinates Entry Row for the Story Writer UI UI flow.
 */
function EntryRow({
  entry,
  category,
  viewYear,
  activeId,
  onActivate,
  onDelete,
  depth = 1,
  className = '',
}) {
  const isActive = entry.id === activeId;
  const exists = existsAt(entry, viewYear);
  const alive = isAliveAt(entry, viewYear);
  const s = stateAt(entry, viewYear);

  const cls =
    'tree-row entry-row' +
    (isActive ? ' active' : '') +
    (entry.modified ? ' dirty' : '') +
    (!exists ? ' future' : '') +
    (exists && !alive ? ' dead' : '') +
    (className ? ` ${className}` : '');

  let tip = entry.name;
  if (!exists)
    tip = `${entry.name} — does not yet exist in ${PROJECT.calendar.yearPrefix} ${viewYear} (born ${entry.born})`;
  else if (!alive) tip = `${entry.name} — gone by ${PROJECT.calendar.yearPrefix} ${viewYear}`;

  return (
    <div
      className={cls}
      style={{ paddingLeft: 16 + depth * 12 }}
      onClick={() => onActivate(entry.id)}
      title={tip}
    >
      <Icon name={category?.icon || 'scroll'} size={14} />
      <button
        type="button"
        className="filename entry-open"
        aria-label={`Open ${entry.name}${entry.discoveryDetail ? ' · ' + entry.discoveryDetail : ''}`}
        title={entry.discoveryDetail ? `${entry.name} · ${entry.discoveryDetail}` : undefined}
        aria-current={isActive ? 'page' : undefined}
        onClick={(event) => {
          event.stopPropagation();
          onActivate(entry.id);
        }}
      >
        {entry.name}
        {entry.discoveryDetail && <small className="world-match" title={entry.discoveryDetail}>{entry.discoveryDetail}</small>}
      </button>
      {!exists && <span className="time-chip future-chip">soon</span>}
      {exists && !alive && <span className="time-chip dead-chip">gone</span>}
      {entry.pinned && exists && (
        <span className="pin-dot">
          <Icon name="pin" size={12} />
        </span>
      )}
      {entry.modified && (
        <span className="modified-dot" title="Unsaved changes" aria-label="Unsaved changes" />
      )}
      {entry.status && <StatusPill status={entry.status} />}
      {onDelete && (
        <button
          type="button"
          className="tree-row-delete"
          title={`Delete ${entry.name}`}
          aria-label={`Delete ${entry.name}`}
          onClick={(event) => {
            event.stopPropagation();
            onDelete(entry);
          }}
        >
          <Icon name="x" size={11} />
        </button>
      )}
    </div>
  );
}

/**
 * Renders or coordinates World Category Group for the Story Writer UI UI flow.
 */
function WorldCategoryGroup({
  category,
  items,
  total,
  viewYear,
  activeWorldEntryId,
  activeTitleByKey = new Map(),
  dirtyKeys = new Set(),
  onNewWorldEntry,
  onOpenWorldEntry,
  onDeleteWorldEntry,
}) {
  const [open, setOpen] = useState(category.defaultOpen !== false);
  const label = category.plural || category.name;
  const createLabel = `New ${category.name.toLowerCase()}`;
  const toggleOpen = () => setOpen((value) => !value);

  return (
    <div className="world-category-group" style={{ '--category-accent': category.accent }}>
      <div
        className={'world-category-head' + (open ? '' : ' collapsed')}
      >
        <button type="button" className="tree-disclosure"
          aria-expanded={open}
          onClick={toggleOpen}
        >
          <span className="chev">
            <Icon name="chevron" size={12} />
          </span>
          <span className="world-category-icon">
            <Icon name={category.icon || 'scroll'} size={13} />
          </span>
          <span className="world-category-name">{label}</span>
          <span className="world-category-count">{total ?? items.length}</span>
        </button>
        {!category.unassigned && <button
          className="world-category-action"
          type="button"
          title={createLabel}
          aria-label={createLabel}
          onClick={(event) => {
            event.stopPropagation();
            onNewWorldEntry?.(category.id);
          }}
        >
          <Icon name="plus" size={11} />
        </button>}
      </div>
      {open && (
        <div className="world-category-body">
          {items.length === 0 ? (
            <button
              className="world-empty-row"
              type="button"
              onClick={() => onNewWorldEntry?.(category.id)}
            >
              <Icon name="plus" size={12} />
              <span>{createLabel}...</span>
            </button>
          ) : (
            items.map((entry) => {
              const entryKey = `world-entry:${entry.id}`;
              return (
                <EntryRow
                  key={entry.id}
                  entry={{
                    ...entry,
                    name: activeTitleByKey.get(entryKey) || entry.name,
                    modified: dirtyKeys.has(entryKey),
                  }}
                  category={category}
                  viewYear={viewYear}
                  activeId={activeWorldEntryId}
                  onActivate={onOpenWorldEntry}
                  onDelete={onDeleteWorldEntry}
                  depth={0}
                  className="world-entry-row"
                />
              );
            })
          )}
        </div>
      )}
    </div>
  );
}

/**
 * Renders or coordinates Time Scope for the Story Writer UI UI flow.
 */
function TimeScope({
  viewYear,
  setViewYear,
  sourceStory,
  calendar = PROJECT.calendar,
  events = WORLD_TIMELINE,
  stories = STORIES,
}) {
  const cal = calendar;
  const storyAnchors = (stories || [])
    .map((story) => ({ ...story, anchorYear: storyAnchorYear(story,events) }))
    .filter((story) => Number.isFinite(story.anchorYear))
    .sort((a, b) => a.anchorYear - b.anchorYear);
  // Only exact dates can become timeline ticks or advance the author's viewed year.
  const timelineEvents = uiTimelineEventsFromWorkspace(events).filter(event => event.dateMode === 'exact');
  const timelineYears = [
    ...timelineEvents.map((event) => event.year).filter(Number.isFinite),
    ...storyAnchors.map((story) => story.anchorYear),
    cal.presentYear,
  ];
  const minYear = Math.min(...timelineYears);
  const maxYear = Math.max(...timelineYears);
  const range = Math.max(1, maxYear - minYear);
  const pct = (year) => Math.max(0, Math.min(100, ((year - minYear) / range) * 100));
  if (timelineEvents.length === 0 && storyAnchors.length === 0) {
    return (
      <div className="time-scope">
        <div className="ts-row">
          <Icon name="timeline" size={12} />
          <span className="ts-label">Workspace</span>
          <span className="ts-year">empty</span>
        </div>
        <div className="ts-track empty-track" />
      </div>
    );
  }
  return (
    <div className="time-scope">
      <div className="ts-row">
        <Icon name="timeline" size={12} />
        <span className="ts-label">World as of</span>
        <span className="ts-year">{fmtYear(viewYear, cal)}</span>
        {sourceStory && (
          <span className="ts-source">
            following <strong>{sourceStory.name}</strong>
          </span>
        )}
      </div>
      <div className="ts-track">
        {timelineEvents.map((ev) => {
          if (!Number.isFinite(ev.year)) return null;
          return (
            <div
              key={ev.id || ev.title}
              className={'ts-evt' + (ev.year <= viewYear ? ' past' : '')}
              style={{ left: `${pct(ev.year)}%` }}
              title={`${fmtYear(ev.year, cal)}${ev.orderLabel} · ${ev.label}`}
            >
              <span className="ts-evt-dot" />
            </div>
          );
        })}
        {storyAnchors.map((s) => {
          const sel = s.anchorYear === viewYear;
          return (
            <button
              key={s.id}
              className={'ts-story' + (sel ? ' on' : '')}
              style={{ left: `${pct(s.anchorYear)}%` }}
              onClick={() => setViewYear(s.anchorYear)}
              title={`View world as of ${s.name} (${fmtYear(s.anchorYear, cal)})`}
            >
              <Icon name="book" size={9} />
            </button>
          );
        })}
        <div className="ts-cursor" style={{ left: `${pct(viewYear)}%` }} />
      </div>
    </div>
  );
}

/**
 * Renders or coordinates project Document Key for the Story Writer UI UI flow.
 */
function projectDocumentKey(storyId, documentId) {
  return `${storyId || 'story'}:${documentId || 'document'}`;
}

/**
 * Renders or coordinates parse Project Document Key for the Story Writer UI UI flow.
 */
function parseProjectDocumentKey(key) {
  const [storyId, ...documentParts] = String(key || '').split(':');
  return { storyId, documentId: documentParts.join(':') };
}

/**
 * Renders or coordinates ui Calendar From Workspace for the Story Writer UI UI flow.
 */
function uiCalendarFromWorkspace(calendar) {
  const normalized = normalizeCalendarConfiguration(calendar || DEFAULT_CALENDAR_CONFIGURATION);
  return {
    eraName: normalized.era_name,
    yearPrefix: normalized.year_prefix,
    yearSuffix: normalized.year_suffix,
    daysPerYear: normalized.days_per_year,
    monthsPerYear: Math.max(1, normalized.month_names.length || 12),
    monthNames: normalized.month_names,
    presentYear: normalized.present_year,
    displayFormat: normalized.display_format,
  };
}

/**
 * Renders or coordinates workspace Calendar From Ui for the Story Writer UI UI flow.
 */
function workspaceCalendarFromUi(calendar) {
  return normalizeCalendarConfiguration({
    era_name: calendar.eraName,
    year_prefix: calendar.yearPrefix,
    year_suffix: calendar.yearSuffix,
    present_year: calendar.presentYear,
    month_names: calendar.monthNames || [],
    days_per_year: calendar.daysPerYear,
    display_format: calendar.displayFormat || 'year',
  });
}

/**
 * Renders or coordinates ui Timeline Events From Workspace for the Story Writer UI UI flow.
 */
function uiTimelineEventsFromWorkspace(events) {
  return sortTimelineEvents(events || []).map((event) => ({
    id: event.id,
    title: event.title,
    label: event.title,
    description: event.description || '',
    dateMode: event.date_mode || 'exact',
    year: event.year,
    timeOrder: event.time_order ?? null,
    orderLabel: event.time_order == null ? '' : ' · order ' + event.time_order,
    tags: event.tags || [],
    source: event,
  }));
}

/**
 * Renders or coordinates ui Category From Workspace for the Story Writer UI UI flow.
 */
function uiCategoryFromWorkspace(category) {
  return {
    id: category.id,
    name: category.name,
    plural: category.plural_name,
    icon: category.icon_key,
    accent: category.accent_color,
    defaultOpen: category.default_open,
  };
}

/**
 * Renders or coordinates ui Entry From Workspace for the Story Writer UI UI flow.
 */
function uiEntryFromWorkspace(entry) {
  return {
    id: entry.id,
    categoryId: entry.category_id,
    name: entry.name,
    aliases: entry.aliases ?? [],
    status: entry.status,
    summary: entry.summary,
    pinned: entry.pinned,
  };
}

/**
 * Renders or coordinates workspace Category From Ui for the Story Writer UI UI flow.
 */
function workspaceCategoryFromUi(category) {
  return {
    id: category.id,
    name: category.name,
    plural_name: category.plural,
    icon_key: category.icon,
    accent_color: category.accent,
    default_open: category.defaultOpen !== false,
  };
}

/**
 * Renders or coordinates Project Sidebar for the Story Writer UI UI flow.
 */
function ProjectSidebar({
  workspace,
  activeFileId,
  activeDocumentTitle,
  documentDirty,
  activeTitleByKey = new Map(),
  dirtyKeys = new Set(),
  activeWorldEntryId,
  onOpenFile,
  onNewStory,
  onNewChapter,
  onEditStory,
  onDeleteDocument,
  onRenameDocument,
  onReorderDocument,
  onManageCategories,
  onAddWorldCategory,
  onNewWorldEntry,
  onOpenWorldEntry,
  onDeleteStory,
  onDeleteWorldEntry,
  viewYear,
  setViewYear,
  viewSource,
  calendar,
  timelineEvents,
  outlineModel,
  onStoryOutline,
  onOutlineJump,
}) {
  const stories = workspace?.stories || [];
  const documents = workspace?.documents || [];
  const worldCategories = workspace?.world_categories || [];
  const worldEntries = workspace?.world_entries || [];
  const storyIds = stories.map((story) => story.id).join('|');
  const [expandedStories, setExpandedStories] = useState({});
  const [draggedDocument, setDraggedDocument] = useState(null);
  const [dragOverDocumentKey, setDragOverDocumentKey] = useState(null);
  const activeStoryId = workspace?.active_story_id || stories[0]?.id || null;

  useEffect(() => {
    setExpandedStories((previous) => {
      let changed = false;
      const next = { ...previous };
      stories.forEach((story) => {
        if (!(story.id in next)) {
          next[story.id] = true;
          changed = true;
        }
      });
      Object.keys(next).forEach((storyId) => {
        if (!stories.some((story) => story.id === storyId)) {
          delete next[storyId];
          changed = true;
        }
      });
      if (workspace?.active_story_id && next[workspace.active_story_id] !== true) {
        next[workspace.active_story_id] = true;
        changed = true;
      }
      return changed ? next : previous;
    });
  }, [stories, storyIds, workspace?.active_story_id]);

  const toggleStory = (storyId) => {
    setExpandedStories((previous) => ({ ...previous, [storyId]: previous[storyId] === false }));
  };

  const openNewChapterForStory = (storyId) => {
    if (!storyId) return;
    setExpandedStories((previous) => ({ ...previous, [storyId]: true }));
    onNewChapter?.(storyId);
  };
  const requestDeleteStory = (story) => {
    if (!story || !onDeleteStory) return;
    onDeleteStory(story.id);
  };
  const requestEditStory = (story) => {
    if (!story || !onEditStory) return;
    onEditStory(story.id);
  };
  const requestDeleteWorldEntry = (entry) => {
    if (!entry || !onDeleteWorldEntry) return;
    onDeleteWorldEntry(entry.id);
  };
  const requestDeleteDocument = (row) => {
    if (!row || !onDeleteDocument) return;
    onDeleteDocument(row.storyId, row.documentId);
  };
  const requestRenameDocument = (row) => {
    if (!row || !onRenameDocument) return;
    onRenameDocument(row.storyId, row.documentId);
  };
  const clearDocumentDrag = () => {
    setDraggedDocument(null);
    setDragOverDocumentKey(null);
  };
  const startDocumentDrag = (event, row) => {
    if (!row) return;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', row.id);
    }
    setDraggedDocument({ storyId: row.storyId, documentId: row.documentId, id: row.id });
  };
  const dragOverDocument = (event, row) => {
    if (!draggedDocument || !row || draggedDocument.storyId !== row.storyId) return;
    if (draggedDocument.documentId === row.documentId) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    setDragOverDocumentKey(row.id);
  };
  const dropDocument = (event, row) => {
    if (!draggedDocument || !row || draggedDocument.storyId !== row.storyId) {
      clearDocumentDrag();
      return;
    }
    event.preventDefault();
    if (draggedDocument.documentId !== row.documentId) {
      onReorderDocument?.(row.storyId, draggedDocument.documentId, row.documentId);
    }
    clearDocumentDrag();
  };
  const storyEmptyState = workspaceEmptyState('stories');
  const storyDocumentsEmptyState = workspaceEmptyState('storyDocuments');
  const worldCategoriesEmptyState = workspaceEmptyState('worldCategories');
  const worldEntriesEmptyState = workspaceEmptyState('worldEntries');

  return (
    <aside className="sidebar">
      <div className="sidebar-head">
        <div>
          <h3>{workspace?.project_name || 'Project'}</h3>
          <div className="project-sub">
            Local project · {documents.length} document{documents.length === 1 ? '' : 's'}
          </div>
        </div>
        <div className="h-actions">
          <button
            title={activeStoryId ? 'New chapter' : 'Create a story before adding chapters'}
            aria-label="New chapter in active story"
            disabled={!activeStoryId}
            onClick={() => openNewChapterForStory(activeStoryId)}
          >
            <Icon name="new-file" size={14} />
          </button>
          <button title="New story" onClick={onNewStory}>
            <Icon name="plus" size={14} />
          </button>
          <button title="Project files are stored on disk">
            <Icon name="folder" size={14} />
          </button>
          <button title="More">
            <Icon name="more" size={14} />
          </button>
        </div>
      </div>

      <TimeScope
        viewYear={viewYear}
        setViewYear={setViewYear}
        sourceStory={viewSource}
        calendar={calendar}
        events={timelineEvents}
        stories={stories}
      />

      <div className="tree">
        <TreeSection title="STORIES" count={`${stories.length}`}>
          {stories.length === 0 && (
            <div className="tree-empty-card">
              <strong>{storyEmptyState.title}</strong>
              <span>{storyEmptyState.message}</span>
              <button type="button" className="tree-empty-action" onClick={onNewStory}>
                <Icon name="plus" size={12} />
                {storyEmptyState.actionLabel}
              </button>
            </div>
          )}
          {stories.map((story) => (
            <div key={story.id} className="story-folder">
              <div
                className={
                  'story-head' + (story.id === workspace?.active_story_id ? ' active' : '')
                }
              >
                <button type="button" className="tree-disclosure"
                  aria-expanded={expandedStories[story.id] !== false}
                  onClick={() => toggleStory(story.id)}
                >
                  <span className={'chev' + (expandedStories[story.id] === false ? ' rot' : '')}>
                    <Icon name="chevron" size={11} />
                  </span>
                  <Icon name="book" size={13} />
                  <span className="story-main">
                    <span className="story-title">{story.name}</span>
                    <span className="story-sub">
                      {story.kind} · {story.status}
                    </span>
                  </span>
                </button>
                <span className="story-row-actions">
                  {onEditStory && (
                    <button
                      className="story-meta-btn"
                      type="button"
                      title={`Edit ${story.name}`}
                      aria-label={`Edit ${story.name}`}
                      onClick={(event) => {
                        event.stopPropagation();
                        requestEditStory(story);
                      }}
                    >
                      <Icon name="edit" size={12} />
                    </button>
                  )}
                  {onDeleteStory && (
                    <button
                      className="story-meta-btn story-delete-btn"
                      type="button"
                      title={`Delete ${story.name}`}
                      aria-label={`Delete ${story.name}`}
                      onClick={(event) => {
                        event.stopPropagation();
                        requestDeleteStory(story);
                      }}
                    >
                      <Icon name="x" size={12} />
                    </button>
                  )}
                </span>
              </div>
              {expandedStories[story.id] !== false &&
                documents
                  .filter((doc) => doc.story_id === story.id)
                  .slice()
                  .sort((left, right) => left.display_order - right.display_order)
                  .map((doc) => {
                    const documentKey = projectDocumentKey(doc.story_id, doc.id);
                    const isActiveDocument = documentKey === activeFileId;
                    return (
                      <ChapterRow
                        key={documentKey}
                        row={{
                          id: documentKey,
                          storyId: doc.story_id,
                          documentId: doc.id,
                          name:
                            activeTitleByKey.get(documentKey) ||
                            (isActiveDocument ? activeDocumentTitle : doc.title),
                          status: doc.status,
                          modified:
                            dirtyKeys.has(documentKey) || (isActiveDocument && documentDirty),
                          words: doc.word_count,
                          scenes: doc.scene_count,
                          dragging: draggedDocument?.id === documentKey,
                          dragOver: dragOverDocumentKey === documentKey,
                        }}
                        activeId={activeFileId}
                        onActivate={onOpenFile}
                        onDelete={requestDeleteDocument}
                        onRename={requestRenameDocument}
                        onDragStart={startDocumentDrag}
                        onDragOver={dragOverDocument}
                        onDrop={dropDocument}
                        onDragEnd={clearDocumentDrag}
                      />
                    );
                  })}
              {expandedStories[story.id] !== false &&
                documents.filter((doc) => doc.story_id === story.id).length === 0 && (
                  <div className="tree-empty-card compact">
                    <strong>{storyDocumentsEmptyState.title}</strong>
                    <span>{storyDocumentsEmptyState.message}</span>
                  </div>
                )}
              {expandedStories[story.id] !== false && (
                <button
                  className="new-chapter-row"
                  aria-label={`New chapter in ${story.name}`}
                  onClick={() => openNewChapterForStory(story.id)}
                >
                  <Icon name="new-file" size={12} />
                  <span>New chapter...</span>
                </button>
              )}
            </div>
          ))}
          <button className="new-story-row" onClick={onNewStory}>
            <Icon name="plus" size={12} />
            <span>New story…</span>
          </button>
        </TreeSection>

        <TreeSection
          title="WORLD"
          count={`${worldEntries.length}`}
          action={{ title: 'Manage categories', icon: 'more', onClick: onManageCategories }}
        >
          <div className="world-tree">
            {worldCategories.length === 0 && worldEntries.length === 0 && (
              <div className="world-empty-note">
                <Icon name="info" size={13} />
                <span>{worldCategoriesEmptyState.message}</span>
              </div>
            )}
            <WorldLibrary
              key={JSON.stringify([workspace?.project_id, workspace?.root_path, workspace?.resolved_root])}
              entries={worldEntries}
              categories={worldCategories}
              titles={activeTitleByKey}
              renderGroup={({ category, rows, total }, filtering) => (
                <WorldCategoryGroup
                  key={JSON.stringify([category?.id, filtering])}
                  category={{
                    ...(category ? uiCategoryFromWorkspace(category) : { name: 'Unassigned', unassigned: true }),
                    ...(filtering ? { defaultOpen: true } : {}),
                  }}
                  items={rows.map(({ entry, detail }) => ({
                    ...uiEntryFromWorkspace(entry), discoveryDetail: detail,
                  }))}
                  total={total}
                  viewYear={viewYear}
                  activeWorldEntryId={activeWorldEntryId}
                  activeTitleByKey={activeTitleByKey}
                  dirtyKeys={dirtyKeys}
                  onNewWorldEntry={onNewWorldEntry}
                  onOpenWorldEntry={onOpenWorldEntry}
                  onDeleteWorldEntry={requestDeleteWorldEntry}
                />
              )}
            />
            {worldCategories.length > 0 && worldEntries.length === 0 && (
              <div className="world-empty-note">
                <Icon name="info" size={13} />
                <span>{worldEntriesEmptyState.message}</span>
              </div>
            )}
            <button className="add-category-row" type="button" onClick={onAddWorldCategory}>
              <Icon name="plus" size={12} />
              <span>Add category…</span>
            </button>
          </div>
        </TreeSection>
      </div>
      <OutlineNavigationView onStory={onStoryOutline} model={outlineModel} onJump={onOutlineJump} />
    </aside>
  );
}

/**
 * Renders or coordinates Sidebar for the Story Writer UI UI flow.
 */
function Sidebar({
  activeFileId,
  activeDocumentTitle,
  documentDirty,
  activeTitleByKey,
  dirtyKeys,
  activeWorldEntryId,
  onOpenFile,
  onNewStory,
  onNewChapter,
  onEditStory,
  onDeleteDocument,
  onRenameDocument,
  onReorderDocument,
  onShowStoryMeta,
  onManageCategories,
  onAddWorldCategory,
  onNewWorldEntry,
  onOpenWorldEntry,
  onDeleteStory,
  onDeleteWorldEntry,
  viewYear,
  setViewYear,
  viewSource,
  calendar,
  timelineEvents,
  workspace,
  outlineModel,
  onStoryOutline,
  onOutlineJump,
}) {
  const [expanded, setExpanded] = useState(() => {
    const m = {};
    STORIES.forEach((s) => (m[s.id] = !!s.active));
    return m;
  });

  if (workspace) {
    return (
      <ProjectSidebar
        workspace={workspace}
        activeFileId={activeFileId}
        activeDocumentTitle={activeDocumentTitle}
        documentDirty={documentDirty}
        activeTitleByKey={activeTitleByKey}
        dirtyKeys={dirtyKeys}
        activeWorldEntryId={activeWorldEntryId}
        onOpenFile={onOpenFile}
        onNewStory={onNewStory}
        onNewChapter={onNewChapter}
        onEditStory={onEditStory}
        onDeleteDocument={onDeleteDocument}
        onRenameDocument={onRenameDocument}
        onReorderDocument={onReorderDocument}
        onManageCategories={onManageCategories}
        onAddWorldCategory={onAddWorldCategory}
        onNewWorldEntry={onNewWorldEntry}
        onOpenWorldEntry={onOpenWorldEntry}
        onDeleteStory={onDeleteStory}
        onDeleteWorldEntry={onDeleteWorldEntry}
        viewYear={viewYear}
        setViewYear={setViewYear}
        viewSource={viewSource}
        calendar={calendar}
        timelineEvents={timelineEvents}
        outlineModel={outlineModel}
        onStoryOutline={onStoryOutline}
        onOutlineJump={onOutlineJump}
      />
    );
  }

  const storyEmptyState = workspaceEmptyState('stories');
  const worldCategoriesEmptyState = workspaceEmptyState('worldCategories');

  return (
    <aside className="sidebar">
      <div className="sidebar-head">
        <div>
          <h3>No project</h3>
          <div className="project-sub">Open or create a local project</div>
        </div>
        <div className="h-actions">
          <button title="New story" onClick={onNewStory}>
            <Icon name="plus" size={14} />
          </button>
          <button title="Manage categories" onClick={onManageCategories}>
            <Icon name="folder" size={14} />
          </button>
          <button title="More">
            <Icon name="more" size={14} />
          </button>
        </div>
      </div>

      <TimeScope viewYear={viewYear} setViewYear={setViewYear} sourceStory={viewSource} />

      <div className="tree">
        <TreeSection title="STORIES" count="0">
          <div className="tree-empty-card">
            <strong>{storyEmptyState.title}</strong>
            <span>{storyEmptyState.message}</span>
          </div>
          <button className="new-story-row" onClick={onNewStory}>
            <Icon name="plus" size={12} />
            <span>New story…</span>
          </button>
        </TreeSection>

        <TreeSection
          title="WORLD"
          count="0"
          action={{ title: 'Manage categories', icon: 'more', onClick: onManageCategories }}
        >
          <div className="world-tree">
            <div className="world-empty-note">
              <Icon name="info" size={13} />
              <span>{worldCategoriesEmptyState.message}</span>
            </div>
            <button className="add-category-row" type="button" onClick={onAddWorldCategory}>
              <Icon name="plus" size={12} />
              <span>Add category…</span>
            </button>
          </div>
        </TreeSection>
      </div>

      <OutlineNavigationView model={outlineModel} onJump={onOutlineJump} />
    </aside>
  );
}

// ----- editor.jsx -----
// ----- Tabs -----
function Tabs({ tabs, activeId, onActivate, onClose }) {
  return (
    <div className="tabs">
      {tabs.map((t) => {
        const tabTitle = t.modified ? `${t.name} has unsaved changes.` : t.name;
        return (
          <div
            key={t.id}
            className={'tab' + (t.id === activeId ? ' active' : '')}
            title={tabTitle}
          >
            <button
              type="button"
              className="tab-activate"
              aria-label={tabTitle}
              aria-pressed={t.id === activeId}
              onClick={() => onActivate(t.id)}
            >
              <Icon name={t.icon || 'doc'} size={13} />
              <span className="label">{t.name}</span>
              {t.modified ? <span className="dot-modified" aria-hidden="true" /> : null}
            </button>
            <button
              type="button"
              className="close"
              aria-label={`Close ${t.name}`}
              onClick={() => onClose(t.id)}
            >
              <Icon name="x" size={12} />
            </button>
          </div>
        );
      })}
    </div>
  );
}

/**
 * Renders or coordinates Editor Toolbar for the Story Writer UI UI flow.
 */
function EditorToolbar({
  sceneLabel,
  viewpoint,
  mode,
  projectName = PROJECT.name,
  storyName = 'Story',
  documentTitle = 'No document open',
}) {
  return (
    <div className="editor-toolbar">
      <div className="breadcrumb">
        <span className="seg">{projectName}</span>
        <span className="crumb-sep">/</span>
        <span className="seg">{storyName}</span>
        <span className="crumb-sep">/</span>
        <span className="seg last">{documentTitle}</span>
        <span className="crumb-sep">·</span>
        <span className="seg">{sceneLabel}</span>
      </div>
      <div className="meta">
        {viewpoint && <div className="meta-chip">
          <span className="k">pov</span>
          <span className="v">{viewpoint}</span>
        </div>}
        <div className="meta-chip">
          <span className="k">mode</span>
          <span className="v">{mode}</span>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Suggest Bar for the Story Writer UI UI flow.
 */
function SuggestBar({ onAccept, onReject, onRevise }) {
  return (
    <div className="suggest-bar">
      <Icon name="sparkles" size={14} />
      <div className="desc">
        <strong>Changes ready.</strong> <span>Review the staged edits before applying them.</span>
      </div>
      <div className="acts">
        <button onClick={onRevise}>
          <Icon name="wand" size={12} /> Revise
        </button>
        <button onClick={onReject}>
          <Icon name="x" size={12} /> Reject
        </button>
        <button className="primary" onClick={onAccept}>
          <Icon name="check" size={12} /> Accept all
        </button>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Diff Menu for the Story Writer UI UI flow.
 */
function DiffMenu({ x, y, onAccept, onReject }) {
  return (
    <div className="diff-menu" style={{ left: x, top: y }}>
      <span className="label">Review hunk</span>
      <button className="btn accept" onClick={onAccept}>
        <Icon name="check" size={12} /> Accept{' '}
        <span className="kbd">{shortcutLabel('accept')}</span>
      </button>
      <button className="btn reject" onClick={onReject}>
        <Icon name="x" size={12} /> Reject <span className="kbd">{shortcutLabel('reject')}</span>
      </button>
      <button className="btn">
        <Icon name="more" size={12} />
      </button>
    </div>
  );
}

// E = inline entity (replaces old W wiki-link).
const E = ({ id, year, onOpenEntry, children }) => (
  <EntityPill id={id} year={year} onOpenEntry={onOpenEntry}>
    {children}
  </EntityPill>
);

/**
 * Renders or coordinates Project Paper for the Story Writer UI UI flow.
 */
function ProjectPaper({
  activeDocument,
  title,
  content,
  dirty,
  saving,
  onTitleChange,
  onContentChange,
  onHistoryDepthChange,
  onCursorPositionChange,
  worldEntries = EMPTY_WORLD_ENTRIES,
  onOpenEntry,
  onPeekEntry,
  inlineSuggestion,
  onAcceptInlineSuggestion,
  onRejectInlineSuggestion,
  assistantAskSelection,
  editorialMarks,
  continuityWarnings = [],
  selectedContinuityIssueId = null,
  onSelectContinuityIssue,
  scrollTarget,
  externalValueRevision,
  externalValueAddsToHistory,
  editorHistoryScopeKey,
  undoScopeKey,
  sourceMode,
  onSourceModeChange,
  onEditorViewChange,
  focusMode,
  responsivePanelMode,
}) {
  // Extension handlers need current callbacks without rebuilding CodeMirror plugins
  // when the shell reports a cursor position or opens a panel.
  const actions = useRef({});
  React.useLayoutEffect(() => {
    actions.current = {onOpenEntry,onPeekEntry,onAcceptInlineSuggestion,onRejectInlineSuggestion,onSelectContinuityIssue};
  });
  const documentTitle = title ?? activeDocument?.title ?? 'Chapter 1';
  const indicator = buildUnsavedChangeIndicator({
    documentId: activeDocument?.document_id || null,
    title: documentTitle,
    dirty,
    saving,
    wordCount: activeDocument?.word_count || 0,
  });
  const editorExtensions = useMemo(
    () => [
      activeDocumentTabAttribute(
        activeDocument
          ? projectDocumentKey(activeDocument.story_id, activeDocument.document_id)
          : null,
      ),
      focusModeEditorAttribute(!!focusMode),
      responsiveWorkspacePanelsEditorAttribute(responsivePanelMode || 'wide'),
      ...inlineSuggestionReviewExtension(
        inlineSuggestion,
        {
          onAccept: (...args) => actions.current.onAcceptInlineSuggestion?.(...args),
          onReject: (...args) => actions.current.onRejectInlineSuggestion?.(...args),
        },
        {
          sourceMode: !!sourceMode,
        },
      ),
      ...(editorialMarks || []),
      ...assistantAskSelectionExtension(assistantAskSelection),
      ...inlineContinuityWarningsExtension(
        activeDocument && activeDocument.story_id !== 'world-entry' ? continuityWarnings : [],
        selectedContinuityIssueId,
        (...args) => actions.current.onSelectContinuityIssue?.(...args),
      ),
      ...(activeDocument && activeDocument.story_id !== 'world-entry'
        ? inlineEntityLinksExtension(
            worldEntries,
            activeDocument.document_id,
            (target) => actions.current.onOpenEntry?.(target),
            (...args) => actions.current.onPeekEntry?.(...args),
            activeDocument.entity_links ?? [],
          )
        : []),
    ],
    [
      activeDocument?.document_id,
      activeDocument?.story_id,
      activeDocument?.entity_links,
      assistantAskSelection,
      editorialMarks,
      continuityWarnings,
      selectedContinuityIssueId,
      focusMode,
      inlineSuggestion,
      responsivePanelMode,
      sourceMode,
      worldEntries,
    ],
  );

  return (
    <div className="paper-wrap">
      <div className="paper project-paper">
        <div className="prose real-prose">
          <div className="functional-editor-head">
            <input
              className="functional-title-input"
              aria-label="Document title"
              value={documentTitle}
              onChange={(event) => onTitleChange?.(event.target.value)}
              spellCheck
            />
            <div className="h1-sub">
              <UnsavedChangeIndicatorView indicator={indicator} />
              <span className="h1-sub-separator" aria-hidden="true">
                ·
              </span>
              <span>{activeDocument?.word_count || 0} words</span>
            </div>
          </div>
          <EditManuscriptTextView
            key={activeDocument?.reloadEpoch ?? 0}
            documentKey={
              activeDocument
                ? projectDocumentKey(activeDocument.story_id, activeDocument.document_id)
                : null
            }
            value={content}
            onChange={(value) => onContentChange?.(value)}
            onHistoryDepthChange={onHistoryDepthChange}
            onCursorPositionChange={onCursorPositionChange}
            scrollTarget={scrollTarget}
            externalValueRevision={externalValueRevision}
            externalValueAddsToHistory={externalValueAddsToHistory}
            historyScopeKey={editorHistoryScopeKey}
            undoScopeKey={undoScopeKey}
            extensions={editorExtensions}
            toolbarPlacement="none"
            sourceMode={sourceMode}
            onSourceModeChange={onSourceModeChange}
            onEditorViewChange={onEditorViewChange}
          />
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Empty Project Paper for the Story Writer UI UI flow.
 */
function EmptyProjectPaper() {
  const contextEmptyState = workspaceEmptyState('context');
  return (
    <div className="paper-wrap empty-editor-wrap">
      <div className="project-empty-state">
        <Icon name="doc" size={22} />
        <div>
          <h2>No document open</h2>
          <p>{contextEmptyState.message}</p>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Paper for the Story Writer UI UI flow.
 */
function Paper({
  showDiff,
  year,
  onOpenEntry,
  activeDocument,
  title,
  content,
  dirty,
  saving,
  onTitleChange,
  onContentChange,
  onHistoryDepthChange,
  onCursorPositionChange,
  projectOpen,
  projectName,
  worldEntries = EMPTY_WORLD_ENTRIES,
  onPeekEntry,
  inlineSuggestion,
  onAcceptInlineSuggestion,
  onRejectInlineSuggestion,
  assistantAskSelection,
  editorialMarks,
  continuityWarnings,
  selectedContinuityIssueId,
  onSelectContinuityIssue,
  scrollTarget,
  externalValueRevision,
  externalValueAddsToHistory,
  editorHistoryScopeKey,
  undoScopeKey,
  sourceMode,
  onSourceModeChange,
  onEditorViewChange,
  focusMode,
  responsivePanelMode,
}) {
  if (activeDocument) {
    return (
      <ProjectPaper
        activeDocument={activeDocument}
        title={title}
        content={content}
        dirty={dirty}
        saving={saving}
        onTitleChange={onTitleChange}
        onContentChange={onContentChange}
        onHistoryDepthChange={onHistoryDepthChange}
        onCursorPositionChange={onCursorPositionChange}
        worldEntries={worldEntries}
        onOpenEntry={onOpenEntry}
        onPeekEntry={onPeekEntry}
        inlineSuggestion={inlineSuggestion}
        onAcceptInlineSuggestion={onAcceptInlineSuggestion}
        onRejectInlineSuggestion={onRejectInlineSuggestion}
        editorialMarks={editorialMarks}
        assistantAskSelection={assistantAskSelection}
        continuityWarnings={continuityWarnings}
        selectedContinuityIssueId={selectedContinuityIssueId}
        onSelectContinuityIssue={onSelectContinuityIssue}
        scrollTarget={scrollTarget}
        externalValueRevision={externalValueRevision}
        externalValueAddsToHistory={externalValueAddsToHistory}
        editorHistoryScopeKey={editorHistoryScopeKey}
        undoScopeKey={undoScopeKey}
        sourceMode={sourceMode}
        onSourceModeChange={onSourceModeChange}
        onEditorViewChange={onEditorViewChange}
        focusMode={focusMode}
        responsivePanelMode={responsivePanelMode}
      />
    );
  }

  return <EmptyProjectPaper />;
}

/**
 * Renders or coordinates Editor for the Story Writer UI UI flow.
 */
function Editor({
  sceneLabel,
  viewpoint,
  tabs,
  activeId,
  onActivate,
  onClose,
  showDiff,
  year,
  onAcceptAll,
  onRejectAll,
  onOpenEntry,
  onPeekEntry,
  projectName,
  storyName,
  activeDocument,
  documentTitle,
  documentContent,
  documentDirty,
  savingDocument,
  onDocumentTitleChange,
  onDocumentChange,
  onEditorHistoryDepthChange,
  onCursorPositionChange,
  projectOpen,
  worldEntries,
  inlineSuggestion,
  onAcceptInlineSuggestion,
  onRejectInlineSuggestion,
  onReviseInlineSuggestion,
  onSaveReviewTask,
  editorialMarks,
  assistantAskSelection,
  onCancelAssistantAskSelection,
  continuityWarnings,
  selectedContinuityIssueId,
  onSelectContinuityIssue,
  scrollTarget,
  externalValueRevision,
  externalValueAddsToHistory,
  editorHistoryScopeKey,
  undoScopeKey,
  focusMode,
  responsivePanelMode,
}) {
  const renderedDocumentTitle =
    documentTitle ??
    activeDocument?.title ??
    tabs.find((t) => t.id === activeId)?.name ??
    'No document open';
  const showProjectEditorToolbar = !projectOpen || !!activeDocument;
  const stagedEditCopy = inlineSuggestion ? stagedEditBarCopy(inlineSuggestion) : null;
  const joinWarning = inlineSuggestion?.[joinedReview]?.some((join) => join.warnings.length);
  const [markdownEditorView, setMarkdownEditorView] = useState(null);
  const [markdownSourceMode, setMarkdownSourceMode] = useState(false);

  useEffect(() => {
    setMarkdownSourceMode(false);
  }, [activeDocument?.story_id, activeDocument?.document_id, activeId]);

  return (
    <main className="editor">
      <Tabs tabs={tabs} activeId={activeId} onActivate={onActivate} onClose={onClose} />
      {activeDocument && (
        <div className="editor-format-toolbar-row">
          <FormattedMarkdownToolbar
            editorView={markdownEditorView}
            sourceMode={markdownSourceMode}
            onSourceModeChange={setMarkdownSourceMode}
          />
        </div>
      )}
      {showProjectEditorToolbar && (
        <EditorToolbar
          sceneLabel={sceneLabel}
          viewpoint={viewpoint}
          mode="manuscript"
          projectName={projectName}
          storyName={storyName}
          documentTitle={renderedDocumentTitle}
        />
      )}
      {showDiff && !activeDocument && !projectOpen && false && (
        <SuggestBar onAccept={onAcceptAll} onReject={onRejectAll} onRevise={() => {}} />
      )}
      {inlineSuggestion && activeDocument && (
        <div className="ai-staged-edit-bar" role="status" aria-live="polite">
          <div>
            <span>{stagedEditCopy.title}</span>
            <small>{joinWarning ? 'Check the highlighted text and its surroundings before accepting.' : stagedEditCopy.description}</small>
          </div>
          <div className="ai-staged-edit-actions">
            {onSaveReviewTask && inlineSuggestion.workflow !== 'revision_history' && !inlineSuggestion.auditIssues && (
              <button type="button" onClick={onSaveReviewTask}>Save as task</button>
            )}
            <button type="button" onClick={() => onRejectInlineSuggestion?.(inlineSuggestion.id)}>
              {inlineSuggestion.hunks.length > 1 ? 'Reject all' : 'Reject'}
            </button>
            {!joinWarning && (
              <button type="button" className="primary" onClick={() => onAcceptInlineSuggestion?.(inlineSuggestion.id)}>
                Accept all
              </button>
            )}
          </div>
        </div>
      )}
      {inlineSuggestion && activeDocument && (
        <ReplacementReview
          suggestion={inlineSuggestion}
          onRevise={onReviseInlineSuggestion}
          onConfirm={(hunkId) => onAcceptInlineSuggestion?.(inlineSuggestion.id, hunkId, inlineSuggestion)}
        />
      )}
      {assistantAskSelection && activeDocument && (
        <div className="ai-ask-mode-bar" role="status" aria-live="polite">
          <div>
            <span>{assistantAskSelection.invalidated ? 'Passage changed' : 'Ask mode enabled'}</span>
            <small>
              {assistantAskSelection.invalidated
                ? 'Select a passage again or exit Ask mode before sending.'
                : 'Selection only · Review the passage and choose any extra context before sending.'}
            </small>
          </div>
          <button
            type="button"
            onClick={onCancelAssistantAskSelection}
            aria-label="Exit Ask mode"
            title="Exit Ask mode"
          >
            <Icon name="x" size={13} />
          </button>
        </div>
      )}
      <Paper
        showDiff={showDiff}
        year={year}
        onOpenEntry={onOpenEntry}
        onPeekEntry={onPeekEntry}
        activeDocument={activeDocument}
        title={renderedDocumentTitle}
        content={documentContent}
        dirty={documentDirty}
        saving={savingDocument}
        onTitleChange={onDocumentTitleChange}
        onContentChange={onDocumentChange}
        onHistoryDepthChange={onEditorHistoryDepthChange}
        onCursorPositionChange={onCursorPositionChange}
        projectOpen={projectOpen}
        projectName={projectName}
        worldEntries={worldEntries}
        inlineSuggestion={inlineSuggestion}
        onAcceptInlineSuggestion={onAcceptInlineSuggestion}
        onRejectInlineSuggestion={onRejectInlineSuggestion}
        editorialMarks={editorialMarks}
        assistantAskSelection={assistantAskSelection?.invalidated ? null : assistantAskSelection}
        continuityWarnings={continuityWarnings}
        selectedContinuityIssueId={selectedContinuityIssueId}
        onSelectContinuityIssue={onSelectContinuityIssue}
        scrollTarget={scrollTarget}
        externalValueRevision={externalValueRevision}
        externalValueAddsToHistory={externalValueAddsToHistory}
        editorHistoryScopeKey={editorHistoryScopeKey}
        undoScopeKey={undoScopeKey}
        sourceMode={markdownSourceMode}
        onSourceModeChange={setMarkdownSourceMode}
        onEditorViewChange={setMarkdownEditorView}
        focusMode={focusMode}
        responsivePanelMode={responsivePanelMode}
      />
    </main>
  );
}

/**
 * Renders or coordinates staged Edit Bar Copy for the Story Writer UI UI flow.
 */
function stagedEditBarCopy(inlineSuggestion) {
  if (inlineSuggestion?.workflow === 'revision_history') {
    return {
      title: 'Revision preview ready',
      description: 'Review or edit the proposed changes in the manuscript.',
    };
  }
  if (
    String(inlineSuggestion?.title || '')
      .toLowerCase()
      .includes('continuity')
  ) {
    return {
      title: 'Continuity changes ready',
      description: 'Review or edit the proposed changes in the manuscript.',
    };
  }
  return {
    title: 'Changes ready',
    description: 'Review or edit the proposed changes in the manuscript.',
  };
}

/**
 * Renders or coordinates active Manuscript Editor View for the Story Writer UI UI flow.
 */
function activeManuscriptEditorView() {
  const editor = document.querySelector('.functional-prose-editor .cm-editor');
  if (!(editor instanceof HTMLElement)) return null;
  return EditorView.findFromDOM(editor);
}

// ----- context.jsx -----
function PinCard({ entry }) {
  return (
    <div className="pin-card">
      <div className="row1">
        <span className="pin-glyph">
          <Icon name="pin" size={12} />
        </span>
        <span className="name">{entry.name}</span>
        <span className="type">{entry.type}</span>
      </div>
      <div className="preview">{entry.preview}</div>
      <div className="meta-row">
        <span>{entry.id}</span>
        <span>·</span>
        <span>{entry.tokens} tok</span>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Context Tab for the Story Writer UI UI flow.
 */
function ContextTab() {
  const used = PINNED_ENTRIES.reduce((s, e) => s + e.tokens, 0);
  const max = 8192;
  return (
    <div>
      <div className="ctx-section">
        <div className="head">
          <h4>Context Packet</h4>
          <span className="count">
            {used}/{max} tok
          </span>
        </div>
        <div
          style={{
            height: 4,
            background: 'var(--chrome-1)',
            borderRadius: 2,
            overflow: 'hidden',
            marginBottom: 12,
          }}
        >
          <div
            style={{
              width: `${(used / max) * 100}%`,
              height: '100%',
              background:
                'linear-gradient(90deg, var(--accent), color-mix(in oklab, var(--accent) 78%, white))',
            }}
          />
        </div>
      </div>

      <div className="ctx-section">
        <div className="head">
          <h4>Pinned Entries</h4>
          <span className="count">{PINNED_ENTRIES.length}</span>
        </div>
        {PINNED_ENTRIES.map((e) => (
          <PinCard key={e.id} entry={e} />
        ))}
        <button className="add-pin">
          <Icon name="plus" size={12} /> Pin entry…
        </button>
      </div>

      <div className="ctx-section">
        <div className="head">
          <h4>Continuity</h4>
          <span className="count">{WARNINGS.length}</span>
        </div>
        {WARNINGS.map((w, i) => (
          <div
            key={i}
            className={
              'warning-card ' + (w.level === 'info' ? 'info' : w.level === 'error' ? 'error' : '')
            }
          >
            <span className="ico">
              <Icon name={w.level === 'info' ? 'info' : 'warn'} size={14} />
            </span>
            <div>
              <div className="msg">{w.message}</div>
              <div className="ref">{w.ref}</div>
            </div>
          </div>
        ))}
      </div>

      <div className="ctx-section">
        <div className="head">
          <h4>Style Fingerprint</h4>
          <span className="count">v3</span>
        </div>
        <div
          style={{
            background: 'var(--chrome-3)',
            border: '1px solid var(--border)',
            borderRadius: 6,
            padding: 10,
            fontSize: 11.5,
            color: 'var(--text-md)',
            lineHeight: 1.55,
          }}
        >
          No style fingerprint is available until a project document is open.
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates AITab for the Story Writer UI UI flow.
 */
function AITab({ onStageDiff }) {
  const [draft, setDraft] = useState('');
  const [scope, setScope] = useState('selection');
  return (
    <div className="chat">
      <div className="chat-msgs">
        {CHAT.map((m, i) => (
          <div key={i} className={'msg ' + m.who}>
            <div className="who">
              {m.who === 'ai' ? (
                <Icon name="sparkles" size={11} />
              ) : (
                <Icon name="feather" size={11} />
              )}
              {m.who === 'ai' ? 'Assistant' : 'You'}
            </div>
            <div className="bubble">{m.text}</div>
            {m.showDiffCTA && (
              <div className="actions">
                <button className="primary" onClick={onStageDiff}>
                  <Icon name="diff" size={12} /> Review changes
                </button>
                <button>
                  <Icon name="wand" size={12} /> Revise
                </button>
                <button>
                  <Icon name="x" size={12} /> Discard
                </button>
              </div>
            )}
          </div>
        ))}
      </div>

      <div className="chat-input-wrap">
        <div className="chat-input">
          <textarea
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            placeholder="Ask for a continuation, rewrite, or audit. Use @ to mention an entry, # for a scene."
          />
          <div className="chat-tools">
            <button
              className={'chat-tool' + (scope === 'selection' ? ' on' : '')}
              onClick={() => setScope('selection')}
            >
              <Icon name="square" size={11} /> Selection
            </button>
            <button
              className={'chat-tool' + (scope === 'scene' ? ' on' : '')}
              onClick={() => setScope('scene')}
            >
              <Icon name="hash" size={11} /> Scene 1
            </button>
            <button className="chat-tool" title="Mention an entry">
              <Icon name="at" size={11} />
            </button>
            <div className="spacer" />
            <button className="chat-send">
              <Icon name="send" size={11} /> Send{' '}
              <span className="kbd">{shortcutLabel('aiContinue')}</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Context Panel for the Story Writer UI UI flow.
 */
function ContextPanel({ onStageDiff, initialTab = 'ai', className = 'context' }) {
  const [tab, setTab] = useState(initialTab);
  useEffect(() => setTab(initialTab), [initialTab]);
  return (
    <aside className={className}>
      <div className="ctx-tabs">
        <button
          className={'ctx-tab' + (tab === 'ai' ? ' active' : '')}
          onClick={() => setTab('ai')}
        >
          AI
        </button>
        <button
          className={'ctx-tab' + (tab === 'context' ? ' active' : '')}
          onClick={() => setTab('context')}
        >
          Context
        </button>
        <button
          className={'ctx-tab' + (tab === 'audit' ? ' active' : '')}
          onClick={() => setTab('audit')}
        >
          Audit
        </button>
      </div>
      <div className="ctx-body">
        {tab === 'ai' && <AITab onStageDiff={onStageDiff} />}
        {tab === 'context' && <ContextTab />}
        {tab === 'audit' && (
          <div style={{ padding: 16, fontSize: 12, color: 'var(--text-md)', lineHeight: 1.6 }}>
            <div
              style={{
                fontFamily: 'var(--mono-font)',
                fontSize: 10,
                textTransform: 'uppercase',
                letterSpacing: '0.1em',
                color: 'var(--text-lo)',
                marginBottom: 8,
              }}
            >
              Continuity audit
            </div>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'auto 1fr',
                gap: '6px 12px',
                marginBottom: 16,
              }}
            >
              <span style={{ color: 'var(--info)' }}>●</span>
              <span>No audit run yet.</span>
            </div>
            <button className="add-pin" style={{ borderStyle: 'solid', color: 'var(--text-hi)' }}>
              <Icon name="shield" size={12} /> Run full continuity audit
            </button>
          </div>
        )}
      </div>
    </aside>
  );
}

// ----- chrome.jsx -----
function StatusBar({
  activeFile,
  wordCount,
  sceneCount,
  line,
  col,
  aiProfile,
  aiWorking,
  dirty,
  saving,
  continuityIssueCount = 0,
  continuityAuditRan = false,
  projectName = 'No project',
  projectOpen = false,
  theme,
  onOpenPalette,
}) {
  const indicator = buildUnsavedChangeIndicator({
    documentId: activeFile || null,
    title: activeFile || 'Untitled document',
    dirty: !!dirty,
    saving: !!saving,
    wordCount: wordCount || 0,
  });

  return (
    <footer className="statusbar">
      <div className="item project-label" title={projectName}>
        <Icon name="branch" size={12} /> <span>{projectOpen ? projectName : 'No project'}</span>
      </div>
      <div className="item" title={aiProfile
        ? aiProfile.name + ' · ' + aiProfile.model_name + ' · Last check: ' + (aiProfile.compatibility_status || 'untested')
        : 'Choose a model profile in Settings'}>
        <span className={'dot-status' + (aiWorking ? ' live' : '')} />{' '}
        {aiWorking ? 'AI active' : aiProfile ? 'AI idle' : 'No AI profile'}
      </div>
      <div className="item">
        <Icon name="shield" size={12} />{' '}
        {!continuityAuditRan
          ? 'No audit run'
          : continuityIssueCount > 0
            ? `${continuityIssueCount} issue${continuityIssueCount === 1 ? '' : 's'}`
            : 'Continuity clean'}
      </div>
      <div className="spacer" />
      <div className="item">
        <UnsavedChangeIndicatorView indicator={indicator} />
      </div>
      <div className="item">{activeFile || 'No document open'}</div>
      <div className="item">{projectOpen ? 'Project timeline' : 'No timeline'}</div>
      <div className="item">
        {wordCount.toLocaleString()} words · {sceneCount} {sceneCount === 1 ? 'scene' : 'scenes'}
      </div>
      <div className="item">
        Ln {line}, Col {col}
      </div>
      <div className="item">Markdown</div>
      <button type="button" className="item" onClick={onOpenPalette} aria-label="Open command palette">
        <Icon name="command" size={12} /> {shortcutLabel('commandPalette')}
      </button>
    </footer>
  );
}

/**
 * Renders or coordinates Command Palette for the Story Writer UI UI flow.
 */
function CommandPalette({ open, onClose, items = [], onAction = () => {}, onDisabled = () => {} }) {
  const [q, setQ] = useState('');
  const [idx, setIdx] = useState(0);
  const inputRef = useDialogFocus(open);
  const filtered = useMemo(() => searchCommandPaletteItems(items, q), [items, q]);
  const listId = 'command-palette-results';
  const activeItem = filtered[idx] || filtered[0];
  const activeOptionId = activeItem ? `command-palette-option-${activeItem.id}` : undefined;

  useEffect(() => {
    if (!open) setQ('');
  }, [open]);

  // aria-activedescendant leaves focus in the textbox. Move the result viewport too.
  React.useLayoutEffect(() => {
    if (open && activeOptionId) {
      document.getElementById(activeOptionId)?.scrollIntoView?.({ block: 'nearest' });
    }
  }, [open, activeOptionId, q]);

  useEffect(() => {
    setIdx(0);
  }, [q, items]);

  useEffect(() => {
    if (filtered.length === 0) {
      if (idx !== 0) setIdx(0);
      return;
    }
    if (idx >= filtered.length) setIdx(filtered.length - 1);
  }, [filtered.length, idx]);

  if (!open) return null;

  const runItem = (item) => {
    if (!item.enabled) {
      if (item.disabledReason) onDisabled(item.disabledReason);
      return;
    }
    onAction(item.action);
    onClose();
  };

  return (
    <div className="palette-backdrop" onClick={onClose}>
      <div
        className="palette"
        role="dialog"
        aria-modal="true"
        aria-labelledby="command-palette-title"
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id="command-palette-title" className="sr-only">
          Command palette
        </h2>
        <div className="palette-input">
          <Icon name="command" size={16} />
          <input
            ref={inputRef}
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Type a command…"
            role="combobox"
            aria-label="Search commands"
            aria-controls={listId}
            aria-expanded="true"
            aria-activedescendant={activeOptionId}
            onKeyDown={(e) => {
              if (composingKey(e.nativeEvent)) return;
              if (e.key === 'Escape') {
                e.stopPropagation();
                e.preventDefault();
                onClose();
              } else if (e.key === 'Enter' && activeItem) {
                e.preventDefault();
                runItem(activeItem);
              } else if (e.key === 'ArrowDown') {
                e.preventDefault();
                setIdx((current) => Math.min(current + 1, Math.max(filtered.length - 1, 0)));
              } else if (e.key === 'ArrowUp') {
                e.preventDefault();
                setIdx((current) => Math.max(current - 1, 0));
              } else if (e.key === 'Home') {
                e.preventDefault();
                setIdx(0);
              } else if (e.key === 'End') {
                e.preventDefault();
                setIdx(Math.max(filtered.length - 1, 0));
              }
            }}
          />
          <span style={{ fontFamily: 'var(--mono-font)', fontSize: 10, color: 'var(--text-lo)' }}>
            esc
          </span>
        </div>
        <div id={listId} className="palette-list" role="listbox" aria-label="Command results">
          {filtered.length === 0 && <div className="palette-empty">No matching commands</div>}
          {filtered.map((it, i) => {
            const showGroup = i === 0 || filtered[i - 1].group !== it.group;
            return (
              <React.Fragment key={it.id}>
                {showGroup && (
                  <div className="grp" role="presentation">
                    {it.group}
                  </div>
                )}
                <div
                  id={`command-palette-option-${it.id}`}
                  className={
                    'palette-row' + (i === idx ? ' active' : '') + (!it.enabled ? ' disabled' : '')
                  }
                  role="option"
                  aria-selected={i === idx}
                  aria-disabled={!it.enabled}
                  title={it.disabledReason || it.title}
                  onMouseEnter={() => setIdx(i)}
                  onClick={() => runItem(it)}
                >
                  <span className="icn">
                    <Icon name={paletteIconForGroup(it.group)} size={14} />
                  </span>
                  <div className="ttl">
                    {it.title}
                    <div className="sub">{it.disabledReason || it.keywords || 'Ready'}</div>
                  </div>
                  {it.shortcut && <span className="kbd">{it.shortcut}</span>}
                </div>
              </React.Fragment>
            );
          })}
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates palette Icon For Group for the Story Writer UI UI flow.
 */
function paletteIconForGroup(group) {
  switch (group) {
    case 'Project':
      return 'folder';
    case 'Document':
      return 'doc';
    case 'Search':
      return 'search';
    case 'View':
      return 'files';
    case 'AI':
      return 'sparkles';
    case 'Settings':
      return 'gear';
    case 'Help':
      return 'info';
    default:
      return 'command';
  }
}

// ----- new-story.jsx -----
const MODES = [
  { id: 'exact', label: 'Exact year', icon: 'timeline', sub: 'A specific point on the calendar' },
  {
    id: 'relative',
    label: 'Relative to event',
    icon: 'branch',
    sub: 'N years before/after a known event',
  },
  { id: 'vague', label: 'Vague era', icon: 'scroll', sub: '"Sometime in the Long Dark"' },
  {
    id: 'unknown',
    label: 'Unmoored',
    icon: 'info',
    sub: 'No anchor — the era is part of the mystery',
  },
];

/**
 * Renders or coordinates rel Years for the Story Writer UI UI flow.
 */
function relYears(d, cal) {
  if (d === 0) return 'the present';
  const unit = cal.eraName.toLowerCase().includes('cycle') ? 'cycle' : 'year';
  const u = Math.abs(d) === 1 ? unit : unit + 's';
  return `${Math.abs(d)} ${u} ${d > 0 ? 'after' : 'before'} now`;
}

/**
 * Renders or coordinates fmt Year for the Story Writer UI UI flow.
 */
function fmtYear(y, cal) {
  return [cal.yearPrefix, y === 0 ? '0' : y, cal.yearSuffix].filter(Boolean).join(' ').trim();
}

/**
 * Renders or coordinates Story Metadata Modal for the Story Writer UI UI flow.
 */
function StoryMetadataModal({ open, story, onClose, onSave }) {
  const [name, setName] = useState('');
  const [kind, setKind] = useState('Novel');
  const [status, setStatus] = useState('draft');
  const [timelineAnchor, setTimelineAnchor] = useState('');
  const [logline, setLogline] = useState('');

  useEffect(() => {
    if (!open || !story) return;
    setName(story.name || '');
    setKind(story.kind || 'novel');
    setStatus(story.status || 'draft');
    setTimelineAnchor(story.timeline_anchor || '');
    setLogline(story.logline || '');
  }, [open, story]);

  if (!open || !story) return null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="story-metadata-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(560px, 92vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="book" size={18} />
          </span>
          <h2 id="story-metadata-title">Story metadata</h2>
          <span className="sub">{story.name}</span>
        </div>
        <div className="modal-body">
          <div className="field">
            <label htmlFor="story-metadata-name">Title</label>
            <input
              id="story-metadata-name"
              autoFocus
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="Story title"
            />
          </div>
          <div className="row-2">
            <div className="field">
              <label htmlFor="story-metadata-kind">Kind</label>
              <select
                id="story-metadata-kind"
                value={kind}
                onChange={(event) => setKind(event.target.value)}
              >
                <option value="novel">Novel</option>
                <option value="novella">Novella</option>
                <option value="short story">Short story</option>
                <option value="serial">Serial</option>
                <option value="vignette">Vignette</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="story-metadata-status">Status</label>
              <select
                id="story-metadata-status"
                value={status}
                onChange={(event) => setStatus(event.target.value)}
              >
                <option value="outline">Outline</option>
                <option value="draft">Draft</option>
                <option value="canon">Canon</option>
              </select>
            </div>
          </div>
          <div className="field">
            <label htmlFor="story-metadata-timeline">Timeline hint</label>
            <input
              id="story-metadata-timeline"
              value={timelineAnchor}
              onChange={(event) => setTimelineAnchor(event.target.value)}
              placeholder='e.g. "exact:1247", "after the founding", or blank'
            />
          </div>
          <div className="field">
            <label htmlFor="story-metadata-logline">Logline</label>
            <textarea
              id="story-metadata-logline"
              rows="3"
              value={logline}
              onChange={(event) => setLogline(event.target.value)}
              placeholder="A one-sentence working premise."
            />
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            disabled={!name.trim()}
            onClick={() =>
              onSave({
                storyId: story.id,
                name,
                kind,
                status,
                timelineAnchor: timelineAnchor.trim() || null,
                logline,
              })
            }
          >
            Save story
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates New Story Modal for the Story Writer UI UI flow.
 */
function NewStoryModal({
  open,
  onClose,
  onCreate,
  onEditCalendar,
  projectName = PROJECT.name,
  calendar = PROJECT.calendar,
  timelineEvents = WORLD_TIMELINE,
}) {
  const cal = calendar;
  const timelineOptions = useMemo(
    () =>
      uiTimelineEventsFromWorkspace(timelineEvents).filter((event) => event.dateMode==='exact' && Number.isFinite(event.year)),
    [timelineEvents],
  );
  const [name, setName] = useState('');
  const [kind, setKind] = useState('Novel');
  const [status, setStatus] = useState('outline');
  const [mode, setMode] = useState('exact');
  const [year, setYear] = useState(cal.presentYear);
  const [offset, setOffset] = useState(-3);
  const [relTo, setRelTo] = useState(timelineOptions[0]?.id || '');
  const [era, setEra] = useState('');
  const [vagueNote, setVagueNote] = useState('');
  const [logline, setLogline] = useState('');

  const yearMin = -200;
  const yearMax = cal.presentYear + 200;

  const ticks = useMemo(() => {
    const arr = timelineOptions.map((e) => ({ ...e, type: 'event' }));
    arr.push({ year: cal.presentYear, label: 'now', type: 'now' });
    return arr.sort((a, b) => a.year - b.year);
  }, [cal.presentYear, timelineEvents]);

  useEffect(() => {
    if (!open) return;
    setYear(cal.presentYear);
    if (!relTo && timelineOptions[0]) setRelTo(timelineOptions[0].id);
  }, [cal.presentYear, open, relTo, timelineOptions]);

  if (!open) return null;

  const pct = (y) => ((y - yearMin) / (yearMax - yearMin)) * 100;
  const refEvent = timelineOptions.find((e) => e.id === relTo);
  const computedRelYear = refEvent ? refEvent.year + offset : null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-story-title-heading"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(640px, 92vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="book" size={18} />
          </span>
          <h2 id="new-story-title-heading">New story</h2>
          <span className="sub">in {projectName}</span>
          <div style={{ flex: 1 }} />
          <button
            className="btn-ghost"
            style={{ padding: '4px 10px', fontSize: 11 }}
            onClick={onEditCalendar}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
              <Icon name="gear" size={11} /> Calendar…
            </span>
          </button>
        </div>

        <div className="modal-body">
          <div className="field">
            <label htmlFor="new-story-title">Title</label>
            <input
              id="new-story-title"
              autoFocus
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Story title"
            />
          </div>

          <div className="row-2">
            <div className="field">
              <label htmlFor="new-story-kind">Kind</label>
              <select id="new-story-kind" value={kind} onChange={(e) => setKind(e.target.value)}>
                <option>Novel</option>
                <option>Novella</option>
                <option>Short story</option>
                <option>Serial</option>
                <option>Vignette</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="new-story-status">Status</label>
              <select
                id="new-story-status"
                value={status}
                onChange={(e) => setStatus(e.target.value)}
              >
                <option value="outline">Outline</option>
                <option value="draft">Draft</option>
                <option value="canon">Canon</option>
              </select>
            </div>
          </div>

          <div className="field">
            <label>When in the world</label>
            <div className="mode-tabs">
              {MODES.map((m) => (
                <button
                  key={m.id}
                  className={'mode-tab' + (mode === m.id ? ' on' : '')}
                  onClick={() => setMode(m.id)}
                  title={m.sub}
                >
                  <Icon name={m.icon} size={12} />
                  <span>{m.label}</span>
                </button>
              ))}
            </div>

            {mode === 'exact' && (
              <div className="year-anchor">
                <div className="display">
                  <span className="yr">{fmtYear(year, cal)}</span>
                  <div className="rel-out">{relYears(year - cal.presentYear, cal)}</div>
                </div>
                <input
                  type="range"
                  min={yearMin}
                  max={yearMax}
                  value={year}
                  onChange={(e) => setYear(parseInt(e.target.value))}
                />
                <div className="axis">
                  <div className="axis-line" />
                  {ticks.map((t, i) => (
                    <div
                      key={i}
                      className={'axis-tick ' + t.type}
                      style={{ left: `${pct(t.year)}%` }}
                      title={`${t.year} · ${t.label}`}
                    >
                      <span className="pip" />
                      <span>{t.year}</span>
                      {(t.type === 'event' || t.type === 'now') && (
                        <span className="lbl">{t.label}</span>
                      )}
                    </div>
                  ))}
                </div>
                <input
                  type="text"
                  value={year}
                  onChange={(e) => {
                    const v = e.target.value.replace(/[^\-0-9]/g, '');
                    if (v !== '') setYear(parseInt(v));
                  }}
                  placeholder="Type a year…"
                  style={{
                    background: 'var(--chrome-3)',
                    border: '1px solid var(--border)',
                    padding: '6px 10px',
                    borderRadius: 6,
                    color: 'var(--text-hi)',
                    fontFamily: 'var(--mono-font)',
                    fontSize: 12,
                  }}
                />
              </div>
            )}

            {mode === 'relative' && (
              <div className="year-anchor">
                <div className="row-3" style={{ alignItems: 'end' }}>
                  <div className="field">
                    <label>Offset</label>
                    <input
                      type="number"
                      value={offset}
                      onChange={(e) => setOffset(parseInt(e.target.value) || 0)}
                    />
                  </div>
                  <div className="field" style={{ gridColumn: 'span 2' }}>
                    <label>Relative to</label>
                    <select value={relTo} onChange={(e) => setRelTo(e.target.value)}>
                      {timelineOptions.map((e) => (
                        <option key={e.id || e.label} value={e.id}>
                          {e.label} ({fmtYear(e.year, cal)})
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
                <div className="display" style={{ marginTop: 8 }}>
                  <span className="yr">
                    {offset === 0 ? 'during' : Math.abs(offset)}{' '}
                    {offset !== 0 && (offset > 0 ? 'after' : 'before')}{' '}
                    <span
                      style={{
                        color: 'var(--text-md)',
                        fontSize: 14,
                        fontFamily: 'var(--ui-font)',
                      }}
                    >
                      {refEvent?.label || 'Choose an event'}
                    </span>
                  </span>
                  <div className="rel-out">
                    {computedRelYear != null ? `≈ ${fmtYear(computedRelYear, cal)}` : ''}
                  </div>
                </div>
              </div>
            )}

            {mode === 'vague' && (
              <div className="year-anchor">
                <div className="field">
                  <label>Era name (free-form)</label>
                  <input
                    value={era}
                    onChange={(e) => setEra(e.target.value)}
                    placeholder='e.g. "Founding era", "Third cycle", "Before the current story"'
                  />
                </div>
                <div className="field" style={{ marginTop: 8 }}>
                  <label>Note (what the AI should know)</label>
                  <textarea
                    rows="2"
                    value={vagueNote}
                    onChange={(e) => setVagueNote(e.target.value)}
                    placeholder='e.g. "Generations before the main story — exact year unknown."'
                  />
                </div>
              </div>
            )}

            {mode === 'unknown' && (
              <div className="year-anchor">
                <div style={{ display: 'flex', gap: 10, alignItems: 'flex-start' }}>
                  <Icon name="info" size={16} />
                  <div style={{ fontSize: 12, color: 'var(--text-md)', lineHeight: 1.5 }}>
                    No anchor. The AI will treat the era as <em>unknown</em> and avoid placing the
                    story relative to canon events. Useful for myth, dream sequences, or stories
                    where the time period is part of the reveal.
                  </div>
                </div>
                <div className="field" style={{ marginTop: 10 }}>
                  <label>Optional hint</label>
                  <input
                    value={vagueNote}
                    onChange={(e) => setVagueNote(e.target.value)}
                    placeholder='e.g. "Possibly mythic."'
                  />
                </div>
              </div>
            )}
          </div>

          <div className="field">
            <label>Logline (optional)</label>
            <textarea
              rows="2"
              value={logline}
              onChange={(e) => setLogline(e.target.value)}
              placeholder="A one-sentence pitch the AI will treat as canon for this story."
            />
          </div>
        </div>

        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            disabled={!name.trim() || (mode === 'relative' && !refEvent)}
            onClick={() =>
              onCreate({ name, kind, status, mode, year, offset, relTo, era, vagueNote, logline })
            }
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
              <Icon name="plus" size={12} /> Create story
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Rename Chapter Modal for the Story Writer UI UI flow.
 */
function RenameChapterModal({ open, target, onClose, onRename }) {
  const [title, setTitle] = useState('');

  useEffect(() => {
    if (open && target) setTitle(target.title || '');
  }, [open, target]);

  if (!open || !target) return null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="rename-chapter-title-heading"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(420px, 92vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="edit" size={18} />
          </span>
          <h2 id="rename-chapter-title-heading">Rename chapter</h2>
        </div>
        <div className="modal-body">
          <div className="field">
            <label htmlFor="rename-chapter-title">Title</label>
            <input
              id="rename-chapter-title"
              autoFocus
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              placeholder="Chapter title"
            />
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            disabled={!title.trim()}
            onClick={() => onRename({ ...target, title })}
          >
            Rename chapter
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates New Chapter Modal for the Story Writer UI UI flow.
 */
function NewChapterModal({ open, onClose, onCreate, storyName = 'Draft' }) {
  const [title, setTitle] = useState('');
  const [status, setStatus] = useState('Draft');

  useEffect(() => {
    if (open) {
      setTitle('');
      setStatus('Draft');
    }
  }, [open]);

  if (!open) return null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-chapter-title-heading"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(460px, 92vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="new-file" size={18} />
          </span>
          <h2 id="new-chapter-title-heading">New chapter</h2>
          <span className="sub">in {storyName}</span>
        </div>
        <div className="modal-body">
          <div className="field">
            <label htmlFor="new-chapter-title">Chapter title</label>
            <input
              id="new-chapter-title"
              autoFocus
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              placeholder="Chapter title"
            />
          </div>
          <div className="field">
            <label htmlFor="new-chapter-status">Status</label>
            <select
              id="new-chapter-status"
              value={status}
              onChange={(event) => setStatus(event.target.value)}
            >
              <option>Draft</option>
              <option>Outline</option>
            </select>
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            disabled={!title.trim()}
            onClick={() => onCreate({ title, kind: 'Chapter', status })}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
              <Icon name="plus" size={12} /> Create chapter
            </span>
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Calendar Modal for the Story Writer UI UI flow.
 */
function CalendarModal({ onClose, calendar = PROJECT.calendar, onSave = null, guard }) {
  // Mount once per opening. Background workspace refreshes cannot replace any reviewed field.
  const [{ cal, review }] = useState(() => ({ cal: calendar, review: guard }));
  const [eraName, setEraName] = useState(cal.eraName);
  const [prefix, setPrefix] = useState(cal.yearPrefix);
  const [suffix, setSuffix] = useState(cal.yearSuffix);
  const [days, setDays] = useState(cal.daysPerYear);
  const [months, setMonths] = useState(cal.monthsPerYear);
  const [monthNames, setMonthNames] = useState(cal.monthNames.join(', '));
  const [present, setPresent] = useState(cal.presentYear);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState(null);

  const draft = {
    eraName,
    yearPrefix: prefix,
    yearSuffix: suffix,
    daysPerYear: days,
    monthsPerYear: months,
    monthNames: monthNames
      .split(',')
      .map((month) => month.trim())
      .filter(Boolean),
    presentYear: present,
    displayFormat: cal.displayFormat || 'year',
  };
  const previewCalendar = workspaceCalendarFromUi(draft);
  const saveCalendar = async () => {
    if (!onSave) {
      onClose();
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await onSave(workspaceCalendarFromUi(draft), review);
      onClose();
    } catch (saveError) {
      setError(String(saveError));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="world-calendar-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(560px, 92vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="globe" size={18} />
          </span>
          <h2 id="world-calendar-title">World calendar</h2>
          <span className="sub">applies to every story in this project</span>
        </div>
        <div className="modal-body">
          <div className="field">
            <label>Era name</label>
            <input
              value={eraName}
              onChange={(e) => setEraName(e.target.value)}
              placeholder='e.g. "Year of the Sun", "Age of Embers", "Cycle"'
            />
          </div>
          <div className="row-2">
            <div className="field">
              <label>Year prefix</label>
              <input
                value={prefix}
                onChange={(e) => setPrefix(e.target.value)}
                placeholder="Yr · Age · AE"
              />
            </div>
            <div className="field">
              <label>Year suffix</label>
              <input
                value={suffix}
                onChange={(e) => setSuffix(e.target.value)}
                placeholder='e.g. "of the Sun"'
              />
            </div>
          </div>
          <div className="row-3">
            <div className="field">
              <label>Days / year</label>
              <input
                type="number"
                value={days}
                onChange={(e) => setDays(parseInt(e.target.value) || 0)}
              />
            </div>
            <div className="field">
              <label>Months / year</label>
              <input
                type="number"
                value={months}
                onChange={(e) => setMonths(parseInt(e.target.value) || 0)}
              />
            </div>
            <div className="field">
              <label>"Now" is</label>
              <input
                type="number"
                value={present}
                onChange={(e) => setPresent(parseInt(e.target.value) || 0)}
              />
            </div>
          </div>
          <div className="field">
            <label>Month names (comma-separated)</label>
            <textarea rows="2" value={monthNames} onChange={(e) => setMonthNames(e.target.value)} />
          </div>
          <div
            style={{
              fontSize: 11,
              color: 'var(--text-lo)',
              padding: '8px 10px',
              background: 'var(--chrome-1)',
              borderRadius: 6,
              lineHeight: 1.5,
              fontFamily: 'var(--mono-font)',
            }}
          >
            preview · {calendarPreviewLabel(previewCalendar)} · {months} months
          </div>
          {error && <div className="field-error">{error}</div>}
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" disabled={saving} onClick={onClose}>
            Cancel
          </button>
          <button className="btn-primary" disabled={saving || days < 1} onClick={saveCalendar}>
            {saving ? 'Saving...' : 'Save calendar'}
          </button>
        </div>
      </div>
    </div>
  );
}

// ----- categories.jsx -----
const ICON_CHOICES = [
  'user',
  'map-pin',
  'shield',
  'scroll',
  'sparkles',
  'feather',
  'hash',
  'book',
  'globe',
  'branch',
  'wand',
  'files',
  'timeline',
  'at',
  'square',
];
/**
 * Stores the SWATCHES value used by the Story Writer UI workflow.
 */
const SWATCHES = [
  '#d8a76f',
  '#6aa9d6',
  '#b4a4e3',
  '#e3c66a',
  '#9bd0b3',
  '#d68fa6',
  '#cdb6a0',
  '#aab2b8',
  '#e29380',
  '#7fb798',
  '#c98ad6',
  '#6fc7c7',
];

/**
 * Renders or coordinates Icon Picker for the Story Writer UI UI flow.
 */
function IconPicker({ value, onChange }) {
  return (
    <div className="icon-picker">
      {ICON_CHOICES.map((ic) => (
        <button
          key={ic}
          className={'ipick' + (value === ic ? ' on' : '')}
          onClick={() => onChange(ic)}
          aria-label={`Use ${ic} icon`}
          aria-pressed={value === ic}
          title={ic}
        >
          <Icon name={ic} size={14} />
        </button>
      ))}
    </div>
  );
}

/**
 * Renders or coordinates Swatch Picker for the Story Writer UI UI flow.
 */
function SwatchPicker({ value, onChange }) {
  return (
    <div className="swatch-picker">
      {SWATCHES.map((c) => (
        <button
          key={c}
          className={'swatch' + (value === c ? ' on' : '')}
          style={{ background: c }}
          onClick={() => onChange(c)}
          aria-label={`Use ${c} accent color`}
          aria-pressed={value === c}
          title={c}
        />
      ))}
    </div>
  );
}

/**
 * Renders or coordinates make Category Slug for the Story Writer UI UI flow.
 */
function makeCategorySlug(name) {
  return (
    name
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '_')
      .replace(/^_+|_+$/g, '') || 'category'
  );
}

/**
 * Renders or coordinates build New Category Draft for the Story Writer UI UI flow.
 */
function buildNewCategoryDraft(existing) {
  const baseName = 'New category';
  const existingNames = new Set(
    existing.map((category) => String(category.name || '').toLowerCase()),
  );
  const existingIds = new Set(existing.map((category) => category.id));
  let index = 1;
  let name = baseName;
  while (existingNames.has(name.toLowerCase())) {
    index += 1;
    name = `${baseName} ${index}`;
  }

  let id = `cat_${makeCategorySlug(name)}`;
  let idIndex = 1;
  while (existingIds.has(id)) {
    idIndex += 1;
    id = `cat_${makeCategorySlug(name)}_${idIndex}`;
  }

  return {
    id,
    name,
    plural: name.toUpperCase(),
    icon: 'scroll',
    accent: SWATCHES[0],
    defaultOpen: true,
  };
}

/**
 * Renders or coordinates Categories Modal for the Story Writer UI UI flow.
 */
function CategoriesModal({
  onClose,
  categories = null,
  entries = null,
  onSave = null,
  startAdding = false,
  guard,
}) {
  const sourceEntries = entries || ENTRIES.map((e) => ({ ...e }));
  const [review] = useState(guard);
  const [cats, setCats] = useState(() => {
    const rows = (categories || CATEGORIES).map((c) => ({ ...c }));
    if (startAdding) rows.push(buildNewCategoryDraft(rows));
    return rows;
  });
  const [selectedId, setSelectedId] = useState(cats[startAdding ? cats.length - 1 : 0]?.id);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState(null);
  const [pendingDeleteCategory, setPendingDeleteCategory] = useState(null);

  const sel = cats.find((c) => c.id === selectedId);
  const usage = (id) => sourceEntries.filter((e) => e.categoryId === id).length;
  const addDraftCategory = () => {
    setCats((current) => {
      const draft = buildNewCategoryDraft(current);
      setSelectedId(draft.id);
      return [...current, draft];
    });
  };

  const updateSel = (patch) => {
    setCats((cs) => cs.map((c) => (c.id === selectedId ? { ...c, ...patch } : c)));
  };

  const requestRemoveSel = () => {
    if (!sel) return;
    const childCount = usage(sel.id);
    const confirmation = buildDestructiveActionConfirmation({
      type: 'deleteWorldCategory',
      label: sel.name,
      childCount,
    });
    setPendingDeleteCategory({ categoryId: sel.id, childCount, confirmation });
  };

  const confirmRemoveSel = () => {
    const pending = pendingDeleteCategory;
    if (!pending || pending.childCount > 0) {
      setPendingDeleteCategory(null);
      return;
    }
    setCats((cs) => {
      const next = cs.filter((c) => c.id !== pending.categoryId);
      setSelectedId(next[0]?.id);
      return next;
    });
    setPendingDeleteCategory(null);
  };

  const moveSel = (dir) => {
    setCats((cs) => {
      const idx = cs.findIndex((c) => c.id === selectedId);
      const ni = idx + dir;
      if (ni < 0 || ni >= cs.length) return cs;
      const next = [...cs];
      [next[idx], next[ni]] = [next[ni], next[idx]];
      return next;
    });
  };

  const saveCats = async () => {
    if (!onSave) {
      onClose();
      return;
    }
    try {
      setSaving(true);
      setSaveError(null);
      await onSave(cats.map(workspaceCategoryFromUi), review);
      onClose();
    } catch (error) {
      setSaveError(String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <div
        className="modal cats-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="manage-categories-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(820px, 96vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="folder" size={18} />
          </span>
          <h2 id="manage-categories-title">Manage categories</h2>
          <span className="sub">define any world-entry types you need — none are hardcoded</span>
        </div>

        {saveError && <div className="field-error" role="alert">{saveError}</div>}
        <div className="cats-body">
          <aside className="cats-list">
            <div className="cats-list-head">CATEGORIES · {cats.length}</div>
            <button className="cats-add-button" type="button" onClick={addDraftCategory}>
              <Icon name="plus" size={12} />
              <span>Add category</span>
            </button>
            {cats.map((c) => (
              <button
                key={c.id}
                className={'cat-row' + (selectedId === c.id ? ' on' : '')}
                aria-pressed={selectedId === c.id}
                onClick={() => setSelectedId(c.id)}
              >
                <span className="cat-swatch" style={{ background: c.accent }} />
                <Icon name={c.icon} size={14} />
                <span className="cat-name">{c.name}</span>
                <span className="cat-use">{usage(c.id)}</span>
              </button>
            ))}
          </aside>

          <section className="cats-edit">
            {sel ? (
              <>
                <div className="cats-edit-head">
                  <span className="cat-swatch lg" style={{ background: sel.accent }} />
                  <Icon name={sel.icon} size={18} />
                  <div style={{ flex: 1 }}>
                    <div className="cats-edit-name">{sel.name}</div>
                    <div className="cats-edit-sub">
                      {usage(sel.id)} {usage(sel.id) === 1 ? 'entry' : 'entries'} use this category
                    </div>
                  </div>
                  <button
                    className="btn-ghost"
                    onClick={() => moveSel(-1)}
                    title="Move up"
                    aria-label="Move category up"
                  >
                    <Icon name="chevron-up" size={12} />
                  </button>
                  <button
                    className="btn-ghost"
                    onClick={() => moveSel(1)}
                    title="Move down"
                    aria-label="Move category down"
                  >
                    <Icon name="chevron" size={12} />
                  </button>
                </div>

                <div className="row-2">
                  <div className="field">
                    <label>Singular name</label>
                    <input value={sel.name} onChange={(e) => updateSel({ name: e.target.value })} />
                  </div>
                  <div className="field">
                    <label>Plural label (sidebar header)</label>
                    <input
                      value={sel.plural}
                      onChange={(e) => updateSel({ plural: e.target.value.toUpperCase() })}
                    />
                  </div>
                </div>

                <div className="field">
                  <label>Icon</label>
                  <IconPicker value={sel.icon} onChange={(ic) => updateSel({ icon: ic })} />
                </div>

                <div className="field">
                  <label>Accent color</label>
                  <SwatchPicker value={sel.accent} onChange={(cl) => updateSel({ accent: cl })} />
                </div>

                <div className="cats-danger">
                  <button
                    className="btn-danger"
                    onClick={requestRemoveSel}
                    title={
                      usage(sel.id) > 0
                        ? `${usage(sel.id)} entries still use this category — reassign them first`
                        : 'Delete category'
                    }
                  >
                    <Icon name="x" size={11} /> Delete category
                  </button>
                  {usage(sel.id) > 0 && (
                    <span className="cats-danger-note">
                      {usage(sel.id)} entries use this — reassign or delete those first.
                    </span>
                  )}
                </div>
              </>
            ) : (
              <div style={{ color: 'var(--text-lo)', padding: 20 }}>Select a category.</div>
            )}
          </section>
        </div>

        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button className="btn-primary" onClick={saveCats} disabled={saving}>
            {saving ? 'Saving...' : 'Save categories'}
          </button>
        </div>
      </div>
      <DeleteConfirmationModal
        open={!!pendingDeleteCategory}
        title={pendingDeleteCategory?.confirmation?.title || ''}
        message={pendingDeleteCategory?.confirmation?.message || ''}
        confirmLabel={pendingDeleteCategory?.confirmation?.confirmLabel || 'Delete category'}
        cancelLabel={pendingDeleteCategory?.confirmation?.cancelLabel || 'Cancel'}
        onCancel={() => setPendingDeleteCategory(null)}
        onConfirm={confirmRemoveSel}
      />
    </div>
  );
}

/**
 * Renders or coordinates New World Entry Modal for the Story Writer UI UI flow.
 */
function NewWorldEntryModal({
  onClose,
  categories: choices = [],
  initialCategoryId = null,
  onCreate,
  guard,
}) {
  const [{ categories, review }] = useState(() => ({ categories: choices, review: guard }));
  const [saveError, setSaveError] = useState(null);
  const initialValidCategoryId = categories.some((category) => category.id === initialCategoryId)
    ? initialCategoryId
    : categories[0]?.id || '';
  const [categoryId, setCategoryId] = useState(initialValidCategoryId);
  const [name, setName] = useState('');
  const [status, setStatus] = useState('draft');
  const [summary, setSummary] = useState('');
  const [saving, setSaving] = useState(false);

  const createEntry = async () => {
    if (!name.trim() || !categoryId) return;
    try {
      setSaving(true);
      setSaveError(null);
      await onCreate?.({ categoryId, name: name.trim(), status, summary }, review);
      onClose();
    } catch (error) {
      setSaveError(String(error));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-world-entry-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(520px, 94vw)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="plus" size={18} />
          </span>
          <h2 id="new-world-entry-title">New world entry</h2>
          <span className="sub">save reusable story context</span>
        </div>
        <div className="modal-body">
          {saveError && <div className="field-error" role="alert">{saveError}</div>}
          {categories.length === 0 ? (
            <div className="empty-mode compact">
              <Icon name="folder" size={16} />
              <p>Create a world category before adding entries.</p>
            </div>
          ) : (
            <>
              <div className="field">
                <label htmlFor="world-entry-category">Category</label>
                <select
                  id="world-entry-category"
                  value={categoryId}
                  onChange={(event) => setCategoryId(event.target.value)}
                >
                  {categories.map((category) => (
                    <option key={category.id} value={category.id}>
                      {category.name}
                    </option>
                  ))}
                </select>
              </div>
              <div className="field">
                <label htmlFor="world-entry-name">Name</label>
                <input
                  id="world-entry-name"
                  value={name}
                  onChange={(event) => setName(event.target.value)}
                  placeholder="Entry name"
                  autoFocus
                />
              </div>
              <div className="field">
                <label htmlFor="world-entry-status">Status</label>
                <select
                  id="world-entry-status"
                  value={status}
                  onChange={(event) => setStatus(event.target.value)}
                >
                  <option value="draft">Draft</option>
                  <option value="canon">Canon</option>
                  <option value="proposed">Proposed</option>
                </select>
              </div>
              <div className="field">
                <label htmlFor="world-entry-summary">Summary</label>
                <textarea
                  id="world-entry-summary"
                  rows="4"
                  value={summary}
                  onChange={(event) => setSummary(event.target.value)}
                  placeholder="Short reusable context note"
                />
              </div>
            </>
          )}
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" onClick={onClose}>
            Cancel
          </button>
          <button
            className="btn-primary"
            onClick={createEntry}
            disabled={!name.trim() || !categoryId || saving}
          >
            {saving ? 'Creating...' : 'Create entry'}
          </button>
        </div>
      </div>
    </div>
  );
}

/**
 * Renders or coordinates Delete Confirmation Modal for the Story Writer UI UI flow.
 */
function DeleteConfirmationModal({
  open,
  title,
  message,
  confirmLabel,
  cancelLabel = 'Cancel',
  busy = false,
  onCancel,
  onConfirm,
}) {
  if (!open) return null;

  return (
    <div className="modal-backdrop">
      <section
        className="modal delete-confirm-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="delete-confirm-title"
      >
        <div className="modal-head">
          <Icon name="x" size={14} />
          <h2 id="delete-confirm-title">{title}</h2>
        </div>
        <div className="modal-body">
          <p className="delete-confirm-message">{message}</p>
        </div>
        <div className="modal-foot">
          <button type="button" className="btn-ghost" disabled={busy} onClick={onCancel}>
            {cancelLabel}
          </button>
          <button type="button" className="btn-danger" disabled={busy} onClick={onConfirm}>
            {busy ? 'Deleting...' : confirmLabel}
          </button>
        </div>
      </section>
    </div>
  );
}

// ----- menubar.jsx -----
const MENUS = [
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
      { label: 'Revert chapter', action: 'revert' },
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
      { label: 'Replace…', shortcut: shortcutLabel('replace'), action: 'replace' },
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
      {
        label: 'Split editor',
        shortcut: shortcutLabel('splitEditor'),
        icon: 'split',
        action: 'splitEditor',
      },
      { divider: true },
      { label: 'Show line numbers', check: true, action: 'toggleLineNumbers' },
      { label: 'Show scene markers', check: true, action: 'toggleSceneMarkers' },
      { label: 'Show invisibles', action: 'toggleInvisibles' },
      { label: 'Show manuscript outline', icon: 'doc', action: 'showOutline' },
      {
        label: 'Focus mode',
        shortcut: shortcutLabel('focusMode'),
        icon: 'feather',
        action: 'focusMode',
      },
      { label: 'Typewriter scrolling', action: 'typewriter' },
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
    items: [
      { label: 'Select all', shortcut: shortcutLabel('selectAll'), action: 'selectAll' },
      {
        label: 'Select sentence',
        shortcut: shortcutLabel('selectSentence'),
        action: 'selectSentence',
      },
      {
        label: 'Select paragraph',
        shortcut: shortcutLabel('selectParagraph'),
        action: 'selectParagraph',
      },
      { label: 'Select scene', action: 'selectScene' },
      { divider: true },
      {
        label: 'Expand selection',
        shortcut: shortcutLabel('expandSelection'),
        action: 'expandSelection',
      },
      {
        label: 'Shrink selection',
        shortcut: shortcutLabel('shrinkSelection'),
        action: 'shrinkSelection',
      },
      { divider: true },
      { label: 'Move line up', shortcut: shortcutLabel('moveLineUp'), action: 'moveLineUp' },
      { label: 'Move line down', shortcut: shortcutLabel('moveLineDown'), action: 'moveLineDown' },
    ],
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
      { label: 'Generate scene summary', action: 'sceneSummary' },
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
      { label: 'Minimize', shortcut: shortcutLabel('minimize'), action: 'minimize' },
      { label: 'Zoom', action: 'zoom' },
      { divider: true },
      { label: 'Next tab', shortcut: shortcutLabel('nextTab'), action: 'nextTab' },
      { label: 'Previous tab', shortcut: shortcutLabel('previousTab'), action: 'prevTab' },
      { label: 'Close tab', shortcut: shortcutLabel('closeTab'), action: 'closeTab' },
      { divider: true },
      { label: 'Bring all to front', action: 'bringToFront' },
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

/**
 * Renders or coordinates Menu Item for the Story Writer UI UI flow.
 */
function MenuItem({ item, onClose, onAction, onDisabled }) {
  const [subOpen, setSubOpen] = useState(false);
  if (item.divider) return <div className="mbar-divider" role="separator" />;
  const hasSub = !!item.sub;
  const disabled = !!item.disabled || !!item.disabledReason;
  const activateItem = (element) => {
    if (disabled) {
      if (item.disabledReason) onDisabled && onDisabled(item.disabledReason);
      return;
    }
    if (!hasSub) {
      // The submenu disappears before a dialog captures its return target.
      // Use the stable Help trigger for pointer and keyboard activation.
      if (guidePageFor(item.action || '')) element.closest('.mbar-root')?.focus();
      if (item.action) onAction && onAction(item.action);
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
          {item.sub.map((it, i) => (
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

/**
 * Renders or coordinates Menu Bar for the Story Writer UI UI flow.
 */
function MenuBar({
  onAction,
  onDisabled,
  mode,
  recentProjects = [],
  recentProjectsError = false,
  workspace = null,
  activeDocument = null,
  activeWorldEntry = null,
  pinnedContextEntryCount = 0,
  documentDirty = false,
  openDocumentTabs = [],
  dirtyDocumentCount = 0,
  projectOpen = false,
  aiConfigured = false,
}) {
  const [openId, setOpenId] = useState(null);
  const ref = useRef(null);
  const menuContext = {
    projectOpen,
    activeDocument: !!activeDocument,
    aiConfigured,
    unsavedChanges: dirtyDocumentCount > 0 || !!documentDirty,
    recentProjectCount: recentProjects.filter((project) => !project.missing).length,
    alternateDocumentCount: openDocumentTabs.length || workspace?.documents?.length || 0,
    openDocumentCount: openDocumentTabs.length || workspace?.documents?.length || 0,
    worldCategoryCount: workspace?.world_categories?.length || 0,
    activeWorldEntry: !!activeWorldEntry,
    activeWorldEntryPinned: !!activeWorldEntry?.pinned,
    pinnedContextEntryCount,
  };
  const menus = buildMenus(mode === 'home' ? HOME_MENUS : MENUS, {
    recentProjects,
    recentProjectsError,
    workspace,
    activeDocument,
    openDocumentTabs,
    menuContext,
  });
  useEffect(() => {
    const onDown = (e) => {
      if (ref.current && !ref.current.contains(e.target)) setOpenId(null);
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

/**
 * Stores the HOME MENUS value used by the Story Writer UI workflow.
 */
const HOME_MENUS = [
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
      { label: 'Clone from Git…', icon: 'globe', action: 'cloneGit' },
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

/**
 * Renders or coordinates build Menus for the Story Writer UI UI flow.
 */
function buildMenus(menus, context) {
  return menus.map((menu) => ({
    ...menu,
    items: buildMenuItems(menu.items, context),
  }));
}

/**
 * Renders or coordinates build Menu Items for the Story Writer UI UI flow.
 */
function buildMenuItems(items, context) {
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

/**
 * Renders or coordinates build Recent Project Items for the Story Writer UI UI flow.
 */
function buildRecentProjectItems(recentProjects, recentProjectsError) {
  const recents = (recentProjects || []).filter((project) => !project.missing).slice(0, 8);
  if (recents.length === 0) {
    if (recentProjectsError) {
      return [{
        label: 'Recent list unavailable',
        disabledReason: 'Retry recent projects on Home or open a folder directly.',
      }];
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
    { divider: true },
    { label: 'Clear recent', action: 'clearRecent' },
  ];
}

/**
 * Renders or coordinates build Workspace Tab Items for the Story Writer UI UI flow.
 */
function buildWorkspaceTabItems(workspace, activeDocument, openDocumentTabs = []) {
  const activeKey = activeDocument
    ? activeDocument.story_id === 'world-entry'
      ? 'world-entry:' + activeDocument.document_id
      : projectDocumentKey(activeDocument.story_id, activeDocument.document_id)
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
          key: projectDocumentKey(document.story_id, document.id),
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

/**
 * Renders or coordinates build World Category Menu Items for the Story Writer UI UI flow.
 */
function buildWorldCategoryMenuItems(workspace) {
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

// ----- modes.jsx -----
// ============================================================
// 1) SEARCH MODE
// ============================================================
const SEARCH_RESULTS = [];

/**
 * Renders or coordinates Search Mode for the Story Writer UI UI flow.
 */
function SearchMode() {
  const [q, setQ] = useState('');
  const [scope, setScope] = useState('all');
  const [respectEra, setRespectEra] = useState(true);
  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>Search</h3>
        <span className="mode-sub">full-text + semantic across the project</span>
      </div>
      <div className="search-bar">
        <Icon name="search" size={13} />
        <input
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder="Ask a question or search keywords…"
        />
        <span className="hint">{shortcutLabel('findProject')}</span>
      </div>
      <div className="filter-row">
        {['all', 'manuscripts', 'world'].map((s) => (
          <button
            key={s}
            className={'chip' + (scope === s ? ' on' : '')}
            onClick={() => setScope(s)}
          >
            {s === 'all' ? 'Everything' : s[0].toUpperCase() + s.slice(1)}
          </button>
        ))}
        <span className="filter-sep" />
        <label className="toggle-row">
          <input type="checkbox" checked={respectEra} onChange={() => setRespectEra((v) => !v)} />
          <span>Respect view-era</span>
        </label>
      </div>
      <div className="filter-row" style={{ marginTop: 4 }}>
        <span className="filter-label">Categories:</span>
        {CATEGORIES.slice(0, 6).map((c) => (
          <button key={c.id} className="chip on">
            <span className="cat-swatch" style={{ background: c.accent }} /> {c.name}
          </button>
        ))}
      </div>
      <div className="results">
        <div className="results-head">{SEARCH_RESULTS.length} results</div>
        {SEARCH_RESULTS.length === 0 && (
          <div className="tree-empty-card compact">
            <strong>No search results</strong>
            <span>Open a project and search its manuscripts or world entries.</span>
          </div>
        )}
        {SEARCH_RESULTS.map((r, i) => (
          <div key={i} className="result">
            <div className="result-head">
              <span className={'result-kind kind-' + r.kind}>
                <Icon name={r.kind === 'manuscript' ? 'doc' : 'scroll'} size={10} />
                {r.kind}
              </span>
              <span className="result-file">{r.file}</span>
              <span className="result-line">L{r.line}</span>
              <span className="result-score">{Math.round(r.score * 100)}%</span>
            </div>
            <div className="result-snippet">
              {r.snippet
                .split(r.match)
                .flatMap((part, j, arr) =>
                  j < arr.length - 1 ? [part, <mark key={j}>{r.match}</mark>] : [part],
                )}
            </div>
            {r.note && <div className="result-note">{r.note}</div>}
          </div>
        ))}
      </div>
    </div>
  );
}

// ============================================================
// 2) WORLD ENTRIES MODE — flat filterable view
// ============================================================
function WorldEntriesMode({ viewYear }) {
  const [catSel, setCatSel] = useState(() => new Set(CATEGORIES.map((c) => c.id)));
  const [stat, setStat] = useState('all');
  const [aliveOnly, setAliveOnly] = useState(false);
  const [sort, setSort] = useState('name');

  const toggleCat = (id) =>
    setCatSel((s) => {
      const n = new Set(s);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });

  const items = useMemo(() => {
    let arr = ENTRIES.filter((e) => catSel.has(e.categoryId));
    if (stat !== 'all') arr = arr.filter((e) => e.status === stat);
    if (aliveOnly) arr = arr.filter((e) => existsAt(e, viewYear) && isAliveAt(e, viewYear));
    if (sort === 'name') arr = arr.slice().sort((a, b) => a.name.localeCompare(b.name));
    if (sort === 'year') arr = arr.slice().sort((a, b) => (a.born ?? 0) - (b.born ?? 0));
    return arr;
  }, [catSel, stat, aliveOnly, sort, viewYear]);

  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>World entries</h3>
        <span className="mode-sub">
          {items.length} of {ENTRIES.length} · viewing {PROJECT.calendar.yearPrefix} {viewYear}
        </span>
      </div>

      <div className="filter-row wrap">
        {CATEGORIES.map((c) => (
          <button
            key={c.id}
            className={'chip' + (catSel.has(c.id) ? ' on' : '')}
            onClick={() => toggleCat(c.id)}
          >
            <span className="cat-swatch" style={{ background: c.accent }} />
            {c.name}
          </button>
        ))}
      </div>
      <div className="filter-row">
        <span className="filter-label">Status:</span>
        {['all', 'canon', 'draft', 'proposed'].map((s) => (
          <button key={s} className={'chip' + (stat === s ? ' on' : '')} onClick={() => setStat(s)}>
            {s}
          </button>
        ))}
        <span className="filter-sep" />
        <label className="toggle-row">
          <input type="checkbox" checked={aliveOnly} onChange={() => setAliveOnly((v) => !v)} />
          <span>Alive at view-year</span>
        </label>
      </div>
      <div className="filter-row">
        <span className="filter-label">Sort:</span>
        {[
          { v: 'name', l: 'A–Z' },
          { v: 'year', l: 'First appearance' },
        ].map((o) => (
          <button
            key={o.v}
            className={'chip' + (sort === o.v ? ' on' : '')}
            onClick={() => setSort(o.v)}
          >
            {o.l}
          </button>
        ))}
      </div>

      <div className="entries-list">
        {items.map((e) => {
          const cat = CATEGORIES.find((c) => c.id === e.categoryId);
          const s = stateAt(e, viewYear);
          const exists = existsAt(e, viewYear);
          const alive = isAliveAt(e, viewYear);
          return (
            <div
              key={e.id}
              className={
                'entry-card' + (!exists ? ' future' : '') + (exists && !alive ? ' dead' : '')
              }
            >
              <span className="cat-swatch lg" style={{ background: cat.accent }} />
              <Icon name={cat.icon} size={14} />
              <div className="entry-body">
                <div className="entry-name">
                  {e.name}
                  {e.pinned && (
                    <span className="pin-glyph">
                      <Icon name="pin" size={10} />
                    </span>
                  )}
                  {!exists && <span className="time-chip future-chip">soon</span>}
                  {exists && !alive && <span className="time-chip dead-chip">gone</span>}
                </div>
                <div className="entry-state">
                  {exists ? (
                    <span>
                      <strong>
                        {PROJECT.calendar.yearPrefix} {viewYear}:
                      </strong>{' '}
                      {s.role || s.state || '—'}
                      {s.location ? ` · ${s.location}` : ''}
                    </span>
                  ) : (
                    <span>Not yet in the world (born {e.born})</span>
                  )}
                </div>
              </div>
              <span className={'status-pill pill-' + (e.status === 'outline' ? 'wip' : e.status)}>
                {e.status === 'proposed' ? 'Prop' : e.status[0].toUpperCase() + e.status.slice(1)}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}

// ============================================================
// 3) TIMELINE MODE — story spans + event ticks
// ============================================================
/** Keep uncertain events distinct from exact dates and inspect saved world state on demand. */
export function TimelineMode({
  viewYear,
  setViewYear,
  workspace = null,
  onOpenCitation = null,
  calendar = PROJECT.calendar,
  events = WORLD_TIMELINE,
  stories = STORIES,
  onCreateEvent = null,
  onUpdateEvent = null,
  onDeleteEvent = null,
  onPreviewEventRemoval = null,
  onRefreshEvents = null,
  focusAnchor = null,
}: TimelineModeProps) {
  const cal = calendar;
  const timelineEvents = uiTimelineEventsFromWorkspace(events);
  const storyAnchors = (stories || [])
    .map((story) => ({ ...story, anchorYear: storyAnchorYear(story,events) }))
    .filter((story) => Number.isFinite(story.anchorYear))
    .sort(
      (left, right) => left.anchorYear - right.anchorYear || left.name.localeCompare(right.name),
    );
  const datedTimelineEvents = timelineEvents.filter((event) => event.dateMode === 'exact' && Number.isFinite(event.year));
  const parents = ownedSceneReferences(events, workspace?.project_id);
  const parentNames = new Map(parents.map(event => [event.id, event.title]));
  const eventsAtViewYear = datedTimelineEvents.filter((event) => event.year === viewYear);
  const storiesAtViewYear = storyAnchors.filter((story) => story.anchorYear === viewYear);
  const [draft, setDraft] = useState({
    id: null,
    title: '',
    description: '',
    dateMode: 'exact',
    year: viewYear,
    parentId: '',
    timeOrder: null,
    tags: '',
  });
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState(null);
  const [removal, setRemoval] = useState(null);
  const [notice, setNotice] = useState(null);
  const years = useMemo(() => {
    const all = [
      ...datedTimelineEvents.map((event) => event.year),
      ...storyAnchors.map((story) => story.anchorYear),
      viewYear,
      cal.presentYear,
    ];
    return { min: Math.min(...all) - 5, max: Math.max(...all) + 5 };
  }, [cal.presentYear, events, stories, viewYear]);
  const range = years.max - years.min;
  const pct = (y) => ((y - years.min) / range) * 100;
  const resetDraft = () =>
    setDraft({
      id: null,
      title: '',
      description: '',
      dateMode: 'exact',
      year: viewYear,
      parentId: '',
      timeOrder: null,
      tags: '',
    });
  const editEvent = (event) => {
    if (saving || removal) return;
    setNotice(null);
    setDraft({
      // A workspace refresh must never grant an old draft a newer precondition.
      original: event.source,
      id: event.id,
      title: event.title,
      description: event.description || '',
      dateMode: event.dateMode || 'exact',
      // Editing an undated event must not turn the currently viewed year into an assertion.
      year: event.year ?? null,
      parentId: event.source.relative_to_event_id ?? '',
      timeOrder: event.timeOrder,
      tags: (event.tags || []).join(', '),
    });
    setError(null);
  };
  const submitDraft = async () => {
    const normalized = normalizeTimelineEventDraft({
      id: draft.id || undefined,
      title: draft.title,
      description: draft.description,
      date_mode: draft.dateMode,
      year: draft.dateMode === 'unknown' ? null : draft.year,
      relative_to_event_id: draft.dateMode === 'relative' ? draft.parentId : null,
      time_order: draft.timeOrder,
      tags: draft.tags.split(','),
    });
    if (
      (normalized.date_mode === 'exact' && normalized.year == null) ||
      (normalized.year != null &&
        (!Number.isInteger(normalized.year) || normalized.year < -2147483648 || normalized.year > 2147483647))
    ) {
      setError('Enter a whole year for this event.');
      return;
    }
    if (draft.dateMode === 'relative' && (!parentNames.has(draft.parentId) || draft.parentId === draft.id)) {
      setError('Choose another saved event as the parent.');
      return;
    }
    if (!validOrder(normalized.time_order)) {
      setError('Enter a whole order from 0 to 2147483647.');
      return;
    }
    if (!normalized.title) {
      setError('Timeline event title is required.');
      return;
    }
    setSaving(true);
    setError(null);
    try {
      if (draft.id) {
        const original = draft.original;
        if (!original || !onUpdateEvent) return;
        await onUpdateEvent({
          ...original,
          title: normalized.title,
          description: normalized.description,
          date_mode: normalized.date_mode,
          relative_to_event_id: normalized.relative_to_event_id,
          year: normalized.year,
          time_order: normalized.time_order,
          tags: normalized.tags,
        }, original);
      } else if (onCreateEvent) {
        await onCreateEvent(normalized);
      }
      resetDraft();
      setNotice(null);
    } catch (saveError) {
      setError(String(saveError));
    } finally {
      setSaving(false);
    }
  };
  // Keep review and confirmation separate, even when there are no current dependents.
  const reviewRemoval = async (event) => {
    if (saving || !onPreviewEventRemoval) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const impact = await onPreviewEventRemoval(event.source);
      if (impact) setRemoval({ event: event.source, impact });
    } catch (reviewError) {
      setError(String(reviewError));
    } finally {
      setSaving(false);
    }
  };
  const confirmRemoval = async () => {
    if (saving || !onDeleteEvent || !removal || removal.impact.blockers.length) return;
    setSaving(true);
    setError(null);
    try {
      await onDeleteEvent(removal.event, removal.impact.impact_version);
      if (draft.id === removal.event.id) resetDraft();
    } catch (deleteError) {
      setError(String(deleteError));
    } finally {
      // A failed review token cannot be retried silently after references change.
      setRemoval(null);
      setSaving(false);
    }
  };
  const refreshEvents = async () => {
    if (saving || !onRefreshEvents) return;
    setSaving(true);
    setError(null);
    setRemoval(null);
    try {
      await onRefreshEvents();
      setNotice(draft.id
        ? 'Timeline refreshed. Your draft is unchanged. Select an event to replace it with the latest saved version.'
        : 'Timeline refreshed.');
    } catch (refreshError) {
      setError(String(refreshError));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>World timeline</h3>
        <span className="mode-sub">
          {cal.eraName} · {fmtYear(years.min, cal)}–{fmtYear(years.max, cal)}
        </span>
      </div>

      <TimelineDiagnostics events={events} />
      {removal && (
        <section className="tl-editor" role="group" aria-label="Review event removal">
          <strong>Delete “{removal.event.title}”?</strong>
          <p>
            {removal.event.year == null ? removal.event.date_mode : fmtYear(removal.event.year, cal)}
            {removal.event.time_order != null && ` · order ${removal.event.time_order}`}
          </p>
          {removal.event.description && <p>{removal.event.description}</p>}
          {draft.id === removal.event.id && <p>This will also discard your open event draft.</p>}
          {removal.impact.references.length ? (
            <>
              <p>These dates will become unresolved until you repair their links.</p>
              <ul>
                {removal.impact.references.map((label, index) => <li key={index}>{label}</li>)}
              </ul>
            </>
          ) : !removal.impact.blockers.length && <p>No story or scene links were found.</p>}
          {removal.impact.blockers.map((reason, index) => <p key={index}>{reason}</p>)}
          <div className="tl-editor-actions">
            <button type="button" className="btn-ghost" autoFocus disabled={saving} onClick={() => setRemoval(null)}>
              Cancel
            </button>
            {!removal.impact.blockers.length && (
              <button type="button" className="btn-primary" disabled={saving} onClick={confirmRemoval}>
                Confirm deletion
              </button>
            )}
          </div>
        </section>
      )}
      <div className="tl-editor">
        <div className="field">
          <label htmlFor="timeline-event-title">{draft.id ? 'Edit event' : 'New event'}</label>
          <input
            id="timeline-event-title"
            disabled={saving || !!removal}
            value={draft.title}
            onChange={(event) => setDraft((current) => ({ ...current, title: event.target.value }))}
            placeholder="Event title"
          />
        </div>
        <div className="row-2">
          <div className="field">
            <label htmlFor="timeline-event-year">Year</label>
            <input
              id="timeline-event-year"
              type="number"
              value={draft.year ?? ''}
              disabled={saving || !!removal || draft.dateMode === 'unknown' || draft.dateMode === 'relative'}
              onChange={(event) =>
                setDraft((current) => ({
                  ...current,
                  year: event.target.value === '' ? null : event.target.valueAsNumber,
                  timeOrder: event.target.value === '' ? null : current.timeOrder,
                }))
              }
            />
          </div>
          <div className="field">
            <label htmlFor="timeline-event-mode">Date mode</label>
            <select
              id="timeline-event-mode"
              disabled={saving || !!removal}
              value={draft.dateMode}
              onChange={(event) =>
                setDraft((current) => ({
                  ...current, dateMode: event.target.value, timeOrder: null,
                  year: ['relative','unknown'].includes(event.target.value) ? null : current.year,
                  parentId: '',
                }))
              }
            >
              <option value="exact">Exact</option>
              <option value="approximate">Approximate</option>
              <option value="relative">Relative to another event</option>
              <option value="unknown">Unknown</option>
            </select>
          </div>
        </div>
        {draft.dateMode === 'relative' && (
          <div className="field">
            <label htmlFor="timeline-event-parent">Parent event</label>
            <select id="timeline-event-parent" value={draft.parentId} disabled={saving || !!removal}
              onChange={event => setDraft(current => ({ ...current, parentId: event.target.value }))}>
              <option value="">Choose a saved event…</option>
              {draft.parentId && (!parentNames.has(draft.parentId) || draft.parentId === draft.id) && (
                <option disabled value={draft.parentId}>Missing or invalid parent</option>
              )}
              {parents.filter(parent => parent.id !== draft.id).map(parent => (
                <option key={parent.id} value={parent.id}>{parent.title} · {parent.id}</option>
              ))}
            </select>
            <small>A relative link records a dependency. It does not establish an exact year.</small>
          </div>
        )}
        <TimeOrderField
          value={draft.timeOrder}
          disabled={saving || !!removal || draft.dateMode !== 'exact' || draft.year == null}
          onChange={(timeOrder) => setDraft((current) => ({ ...current, timeOrder }))}
        />
        <div className="field">
          <label htmlFor="timeline-event-description">Description</label>
          <textarea
            id="timeline-event-description"
            disabled={saving || !!removal}
            rows="2"
            value={draft.description}
            onChange={(event) =>
              setDraft((current) => ({ ...current, description: event.target.value }))
            }
            placeholder="What changed in the world?"
          />
        </div>
        <div className="field">
          <label htmlFor="timeline-event-tags">Tags</label>
          <input
            id="timeline-event-tags"
            disabled={saving || !!removal}
            value={draft.tags}
            onChange={(event) => setDraft((current) => ({ ...current, tags: event.target.value }))}
            placeholder="war, founding, migration"
          />
        </div>
        {error && (
          <div className="field-error" role="alert">
            {error}
            {onRefreshEvents && (
              <button type="button" className="btn-ghost" disabled={saving} onClick={refreshEvents}>
                Refresh timeline
              </button>
            )}
          </div>
        )}
        {notice && <p role="status">{notice}</p>}
        <div className="tl-editor-actions">
          {draft.id && (
            <button className="btn-ghost" disabled={saving || !!removal} onClick={resetDraft}>
              New event
            </button>
          )}
          <button
            className="btn-primary"
            disabled={saving || !!removal || !draft.title.trim()}
            onClick={submitDraft}
          >
            {saving ? 'Saving...' : draft.id ? 'Save event' : 'Create event'}
          </button>
        </div>
      </div>

      <div className="tl-canvas">
        <div className="tl-axis">
          {[0, 0.25, 0.5, 0.75, 1].map((p) => {
            const y = Math.round(years.min + p * range);
            return (
              <div key={p} className="tl-axis-tick" style={{ left: `${p * 100}%` }}>
                <span className="tl-axis-year">{fmtYear(y, cal)}</span>
              </div>
            );
          })}
        </div>

        <div className="tl-row tl-events">
          <div className="tl-row-label">events</div>
          <div className={'tl-track' + (datedTimelineEvents.length === 0 ? ' is-empty' : '')}>
            {datedTimelineEvents.length === 0 ? (
              <div className="tl-track-empty">No exact timeline events yet.</div>
            ) : (
              datedTimelineEvents.map((ev) => (
                <button
                  type="button"
                  key={ev.id || ev.title}
                  className={'tl-event' + (ev.year <= viewYear ? ' past' : '')}
                  style={{ '--tl-x': `${pct(ev.year)}%` }}
                  onClick={() => setViewYear(ev.year)}
                  onDoubleClick={() => editEvent(ev)}
                  aria-label={`${ev.title}, ${fmtYear(ev.year, cal)}${ev.orderLabel}. Click to view this year, double-click to edit.`}
                  title={`${ev.title} · ${fmtYear(ev.year, cal)}${ev.orderLabel}${ev.description ? ` · ${ev.description}` : ''}`}
                >
                  <span className="tl-event-dot" />
                  <span className="tl-event-label">{ev.label}</span>
                  <span className="tl-event-year">{fmtYear(ev.year, cal)}</span>
                </button>
              ))
            )}
          </div>
        </div>

        <div className="tl-row tl-stories">
          <div className="tl-row-label">stories</div>
          <div className={'tl-track' + (storyAnchors.length === 0 ? ' is-empty' : '')}>
            {storyAnchors.length === 0 ? (
              <div className="tl-track-empty">No story anchors set.</div>
            ) : (
              storyAnchors.map((s, i) => (
                <button
                  type="button"
                  key={s.id}
                  className={'tl-story-anchor' + (s.anchorYear === viewYear ? ' on' : '')}
                  style={{ '--tl-x': `${pct(s.anchorYear)}%`, top: 6 + i * 24 }}
                  onClick={() => setViewYear(s.anchorYear)}
                  aria-label={`${s.name}, ${fmtYear(s.anchorYear, cal)}`}
                  title={`${s.name} · ${fmtYear(s.anchorYear, cal)}`}
                >
                  <Icon name="book" size={10} />
                  <span>{s.name}</span>
                </button>
              ))
            )}
          </div>
        </div>

        <div className="tl-cursor" style={{ left: `${pct(viewYear)}%` }}>
          <span className="tl-cursor-label">{fmtYear(viewYear, cal)}</span>
        </div>
      </div>

      <div className="tl-detail">
        <div className="tl-detail-head">As of {fmtYear(viewYear, cal)}</div>
        <div className="tl-detail-grid">
          <div>
            <span className="lbl">Stories anchored</span>
            <span className="val">{storiesAtViewYear.length}</span>
          </div>
          <div>
            <span className="lbl">Events past</span>
            <span className="val">
              {datedTimelineEvents.filter((e) => e.year <= viewYear).length} /{' '}
              {datedTimelineEvents.length}
            </span>
          </div>
          <div>
            <span className="lbl">Events this year</span>
            <span className="val">{eventsAtViewYear.length}</span>
          </div>
          <div>
            <span className="lbl">Uncertain dates</span>
            <span className="val">{timelineEvents.length - datedTimelineEvents.length}</span>
          </div>
        </div>
      </div>

      {workspace && onOpenCitation && (
        <WorldStateLanes workspace={workspace} year={viewYear} onOpen={onOpenCitation}
          editingEvent={!!(draft.id || draft.title || draft.description || draft.tags || draft.parentId)}
          disabled={saving || !!removal} />
      )}

      <div className="tl-event-list">
        {timelineEvents.length === 0 ? (
          <div className="world-empty-note">
            <Icon name="info" size={13} />
            <span>No timeline events yet.</span>
          </div>
        ) : (
          timelineEvents.map((event) => (
            <div key={event.id || event.title} className="tl-event-card">
              {focusAnchor?.source.kind === 'timeline_event' && focusAnchor.source.document_id === event.id && (
                <FocusedEvidence anchor={focusAnchor} />
              )}
              <button type="button" disabled={saving || !!removal} onClick={() => editEvent(event)}>
                <strong>{event.title}</strong>
                <span>{event.dateMode === 'relative'
                  ? 'Relative to ' + (parentNames.get(event.source.relative_to_event_id) ?? 'missing event')
                  : event.year == null ? event.dateMode
                  : (event.dateMode === 'exact' ? '' : event.dateMode + ' · ') + fmtYear(event.year, cal) + event.orderLabel}</span>
              </button>
              {onDeleteEvent && onPreviewEventRemoval && (
                <button
                  type="button"
                  className="tree-row-delete"
                  aria-label={`Delete ${event.title}`}
                  title={`Delete ${event.title}`}
                  disabled={saving || !!removal}
                  onClick={() => reviewRemoval(event)}
                >
                  <Icon name="x" size={11} />
                </button>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );
}

// ============================================================
// 4) CONTINUITY MODE — audit dashboard
// ============================================================
const AUDIT = [];

/**
 * Renders or coordinates Continuity Mode for the Story Writer UI UI flow.
 */
function ContinuityMode() {
  const [sev, setSev] = useState('all');
  const items = AUDIT.filter((a) => sev === 'all' || a.sev === sev);
  const counts = {
    high: AUDIT.filter((a) => a.sev === 'high').length,
    med: AUDIT.filter((a) => a.sev === 'med').length,
    low: AUDIT.filter((a) => a.sev === 'low').length,
    info: AUDIT.filter((a) => a.sev === 'info').length,
  };

  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>Continuity audit</h3>
        <span className="mode-sub">No audit run yet</span>
      </div>

      <div className="audit-summary">
        <div className="aud-stat sev-high">
          <span className="aud-num">{counts.high}</span>
          <span className="aud-lbl">Contradictions</span>
        </div>
        <div className="aud-stat sev-med">
          <span className="aud-num">{counts.med}</span>
          <span className="aud-lbl">Anachronisms</span>
        </div>
        <div className="aud-stat sev-low">
          <span className="aud-num">{counts.low}</span>
          <span className="aud-lbl">Drafts in use</span>
        </div>
        <div className="aud-stat sev-info">
          <span className="aud-num">{counts.info}</span>
          <span className="aud-lbl">Notices</span>
        </div>
      </div>

      <div className="filter-row">
        {[
          ['all', 'All'],
          ['high', 'High'],
          ['med', 'Medium'],
          ['low', 'Low'],
          ['info', 'Info'],
        ].map(([v, l]) => (
          <button key={v} className={'chip' + (sev === v ? ' on' : '')} onClick={() => setSev(v)}>
            {l}
          </button>
        ))}
        <span className="filter-sep" />
        <button className="chip ghost">
          <Icon name="sparkles" size={10} /> Re-run audit
        </button>
      </div>

      <div className="audit-list">
        {items.length === 0 && (
          <div className="tree-empty-card compact">
            <strong>No continuity results</strong>
            <span>Open a project document and run an audit to populate this panel.</span>
          </div>
        )}
        {items.map((a, i) => (
          <div key={i} className={'audit-card sev-' + a.sev}>
            <div className="aud-card-head">
              <span className={'aud-pill sev-' + a.sev}>
                {a.sev === 'med' ? 'MEDIUM' : a.sev.toUpperCase()}
              </span>
              <span className="aud-title">{a.title}</span>
              <span className="aud-where">{a.where}</span>
            </div>
            <div className="aud-body">
              <div className="aud-line">
                <span className="aud-tag">Canon</span>
                <span>{a.canon}</span>
              </div>
              <div className="aud-line">
                <span className="aud-tag found">Found</span>
                <span>{a.found}</span>
              </div>
            </div>
            <div className="aud-actions">
              {a.actions.map((act) => (
                <button
                  key={act}
                  className={
                    'btn-aud' +
                    (act.startsWith('Update manuscript') ||
                    act.startsWith('Promote') ||
                    act.startsWith('Pin')
                      ? ' primary'
                      : '')
                  }
                >
                  {act}
                </button>
              ))}
              <button className="btn-aud ghost" title="Jump to line">
                <Icon name="chevron" size={9} style={{ transform: 'rotate(-90deg)' }} /> Jump
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

// ============================================================
// 5) AI ASSISTANT MODE — convos / prompts / context preview
// ============================================================
const CONVERSATIONS = [];

/**
 * Stores the PROMPTS value used by the Story Writer UI workflow.
 */
const PROMPTS = [
  {
    name: 'Rewrite for atmosphere',
    icon: 'feather',
    desc: 'Tighten sensory load; preserve events.',
  },
  { name: 'Tighten dialogue', icon: 'users', desc: 'Remove hedges and stage business.' },
  {
    name: 'Continue from cursor',
    icon: 'sparkles',
    desc: '200–400 words; match style fingerprint.',
  },
  { name: 'Continuity check (selection)', icon: 'shield', desc: 'Flag canon contradictions only.' },
];

/**
 * Renders or coordinates AIMode for the Story Writer UI UI flow.
 */
function AIMode() {
  const [tab, setTab] = useState('convos');
  const tokensUsed = 0;
  const tokensMax = 8192;
  const tokenPct = (tokensUsed / tokensMax) * 100;
  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>AI assistant</h3>
        <span className="mode-sub">No model profile selected</span>
      </div>
      <div className="tab-strip">
        {[
          ['convos', 'Conversations'],
          ['prompts', 'Prompt library'],
          ['preview', 'Context preview'],
        ].map(([v, l]) => (
          <button
            key={v}
            className={'tab-strip-btn' + (tab === v ? ' on' : '')}
            onClick={() => setTab(v)}
          >
            {l}
          </button>
        ))}
      </div>

      {tab === 'convos' && (
        <div className="convos">
          {CONVERSATIONS.map((c, i) => (
            <div key={i} className="convo-row">
              <span className="convo-chap">{c.chapter}</span>
              <div className="convo-body">
                <div className="convo-title">{c.title}</div>
                <div className="convo-sub">
                  {c.model} · {c.ago}
                </div>
              </div>
              <button className="icon-btn-sm">
                <Icon name="more" size={12} />
              </button>
            </div>
          ))}
          {CONVERSATIONS.length === 0 && (
            <div className="tree-empty-card compact">
              <strong>No conversations</strong>
              <span>Open a document and ask the Assistant to start a thread.</span>
            </div>
          )}
        </div>
      )}

      {tab === 'prompts' && (
        <div className="prompts">
          {PROMPTS.map((p, i) => (
            <div key={i} className="prompt-row">
              <Icon name={p.icon} size={13} />
              <div className="prompt-body">
                <div className="prompt-name">{p.name}</div>
                <div className="prompt-desc">{p.desc}</div>
              </div>
              <button className="btn-sm">Use</button>
            </div>
          ))}
          <button className="add-row">
            <Icon name="plus" size={11} /> Add prompt template…
          </button>
        </div>
      )}

      {tab === 'preview' && (
        <div className="ctx-preview">
          <div className="ctx-line">
            <span className="ctx-key">view era</span>
            <span className="ctx-val">
              {PROJECT.calendar.yearPrefix} {PROJECT.calendar.presentYear}
            </span>
          </div>
          <div className="ctx-line">
            <span className="ctx-key">style</span>
            <span className="ctx-val">No project style profile</span>
          </div>
          <div className="ctx-line">
            <span className="ctx-key">canon lock</span>
            <span className="ctx-val on">enabled</span>
          </div>
          <div className="ctx-section">PINNED · {PINNED_ENTRIES.length}</div>
          {PINNED_ENTRIES.map((p) => {
            const e = ENTRIES.find((x) => x.id === p.id);
            return (
              <div key={p.id} className="ctx-pin">
                <Icon name="pin" size={10} />
                <span className="ctx-name">{e?.name}</span>
                <span className="ctx-tokens">{p.tokens}t</span>
              </div>
            );
          })}
          <div className="ctx-section">SUMMARIES</div>
          <div className="tree-empty-card compact">
            <strong>No summaries</strong>
            <span>Open a project to build context from its documents.</span>
          </div>
          <div className="ctx-token-bar">
            <div className="ctx-token-fill" style={{ width: `${tokenPct}%` }} />
            <span className="ctx-token-label">
              {tokensUsed.toLocaleString()} / {tokensMax.toLocaleString()} tokens
            </span>
          </div>
          <button className="btn-sm wide">
            <Icon name="files" size={11} /> Export packet (JSON)
          </button>
        </div>
      )}
    </div>
  );
}

// ============================================================
// 6) REVISIONS MODE
// ============================================================
const REVISIONS = [];

/**
 * Renders or coordinates Revisions Mode for the Story Writer UI UI flow.
 */
function RevisionsMode() {
  const [filter, setFilter] = useState('all');
  const items = REVISIONS.filter((r) => filter === 'all' || r.who === filter);
  return (
    <div className="mode-panel">
      <div className="mode-head">
        <h3>Revisions</h3>
        <span className="mode-sub">{REVISIONS.length} revisions</span>
      </div>
      <div className="filter-row">
        {[
          ['all', 'All'],
          ['human', 'Manual'],
          ['ai', 'AI'],
        ].map(([v, l]) => (
          <button
            key={v}
            className={'chip' + (filter === v ? ' on' : '')}
            onClick={() => setFilter(v)}
          >
            {l}
          </button>
        ))}
        <span className="filter-sep" />
        <button className="chip ghost">
          <Icon name="branch" size={10} /> Branch from here
        </button>
      </div>
      <div className="rev-list">
        {items.length === 0 && (
          <div className="tree-empty-card compact">
            <strong>No revisions</strong>
            <span>Save or preview changes in a project to build revision history.</span>
          </div>
        )}
        {items.map((r, i) => (
          <div key={i} className={'rev-row' + (r.current ? ' current' : '')}>
            <div className="rev-rail">
              <span className={'rev-dot who-' + r.who} />
              {i < items.length - 1 && <span className="rev-line" />}
            </div>
            <div className="rev-body">
              <div className="rev-head">
                <span className={'rev-who who-' + r.who}>{r.who === 'ai' ? 'AI' : 'you'}</span>
                <span className="rev-file">{r.file}</span>
                <span className="rev-ts">{r.ts}</span>
                {r.branched && (
                  <span className="rev-branch">
                    <Icon name="branch" size={9} /> branched
                  </span>
                )}
                {r.current && <span className="rev-current">HEAD</span>}
              </div>
              <div className="rev-summary">{r.summary}</div>
              <div className="rev-stats">
                <span className="add">+{r.adds}</span>
                <span className="del">−{r.dels}</span>
                <button className="rev-act">View diff</button>
                <button className="rev-act">Revert</button>
                <button className="rev-act">Branch</button>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

// ----- app.jsx -----
function selectionAiTaskLabel(workflow) {
  switch (workflow) {
    case 'continue':
      return 'Continue from cursor';
    case 'rewrite':
      return 'Rewrite selected text';
    case 'expand':
      return 'Expand selected text';
    case 'condense':
      return 'Condense selected text';
    default:
      return 'Revise selected text';
  }
}

/**
 * Renders or coordinates selection Ai Assistant Summary for the Story Writer UI UI flow.
 */
function selectionAiAssistantSummary(workflow, response, suggestion) {
  const replacement = (suggestion?.replacementText || '').trim();
  const explanation = (suggestion?.explanation || '').trim();
  if (explanation && explanation !== replacement) return explanation;

  const userVisibleText = (response?.parsed_response?.user_visible_text || '').trim();
  if (userVisibleText && userVisibleText !== replacement) return userVisibleText;

  switch (workflow) {
    case 'expand':
      return 'I expanded the selected text with added detail while keeping the original beat intact. Review the staged diff before applying it.';
    case 'condense':
      return 'I condensed the selected text to tighten the passage while preserving its core meaning. Review the staged diff before applying it.';
    case 'rewrite':
      return 'I rewrote the selected text while preserving the surrounding intent. Review the staged diff before applying it.';
    default:
      return 'I revised the selected text and staged the change for review.';
  }
}

/**
 * Renders or coordinates assistant Staged Edit Key For Message for the Story Writer UI UI
 * flow.
 */
function assistantStagedEditKeyForMessage(message, index) {
  return `${message.id}-${message.created_at}-${index}`;
}

/**
 * Renders or coordinates Story Writer Workspace for the Story Writer UI UI flow.
 */
export function StoryWriterWorkspace({
  project = null,
  workspace = null,
  activeDocument = null,
  documentTitle = null,
  documentContent = '',
  documentDirty = false,
  savingDocument = false,
  openDocumentTabs = [],
  activeDocumentTabId = null,
  dirtyDocumentCount = 0,
  recentProjects = [],
  onDocumentTitleChange = () => {},
  onDocumentChange = () => {},
  onEditorHistoryDepthChange = () => {},
  onSaveDocument = null,
  onSaveAllDocuments = null,
  closePending = false,
  recoveryStatus = null,
  onCreateStory = null,
  onUpdateStoryMetadata = null,
  onDeleteStory = null,
  onCreateChapter = null,
  onRenameChapter = null,
  onReorderChapters = null,
  onPublishSceneChange = null,
  onDeleteDocument = null,
  onSaveProjectCalendar = null,
  onCreateTimelineEvent = null,
  onUpdateTimelineEvent = null,
  onDeleteTimelineEvent = null,
  onPreviewTimelineEventRemoval = null,
  onRefreshTimelineEvents = null,
  onSaveWorldCategories = null,
  onCreateWorldEntry = null,
  onPreviewWorldEntryDelete = null,
  onDeleteWorldEntry = null,
  onReadWorldEntry = null,
  onReadEntityPeekCard = null,
  onOpenWorldEntryDocument = null,
  onSaveWorldEntry = null,
  onSetContextEntryPin = null,
  onAskAssistant = null,
  onRunSelectionEdit = null,
  onRunContinuityAudit = null,
  onUpdateContinuityIssueState = null,
  modelProfiles = [],
  activeModelProfileId = null,
  modelProfileStatus = null,
  modelProfileError = null,
  modelProfileTestResult = null,
  onSaveModelProfile = null,
  onSetActiveModelProfile = null,
  onDeleteModelProfile = null,
  onTestModelProfile = null,
  onRefreshModelProfiles = null,
  onClearModelProfileFeedback = null,
  onProposeWorldEntryEdit = null,
  onAcceptWorldEntryProposal = null,
  onRejectWorldEntryProposal = null,
  onOpenDocument = null,
  onOpenEvidenceOwner = null,
  onEntityLinksSaved = null,
  onWorldMemorySaved = null,
  onCloseDocumentTab = null,
  onImportExportWorkspaceChange = null,
  onOpenProject = () => {},
  onOpenRecentProject = () => {},
  onCloseProject = () => {},
  onQuit = () => {},
}) {
  const [tweaks, setTweak] = useTweaks(tweaksFromSettings(loadSettingsValues()));
  useEffect(() => {
    applyTweaks(tweaks);
  }, [tweaks]);
  const isRealProject = Boolean(project || workspace);
  const projectName = workspace?.project_name || project?.name || 'No project';
  const editorHistoryScopeKey = workspace?.root_path || project?.path || projectName;
  // Keep physical file paths intact for navigation, AI and publication requests.
  const undoProject = JSON.stringify([project?.id ?? workspace?.project_id, workspace?.resolved_root ?? editorHistoryScopeKey]);
  useOpenEditorHistory(undoProject, openDocumentTabs);
  const activeStoryForProject =
    workspace?.stories?.find((s) => s.id === workspace?.active_story_id) || workspace?.stories?.[0];
  const storyName = activeStoryForProject?.name || 'Draft';
  const activeProjectDocumentKey =
    activeDocumentTabId ||
    (activeDocument
      ? projectDocumentKey(activeDocument.story_id, activeDocument.document_id)
      : null);
  const activeDocumentTitle = activeDocument
    ? (documentTitle ?? activeDocument?.title ?? 'Chapter 1')
    : '';
  const activeDocumentIsManuscript = !!activeDocument && activeDocument.story_id !== 'world-entry';
  const activeOutlineModel = useMemo(
    () =>
      buildOutlineNavigationModel({
        documentKey: activeProjectDocumentKey,
        documentTitle: activeDocumentTitle || activeDocument?.title || '',
        content: documentContent ?? activeDocument?.content ?? '',
        enabled: activeDocumentIsManuscript,
      }),
    [
      activeDocument?.content,
      activeDocument?.title,
      activeDocumentIsManuscript,
      activeDocumentTitle,
      activeProjectDocumentKey,
      documentContent,
    ],
  );
  const activeUnsavedIndicator = useMemo(
    () =>
      buildUnsavedChangeIndicator({
        documentId: activeDocument?.document_id || null,
        title: activeDocumentTitle,
        dirty: !!documentDirty,
        saving: !!savingDocument,
        wordCount: activeDocument?.word_count || 0,
      }),
    [
      activeDocument?.document_id,
      activeDocument?.word_count,
      activeDocumentTitle,
      documentDirty,
      savingDocument,
    ],
  );

  const [activity, setActivity] = useActivity(workspace);
  const [searchMemory] = useState(() => ({}));
  const [searchRequest, setSearchRequest] = useState(0);
  const [chapterFind, setChapterFind] = useState(null);
  useEffect(() => { setChapterFind(null); }, [activeProjectDocumentKey]);
  const [editorialView, setEditorialView] = useState('notebook');
  const [editorialFocus, setEditorialFocus] = useState(null);
  const [planningOwner, setPlanningOwner] = useState(null);
  // The project-generation key retires these navigation hints on close or replacement.
  const [planningTarget, setPlanningTarget] = useState(null);
  const [milestoneOwner, setMilestoneOwner] = useState(null);
  const [taskProposal, setTaskProposal] = useState(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [guidePage, setGuidePage] = useState(null);
  const [newStoryOpen, setNewStoryOpen] = useState(false);
  const [storyMetadataStoryId, setStoryMetadataStoryId] = useState(null);
  const storyMetadataStory = storyMetadataStoryId
    ? workspace?.stories?.find((story) => story.id === storyMetadataStoryId) || null
    : null;
  const [newChapterOpen, setNewChapterOpen] = useState(false);
  const [newChapterStoryId, setNewChapterStoryId] = useState(null);
  const [renameChapterTarget, setRenameChapterTarget] = useState(null);
  const [calendarOpen, setCalendarOpen] = useState(false);
  const [catsOpen, setCatsOpen] = useState(false);

  // A dialog, its selected paths and any pending jobs belong to a single project session.
  const [publication, setPublication] = useState(null);
  const PublishingDialog = publication && publication.project === project &&
    publication.path === editorHistoryScopeKey ? publication.view : null;
  const [projectBackupOpen, setProjectBackupOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsGroup, setSettingsGroup] = useState(null);
  const openSettings = (group) => {
    setSettingsGroup(group || null);
    setSettingsOpen(true);
  };
  const [showDiff, setShowDiff] = useState(true);
  const [showWarn, setShowWarn] = useState(true);
  const [focusMode, setFocusMode] = useState(false);
  const {
    sidebarVisible, contextVisible, contextRevealMode, rightPanelMode,
    setSidebarVisible, setContextVisible, setContextRevealMode, setRightPanelMode,
    responsivePanelMode, applyResponsivePanelState, resetPanelIntent, intent: panelIntent,
  } = useWorkspacePanels(workspace, isRealProject, focusMode);
  const [assistantSessionsByDocument, setAssistantSessionsByDocument] = useState({});
  const assistantRequestSequenceRef = useRef(0);
  const assistantPendingRequestsRef = useRef({});
  const activeAssistantConversationKeyRef = useRef(null);
  const assistantProjectPathRef = useRef('');
  const documentContentRef = useRef('');
  const [statusVisible, setStatusVisible] = useState(true);
  const [cursorPosition, setCursorPosition] = useState({ line: 1, column: 1 });
  const [editorSelection, setEditorSelection] = useState(null);
  const [reviewProgress] = useState(() => new ReviewProgress());
  const [visibleSuggestion, setInlineSuggestion] = useState(null);
  const inlineSuggestionStageTokenRef = useRef(0);
  const issueDecisions = useRef(new Set());
  const [entityPeek, setEntityPeek] = useState({
    open: false,
    entryId: null,
    position: { x: 0, y: 0 },
    card: null,
    loading: false,
    error: null,
  });
  const entityPeekRequestRef = useRef(0);
  const [editorExternalValueRevision, setEditorExternalValueRevision] = useState(0);
  const [assistantDraftQuestion, setAssistantDraftQuestion] = useState({ text: '', revision: 0 });
  const [writingTarget, setWritingTarget] = useState(null);
  const [guideChoice, setGuideChoice] = useState(null);
  const [craftQuestion, setCraftQuestion] = useState(null);
  const [assistantComposerFocusRevision, setAssistantComposerFocusRevision] = useState(0);
  const [assistantAskSelection, setAssistantAskSelection] = useState(null);
  // Hiding a suggestion belongs to this exact draft and never changes send authorization.
  const [hiddenMentions, setHiddenMentions] = useState({});
  const mentionScope = JSON.stringify([editorHistoryScopeKey, activeDocument?.story_id, activeDocument?.document_id]);
  const ignoredAutomaticContextEntryIds = hiddenMentions[mentionScope] ?? EMPTY_WORLD_ENTRIES;
  const [selectionAiState, setSelectionAiState] = useState({
    action: null,
    error: null,
    startedAtMs: null,
  });
  const [continuityAuditResultsByDocument, setContinuityAuditResultsByDocument] = useState({});
  const [continuityAuditErrorsByDocument, setContinuityAuditErrorsByDocument] = useState({});
  // Multiple chapters may have requests pending. A late completion cannot release a newer run.
  const auditOwners = useRef(new Map());
  const [pendingAudits, setPendingAudits] = useState({});
  const [selectedContinuityIssueId, setSelectedContinuityIssueId] = useState(null);
  const [outlineStory,setOutlineStory]=useState(null);
  const [editorScrollTarget, setEditorScrollTarget] = useState(null);
  const { items: notices, notify: toast, dismiss: dismissNotice, resolve: resolveNotice } = useWorkspaceFeedback();
  const backupNotice = React.useCallback((message, icon) => toast(message,icon,'backup'),[toast]);

  const dailyBackup = useDailyBackup(workspace?.root_path, workspace?.project_id, backupNotice);
  useEffect(()=>{
    if(!dailyBackup.current?.busy && dailyBackup.current?.status && !dailyBackup.current.status.error) resolveNotice('backup');
  },[dailyBackup.current,resolveNotice]);

  const clearInlineSuggestion = (outcome = null) => {
    inlineSuggestionStageTokenRef.current += 1;
    if (outcome && inlineSuggestion) reviewProgress.finish(inlineSuggestion, outcome);
    if (reviewTargetId) reviewProgress.hide(reviewTargetId);
    setInlineSuggestion(null);
  };

  const stageInlineSuggestion = (suggestion, message, icon, source = documentContentRef.current) => {
    if (!reviewTargetId || reviewTargetId !== reviewTargetRef.current) return false;
    const insert = suggestion.workflow === 'continue';
    const cursor = insert ? insertionCursor(activeManuscriptEditorView(), source) : null;
    const generation = writingGeneration.current;
    const bound = stageInlineReview(source, suggestion, reviewTargetId, cursor, generation);
    if (!bound) {
      toast(insert ? 'The cursor or draft changed. Request a new continuation.' :
        'The draft changed. Review the source before trying again.', 'info');
      return false;
    }
    const token = inlineSuggestionStageTokenRef.current + 1;
    inlineSuggestionStageTokenRef.current = token;
    // A tab switch can precede the next frame. Record partial decisions and manual
    // corrections immediately. A continuation still needs the actual caret below.
    reviewProgress.remember(bound);
    setInlineSuggestion(null);

    // Always let CodeMirror receive an empty diff state before mounting the
    // next staged edit. This keeps selection edits, Assistant edits, and
    // Continuity fixes from stacking decorations.
    const applySuggestion = () => {
      if (inlineSuggestionStageTokenRef.current !== token || reviewTargetId !== reviewTargetRef.current) return;
      if (insert && (documentContentRef.current !== source || generation !== writingGeneration.current ||
          insertionCursor(activeManuscriptEditorView(), source) !== cursor)) {
        reviewProgress.hide(reviewTargetId);
        toast('The cursor or draft changed. Request a new continuation.', 'info');
        return;
      }
      setInlineSuggestion(bound);
      const firstHunk = bound.hunks?.[0];
      const scrollPosition = Number.isFinite(firstHunk?.rangeStart)
        ? firstHunk.rangeStart
        : suggestion?.rangeStart;
      // The continuation is already at the caret. Leave the editor selection alone.
      if (!insert && Number.isFinite(scrollPosition)) {
        setEditorScrollTarget((current) => ({
          position: editorOffset(documentContentRef.current, scrollPosition),
          revision: (current?.revision || 0) + 1,
        }));
      }
      if (message) toast(message, icon);
    };

    if (typeof window !== 'undefined' && typeof window.requestAnimationFrame === 'function') {
      window.requestAnimationFrame(applySuggestion);
    } else {
      setTimeout(applySuggestion, 0);
    }
    return true;
  };

  const syncWorkspaceAppearance = React.useCallback(
    (values) => {
      const nextTweaks = tweaksFromSettings(values);
      setTweak({
        accent: nextTweaks.accent,
        palette: nextTweaks.palette,
        density: nextTweaks.density,
        proseFont: nextTweaks.proseFont,
        uiScale: nextTweaks.uiScale,
      });
    },
    [setTweak],
  );

  const applyWorkspaceSettings = React.useCallback(
    (values) => {
      setStatusVisible(values['appearance.statusBar'] !== false);
      syncWorkspaceAppearance(values);
    },
    [syncWorkspaceAppearance],
  );

  useEffect(() => {
    setCursorPosition({ line: 1, column: 1 });
    setEditorSelection(null);
    setEditorExternalValueRevision(0);
    setAssistantDraftQuestion({ text: '', revision: 0 });
    setWritingTarget(null);
    setGuideChoice(null);
    setAssistantAskSelection(null);
    setSelectionAiState({ action: null, error: null });
    setEntityPeek((current) => ({ ...current, open: false }));
    setSelectedContinuityIssueId(null);
  }, [activeProjectDocumentKey]);

  useEffect(() => {
    setContinuityAuditResultsByDocument({});
    setContinuityAuditErrorsByDocument({});
    auditOwners.current.clear();
    setPendingAudits({});
  }, [workspace?.project_id, editorHistoryScopeKey]);

  useEffect(() => {
    const values = loadSettingsValues();
    applySettingsValues(values);
    applyWorkspaceSettings(values);
  }, [applyWorkspaceSettings]);

  // World-state-over-time: which year are we viewing the world AS OF?
  // Defaults to the active story's anchor (so editing a prequel shows the prequel-era world).
  const projectCalendar = useMemo(
    () => uiCalendarFromWorkspace(workspace?.calendar),
    [workspace?.calendar],
  );
  const projectTimelineEvents = useMemo(
    () => workspace?.timeline_events || EMPTY_WORLD_TIMELINE,
    [workspace?.timeline_events],
  );
  const activeStory = activeStoryForProject || STORIES.find((s) => s.active) || STORIES[0] || null;
  const activeStoryYear = storyAnchorYear(activeStory,projectTimelineEvents);
  const [viewYear, setViewYear] = useState(activeStoryYear ?? projectCalendar.presentYear);
  useEffect(() => {
    setViewYear(activeStoryYear ?? projectCalendar.presentYear);
  }, [activeStoryYear, projectCalendar.presentYear, workspace?.project_id]);
  const viewSource =
    workspace?.stories?.find((story) => storyAnchorYear(story,projectTimelineEvents) === viewYear) ||
    STORIES.find((s) => s.anchor?.year === viewYear) ||
    null;
  const newChapterStoryForProject =
    workspace?.stories?.find((story) => story.id === newChapterStoryId) || activeStoryForProject;
  const projectWorldCategories = useMemo(
    () => (workspace?.world_categories || []).map(uiCategoryFromWorkspace),
    [workspace?.world_categories],
  );
  const projectWorldEntries = useMemo(
    () => (workspace?.world_entries || []).map(uiEntryFromWorkspace),
    [workspace?.world_entries],
  );
  const [newWorldEntryOpen, setNewWorldEntryOpen] = useState(false);
  const [metadataEntryId, setMetadataEntryId] = useState(null);
  const metadataTab = metadataEntryId
    ? openDocumentTabs.find((tab) => tab.kind === 'worldEntry' && tab.entryId === metadataEntryId)
    : null;
  const [newWorldEntryCategoryId, setNewWorldEntryCategoryId] = useState(null);
  const [pendingDeleteDocument, setPendingDeleteDocument] = useState(null);
  const [restoreProjectPath, setRestoreProjectPath] = useState(null);
  const [deletingDocument, setDeletingDocument] = useState(false);
  const [pendingDeleteStory, setPendingDeleteStory] = useState(null);
  const [deletingStory, setDeletingStory] = useState(false);
  const [pendingDeleteWorldEntry, setPendingDeleteWorldEntry] = useState(null);
  const worldDeleteReview = useRef(0);
  const [deletingWorldEntry, setDeletingWorldEntry] = useState(false);
  const [activeWorldEntryId, setActiveWorldEntryId] = useState(null);
  const [activeWorldEntryDetails, setActiveWorldEntryDetails] = useState(null);
  const [worldEntryLoading, setWorldEntryLoading] = useState(false);
  const [worldEntryLoadError, setWorldEntryLoadError] = useState(null);
  const activeWorldEntry =
    projectWorldEntries.find((entry) => entry.id === activeWorldEntryId) || null;
  const activeWorldEntryCategory = activeWorldEntry
    ? projectWorldCategories.find((category) => category.id === activeWorldEntry.categoryId) || null
    : null;
  const activeOpenDocumentTab =
    openDocumentTabs.find((tab) => tab.id === activeDocumentTabId) || null;
  const activeWorldEntryDocumentId =
    activeOpenDocumentTab?.kind === 'worldEntry'
      ? activeOpenDocumentTab.entryId
      : typeof activeDocumentTabId === 'string' && activeDocumentTabId.startsWith('world-entry:')
        ? activeDocumentTabId.slice('world-entry:'.length)
        : null;
  const contextWorldEntry = activeWorldEntryDocumentId ? activeWorldEntry : null;
  const contextWorldEntryCategory = contextWorldEntry ? activeWorldEntryCategory : null;

  useEffect(() => {
    if (activeWorldEntryDocumentId && activeWorldEntryDocumentId !== activeWorldEntryId) {
      setActiveWorldEntryId(activeWorldEntryDocumentId);
    }
  }, [activeWorldEntryDocumentId, activeWorldEntryId]);

  useEffect(() => {
    let cancelled = false;
    if (!activeWorldEntryId || !isRealProject || !onReadWorldEntry) {
      setActiveWorldEntryDetails(null);
      setWorldEntryLoading(false);
      setWorldEntryLoadError(null);
      return () => {
        cancelled = true;
      };
    }

    setWorldEntryLoading(true);
    setWorldEntryLoadError(null);
    onReadWorldEntry(activeWorldEntryId)
      .then((details) => {
        if (!cancelled) setActiveWorldEntryDetails(details);
      })
      .catch((error) => {
        if (!cancelled) {
          setActiveWorldEntryDetails(null);
          setWorldEntryLoadError(
            formatRecoverableError({
              error,
              fallbackMessage: 'Could not load the world entry.',
              fallbackRecovery: ['Try reopening the entry or refreshing the project.'],
            }),
          );
        }
      })
      .finally(() => {
        if (!cancelled) setWorldEntryLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, [activeWorldEntryId, isRealProject, onReadWorldEntry, workspace?.world_entries]);

  const [tabs, setTabs] = useState([]);
  const [activeTabId, setActiveTabId] = useState(null);
  const projectTabs = useMemo(() => {
    if (!workspace) return [];
    const tabsSource =
      openDocumentTabs.length > 0
        ? openDocumentTabs
        : activeDocument
          ? workspace.documents.map((document) => {
              const id = projectDocumentKey(document.story_id, document.id);
              const isActive = id === activeProjectDocumentKey;
              return {
                id,
                storyId: document.story_id,
                documentId: document.id,
                title: isActive ? activeDocumentTitle : document.title,
                dirty: isActive && documentDirty,
              };
            })
          : [];
    return tabsSource.map((tab) => ({
      id: tab.id || projectDocumentKey(tab.storyId, tab.documentId),
      name: tab.title,
      icon: 'doc',
      modified: !!tab.dirty,
    }));
  }, [
    activeDocument,
    activeDocumentTitle,
    activeProjectDocumentKey,
    documentDirty,
    openDocumentTabs,
    workspace,
  ]);
  const projectTreeActiveTitleByKey = useMemo(() => {
    const names = new Map();
    openDocumentTabs.forEach((tab) =>
      names.set(tab.id || projectDocumentKey(tab.storyId, tab.documentId), tab.title),
    );
    return names;
  }, [openDocumentTabs]);
  const projectTreeDirtyKeys = useMemo(
    () =>
      new Set(
        openDocumentTabs
          .filter((tab) => tab.dirty)
          .map((tab) => tab.id || projectDocumentKey(tab.storyId, tab.documentId)),
      ),
    [openDocumentTabs],
  );
  const renderedTabs = isRealProject ? projectTabs : tabs;
  const renderedActiveTabId = isRealProject
    ? activeProjectDocumentKey || projectTabs[0]?.id || null
    : activeTabId;
  const aiConfigured = hasUsableModelProfile(modelProfiles, activeModelProfileId);
  const commandContext = useMemo(
    () => ({
      projectOpen: isRealProject,
      activeDocument: !!activeDocument,
      activeManuscript: activeDocumentIsManuscript,
      aiConfigured,
      unsavedChanges: dirtyDocumentCount > 0 || !!documentDirty,
      recentProjectCount: recentProjects.filter((project) => !project.missing).length,
      alternateDocumentCount: openDocumentTabs.length || workspace?.documents?.length || 0,
      openDocumentCount: openDocumentTabs.length || (activeDocument ? 1 : 0),
      worldCategoryCount: workspace?.world_categories?.length || 0,
      activeWorldEntry: !!activeWorldEntry,
      activeWorldEntryPinned: !!activeWorldEntry?.pinned,
      pinnedContextEntryCount: projectWorldEntries.filter((entry) => entry.pinned).length,
      outlineItemCount: activeOutlineModel.items.length,
    }),
    [
      activeDocument,
      activeDocumentIsManuscript,
      activeOutlineModel.items.length,
      activeWorldEntry,
      aiConfigured,
      dirtyDocumentCount,
      documentDirty,
      isRealProject,
      openDocumentTabs.length,
      projectWorldEntries,
      recentProjects,
      workspace,
    ],
  );
  const defaultAssistantModelProfileId = useMemo(() => {
    const active = modelProfiles.find(profile => profile.id === activeModelProfileId);
    if (active && modelProfileIsUsable(active)) return active.id;
    const usableProfile = modelProfiles.find(modelProfileIsUsable);
    return usableProfile?.id || modelProfiles[0]?.id || null;
  }, [modelProfiles, activeModelProfileId]);
  const commandPaletteItems = useMemo(
    () => buildCommandPaletteItems(commandContext),
    [commandContext],
  );
  const loadedSearchDocuments = useMemo(() => {
    const documents = openDocumentTabs
      .map((tab) => ({
        storyId: tab.kind === 'worldEntry' ? 'world-entry' : tab.storyId,
        documentId: tab.kind === 'worldEntry' ? tab.entryId : tab.documentId,
        title: tab.title,
        content: tab.content,
        targetType: tab.kind === 'worldEntry' ? 'world_entry' : 'manuscript',
      }))
      .filter((document) => document.storyId && document.documentId);

    if (documents.length === 0 && activeDocument) {
      documents.push({
        storyId: activeDocument.story_id,
        documentId: activeDocument.document_id,
        title: activeDocumentTitle || activeDocument.title,
        content: documentContent ?? activeDocument.content ?? '',
        targetType: activeDocument.story_id === 'world-entry' ? 'world_entry' : 'manuscript',
      });
    }

    return documents;
  }, [activeDocument, activeDocumentTitle, documentContent, openDocumentTabs]);
  const latestSearchDocuments = useRef(loadedSearchDocuments);
  latestSearchDocuments.current = loadedSearchDocuments;
  const activeAssistantConversationKey = assistantConversationKey(
    project?.path || workspace?.root_path || '',
    activeDocument,
  );
  // Scope and pending approvals belong to the project window. Bind the model before
  // App adds open drafts so preparation and execution see the same snapshots.
  const aiSession = useMemo(() => new AiOperationSession(), [editorHistoryScopeKey]);
  const interpretations = React.useSyncExternalStore(
    aiSession.interpretationSubscribe, aiSession.interpretationSnapshot,
  );
  const interpretation = interpretations.get(activeAssistantConversationKey);
  // Tab focus updates the workspace object without changing authored metadata.
  const memoryMetadata = useMemo(() => ({
    stories: workspace?.stories,
    documents: workspace?.documents,
    entries: workspace?.world_entries,
    categories: workspace?.world_categories,
    events: workspace?.timeline_events,
    calendar: workspace?.calendar,
  }), [workspace?.stories, workspace?.documents, workspace?.world_entries,
    workspace?.world_categories, workspace?.timeline_events, workspace?.calendar]);
  // Use the same raw passage ranges for the breadcrumb, search and approval controls.
  const activeScenes = activeOutlineModel.scenes;
  const sceneSuggestion = useSceneDefaults(workspace, activeOpenDocumentTab, cursorPosition, activeScenes);
  const sceneLabel = useMemo(() => {
    if (!activeDocumentIsManuscript) return 'Document';
    if (!activeScenes?.length) return 'No scenes';
    const start = sourceOffset(documentContent ?? activeDocument?.content ?? '', cursorPosition.selectionStart ?? 0);
    const index = activeScenes.findIndex((span) => start >= span.start && start <= span.end);
    return index < 0 ? 'Between scenes' : 'Scene ' + (index + 1);
  }, [activeDocumentIsManuscript, activeScenes, documentContent, activeDocument?.content, cursorPosition.selectionStart]);
  const activeContinuityDocumentKey = activeDocument
    ? projectDocumentKey(activeDocument.story_id, activeDocument.document_id)
    : null;
  const savedAudit = activeContinuityDocumentKey
    ? continuityAuditResultsByDocument[activeContinuityDocumentKey] || null
    : null;
  // A bounded response contains only the final section. Compare the entire submitted
  // draft instead, including changes made while the model was still working.
  const auditStale =
    savedAudit && (savedAudit.auditedContent !== (documentContent ?? activeDocument?.content ?? '') ||
      savedAudit.sceneVersion !== activeOpenDocumentTab?.diskVersion ||
      savedAudit.interpretation !== interpretation);
  const continuityAuditResult = auditStale ? null : savedAudit;
  const continuityAuditError = auditStale
    ? 'The draft or evidence scope has changed. Run the audit again to refresh highlights.'
    : activeContinuityDocumentKey
      ? continuityAuditErrorsByDocument[activeContinuityDocumentKey] || null
      : null;
  const continuityAuditLoading =
    !!activeContinuityDocumentKey && !!pendingAudits[activeContinuityDocumentKey];
  const allContinuityIssues = useMemo(() => continuityIssuesFromResponse(continuityAuditResult), [continuityAuditResult]);
  const { staleIssueIds, check: checkIssueEvidence } = useAuditFreshness(
    editorHistoryScopeKey, continuityAuditResult, loadedSearchDocuments, memoryMetadata,
  );
  const activeContinuityIssues = useMemo(() => activeContinuityIssuesForDisplay(allContinuityIssues)
    .filter((issue) => !staleIssueIds.includes(issue.id)), [allContinuityIssues, staleIssueIds]);
  const continuityIssueCount = continuityAuditIssueCounts(activeContinuityIssues).total;
  const inlineContinuityWarnings = useMemo(
    () =>
      buildInlineContinuityWarnings({
        documentId: activeDocument?.document_id || null,
        content: documentContent ?? activeDocument?.content ?? '',
        issues: activeContinuityIssues.filter((issue) => issue.story_id === activeDocument?.story_id && !!issue.evidence?.length),
        evidence: continuityAuditResult?.coverage?.evidence,
      }).warnings,
    [
      activeContinuityIssues,
      activeDocument?.content,
      activeDocument?.document_id,
      activeDocument?.story_id,
      documentContent,
      continuityAuditResult,
    ],
  );
  const selectedInlineContinuityWarning = inlineContinuityWarningByIssueId(
    inlineContinuityWarnings,
    selectedContinuityIssueId,
  );
  const selectedContinuityIssue =
    activeContinuityIssues.find((issue) => issue.id === selectedContinuityIssueId) || null;
  useEffect(() => {
    if (
      selectedContinuityIssueId &&
      !activeContinuityIssues.some((issue) => issue.id === selectedContinuityIssueId)
    ) {
      setSelectedContinuityIssueId(null);
    }
  }, [activeContinuityIssues, selectedContinuityIssueId]);
  const assistantContextCandidates = useMemo(
    () =>
      buildAssistantContextCandidates(
        documentContent ?? activeDocument?.content ?? '',
        '',
        workspace?.world_entries || EMPTY_WORLD_ENTRIES,
        ignoredAutomaticContextEntryIds,
        activeDocument?.entity_links ?? [],
        editorSelection?.selectedText ?? '',
      ),
    [
      activeDocument?.content,
      documentContent,
      ignoredAutomaticContextEntryIds,
      activeDocument?.entity_links,
      editorSelection?.selectedText,
      workspace?.world_entries,
    ],
  );
  const automaticContextCandidates = useMemo(
    () => assistantContextCandidates.filter((candidate) => candidate.source === 'automatic'),
    [assistantContextCandidates],
  );
  const pinnedDocumentContextDocuments = useMemo(() => {
    const activeStoryId = activeDocument?.story_id;
    const activeDocumentId = activeDocument?.document_id;
    return (workspace?.documents || [])
      .filter((document) => document.pinned)
      .filter((document) => document.story_id !== activeStoryId || document.id !== activeDocumentId)
      .map((document) => ({
        storyId: document.story_id,
        documentId: document.id,
        source: 'pinned',
        reason: 'Pinned document',
        priority: 0,
      }));
  }, [activeDocument?.document_id, activeDocument?.story_id, workspace?.documents]);

  activeAssistantConversationKeyRef.current = activeAssistantConversationKey;
  assistantProjectPathRef.current = project?.path || workspace?.root_path || '';
  documentContentRef.current = documentContent || '';
  const activeContinuityDocument = activeDocument
    ? {
        story_id: activeDocument.story_id,
        document_id: activeDocument.document_id,
        title: activeDocumentTitle || activeDocument.title,
        content: documentContent ?? activeDocument.content ?? '',
        word_count: activeDocument.word_count || 0,
        scene_count: activeDocument.scene_count || 0,
      }
    : null;
  const activeRevisionTarget = useMemo(
    () => revisionTargetFromDocument(activeDocument, activeDocumentTitle),
    [activeDocument, activeDocumentTitle],
  );
  const assistantSessionForActiveDocument = activeAssistantConversationKey
    ? assistantSessionsByDocument[activeAssistantConversationKey] || EMPTY_ASSISTANT_SESSION
    : EMPTY_ASSISTANT_SESSION;

  // A reused title or identical passage in another document cannot authorize an edit.
  const reviewTargetId = activeProjectDocumentKey
    ? JSON.stringify([aiSession.id, activeProjectDocumentKey, undoScope(undoProject, activeOpenDocumentTab)])
    : null;
  const writingDrafts = useWritingDrafts(
    workspace, aiSession.id,
    activeDocumentIsManuscript ? activeDocument.story_id : undefined,
    activeDocumentIsManuscript ? activeDocument.document_id : undefined,
  );
  const reviewTargetRef = useRef(reviewTargetId);
  reviewTargetRef.current = reviewTargetId;
  // Restore a preview, never its authorization. Acceptance still checks source versions,
  // the live cursor, evidence and the exact joins displayed before leaving this tab.
  const inlineSuggestion = visibleSuggestion?.targetId === reviewTargetId ? visibleSuggestion : null;
  React.useLayoutEffect(() => {
    inlineSuggestionStageTokenRef.current += 1;
    setInlineSuggestion(reviewProgress.active(reviewTargetId));
  }, [reviewProgress, reviewTargetId]);
  React.useEffect(() => {
    const live = new Set(openDocumentTabs.map(tab =>
      JSON.stringify([aiSession.id, tab.id, undoScope(undoProject, tab)])));
    if (reviewTargetId) live.add(reviewTargetId);
    reviewProgress.retain(live);
  }, [reviewProgress, aiSession, undoProject, openDocumentTabs, reviewTargetId]);
  // Editorial file access is opt-in. Keep a single version across imports and task edits.
  const editorialOpen = sidebarVisible && activity === 'editorial';
  const proposalOpen = taskProposal && taskProposal.owner === reviewTargetId &&
    taskProposal.suggestion === inlineSuggestion && taskProposal.generation === activeOpenDocumentTab?.generation;
  const reviewLibrary = useReviewLibrary(workspace, !!isRealProject && (!!proposalOpen ||
    (sidebarVisible && ['editorial','craft','continuity'].includes(activity))));
  const editorialMarks = useAnnotationMarks(editorialOpen ? reviewLibrary.data : null, editorialOpen ? activeOpenDocumentTab : null);
  const editorialStory = activeDocumentIsManuscript ? activeDocument.story_id : workspace?.active_story_id;
  const nativeProgress = React.useSyncExternalStore(aiSession.subscribe, aiSession.progressSnapshot);
  const activeOperation = nativeProgress.get(activeAssistantConversationKey);
  useEffect(() => () => aiSession.dispose(), [aiSession]);
  const askProjectId = project?.id ?? workspace?.project_id;
  const askSelectionValid = assistantAskSelection &&
    askSelectionCurrent(assistantAskSelection, askProjectId, activeOpenDocumentTab) &&
    activeOpenDocumentTab?.content === (documentContent ?? activeDocument?.content ?? '');
  const activeAssistantAskSelection =
    assistantAskSelection &&
    assistantAskSelection.storyId === activeDocument?.story_id &&
    assistantAskSelection.documentId === activeDocument?.document_id
      ? askSelectionValid ? assistantAskSelection : { ...assistantAskSelection, invalidated: true }
      : null;
  // Keep a stale marker until the author explicitly detaches or reselects. Otherwise an old
  // question could silently become an ordinary full-chapter request after an edit or tab switch.
  React.useLayoutEffect(() => {
    aiSession.reconcile(openDocumentTabs, activeDocumentTabId);
    if (assistantAskSelection && !askSelectionValid && !assistantAskSelection.invalidated)
      setAssistantAskSelection({ ...assistantAskSelection, invalidated: true, text: '' });
  }, [aiSession, openDocumentTabs, activeDocumentTabId, assistantAskSelection, askSelectionValid]);
  const currentAskSnapshot = useRef(null);
  currentAskSnapshot.current = askSelectionValid ? activeAssistantAskSelection : null;
  const askHighlight = useMemo(
    () => activeAssistantAskSelection && askSelectionValid
      ? askSelectionHighlight(activeAssistantAskSelection, activeOpenDocumentTab.content)
      : activeAssistantAskSelection,
    [activeAssistantAskSelection, askSelectionValid, activeOpenDocumentTab?.content],
  );
  const aiApproval = (profileId = null) => aiSession.bind(
    activeAssistantConversationKey,
    profileId || assistantSessionForActiveDocument.modelProfileId || defaultAssistantModelProfileId,
    sceneSuggestion,
  );
  const selectedAssistantContextLimit = useMemo(() => {
    const selectedProfileId =
      assistantSessionForActiveDocument.modelProfileId || defaultAssistantModelProfileId;
    const selectedProfile = modelProfiles.find((profile) => profile.id === selectedProfileId);
    return selectedProfile?.context_limit || 32768;
  }, [
    assistantSessionForActiveDocument.modelProfileId,
    defaultAssistantModelProfileId,
    modelProfiles,
  ]);
  const assistantContextBudget = useMemo(
    () =>
      buildContextBudgetAwareness(
        activeDocument
          ? {
              storyId: activeDocument.story_id,
              documentId: activeDocument.document_id,
              title: activeDocumentTitle || activeDocument.title,
              content: documentContent ?? activeDocument.content ?? '',
            }
          : null,
        assistantContextCandidates,
        selectedAssistantContextLimit,
      ),
    [
      activeDocument,
      activeDocumentTitle,
      assistantContextCandidates,
      documentContent,
      selectedAssistantContextLimit,
    ],
  );

  const updateAssistantSessionForKey = React.useCallback((sessionKey, update) => {
    if (!sessionKey) return;
    setAssistantSessionsByDocument((current) => {
      const previous = current[sessionKey] || EMPTY_ASSISTANT_SESSION;
      const patch = typeof update === 'function' ? update(previous) : update;
      return {
        ...current,
        [sessionKey]: {
          ...previous,
          ...patch,
        },
      };
    });
  }, []);
  const setAssistantMessagesForActiveDocument = React.useCallback(
    (messages) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { messages });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const setAssistantContextDetailsForActiveDocument = React.useCallback(
    (contextPlan, retrievalSteps) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { contextPlan, retrievalSteps });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const setAssistantDecomposedRewriteForActiveDocument = React.useCallback(
    (decomposedRewrite) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { decomposedRewrite });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const setAssistantProgressEventsForActiveDocument = React.useCallback(
    (progressEvents) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { progressEvents });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const setAssistantStagedEditsForActiveDocument = React.useCallback(
    (stagedEditsByMessageKey) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { stagedEditsByMessageKey });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const setAssistantModelProfileForActiveDocument = React.useCallback(
    (modelProfileId) => {
      updateAssistantSessionForKey(activeAssistantConversationKey, { modelProfileId });
    },
    [activeAssistantConversationKey, updateAssistantSessionForKey],
  );
  const appendSelectionAiAssistantResult = React.useCallback(
    (sessionKey, workflow, response, suggestion) => {
      if (!sessionKey || !suggestion) return;
      const createdAt = new Date().toISOString();
      const idBase = `selection_${workflow}_${Date.now()}`;
      const userMessage = {
        id: `${idBase}_user`,
        role: 'user',
        text: selectionAiTaskLabel(workflow),
        requiresAttachment: true,
        created_at: createdAt,
      };
      const assistantMessage = {
        id: `${idBase}_assistant`,
        role: 'assistant',
        text: selectionAiAssistantSummary(workflow, response, suggestion),
        requiresAttachment: true,
        evidence: responseEvidence(response?.parsed_response?.metadata?.evidence),
        created_at: createdAt,
      };

      updateAssistantSessionForKey(sessionKey, (previous) => {
        const previousMessages = previous.messages || [];
        const assistantIndex = previousMessages.length + 1;
        const stagedEditKey = assistantStagedEditKeyForMessage(assistantMessage, assistantIndex);
        return {
          messages: [...previousMessages, userMessage, assistantMessage],
          contextPlan: response?.prepared_request?.context_plan ?? previous.contextPlan,
          retrievalSteps: response?.retrieval_steps ?? previous.retrievalSteps,
          stagedEditsByMessageKey: {
            ...(previous.stagedEditsByMessageKey || {}),
            [stagedEditKey]: suggestion,
          },
        };
      });
    },
    [updateAssistantSessionForKey],
  );
  const appendSelectionAiAssistantFailure = React.useCallback(
    (sessionKey, workflow, error, target) => {
      if (!sessionKey) return;
      const createdAt = new Date().toISOString();
      const idBase = `selection_${workflow}_${Date.now()}`;
      const userMessage = {
        id: `${idBase}_user`,
        role: 'user',
        text: selectionAiTaskLabel(workflow),
        requiresAttachment: true,
        created_at: createdAt,
      };
      const assistantMessage = assistantErrorMessage(error, {
        kind: 'selection_edit',
        workflow,
        // A retry carries only a local pointer. Never copy private briefs into conversation history.
        reopenWritingBrief: !!target,
        writingStepId: target?.stepId,
        label: selectionAiTaskLabel(workflow),
      });

      updateAssistantSessionForKey(sessionKey, (previous) => ({
        messages: [...(previous.messages || []), userMessage, assistantMessage],
      }));
    },
    [updateAssistantSessionForKey],
  );
  const beginAssistantRequestForKey = React.useCallback(
    (sessionKey) => {
      if (!sessionKey) return null;
      const requestId = assistantRequestSequenceRef.current + 1;
      assistantRequestSequenceRef.current = requestId;
      assistantPendingRequestsRef.current = {
        ...assistantPendingRequestsRef.current,
        [sessionKey]: { requestId, stopped: false },
      };
      updateAssistantSessionForKey(sessionKey, {
        loading: true,
        error: null,
        progressEvents: EMPTY_ASSISTANT_PROGRESS_EVENTS,
      });
      return requestId;
    },
    [updateAssistantSessionForKey],
  );
  const stopAssistantRequestForKey = React.useCallback(
    (sessionKey) => {
      if (!sessionKey) return;
      // A queued request has never reached the server. Only a dispatched request needs
      // the remote-processing caveat after native Stop is acknowledged.
      const waiting = aiSession.progressSnapshot().get(sessionKey)?.waiting;
      void aiSession.stop(sessionKey).then((outcome) => {
        if (sessionKey !== activeAssistantConversationKeyRef.current) return;
        if (waiting) toast('Removed the waiting request. Nothing was sent.', 'info');
        else if (outcome === 'cancelled') toast('Stopped locally. Remote processing may continue.', 'info');
        else if (outcome !== 'already_terminal') toast('Ignored later results. Local Stop could not be confirmed.', 'info');
      });
      const pending = assistantPendingRequestsRef.current[sessionKey];
      if (pending) {
        assistantPendingRequestsRef.current = {
          ...assistantPendingRequestsRef.current,
          [sessionKey]: { ...pending, stopped: true },
        };
      }
      updateAssistantSessionForKey(sessionKey, { loading: false });
    },
    [aiSession, toast, updateAssistantSessionForKey],
  );
  const completeAssistantRequestForKey = React.useCallback(
    (sessionKey, requestId, patch = {}) => {
      if (!sessionKey) return;
      const pending = assistantPendingRequestsRef.current[sessionKey];
      if (!pending || pending.requestId !== requestId) return;
      const { [sessionKey]: _completed, ...remaining } = assistantPendingRequestsRef.current;
      assistantPendingRequestsRef.current = remaining;
      updateAssistantSessionForKey(sessionKey, { loading: false, ...patch });
    },
    [updateAssistantSessionForKey],
  );
  const assistantRequestIsStopped = React.useCallback((sessionKey, requestId) => {
    const pending = sessionKey ? assistantPendingRequestsRef.current[sessionKey] : null;
    return !pending || pending.requestId !== requestId || pending.stopped;
  }, []);
  const buildAssistantInputForQuestion = React.useCallback(
    (question, priorMessages = [], samplingMode = 'drafting') => {
      if (!activeDocument) return null;
      const assistantInput = {
        storyId: activeDocument.story_id,
        documentId: activeDocument.document_id,
        question,
        modelProfileId:
          assistantSessionForActiveDocument.modelProfileId || defaultAssistantModelProfileId,
        samplingMode,
        conversationTurns: assistantConversationTurnsForRequest(priorMessages),
        loadedDocument: {
          storyId: activeDocument.story_id,
          documentId: activeDocument.document_id,
          title: activeDocumentTitle || activeDocument.title,
          content: documentContent ?? activeDocument.content ?? '',
          wordCount: activeDocument.word_count || 0,
          sceneCount: activeDocument.scene_count || 0,
        },
      };
      if (activeAssistantAskSelection) {
        if (activeAssistantAskSelection.invalidated) {
          toast('Select the passage again or exit Ask mode before sending.', 'info');
          throw new AiPreviewCancelled();
        }
        assistantInput.selectionAttachment = activeAssistantAskSelection;
        assistantInput.conversationTurns = [];
      }
      if (pinnedDocumentContextDocuments.length > 0) {
        assistantInput.contextDocuments = pinnedDocumentContextDocuments;
      }
      return assistantInput;
    },
    [
      activeDocument,
      activeDocumentTitle,
      assistantSessionForActiveDocument.modelProfileId,
      activeAssistantAskSelection,
      defaultAssistantModelProfileId,
      documentContent,
      pinnedDocumentContextDocuments,
    ],
  );
  const saveCurrentDocumentRef = useRef(async () => {});
  saveCurrentDocumentRef.current = async () => {
    if (onSaveDocument) {
      try {
        const result = await onSaveDocument();
        if (result === false) return;
        toast('Saved ' + activeDocumentTitle, 'check', 'save:'+activeProjectDocumentKey);
      } catch (error) {
        toast(
          formatRecoverableError({
            error,
            fallbackMessage: 'Could not save the current document.',
            fallbackRecovery: ['Check that the project folder is still available and try again.'],
          }),
          'x', 'save:'+activeProjectDocumentKey,
        );
      }
      return;
    }

    toast('Saved ' + (tabs.find((t) => t.id === activeTabId)?.name || 'file'), 'check');
    setTabs((ts) => ts.map((t) => (t.id === activeTabId ? { ...t, modified: false } : t)));
  };

  const openFile = (id) => {
    if (isRealProject) {
      if (typeof id === 'string' && id.startsWith('world-entry:')) {
        const entryId = id.slice('world-entry:'.length);
        setActiveWorldEntryId(entryId);
        onOpenWorldEntryDocument?.(entryId);
        return;
      }
      const { storyId, documentId } = parseProjectDocumentKey(id);
      if (storyId && documentId) onOpenDocument?.(storyId, documentId);
      return;
    }
    if (!tabs.find((t) => t.id === id)) {
      const meta = lookupFileMeta(id);
      setTabs((ts) => [...ts, meta]);
    }
    setActiveTabId(id);
  };
  const { openCitation, focusAnchor, sourceAnchor } = useEvidenceNavigation({
    projectId: workspace?.project_id,
    path: editorHistoryScopeKey,
    activeTab: activeProjectDocumentKey,
    metadata: memoryMetadata,
    timelineVisible: sidebarVisible && activity === 'timeline',
    documents: loadedSearchDocuments,
    openOwner: onOpenEvidenceOwner,
    setScroll: setEditorScrollTarget,
    notify: toast,
    onTimeline: () => {
      leaveFocusModeForWorkspacePanel();
      setActivity('timeline');
      setSidebarVisible(true);
      closeContextPanelForLeftPanel();
    },
    onContext: () => {
      if (!contextVisible || rightPanelMode !== 'context') toggleContextPanel();
    },
  });
  const openSearchResult = (result) => {
    if (!result) return;
    if (result.targetType === 'world_entry' && result.entryId) {
      openWorldEntry(result.entryId);
    } else if (result.storyId && result.documentId) {
      openFile(projectDocumentKey(result.storyId, result.documentId));
    } else {
      openFile(result.openTargetId || result.targetId);
    }

    if (Number.isFinite(result.matchStart)) {
      setEditorScrollTarget((current) => ({
        position: result.matchStart,
        revision: (current?.revision || 0) + 1,
      }));
    }
    toast('Opened ' + (result.title || 'search result'), 'search');
  };
  const closeTab = (id) => {
    if (isRealProject) {
      onCloseDocumentTab?.(id);
      return;
    }
    setTabs((ts) => ts.filter((t) => t.id !== id));
    if (activeTabId === id && tabs.length > 1) {
      const next = tabs.find((t) => t.id !== id);
      setActiveTabId(next ? next.id : null);
    }
  };
  const createTimelineAnchor = (story) => {
    if (story.mode === 'exact') return 'exact:' + story.year;
    if (story.mode === 'relative') return 'event:' + story.relTo + ':' + story.offset;
    if (story.mode === 'vague') return 'vague:' + (story.era || story.vagueNote || 'unspecified');
    return 'unknown:' + (story.vagueNote || 'unspecified');
  };
  const createStoryFromModal = async (story) => {
    const input = {
      name: story.name.trim(),
      kind: story.kind,
      status: story.status,
      timelineAnchor: createTimelineAnchor(story),
      logline: story.logline || '',
    };
    if (isRealProject && onCreateStory) {
      try {
        await onCreateStory(input);
        toast('Created ' + input.name, 'plus');
      } catch (error) {
        toast(
          formatRecoverableError({
            error,
            fallbackMessage: 'Could not create the story.',
            fallbackRecovery: ['Check project write permissions and try again.'],
          }),
          'x',
        );
        return;
      }
    }
    setNewStoryOpen(false);
  };
  const openStoryMetadataModal = (storyId = activeStoryForProject?.id) => {
    if (!storyId) {
      toast('Select a story before editing metadata.', 'info');
      return;
    }
    setStoryMetadataStoryId(storyId);
  };
  const saveStoryMetadataFromModal = async (story) => {
    if (!story?.storyId || !onUpdateStoryMetadata) return;
    try {
      await onUpdateStoryMetadata(story);
      setStoryMetadataStoryId(null);
      toast('Updated ' + story.name.trim(), 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not update the story metadata.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    }
  };
  const openNewChapterModal = (storyId = null) => {
    setNewChapterStoryId(
      storyId || activeStoryForProject?.id || workspace?.active_story_id || null,
    );
    setNewChapterOpen(true);
  };
  const createChapterFromModal = async (chapter) => {
    const input = {
      storyId:
        newChapterStoryForProject?.id ||
        activeStoryForProject?.id ||
        workspace?.active_story_id ||
        null,
      title: chapter.title.trim(),
      kind: chapter.kind,
      status: chapter.status,
    };
    if (isRealProject && onCreateChapter) {
      try {
        await onCreateChapter(input);
        toast('Created ' + input.title, 'plus');
      } catch (error) {
        toast(
          formatRecoverableError({
            error,
            fallbackMessage: 'Could not create the chapter.',
            fallbackRecovery: ['Check project write permissions and try again.'],
          }),
          'x',
        );
        return;
      }
    }
    setNewChapterOpen(false);
    setNewChapterStoryId(null);
  };
  const openRenameChapterModal = (storyId, documentId) => {
    const document = workspace?.documents?.find(
      (candidate) => candidate.story_id === storyId && candidate.id === documentId,
    );
    if (!document) {
      toast('Document was not found.', 'info');
      return;
    }
    const targetKey = projectDocumentKey(storyId, documentId);
    const openTab = openDocumentTabs.find((tab) => tab.id === targetKey);
    setRenameChapterTarget({
      storyId,
      documentId,
      title: openTab?.title || document.title,
    });
  };
  const renameChapterFromModal = async ({ storyId, documentId, title }) => {
    if (!storyId || !documentId || !onRenameChapter) return;
    try {
      await onRenameChapter({ storyId, documentId, title: title.trim() });
      setRenameChapterTarget(null);
      toast('Renamed ' + title.trim(), 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not rename the chapter.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    }
  };
  const moveProjectDocument = async (storyId, documentId, direction) => {
    if (!onReorderChapters) return;
    const storyDocuments = (workspace?.documents || [])
      .filter((document) => document.story_id === storyId)
      .slice()
      .sort((left, right) => left.display_order - right.display_order);
    const index = storyDocuments.findIndex((document) => document.id === documentId);
    const nextIndex = index + direction;
    if (index < 0 || nextIndex < 0 || nextIndex >= storyDocuments.length) return;

    const orderedDocumentIds = storyDocuments.map((document) => document.id);
    const [moved] = orderedDocumentIds.splice(index, 1);
    orderedDocumentIds.splice(nextIndex, 0, moved);
    try {
      await onReorderChapters({ storyId, orderedDocumentIds });
      toast('Moved ' + (storyDocuments[index]?.title || 'chapter'), 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not reorder chapters.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    }
  };
  const reorderProjectDocumentByDrop = async (storyId, draggedDocumentId, targetDocumentId) => {
    if (!onReorderChapters) return;
    const storyDocuments = (workspace?.documents || [])
      .filter((document) => document.story_id === storyId)
      .slice()
      .sort((left, right) => left.display_order - right.display_order);
    const sourceIndex = storyDocuments.findIndex((document) => document.id === draggedDocumentId);
    const targetIndex = storyDocuments.findIndex((document) => document.id === targetDocumentId);
    if (sourceIndex < 0 || targetIndex < 0 || sourceIndex === targetIndex) return;

    const orderedDocumentIds = storyDocuments.map((document) => document.id);
    const [moved] = orderedDocumentIds.splice(sourceIndex, 1);
    orderedDocumentIds.splice(targetIndex, 0, moved);
    try {
      await onReorderChapters({ storyId, orderedDocumentIds });
      const movedTitle = storyDocuments[sourceIndex]?.title || 'chapter';
      toast('Moved ' + movedTitle, 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not reorder chapters.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    }
  };
  const saveWorldCategoriesFromModal = async (categories, review) => {
    if (!isRealProject || !onSaveWorldCategories) return;
    try {
      await onSaveWorldCategories(categories, review);
      toast('Saved world categories', 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not save world categories.',
          fallbackRecovery: [
            'Check that entries are still assigned to valid categories and try again.',
          ],
        }),
        'x',
      );
      throw error;
    }
  };
  const openAddCategoryModal = () => {
    setCatsOpen('add');
  };
  const openNewWorldEntryModal = (categoryId = null) => {
    const validCategoryId = projectWorldCategories.some((category) => category.id === categoryId)
      ? categoryId
      : projectWorldCategories[0]?.id || null;
    setNewWorldEntryCategoryId(validCategoryId);
    setNewWorldEntryOpen(true);
  };
  const createWorldEntryFromModal = async (entry, review) => {
    if (!isRealProject || !onCreateWorldEntry) return;
    try {
      const created = await onCreateWorldEntry(entry, review);
      if (created?.id) {
        setActiveWorldEntryId(created.id);
        onOpenWorldEntryDocument?.(created.id);
      }
      toast('Created ' + entry.name, 'plus');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not create the world entry.',
          fallbackRecovery: ['Check project write permissions and try again.'],
        }),
        'x',
      );
      throw error;
    }
  };
  const openWorldEntry = (entryId) => {
    setActiveWorldEntryId(entryId);
    onOpenWorldEntryDocument?.(entryId);
  };
  const closeEntityPeek = () => {
    setEntityPeek((current) => ({ ...current, open: false }));
  };
  const showEntityPeek = async (interaction) => {
    const entryId = interaction?.entryId;
    if (!entryId) return;
    const rect = interaction.rect;
    const position = {
      x: Math.max(8, rect?.left ?? 24),
      y: Math.max(8, (rect?.bottom ?? 48) + 8),
    };
    const requestId = entityPeekRequestRef.current + 1;
    entityPeekRequestRef.current = requestId;
    setEntityPeek({
      open: true,
      entryId,
      position,
      card: null,
      loading: true,
      error: null,
    });

    try {
      if (!onReadEntityPeekCard) {
        throw new Error('Entry preview is unavailable.');
      }
      const response = await onReadEntityPeekCard(entryId, viewYear);
      if (entityPeekRequestRef.current !== requestId) return;
      setEntityPeek({
        open: true,
        entryId,
        position,
        card: response?.card || null,
        loading: false,
        error: null,
      });
    } catch (error) {
      if (entityPeekRequestRef.current !== requestId) return;
      setEntityPeek({
        open: true,
        entryId,
        position,
        card: null,
        loading: false,
        error: String(error),
      });
    }
  };
  const setWorldEntryPin = async (entryId, pinned) => {
    if (!isRealProject || !onSetContextEntryPin) {
      toast('Open a project world entry before updating context pins.', 'info');
      return;
    }

    try {
      await onSetContextEntryPin(entryId, pinned);
      toast(
        (pinned ? 'Pinned ' : 'Unpinned ') +
          (projectWorldEntries.find((entry) => entry.id === entryId)?.name || 'entry'),
        pinned ? 'pin' : 'check',
      );
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not update the context pin.',
          fallbackRecovery: ['Try refreshing the project and updating the pin again.'],
        }),
        'x',
      );
    }
  };
  const ignoreAutomaticContextEntry = React.useCallback((entryId) => {
    setHiddenMentions((current) => ({
      ...current,
      [mentionScope]: [...new Set([...(current[mentionScope] ?? []), entryId])],
    }));
  }, [mentionScope]);
  const unpinAllContextEntries = async () => {
    const pinnedEntries = projectWorldEntries.filter((entry) => entry.pinned);
    for (const entry of pinnedEntries) {
      await setWorldEntryPin(entry.id, false);
    }
  };
  const requestDeleteStory = (storyId = activeStoryForProject?.id) => {
    if (!storyId || !onDeleteStory) {
      toast('Select a story before deleting it.', 'info');
      return;
    }
    const story = workspace?.stories?.find((candidate) => candidate.id === storyId);
    if (!story) {
      toast('Story was not found.', 'info');
      return;
    }
    if (deletionBlocked(openDocumentTabs, { storyId: story.id }) ||
      (activeDocument?.story_id === story.id && (documentDirty || savingDocument))) {
      toast(deletionWarning, 'info');
      return;
    }
    const confirmation = buildDestructiveActionConfirmation({
      type: 'deleteStory',
      label: story.name,
    });
    setPendingDeleteStory({ storyId: story.id, title: story.name, confirmation });
  };
  const confirmDeleteStory = async () => {
    const pending = pendingDeleteStory;
    if (!pending || !onDeleteStory) return;
    setDeletingStory(true);
    try {
      await onDeleteStory(pending.storyId);
      setPendingDeleteStory(null);
      toast('Deleted ' + pending.title, 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not delete the story.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    } finally {
      setDeletingStory(false);
    }
  };
  const requestDeleteWorldEntry = async (entryId = activeWorldEntry?.id) => {
    const request = ++worldDeleteReview.current;
    if (!entryId || !onDeleteWorldEntry) {
      toast('Select a world entry before deleting it.', 'info');
      return;
    }
    const entry = projectWorldEntries.find((candidate) => candidate.id === entryId);
    if (!entry) {
      toast('World entry was not found.', 'info');
      return;
    }
    if (deletionBlocked(openDocumentTabs, { entryId: entry.id }) ||
      (activeDocument?.story_id === 'world-entry' && activeDocument?.document_id === entry.id &&
        (documentDirty || savingDocument))) {
      toast(deletionWarning, 'info');
      return;
    }
    try {
      const preview = await onPreviewWorldEntryDelete?.(entry.id);
      if (request !== worldDeleteReview.current) return;
      if (!preview?.guard || preview.title !== entry.name) {
        throw new Error('Refresh the world library and review the entry before deleting.');
      }
      const confirmation = buildDestructiveActionConfirmation({
        type: 'deleteWorldEntry',
        label: preview.title,
      });
      const factLabel = preview.factCount === 1 ? 'saved fact' : 'saved facts';
      confirmation.message += ' This includes its notes and ' + preview.factCount + ' ' + factLabel + '.';
      setPendingDeleteWorldEntry({
        entryId: entry.id,
        title: preview.title,
        confirmation,
        guard: preview.guard,
      });
    } catch (error) {
      if (request === worldDeleteReview.current) toast(String(error), 'x');
    }
  };
  const confirmDeleteWorldEntry = async () => {
    const pending = pendingDeleteWorldEntry;
    if (!pending || !onDeleteWorldEntry) return;
    setDeletingWorldEntry(true);
    try {
      await onDeleteWorldEntry(pending.entryId, pending.guard);
      if (activeWorldEntryId === pending.entryId) setActiveWorldEntryId(null);
      setPendingDeleteWorldEntry(null);
      toast('Deleted ' + pending.title, 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not delete the world entry.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    } finally {
      setDeletingWorldEntry(false);
    }
  };
  const requestDeleteDocument = async (
    storyId = activeOpenDocumentTab?.kind === 'manuscript'
      ? activeOpenDocumentTab.storyId
      : activeDocument?.story_id,
    documentId = activeOpenDocumentTab?.kind === 'manuscript'
      ? activeOpenDocumentTab.documentId
      : activeDocument?.document_id,
  ) => {
    if (!storyId || !documentId || !onDeleteDocument) {
      toast('Select a manuscript document before deleting it.', 'info');
      return;
    }
    const document = workspace?.documents?.find(
      (candidate) => candidate.story_id === storyId && candidate.id === documentId,
    );
    if (!document) {
      toast('Document was not found.', 'info');
      return;
    }

    const targetKey = projectDocumentKey(storyId, documentId);
    const matchingTab = openDocumentTabs.find((tab) => tab.id === targetKey);
    const title = matchingTab?.title || document.title || 'document';
    if (deletionBlocked(openDocumentTabs, { storyId, documentId }) ||
      (activeProjectDocumentKey === targetKey && (documentDirty || savingDocument))) {
      toast(deletionWarning, 'info');
      return;
    }
    const confirmation = buildDestructiveActionConfirmation({
      type: 'deleteDocument',
      label: title,
    });
    setPendingDeleteDocument({ storyId, documentId, title, confirmation });
  };
  const confirmDeleteDocument = async () => {
    const pending = pendingDeleteDocument;
    if (!pending || !onDeleteDocument) return;
    setDeletingDocument(true);
    try {
      await onDeleteDocument(pending.storyId, pending.documentId);
      setPendingDeleteDocument(null);
      toast('Deleted ' + pending.title, 'check');
    } catch (error) {
      toast(
        formatRecoverableError({
          error,
          fallbackMessage: 'Could not delete the document.',
          fallbackRecovery: ['Refresh the project and try again.'],
        }),
        'x',
      );
    } finally {
      setDeletingDocument(false);
    }
  };

  const currentResponsivePanelMode = () => responsivePanelModeFromWindow();

  const responsivePanelStateFor = (overrides = {}) =>
    reconcileResponsiveWorkspacePanels({
      mode: overrides.mode || currentResponsivePanelMode(),
      projectOpen: isRealProject,
      focusMode: overrides.focusMode ?? focusMode,
      sidebarVisible: overrides.sidebarVisible ?? panelIntent.sidebarVisible,
      contextVisible: overrides.contextVisible ?? panelIntent.contextVisible,
      contextRevealMode: overrides.contextRevealMode ?? panelIntent.contextRevealMode,
      preferredPanel: overrides.preferredPanel,
    });

  const currentFocusLayoutSnapshot = () => ({
    sidebarVisible,
    contextVisible,
    contextRevealMode,
    rightPanelMode,
  });

  const enterFocusMode = () => {
    const state = buildFocusModeState({
      enabled: true,
      projectOpen: isRealProject,
      activeDocument: !!activeDocument,
      layout: currentFocusLayoutSnapshot(),
    });
    if (state.disabledReason) {
      toast(state.disabledReason, 'info');
      return;
    }

    // CodeMirror retains its selection while chrome controls have the DOM focus.
    setFocusMode(true);
    activeManuscriptEditorView()?.focus();
  };

  const exitFocusMode = ({ restoreLayout = true } = {}) => {
    setFocusMode(false);
    if (restoreLayout) activeManuscriptEditorView()?.focus();
  };

  const leaveFocusModeForWorkspacePanel = () => {
    if (!focusMode) return;
    exitFocusMode({ restoreLayout: false });
  };

  const toggleFocusMode = () => {
    if (focusMode) {
      exitFocusMode();
    } else {
      enterFocusMode();
    }
  };

  const toggleContextPanel = () => {
    leaveFocusModeForWorkspacePanel();

    if (contextVisible && rightPanelMode === 'context') {
      setContextVisible(false);
      setContextRevealMode(false);
      return;
    }

    setRightPanelMode('context');
    applyResponsivePanelState(
      responsivePanelStateFor({
        focusMode: false,
        contextVisible: true,
        contextRevealMode: true,
        preferredPanel: 'context',
      }),
    );
  };

  const revealAssistantPanel = () => {
    leaveFocusModeForWorkspacePanel();
    setRightPanelMode('assistant');
    applyResponsivePanelState(
      responsivePanelStateFor({
        focusMode: false,
        contextVisible: true,
        contextRevealMode: true,
        preferredPanel: 'context',
      }),
    );
  };

  const toggleAssistantPanel = () => {
    if (contextVisible && rightPanelMode === 'assistant') {
      setContextVisible(false);
      setContextRevealMode(false);
      return;
    }

    revealAssistantPanel();
  };

  const selectContinuityIssue = React.useCallback(
    (issueId, passageStart) => {
      const range = inlineContinuityWarnings.find(
        (warning) =>
          warning.issueId === issueId &&
          (passageStart === undefined || (warning.sourceStart ?? warning.range.start) === passageStart),
      )?.range;
      setSelectedContinuityIssueId(issueId);
      // Opening Context can collapse the audit panel on compact windows. Keep the
      // numbered passage buttons available while the writer compares the evidence.
      if (activity !== 'continuity' || !sidebarVisible) {
        setRightPanelMode('context');
        applyResponsivePanelState(
          responsivePanelStateFor({
            focusMode: false,
            contextVisible: true,
            contextRevealMode: true,
            preferredPanel: 'context',
          }),
        );
      }

      if (!range) return;
      const editorView = activeManuscriptEditorView();
      if (editorView) {
        editorView.dispatch({
          selection: { anchor: range.start, head: range.end },
          effects: EditorView.scrollIntoView(range.start, { y: 'center' }),
        });
        editorView.focus();
        return;
      }

      setEditorScrollTarget((current) => ({
        position: range.start,
        revision: (current?.revision || 0) + 1,
      }));
    },
    [
      activity,
      sidebarVisible,
      inlineContinuityWarnings,
      applyResponsivePanelState,
      responsivePanelStateFor,
      setEditorScrollTarget,
    ],
  );

  const activeSelectionRange =
    editorSelection && selectionHasText(editorSelection)
      ? sourceSelectionRange(editorSelection, documentContent ?? activeDocument?.content ?? '')
      : null;

  // Capture the cursor from CodeMirror before a dialog can take focus. Its LF positions
  // must never be used as offsets in a raw CRLF manuscript.
  const writingGeneration = useRef(null);
  writingGeneration.current = activeOpenDocumentTab?.generation;
  const captureWritingTarget = (continuing, stepId = undefined) => {
    if (!activeDocumentIsManuscript || !reviewTargetId) {
      toast('Open a manuscript chapter to use writing tools.', 'info');
      return;
    }
    const source = documentContentRef.current;
    const offset = continuing ? insertionCursor(activeManuscriptEditorView(), source) : 0;
    if (offset === null) {
      toast('Place the cursor where new prose should begin, without selecting text.', 'info');
      return;
    }
    if (!continuing && !activeSelectionRange) {
      toast('Select text for a custom revision.', 'info');
      return;
    }
    const draft = writingDrafts.draft(continuing, stepId);
    if (stepId && (!draft || !draft.brief.trim() || inlineSuggestion || activeOperation)) {
      toast('Finish the current review and choose an unfinished step with directions.', 'info');
      return false;
    }
    setWritingTarget({
      owner: reviewTargetId, generation: writingGeneration.current, source, continuing,
      stepId, draft,
      stepNumber: stepId ? writingDrafts.value.steps.findIndex(step => step.id === stepId) + 1 : undefined,
      range: continuing ? {start: offset, end: offset, text: ''} : activeSelectionRange,
    });
    return true;
  };
  const selectionEditInput = (workflow, range, directions) => {
    if (!activeDocument || !range) return null;
    return {
      storyId: activeDocument.story_id,
      documentId: activeDocument.document_id,
      workflow,
      instruction: directions?.instruction ?? defaultSelectionInstruction(workflow),
      maxWords: directions?.maxWords,
      includeFollowing: directions?.includeFollowing,
      selection: range,
      loadedDocument: {
        storyId: activeDocument.story_id,
        documentId: activeDocument.document_id,
        title: activeDocumentTitle || activeDocument.title,
        content: documentContent ?? activeDocument.content ?? '',
        wordCount: activeDocument.word_count || 0,
        sceneCount: activeDocument.scene_count || 0,
      },
      contextDocuments: pinnedDocumentContextDocuments,
    };
  };

  const selectionAiProgressEvents =
    selectionAiState.action && activeDocument
      ? [
          {
            request_id: `selection_ai_${selectionAiState.action}_${selectionAiState.startedAtMs || 0}`,
            project_path: project?.path || workspace?.root_path || '',
            story_id: activeDocument.story_id,
            document_id: activeDocument.document_id,
            workflow: 'selection_ai',
            task: selectionAiState.action,
            label: selectionAiTaskLabel(selectionAiState.action),
            status: 'running',
            detail: selectionAiState.action === 'continue' ? 'Drafting an insertion for review.' : 'Generating an inline diff for the selected text.',
            pass_number: 1,
            attempt: null,
            task_elapsed_seconds: 0,
            overall_elapsed_seconds: 0,
            receivedAtMs: selectionAiState.startedAtMs || Date.now(),
          },
        ]
      : [];

  // Toolbar and craft observations use exactly the same owner and raw-range checks.
  const attachAssistantSelection = (range) => {
    const attachment = captureAskSelection(askProjectId, activeOpenDocumentTab, range);
    if (!attachment || attachment.storyId !== activeDocument?.story_id ||
        attachment.documentId !== activeDocument?.document_id ||
        activeOpenDocumentTab.content !== (documentContent ?? activeDocument?.content ?? '')) {
      toast('Select text before asking the assistant about it.', 'info');
      return false;
    }
    revealAssistantPanel();
    setAssistantAskSelection(attachment);
    setAssistantComposerFocusRevision((revision) => revision + 1);
    return true;
  };
  const askAssistantAboutSelection = () => attachAssistantSelection(activeSelectionRange);

  // Craft review can jump across chapters. Never copy the old quote into the
  // question. Navigation first resolves a single current passage in its owner.
  const askAboutCraft = async (question, anchor) => {
    if (await openCitation(anchor)) setCraftQuestion({question, anchor});
  };
  useEffect(() => {
    if (!craftQuestion) return;
    const {question, anchor} = craftQuestion;
    setCraftQuestion(null);
    if (!focusAnchor || focusAnchor.quote !== anchor.quote ||
        focusAnchor.version !== anchor.version || focusAnchor.field !== anchor.field ||
        focusAnchor.start !== anchor.start || focusAnchor.end !== anchor.end ||
        focusAnchor.source.project_id !== anchor.source.project_id ||
        focusAnchor.source.document_id !== anchor.source.document_id ||
        focusAnchor.source.story_id !== anchor.source.story_id ||
        !attachAssistantSelection({ start:focusAnchor.start, end:focusAnchor.end, text:focusAnchor.quote })) {
      toast('The observation changed. Review the passage again.', 'info');
      return;
    }
    setGuideChoice(null);
    setAssistantDraftQuestion((prior) => ({ text: question, revision: prior.revision + 1 }));
  }, [craftQuestion, focusAnchor]);

  const runSelectionEdit = async (workflow, target = null, directions = null) => {
    const range = target?.range ?? activeSelectionRange;
    const input = selectionEditInput(workflow, range, directions);
    const current = () => {
      if (!target) return true;
      if (target.owner !== reviewTargetRef.current || target.generation !== writingGeneration.current ||
          target.source !== documentContentRef.current) return false;
      if (!target.continuing) return true;
      return insertionCursor(activeManuscriptEditorView(), target.source) === range.start;
    };
    if (!current()) {
      toast('The draft or cursor changed. Review your writing target again.', 'info');
      return;
    }
    if (!input || !range) {
      toast('Select text before asking AI to revise it.', 'info');
      return;
    }
    if (!onRunSelectionEdit) {
      toast('Selection AI is not available.', 'info');
      return;
    }

    const sessionKey = activeAssistantConversationKey;
    revealAssistantPanel();
    setSelectionAiState({ action: workflow, error: null, startedAtMs: Date.now() });
    try {
      const response = await onRunSelectionEdit({...input, aiOperation: {
        ...aiApproval(), writingGuides: directions?.writingGuides, excerpt: directions?.excerpt,
        stillCurrent: current,
      }});
      if (!response) {
        setSelectionAiState({ action: null, error: null, startedAtMs: null });
        return;
      }
      if (response.parsed_response?.status !== 'success') {
        throw new Error('Selection response incomplete. No changes were staged.');
      }
      if (!current()) throw new Error('The writing target changed. No edit was staged.');
      const proposal = workflow === 'continue'
        ? bindCursorInsertion(response.suggestion, target.source, range.start, reviewTargetId, target.generation)
        : suggestionFromResponse(response, range, workflow);
      if (!proposal) throw new Error('Could not verify this continuation at the reviewed cursor.');
      const suggestion = bindReviewOrigin({
        ...proposal,
        targetId: reviewTargetId,
        editEvidence: bindEditEvidence(response.parsed_response.metadata, aiSession.interpretationSnapshot().get(sessionKey)),
      }, input.loadedDocument.content);
      if (target && !target.stepId) writingDrafts.finish(target.continuing, target.submittedDraft);
      resolveNotice('writing:'+sessionKey);
      appendSelectionAiAssistantResult(sessionKey, workflow, response, suggestion);
      stageInlineSuggestion(suggestion, suggestion.title, 'sparkles');
      setSelectionAiState({ action: null, error: null, startedAtMs: null });
    } catch (error) {
      if (error instanceof AiPreviewCancelled || error instanceof AiOperationStopped) {
        setSelectionAiState({ action: null, error: null, startedAtMs: null });
        return;
      }
      setSelectionAiState({ action: null, error: String(error), startedAtMs: null });
      appendSelectionAiAssistantFailure(sessionKey, workflow, error, target);
      toast('Writing request failed. Check the assistant for details before retrying.', 'x', 'writing:'+sessionKey);
    }
  };

  /** A staged continuity diff can outlive a supporting draft or even its originating audit. */
  const requireFreshIssues = async (issues) => {
    if (issues.some((item) => staleIssueIds.includes(item.id)) || !(await checkIssueEvidence(issues))) {
      toast('The supporting evidence changed or could not be verified. Run the audit again.', 'info');
      return false;
    }
    return true;
  };
  const reviseInlineSuggestion = (hunkId, text) => {
    if (!inlineSuggestion) return false;
    const revised = reviseInlineProposal(inlineSuggestion, hunkId, text);
    return !!revised && stageInlineSuggestion(revised, 'Review the revised proposal before accepting.', 'info');
  };

  const acceptInlineSuggestion = async (suggestionId, hunkId, acknowledged) => {
    if (!inlineSuggestion || suggestionId !== inlineSuggestion.id) return;
    // The snapshot file, saved chapter and live tab must all still match the preview.
    if (inlineSuggestion.milestone) {
      const token = inlineSuggestionStageTokenRef.current;
      const verified = await verifyMilestoneRestore(inlineSuggestion, workspace, activeOpenDocumentTab).catch(() => false);
      if (token !== inlineSuggestionStageTokenRef.current) return;
      if (!verified || reviewTargetRef.current !== inlineSuggestion.targetId ||
          writingGeneration.current !== inlineSuggestion.milestone.generation) {
        clearInlineSuggestion();
        toast('The chapter or milestone changed. Compare again before restoring.', 'info');
        return;
      }
    }
    if (inlineSuggestion.editEvidence) {
      const token = inlineSuggestionStageTokenRef.current;
      const valid = await checkEditEvidence(
        editorHistoryScopeKey, inlineSuggestion.editEvidence, interpretation, loadedSearchDocuments,
      );
      if (token !== inlineSuggestionStageTokenRef.current) return;
      if (!valid || latestSearchDocuments.current !== loadedSearchDocuments ||
          interpretation !== aiSession.interpretationSnapshot().get(activeAssistantConversationKey)) {
        toast('The evidence for this edit changed. Ask the assistant to review it again.', 'info');
        return;
      }
    }
    if (inlineSuggestion.auditIssues) {
      const token = inlineSuggestionStageTokenRef.current;
      if (!(await requireFreshIssues(inlineSuggestion.auditIssues)) ||
          token !== inlineSuggestionStageTokenRef.current) return;
    }
    const cursor = inlineSuggestion.workflow === 'continue'
      ? insertionCursor(activeManuscriptEditorView(), documentContentRef.current) : null;
    const review = reviewInlineAcceptance(documentContentRef.current, inlineSuggestion, reviewTargetRef.current, acknowledged, hunkId, cursor, writingGeneration.current);
    if (review.status === 'changed') {
      stageInlineSuggestion(review.suggestion, 'The surrounding text changed. Check the new preview and accept again.', 'info');
      return;
    }
    if (review.status === 'warning') {
      toast('Check the highlighted text above the manuscript. Revise the change or confirm the wording shown.', 'info');
      return;
    }
    if (review.status === 'relocated') {
      stageInlineSuggestion(review.suggestion, 'The passage moved. Review the new location and accept again.', 'info');
      return;
    }
    if (review.status === 'invalid') {
      if (inlineSuggestion.workflow === 'continue') {
        clearInlineSuggestion();
        toast('The cursor or draft changed. Request a new continuation.', 'info');
        return;
      }
      if (hunkId !== undefined && inlineSuggestion.hunks.length > 1) {
        toast('A pending passage changed. Review the draft or reject the stale proposal.', 'info');
        return;
      }
      clearInlineSuggestion();
      toast(
        inlineSuggestion.workflow === 'revision_history'
          ? "Revision diff can't be applied because the document text changed. Preview it again."
          : "Staged diff can't be applied because the document text changed. Ask the assistant to regenerate it.",
        'info',
      );
      return;
    }
    setEditorExternalValueRevision((revision) => revision + 1);
    onDocumentChange?.(
      review.content,
      inlineSuggestion.workflow === 'revision_history'
        ? {
            revisionSource: 'restored',
            revisionSummary: inlineSuggestion.title || 'Accepted revision preview',
          }
        : {
            revisionSource: 'ai_assisted',
            revisionSummary: inlineSuggestion.title || 'Accepted AI edit',
          },
    );
    // React has not yet published the changed draft to documentContentRef. Bind the
    // remaining ranges against this exact accepted text, including its raw line endings.
    if (review.remaining) {
      stageInlineSuggestion(review.remaining, 'Change accepted. Review the remaining changes.', 'check', review.content);
      activeManuscriptEditorView()?.focus();
      return;
    }
    clearInlineSuggestion('accepted');
    activeManuscriptEditorView()?.focus();
    toast(
      inlineSuggestion.workflow === 'revision_history' ? 'Accepted revision diff' : 'Accepted edit',
      'check',
    );
  };

  const rejectInlineSuggestion = (suggestionId, hunkId) => {
    if (!inlineSuggestion || suggestionId !== inlineSuggestion.id) return;
    const review = reviewInlineRejection(documentContentRef.current, inlineSuggestion, reviewTargetRef.current, hunkId);
    if (review.status === 'changed') {
      stageInlineSuggestion(review.suggestion, 'The grouping changed. Review the new choices before rejecting.', 'info');
      return;
    }
    if (review.status === 'invalid') {
      toast('The draft changed. Review the remaining passages or reject all changes.', 'info');
      return;
    }
    if (review.remaining) {
      stageInlineSuggestion(review.remaining, 'Change rejected. Review the remaining changes.', 'info');
      activeManuscriptEditorView()?.focus();
      return;
    }
    clearInlineSuggestion('rejected');
    activeManuscriptEditorView()?.focus();
    toast('Rejected staged edit', 'info');
  };

  const stageAssistantChatEdit = (suggestion, sourceDocument = null) => {
    if (sourceDocument) {
      const sourceKey = assistantConversationKey(assistantProjectPathRef.current, {
        story_id: sourceDocument.story_id,
        document_id: sourceDocument.document_id,
      });
      if (sourceKey !== activeAssistantConversationKeyRef.current) {
        return;
      }
    }

    // An older message may outlive a decision, a manual correction or the initiating tab.
    const current = reviewProgress.reopen(suggestion, reviewTargetRef.current);
    if (!current) {
      toast('This review is complete or belongs to an earlier draft.', 'info');
      return;
    }
    const resolvedSuggestion = resolveInlineSuggestionReview(documentContentRef.current || '', current);
    if (!resolvedSuggestion) {
      toast(
        "Staged diff can't be previewed because the document text changed. Ask the assistant to regenerate it.",
        'info',
      );
      return;
    }
    const moved = resolvedSuggestion.hunks.some((hunk, index) =>
      hunk.rangeStart !== current.hunks[index]?.rangeStart);
    stageInlineSuggestion(resolvedSuggestion, moved
      ? 'The passage moved. Review the new location before accepting.'
      : 'Assistant changes ready', moved ? 'info' : 'sparkles');
  };

  const continuitySuggestionFromIssue = (issue) => {
    const edit = issue?.suggested_edit;
    if (!edit?.original_text && typeof edit?.replacement_text !== 'string') return null;

    const editRange = edit.range || issue.range || null;
    const rangeStart = Number.isFinite(editRange?.start) ? editRange.start : 0;
    const rangeEnd = Number.isFinite(editRange?.end)
      ? editRange.end
      : rangeStart + (edit.original_text || '').length;
    return {
      id: `continuity_${issue.id}`,
      workflow: 'assistant_chat',
      title: 'Continuity changes ready',
      explanation: issue.suggested_action || issue.message,
      rangeStart,
      rangeEnd,
      originalText: edit.original_text || '',
      replacementText: edit.replacement_text || '',
      hunks: [
        {
          id: `continuity_${issue.id}_hunk_1`,
          rangeStart,
          rangeEnd,
          originalText: edit.original_text || '',
          replacementText: edit.replacement_text || '',
          status: 'pending',
        },
      ],
    };
  };

  const stageContinuityIssueEdit = async (issue) => {
    if (!(await requireFreshIssues([issue]))) return;
    const suggestion = continuitySuggestionFromIssue(issue);
    if (!suggestion) {
      toast('This continuity issue does not include a manuscript diff.', 'info');
      return;
    }

    const resolvedSuggestion = resolveInlineSuggestionReview(documentContent || '', suggestion);
    if (!resolvedSuggestion) {
      toast(
        "Continuity diff can't be previewed because the manuscript text changed. Rerun the audit.",
        'info',
      );
      return;
    }

    stageInlineSuggestion({ ...resolvedSuggestion, auditIssues: [issue] }, 'Continuity changes ready', 'shield');
  };

  const stageAllContinuityIssueEdits = async (issues = []) => {
    if (!(await requireFreshIssues(issues))) return;
    const suggestions = issues.map(continuitySuggestionFromIssue).filter(Boolean);
    if (!suggestions.length) {
      toast('No continuity diffs are available to preview.', 'info');
      return;
    }

    const hunks = suggestions
      .flatMap((suggestion) => suggestion.hunks || [])
      .sort((left, right) => left.rangeStart - right.rangeStart);
    const firstHunk = hunks[0];
    const lastHunk = hunks[hunks.length - 1];
    const suggestion = {
      id: `continuity_all_${activeContinuityDocumentKey || 'document'}`,
      workflow: 'assistant_chat',
      title: 'Continuity changes ready',
      explanation: `Review ${hunks.length} continuity diff${hunks.length === 1 ? '' : 's'} in the manuscript.`,
      rangeStart: firstHunk?.rangeStart || 0,
      rangeEnd: lastHunk?.rangeEnd || firstHunk?.rangeEnd || 0,
      originalText: hunks.map((hunk) => hunk.originalText).join('\n\n'),
      replacementText: hunks.map((hunk) => hunk.replacementText).join('\n\n'),
      hunks,
    };
    const resolvedSuggestion = resolveInlineSuggestionReview(documentContent || '', suggestion);
    if (!resolvedSuggestion) {
      toast(
        "Continuity diffs can't be previewed because one or more manuscript targets changed. Rerun the audit.",
        'info',
      );
      return;
    }
    stageInlineSuggestion({ ...resolvedSuggestion, auditIssues: issues }, 'Continuity changes ready', 'shield');
  };

  const stageRevisionPreviewDiff = (preview, currentContent) => {
    const suggestion = revisionPreviewInlineSuggestion(
      currentContent || '',
      preview.content || '',
      preview.revision,
    );
    if (!suggestion) {
      toast('Revision matches the current document.', 'info');
      return false;
    }

    const resolvedSuggestion = resolveInlineSuggestionReview(currentContent || '', suggestion);
    if (!resolvedSuggestion) {
      toast(
        "Revision diff can't be previewed because the document text changed. Refresh revisions and try again.",
        'info',
      );
      return false;
    }

    stageInlineSuggestion(resolvedSuggestion, 'Revision preview ready', 'history');
    return true;
  };

  const runContinuityAuditForActiveDocument = async () => {
    if (!activeContinuityDocument) {
      toast('Open a manuscript document before running continuity audit.', 'info');
      return;
    }
    if (activeContinuityDocument.story_id === 'world-entry') {
      toast('Continuity audit runs against manuscript documents.', 'info');
      return;
    }
    if (!aiConfigured) {
      toast('Configure and validate a model profile before running continuity audit.', 'info');
      return;
    }
    if (!onRunContinuityAudit) {
      toast('Continuity audit is not available.', 'info');
      return;
    }

    const auditKey = activeContinuityDocumentKey;
    if (!auditKey || auditOwners.current.has(auditKey)) return;

    // Keep the author's previous findings and staged edit intact through preview and cancellation.
    const owner = Symbol();
    auditOwners.current.set(auditKey, owner);
    const ownsAudit = () => auditOwners.current.get(auditKey) === owner &&
      assistantProjectPathRef.current === editorHistoryScopeKey;
    setPendingAudits((current) => ({ ...current, [auditKey]: true }));
    setContinuityAuditErrorsByDocument((current) => {
      const next = { ...current };
      delete next[auditKey];
      return next;
    });
    try {
      const response = await onRunContinuityAudit({
        ...buildContinuityAuditInput(activeContinuityDocument),
        aiOperation: aiApproval(),
        contextDocuments: pinnedDocumentContextDocuments,
      });
      if (response && ownsAudit()) {
        const status = response.parsed_response?.status;
        if (status !== 'success' && status !== 'partial' && (savedAudit || status !== 'not_run')) {
          setContinuityAuditErrorsByDocument((current) => ({
            ...current,
            [auditKey]: 'The new audit did not complete. Check the model profile and try again.',
          }));
          return;
        }
        setContinuityAuditResultsByDocument((current) => ({
          ...current,
          [auditKey]: {
            ...response,
            auditedContent: activeContinuityDocument.content,
            sceneVersion:activeOpenDocumentTab?.diskVersion,
            interpretation: aiSession.interpretationSnapshot().get(activeAssistantConversationKey),
          },
        }));
        resolveNotice('audit:'+auditKey);
        const issueTotal = continuityAuditIssueCounts(response.issues || []).total;
        if (response.parsed_response?.status === 'not_run') {
          toast('Continuity audit did not run.', 'info');
          return;
        }
        if (response.parsed_response?.status === 'partial' || response.coverage?.missing?.length) {
          toast('Incomplete audit. Check the missing coverage before relying on these findings.', 'info');
          return;
        }
        toast(
          issueTotal > 0
            ? `Continuity audit found ${issueTotal} issue${issueTotal === 1 ? '' : 's'}.`
            : 'Continuity audit completed with no issues.',
          issueTotal > 0 ? 'shield' : 'check',
        );
      }
    } catch (error) {
      if (!ownsAudit() || error instanceof AiPreviewCancelled || error instanceof AiOperationStopped) return;
      setContinuityAuditErrorsByDocument((current) => ({
        ...current,
        [auditKey]: String(error),
      }));
      toast('Continuity audit failed. Open Continuity to review and retry.', 'x', 'audit:'+auditKey);
    } finally {
      if (auditOwners.current.get(auditKey) === owner) {
        auditOwners.current.delete(auditKey);
        setPendingAudits((current) => {
          const next = { ...current };
          delete next[auditKey];
          return next;
        });
      }
    }
  };

  const updateContinuityIssueStateForActiveDocument = async (issue, status) => {
    if (
      !activeContinuityDocumentKey ||
      !activeContinuityDocument ||
      !onUpdateContinuityIssueState
    ) {
      toast('Continuity issue state cannot be updated right now.', 'info');
      return;
    }

    const pendingKey = JSON.stringify([reviewTargetId, issue.id]);
    if (issueDecisions.current.has(pendingKey)) return;
    issueDecisions.current.add(pendingKey);
    try {
      if (!(await requireFreshIssues([issue]))) return;
      await onUpdateContinuityIssueState(
        activeContinuityDocument.document_id, issue, status, loadedSearchDocuments,
      );
      reviewLibrary.refresh();
      setContinuityAuditResultsByDocument((current) => {
        const result = current[activeContinuityDocumentKey];
        // Other decisions may already have cloned this audit. An untouched issue still
        // has its original identity. A new audit creates new objects even for matching IDs.
        if (!result?.issues?.includes(issue)) return current;
        return {
          ...current,
          [activeContinuityDocumentKey]: {
            ...result,
            issues: (result.issues || []).map((item) =>
              item.id === issue.id ? { ...item, status } : item,
            ),
          },
        };
      });
      const label =
        status === 'planned_revision'
          ? 'planned as a revision'
          : status === 'ignored'
            ? 'ignored'
            : status;
      toast(`Continuity issue ${label}.`, status === 'resolved' ? 'check' : 'shield', 'decision:'+pendingKey);
    } catch (error) {
      toast('Could not update the issue. Refresh Continuity and review its status.', 'x', 'decision:'+pendingKey);
    } finally {
      issueDecisions.current.delete(pendingKey);
    }
  };

  const closeContextPanelForLeftPanel = () => {
    applyResponsivePanelState(
      responsivePanelStateFor({
        focusMode: false,
        sidebarVisible: true,
        contextRevealMode: false,
        preferredPanel: 'sidebar',
      }),
    );
  };

  const revealOutlinePanel = () => {
    setActivity('files');
    leaveFocusModeForWorkspacePanel();
    setSidebarVisible(true);
    closeContextPanelForLeftPanel();
  };

  const outlineStoryId = activeStoryForProject?.id;
  const openStoryOutline = React.useCallback(() => setOutlineStory(outlineStoryId), [outlineStoryId]);
  const jumpToOutlineItem = React.useCallback((item) => {
    if (!activeDocumentIsManuscript) {
      toast('Open a manuscript document before using outline navigation.', 'info');
      return;
    }
    if (!item) return;

    const position = editorOffset(documentContent ?? activeDocument?.content ?? '', item.position);
    const jumped = jumpToOutlineNavigationItem(activeManuscriptEditorView(), {position});
    if (!jumped) {
      setEditorScrollTarget((current) => ({
        position,
        revision: (current?.revision || 0) + 1,
      }));
    }
  }, [activeDocumentIsManuscript, documentContent, activeDocument?.content, toast]);

  const planningKey = workspace && JSON.stringify([workspace.project_id,workspace.root_path,workspace.resolved_root]);
  const openPlanningTarget = target => {
    if (!planningKey || target.owner !== planningKey) return;
    setPlanningTarget(target);
    setPlanningOwner(planningKey);
  };
  const changeActivity = (nextActivity) => {
    if (nextActivity === 'planning') {
      if (planningKey) setPlanningOwner(planningKey);
      else toast('Open a project to plan a story.', 'info');
      return;
    }
    if (nextActivity === 'ai') {
      revealAssistantPanel();
      return;
    }

    if (nextActivity === activity) {
      if (focusMode || !sidebarVisible) {
        if (focusMode) {
          exitFocusMode();
          return;
        }
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
      } else {
        setSidebarVisible(false);
      }
      return;
    }

    setActivity(nextActivity);
    leaveFocusModeForWorkspacePanel();
    setSidebarVisible(true);
    closeContextPanelForLeftPanel();
  };

  const openEditorial = (view = 'notebook', item = null) => {
    setEditorialView(view);
    setEditorialFocus(item);
    if (!editorialOpen || focusMode) changeActivity('editorial');
  };
  const openMilestones = () => {
    if (reviewTargetId && activeDocumentIsManuscript && activeOpenDocumentTab) setMilestoneOwner(reviewTargetId);
    else toast('Open a manuscript chapter to compare drafts.', 'info');
  };
  const reviewImports = activeDocumentIsManuscript && workspace ? {
    library:reviewLibrary, workspace, storyId:editorialStory, loadedDocuments: loadedSearchDocuments, tabs:openDocumentTabs,
    onOpenItem: id => openEditorial('notebook', id),
  } : undefined;
  const resetWorkspacePanels = () => {
    const mode = currentResponsivePanelMode();
    const nextState = reconcileResponsiveWorkspacePanels({
      mode,
      projectOpen: isRealProject,
      focusMode: false,
      sidebarVisible: true,
      contextVisible: mode === 'wide',
      contextRevealMode: false,
      preferredPanel: 'sidebar',
    });

    if (nextState.disabledReason) {
      toast(nextState.disabledReason, 'info');
      return;
    }

    if (focusMode) exitFocusMode({ restoreLayout: false });
    resetPanelIntent();
    toast('Workspace panels reset', 'check');
  };

  const handleAction = (a) => {
    const [key, ...rest] = a.split(':');
    // The close dialog owns Save and Discard. Consume workspace shortcuts even if focus
    // moves to a prompt button or back into the editor before a decision is complete.
    if (closePending && (key === 'save' || key === 'saveAll')) return;
    const arg = rest.join(':');
    switch (key) {
      case 'openProject':
        onOpenProject();
        break;
      case 'openRecent':
        if (arg && arg !== 'none') onOpenRecentProject(arg);
        break;
      case 'openSettings':
        openSettings(arg);
        break;
      case 'openModelProfiles':
        openSettings('ai');
        break;
      case 'newStory':
        setNewStoryOpen(true);
        break;
      case 'editStory':
        openStoryMetadataModal(activeStoryForProject?.id || workspace?.active_story_id || null);
        break;
      case 'newChapter':
        openNewChapterModal();
        break;
      case 'renameChapter':
        if (!activeDocument || activeDocument.story_id === 'world-entry') {
          toast('Open a manuscript chapter before renaming it.', 'info');
          break;
        }
        openRenameChapterModal(activeDocument.story_id, activeDocument.document_id);
        break;
      case 'moveChapterUp':
        if (!activeDocument || activeDocument.story_id === 'world-entry') {
          toast('Open a manuscript chapter before moving it.', 'info');
          break;
        }
        moveProjectDocument(activeDocument.story_id, activeDocument.document_id, -1);
        break;
      case 'moveChapterDown':
        if (!activeDocument || activeDocument.story_id === 'world-entry') {
          toast('Open a manuscript chapter before moving it.', 'info');
          break;
        }
        moveProjectDocument(activeDocument.story_id, activeDocument.document_id, 1);
        break;
      case 'openCalendar':
        setCalendarOpen(true);
        break;
      case 'manageCategories':
        setCatsOpen(true);
        break;
      case 'newEntry':
        openNewWorldEntryModal(arg || null);
        break;
      case 'deleteStory':
        requestDeleteStory();
        break;
      case 'restoreDeletedWork':
        setRestoreProjectPath(project?.path || workspace?.root_path);
        break;
      case 'deleteDocument':
        requestDeleteDocument();
        break;
      case 'deleteWorldEntry':
        requestDeleteWorldEntry();
        break;
      case 'importProjectContent':
        setPublication({ project, path: editorHistoryScopeKey, view: ProjectContentImportDialog });
        break;
      case 'exportProjectContent':
        setPublication({ project, path: editorHistoryScopeKey, view: ProjectContentExportDialog });
        break;
      case 'compileManuscript':
        setPublication({ project, path: editorHistoryScopeKey, view: CompileManuscriptDialog });
        break;
      case 'projectBackup':
        setProjectBackupOpen(true);
        break;
      case 'peekWorldEntry':
        if (!activeWorldEntry) {
          toast('Select a world entry before previewing it.', 'info');
          break;
        }
        showEntityPeek({
          entryId: activeWorldEntry.id,
          text: activeWorldEntry.name,
          rect: {
            left: Math.max(24, window.innerWidth - 380),
            bottom: 80,
          },
        });
        break;
      case 'editWorldEntry':
        if (!activeWorldEntry) {
          toast('Select a world entry before editing it.', 'info');
          break;
        }
        setMetadataEntryId(activeWorldEntry.id);
        break;
      case 'pin':
        if (!activeWorldEntry) {
          toast('Select a world entry before pinning it.', 'info');
          break;
        }
        setWorldEntryPin(activeWorldEntry.id, true);
        break;
      case 'unpin':
        if (!activeWorldEntry) {
          toast('Select a world entry before unpinning it.', 'info');
          break;
        }
        setWorldEntryPin(activeWorldEntry.id, false);
        break;
      case 'unpinAll':
        unpinAllContextEntries();
        break;
      case 'openPalette':
        setPaletteOpen(true);
        break;
      case 'toggleSidebar':
        leaveFocusModeForWorkspacePanel();
        if (!sidebarVisible) {
          applyResponsivePanelState(
            responsivePanelStateFor({
              focusMode: false,
              sidebarVisible: true,
              contextRevealMode: false,
              preferredPanel: 'sidebar',
            }),
          );
        } else {
          setSidebarVisible(false);
        }
        break;
      case 'toggleContext':
        toggleContextPanel();
        break;
      case 'resetWorkspacePanels':
        resetWorkspacePanels();
        break;
      case 'toggleStatusBar':
        setStatusVisible((v) => !v);
        break;
      case 'focusMode':
        toggleFocusMode();
        break;
      case 'theme':
        if (arg === 'light' || arg === 'dark' || arg === 'system') {
          // The shared subscription applies only acknowledged preferences.
          updateStoredSettingsValues({ 'appearance.theme': arg });
        }
        break;
      case 'density': {
        updateStoredSettingsValues({ 'appearance.density': arg });
        break;
      }
      case 'closeTab':
        if (renderedActiveTabId) closeTab(renderedActiveTabId);
        break;
      case 'nextTab': {
        const i = renderedTabs.findIndex((t) => t.id === renderedActiveTabId);
        if (i >= 0 && renderedTabs.length > 1) {
          const nextId = renderedTabs[(i + 1) % renderedTabs.length].id;
          if (isRealProject) openFile(nextId);
          else setActiveTabId(nextId);
        }
        break;
      }
      case 'prevTab': {
        const i = renderedTabs.findIndex((t) => t.id === renderedActiveTabId);
        if (i >= 0 && renderedTabs.length > 1) {
          const nextId = renderedTabs[(i - 1 + renderedTabs.length) % renderedTabs.length].id;
          if (isRealProject) openFile(nextId);
          else setActiveTabId(nextId);
        }
        break;
      }
      case 'focusTab':
        if (arg) openFile(arg);
        break;
      case 'undo':
        document.execCommand('undo');
        break;
      case 'redo':
        document.execCommand('redo');
        break;
      case 'cut':
        document.execCommand('cut');
        toast('Cut selection', 'check');
        break;
      case 'copy':
        document.execCommand('copy');
        toast('Copied selection', 'check');
        break;
      case 'paste':
        document.execCommand('paste');
        toast('Paste requested', 'check');
        break;
      case 'pasteMatch':
        document.execCommand('paste');
        toast('Paste without style requested', 'check');
        break;
      case 'selectAll':
        document.execCommand('selectAll');
        break;
      case 'save':
        saveCurrentDocumentRef.current();
        break;
      case 'saveAll':
        if (onSaveAllDocuments) {
          onSaveAllDocuments()
            .then((result) => {
              if (result !== false) toast('Saved all open documents', 'check', 'save-all');
            })
            .catch(() => toast('Save all failed. Check the document save states before retrying.', 'x', 'save-all'));
        } else {
          toast('Saved ' + tabs.filter((t) => t.modified).length + ' files', 'check');
          setTabs((ts) => ts.map((t) => ({ ...t, modified: false })));
        }
        break;
      case 'showUnsavedChanges':
        toast(
          activeUnsavedIndicator.label,
          activeUnsavedIndicator.status === 'dirty' ? 'info' : 'check',
        );
        break;
      case 'showDocumentMetrics':
        toast(
          `${activeDocument?.word_count || 0} words · ${activeDocument?.scene_count || 0} scenes`,
          'info',
        );
        break;
      case 'showOutline': {
        revealOutlinePanel();
        const feedback = outlineNavigationFeedback(activeOutlineModel);
        if (feedback) toast(feedback, 'info');
        break;
      }
      case 'format': {
        const editorView = activeManuscriptEditorView();
        if (!editorView) {
          toast('Open a document before formatting text.', 'info');
          break;
        }
        if (!runMarkdownFormattingCommand(editorView, arg)) {
          toast('Formatting command could not run.', 'info');
        }
        break;
      }
      case 'runAudit':
        setActivity('continuity');
        leaveFocusModeForWorkspacePanel();
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        runContinuityAuditForActiveDocument();
        break;
      case 'aiAsk':
        revealAssistantPanel();
        break;
      case 'aiContinue':
        captureWritingTarget(true);
        break;
      case 'aiCustom':
        captureWritingTarget(false);
        break;
      case 'openPlanning':
        changeActivity('planning');
        return;
      case 'openEditorial':
        openEditorial();
        break;
      case 'openMilestones':
        openMilestones();
        break;
      case 'openReviewQueue':
        openEditorial('queue');
        break;
      case 'openReaderFeedback':
        openEditorial('feedback');
        break;
      case 'openReadiness':
        openEditorial('readiness');
        break;
      case 'craftReview':
        if (activeDocumentIsManuscript) changeActivity('craft');
        else toast('Open a chapter to review story craft.', 'info');
        break;
      case 'aiRewrite':
        runSelectionEdit('rewrite');
        break;
      case 'aiExpand':
        runSelectionEdit('expand');
        break;
      case 'aiCondense':
        runSelectionEdit('condense');
        break;
      case 'toggleSmartQuotes':
      case 'toggleEmDash':
      case 'toggleAutoLink':
        openSettings('editor');
        break;
      case 'showAIContext':
        revealAssistantPanel();
        break;
      case 'showFiles':
        leaveFocusModeForWorkspacePanel();
        setActivity('files');
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        break;
      case 'showContinuity':
        leaveFocusModeForWorkspacePanel();
        setActivity('continuity');
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        break;
      case 'showRevisions':
        leaveFocusModeForWorkspacePanel();
        setActivity('history');
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        break;
      case 'viewEra': {
        if (arg === 'present') {
          setViewYear(projectCalendar.presentYear);
        } else if (arg === 'active') {
          setViewYear(activeStoryYear ?? projectCalendar.presentYear);
        } else if (arg === 'start') {
          const years = [
            ...projectTimelineEvents.map((event) => event.year).filter(Number.isFinite),
            ...(workspace?.stories || []).map(story=>storyAnchorYear(story,projectTimelineEvents)).filter(Number.isFinite),
          ];
          setViewYear(years.length ? Math.min(...years) : projectCalendar.presentYear);
        } else {
          setCalendarOpen(true);
        }
        break;
      }
      case 'editTimeline':
        leaveFocusModeForWorkspacePanel();
        setActivity('timeline');
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        break;
      case 'find': {
        const view = activeManuscriptEditorView();
        if (!view || !activeDocumentIsManuscript) {
          toast('Open a manuscript chapter to find text.', 'info');
          break;
        }
        setChapterFind(previous => ({view, owner:activeProjectDocumentKey, request:(previous?.request ?? 0)+1}));
        break;
      }
      case 'findProject':
        setChapterFind(null);
        setSearchRequest(previous => previous + 1);
        leaveFocusModeForWorkspacePanel();
        setActivity('search');
        setSidebarVisible(true);
        closeContextPanelForLeftPanel();
        break;
      case 'showAccessibilityBasics':
        setGuidePage('accessibility');
        break;
      case 'help':
        if (arg === 'shortcuts') openSettings('shortcuts');
        else setGuidePage(guidePageFor(a));
        break;
      case 'quit':
        onQuit();
        break;
      case 'closeProject':
        exitFocusMode({ restoreLayout: false });
        onCloseProject();
        break;
      default:
        toast(item_label(a), 'info');
    }
  };

  useEffect(() => {
    const onKey = (event) => {
      if (routeModalKey(event)) return;

      const match = findKeyboardShortcutMatch(event, {
        context: commandContext,
        surface: 'workspace',
      });
      if (!match) return;

      event.preventDefault();

      if (!match.enabled) {
        toast(match.disabledReason || 'Command is unavailable.', 'info');
        return;
      }

      if (match.definition.action === 'openPalette') {
        setPaletteOpen((open) => !open);
        return;
      }

      handleAction(match.definition.action);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [commandContext, handleAction, toast]);

  return (
    <div
      className={
        'app' +
        (activity === 'timeline' ? ' wide-aside' : '') +
        (focusMode ? ' focus-mode' : '') +
        ` responsive-${responsivePanelMode}`
      }
    >
      <div className="titlebar">
        <div className="traffic-spacer" aria-hidden="true" />
        <MenuBar
          onAction={(a) => handleAction(a)}
          onDisabled={(reason) => toast(reason, 'info')}
          recentProjects={recentProjects}
          workspace={workspace}
          activeDocument={activeDocument}
          activeWorldEntry={activeWorldEntry}
          pinnedContextEntryCount={projectWorldEntries.filter((entry) => entry.pinned).length}
          documentDirty={documentDirty}
          openDocumentTabs={openDocumentTabs}
          dirtyDocumentCount={dirtyDocumentCount}
          projectOpen={isRealProject}
          aiConfigured={aiConfigured}
        />
        <div className="title">
          <Icon name="feather" size={13} />
          <span className="project">StoryWriter</span>
          <span className="crumb-sep">—</span>
          <span>{projectName}</span>
          <span className="crumb-sep">·</span>
          <span style={{ color: 'var(--accent)' }}>{activeDocumentTitle}</span>
          <UnsavedChangeIndicatorView
            indicator={activeUnsavedIndicator}
            compact
            showClean={false}
          />
        </div>
        <div className="actions">
          {recoveryStatus}
          <button
            className={'icon-btn focus-mode-button' + (focusMode ? ' active' : '')}
            onClick={toggleFocusMode}
            title={focusMode ? 'Exit focus mode' : 'Enter focus mode'}
            aria-label={focusMode ? 'Exit focus mode' : 'Enter focus mode'}
            aria-pressed={focusMode}
          >
            <Icon name="feather" size={14} />
            {focusMode && <span>Exit focus</span>}
          </button>
          <button
            className={
              'icon-btn' + (contextVisible && rightPanelMode === 'assistant' ? ' active' : '')
            }
            onClick={toggleAssistantPanel}
            title="Open Assistant"
            aria-label="Open Assistant"
            aria-pressed={contextVisible && rightPanelMode === 'assistant'}
          >
            <Icon name="sparkles" size={14} />
          </button>
          <button
            className={
              'icon-btn' + (contextVisible && rightPanelMode === 'context' ? ' active' : '')
            }
            onClick={toggleContextPanel}
            title="Toggle context panel"
            aria-label="Toggle context panel"
            aria-pressed={contextVisible && rightPanelMode === 'context'}
          >
            <Icon name="pin-outline" size={14} />
          </button>
          <button className="icon-btn" onClick={() => setPaletteOpen(true)} title="Command palette">
            <Icon name="command" size={14} />
          </button>
        </div>
      </div>

      <div
        className={
          'body' +
          ` responsive-${responsivePanelMode}` +
          (editorialOpen ? ' editorial-active' : '') +
          (sidebarVisible ? '' : ' no-sidebar') +
          (contextVisible ? '' : ' no-context') +
          (contextVisible && contextRevealMode ? ' context-mode' : '')
        }
      >
        <ActivityBar
          active={activity}
          onChange={changeActivity}
          warningCount={isRealProject ? continuityIssueCount : 2}
          onOpenSettings={() => openSettings()}
          panelOpen={sidebarVisible}
        />
        {outlineStory && workspace && <StoryOutline key={editorHistoryScopeKey+':'+outlineStory} workspace={workspace} storyId={outlineStory} tabs={openDocumentTabs} onPublish={onPublishSceneChange} onClose={()=>setOutlineStory(null)}
          onJump={async (id,body,start,end)=>{
            const story=outlineStory;
            setOutlineStory(null);
            await onOpenDocument?.(story,id);
            // The editor verifies owner, neighborhood and actual quoted text after activation.
            setEditorScrollTarget(current=>({position:start,revision:(current?.revision||0)+1,evidence:{
              historyScopeKey:editorHistoryScopeKey,documentKey:projectDocumentKey(story,id),
              quote:body.slice(start,end),before:body.slice(Math.max(0,start-24),start),after:body.slice(end,end+24),
              onStale:()=>toast('The scene changed. Refresh the story outline and choose it again.','info')
            }}));
          }}/>}
        {editorialOpen && isRealProject && workspace && (
          <EditorialPanel key={JSON.stringify([workspace.project_id,workspace.resolved_root,editorialStory])}
            workspace={workspace} storyId={editorialStory} tab={activeDocumentIsManuscript ? activeOpenDocumentTab : null}
            library={reviewLibrary} loadedDocuments={loadedSearchDocuments}
            selection={reviewTarget(activeOpenDocumentTab, activeSelectionRange)}
            view={editorialView} focusItemId={editorialFocus}
            onOpen={openCitation} onOpenDocument={onOpenDocument}
            onOpenPlan={openPlanningTarget}
            onView={view=>openEditorial(view)} onOpenItem={id=>openEditorial('notebook',id)}
            onClose={()=>setActivity('files')} onMilestones={openMilestones} />
        )}
        {sidebarVisible && activity === 'craft' && isRealProject && (
          activeDocumentIsManuscript ? (
            <CraftReview review={reviewImports} key={JSON.stringify([workspace.project_id, workspace.resolved_root, activeDocument.story_id])}
              workspace={workspace} storyId={activeDocument.story_id} documentId={activeDocument.document_id}
              loadedDocuments={loadedSearchDocuments} onOpen={openCitation} onAsk={askAboutCraft}
              onClose={() => setActivity('files')} />
          ) : (
            <aside className="sidebar mode-aside"><button onClick={() => setActivity('files')}>Open a chapter in Files</button></aside>
          )
        )}
        {sidebarVisible && activity === 'files' && (
          <Sidebar
            activeFileId={renderedActiveTabId}
            activeDocumentTitle={activeDocumentTitle}
            documentDirty={documentDirty}
            activeTitleByKey={projectTreeActiveTitleByKey}
            dirtyKeys={projectTreeDirtyKeys}
            activeWorldEntryId={activeWorldEntryId}
            onOpenFile={openFile}
            onNewStory={() => setNewStoryOpen(true)}
            onEditStory={openStoryMetadataModal}
            onDeleteStory={requestDeleteStory}
            onNewChapter={openNewChapterModal}
            onRenameDocument={openRenameChapterModal}
            onReorderDocument={reorderProjectDocumentByDrop}
            onDeleteDocument={requestDeleteDocument}
            onShowStoryMeta={() => setNewStoryOpen(true)}
            onManageCategories={() => setCatsOpen(true)}
            onAddWorldCategory={openAddCategoryModal}
            onNewWorldEntry={openNewWorldEntryModal}
            onOpenWorldEntry={openWorldEntry}
            onDeleteWorldEntry={requestDeleteWorldEntry}
            viewYear={viewYear}
            setViewYear={setViewYear}
            viewSource={viewSource}
            calendar={projectCalendar}
            timelineEvents={projectTimelineEvents}
            workspace={workspace}
            outlineModel={activeOutlineModel}
            onStoryOutline={activeStoryForProject ? openStoryOutline : undefined}
            onOutlineJump={jumpToOutlineItem}
          />
        )}
        {sidebarVisible &&
          activity === 'search' &&
          (isRealProject ? (
            <ProjectSearchPanel
              memory={searchMemory}
              focusRequest={searchRequest}
              onReturn={() => activeManuscriptEditorView()?.focus()}
              scene={sceneSuggestion}
              projectPath={project?.path || workspace?.root_path || ''}
              loadedDocuments={loadedSearchDocuments}
              onOpenResult={openSearchResult}
              currentStoryId={activeDocumentIsManuscript ? activeDocument.story_id : null}
              viewpoints={workspace?.world_entries}
              onOpenCitation={openCitation}
            />
          ) : (
            <aside className="sidebar mode-aside">
              <SearchMode />
            </aside>
          ))}
        {sidebarVisible &&
          activity === 'continuity' &&
          (isRealProject ? (
            <ContinuityAuditView
              review={continuityAuditResult ? reviewImports : undefined}
              activeDocument={activeContinuityDocument}
              result={continuityAuditResult}
              loading={continuityAuditLoading}
              error={continuityAuditError}
              onRun={runContinuityAuditForActiveDocument}
              onOpenCitation={async (anchor) => {
                const issue = allContinuityIssues.find((item) => item.evidence?.includes(anchor));
                if (await openCitation(anchor) && issue &&
                    anchor.source.kind === 'manuscript' &&
                    anchor.source.story_id === activeDocument?.story_id &&
                    anchor.source.document_id === activeDocument?.document_id) {
                  setSelectedContinuityIssueId(issue.id);
                }
              }}
              staleIssueIds={staleIssueIds}
              onStageIssueEdit={stageContinuityIssueEdit}
              onStageAllIssueEdits={stageAllContinuityIssueEdits}
              selectedIssueId={selectedContinuityIssueId}
              onSelectIssue={selectContinuityIssue}
              onUpdateIssueState={updateContinuityIssueStateForActiveDocument}
            />
          ) : (
            <aside className="sidebar mode-aside">
              <AIMode />
            </aside>
          ))}
        {sidebarVisible &&
          activity === 'timeline' &&
          (isRealProject ? (
            <aside className="sidebar mode-aside timeline-aside">
              <TimelineMode
                viewYear={viewYear}
                setViewYear={setViewYear}
                calendar={projectCalendar}
                events={projectTimelineEvents}
                stories={workspace?.stories || []}
                onCreateEvent={onCreateTimelineEvent}
                onUpdateEvent={onUpdateTimelineEvent}
                onDeleteEvent={onDeleteTimelineEvent}
                onPreviewEventRemoval={onPreviewTimelineEventRemoval}
                onRefreshEvents={onRefreshTimelineEvents}
                workspace={workspace}
                onOpenCitation={openCitation}
                focusAnchor={focusAnchor}
              />
            </aside>
          ) : (
            <aside className="sidebar mode-aside">
              <TimelineMode viewYear={viewYear} setViewYear={setViewYear} />
            </aside>
          ))}
        {sidebarVisible && activity === 'ai' && !isRealProject && (
          <aside className="sidebar mode-aside">
            <AIMode />
          </aside>
        )}
        {sidebarVisible &&
          activity === 'history' &&
          (isRealProject ? (
            <RevisionHistoryView
              owner={{project_id: project?.id ?? workspace?.project_id, resolved_root: workspace?.resolved_root}}
              projectPath={project?.path || workspace?.root_path || ''}
              target={activeRevisionTarget}
              dirty={!!documentDirty}
              currentContent={documentContent || ''}
              onPreviewRevisionDiff={stageRevisionPreviewDiff}
              diskVersion={activeOpenDocumentTab?.diskVersion}
              onWorldRestored={(saved) => onWorldMemorySaved?.(saved, activeOpenDocumentTab?.diskVersion)}
            />
          ) : (
            <aside className="sidebar mode-aside">
              <RevisionsMode />
            </aside>
          ))}
        {chapterFind?.owner && chapterFind.owner === activeProjectDocumentKey && (
          <ChapterFind view={chapterFind.view} request={chapterFind.request} onClose={() => {
            setChapterFind(null);
            activeManuscriptEditorView()?.focus();
          }} />
        )}
        <EditorPositionScope workspace={workspace} tab={activeOpenDocumentTab}>
        <Editor
          sceneLabel={sceneLabel}
          viewpoint={sceneSuggestion?.viewpoint}
          tabs={renderedTabs}
          activeId={renderedActiveTabId}
          onActivate={isRealProject ? openFile : setActiveTabId}
          onClose={closeTab}
          showDiff={isRealProject ? false : showDiff}
          year={viewYear}
          onAcceptAll={() => setShowDiff(false)}
          onRejectAll={() => setShowDiff(false)}
          onOpenEntry={openFile}
          onPeekEntry={showEntityPeek}
          projectName={projectName}
          storyName={activeOpenDocumentTab?.kind === 'worldEntry' ? 'World' : storyName}
          activeDocument={activeDocument}
          documentTitle={activeDocumentTitle}
          documentContent={documentContent}
          documentDirty={documentDirty}
          savingDocument={savingDocument}
          onDocumentTitleChange={onDocumentTitleChange}
          onDocumentChange={onDocumentChange}
          onEditorHistoryDepthChange={onEditorHistoryDepthChange}
          onCursorPositionChange={(position) => {
            setCursorPosition(position);
            setEditorSelection(position);
          }}
          projectOpen={isRealProject}
          worldEntries={workspace?.world_entries || EMPTY_WORLD_ENTRIES}
          inlineSuggestion={inlineSuggestion}
          onAcceptInlineSuggestion={acceptInlineSuggestion}
          onRejectInlineSuggestion={rejectInlineSuggestion}
          editorialMarks={editorialMarks}
          onSaveReviewTask={activeDocumentIsManuscript && activeOpenDocumentTab && inlineSuggestion
            ? () => setTaskProposal({owner:reviewTargetId, generation:activeOpenDocumentTab.generation, suggestion:inlineSuggestion})
            : undefined}
          onReviseInlineSuggestion={reviseInlineSuggestion}
          assistantAskSelection={askHighlight}
          onCancelAssistantAskSelection={() => setAssistantAskSelection(null)}
          continuityWarnings={inlineContinuityWarnings}
          selectedContinuityIssueId={selectedContinuityIssueId}
          onSelectContinuityIssue={selectContinuityIssue}
          scrollTarget={editorScrollTarget}
          externalValueRevision={editorExternalValueRevision}
          externalValueAddsToHistory
          editorHistoryScopeKey={editorHistoryScopeKey}
          undoScopeKey={undoScope(undoProject, activeOpenDocumentTab)}
          focusMode={focusMode}
          responsivePanelMode={responsivePanelMode}
        />
        </EditorPositionScope>
        {entityPeek.open && (
          <EntityPeekCard
            card={entityPeek.card}
            position={entityPeek.position}
            loading={entityPeek.loading}
            error={entityPeek.error}
            onClose={closeEntityPeek}
            onOpenEntry={(entryId) => {
              closeEntityPeek();
              openWorldEntry(entryId);
            }}
          />
        )}
        <InlineSelectionToolbar
          selection={
            activeDocument && !inlineSuggestion && (!activeAssistantAskSelection || activeAssistantAskSelection.invalidated)
              ? editorSelection
              : null
          }
          processingAction={selectionAiState.action}
          onAsk={askAssistantAboutSelection}
          onRewrite={() => runSelectionEdit('rewrite')}
          onExpand={() => runSelectionEdit('expand')}
          onCondense={() => runSelectionEdit('condense')}
          onCustomize={() => captureWritingTarget(false)}
        />
        {contextVisible &&
          (isRealProject ? (
            rightPanelMode === 'assistant' ? (
              <AssistantChatView
                selectionAttached={!!activeAssistantAskSelection}
                creativeTools={!activeAssistantAskSelection && workspace && activeDocumentIsManuscript ? (
                  <>
                    <div className="writing-tools">
                      <button type="button" onClick={() => captureWritingTarget(true)}>Continue from cursor</button>
                      <button type="button" onClick={() => writingDrafts.show(true)}>Draft in steps</button>
                      <button type="button" onClick={() => changeActivity('craft')}>Review story craft</button>
                    </div>
                    <WritingGuidePicker key={reviewTargetId} workspace={workspace} tabs={openDocumentTabs}
                      selection={guideChoice} onChange={setGuideChoice} />
                  </>
                ) : null}
                key={activeAssistantConversationKey || 'assistant'}
                onOpenCitation={openCitation}
                activeDocument={activeDocument}
                contextCandidates={assistantContextCandidates}
                contextBudget={assistantContextBudget}
                messages={assistantSessionForActiveDocument.messages}
                contextPlan={assistantSessionForActiveDocument.contextPlan}
                retrievalSteps={assistantSessionForActiveDocument.retrievalSteps}
                decomposedRewrite={assistantSessionForActiveDocument.decomposedRewrite}
                progressEvents={assistantSessionForActiveDocument.progressEvents || []}
                externalProgressEvents={selectionAiProgressEvents}
                nativeProgressListener={false}
                operationProgress={activeOperation}
                loading={!!assistantSessionForActiveDocument.loading}
                error={assistantSessionForActiveDocument.error}
                draftQuestion={assistantDraftQuestion.text}
                draftQuestionRevision={assistantDraftQuestion.revision}
                focusComposerRevision={assistantComposerFocusRevision}
                stagedEditsByMessageKey={reviewProgress.messages(
                  assistantSessionForActiveDocument.stagedEditsByMessageKey || {}, reviewTargetId,
                )}
                modelProfiles={modelProfiles}
                selectedModelProfileId={
                  assistantSessionForActiveDocument.modelProfileId || defaultAssistantModelProfileId
                }
                onSelectedModelProfileChange={setAssistantModelProfileForActiveDocument}
                onMessagesChange={setAssistantMessagesForActiveDocument}
                onContextDetailsChange={setAssistantContextDetailsForActiveDocument}
                onDecomposedRewriteChange={setAssistantDecomposedRewriteForActiveDocument}
                onProgressEventsChange={setAssistantProgressEventsForActiveDocument}
                onStagedEditsChange={setAssistantStagedEditsForActiveDocument}
                onStopRequest={() => stopAssistantRequestForKey(activeAssistantConversationKey)}
                onRetryOperation={(retry) => {
                  if (retry?.kind === 'selection_edit' && retry.workflow) {
                    if (retry.reopenWritingBrief || retry.workflow === 'continue') {
                      captureWritingTarget(retry.workflow === 'continue', retry.writingStepId);
                    } else void runSelectionEdit(retry.workflow);
                  }
                }}
                onStagedEditProposal={stageAssistantChatEdit}
                onAsk={async (question, priorMessages = [], modelProfileId = null, creative = undefined) => {
                  const sessionKey = activeAssistantConversationKey;
                  if (!activeDocument) {
                    toast('Open a document before asking the assistant.', 'info');
                    return null;
                  }
                  const assistantSamplingMode = activeAssistantAskSelection || creative?.action === 'revise'
                    ? 'editing'
                    : 'drafting';
                  const assistantInput = buildAssistantInputForQuestion(
                    question,
                    priorMessages,
                    assistantSamplingMode,
                  );
                  if (assistantInput && modelProfileId) {
                    assistantInput.modelProfileId = modelProfileId;
                  }
                  if (!assistantInput) return null;
                  assistantInput.creative = activeAssistantAskSelection
                    ? {action:'ask', focus:'general'} : creative;
                  if (!onAskAssistant) {
                    toast('Assistant is not available.', 'info');
                    return null;
                  }
                  const requestId = beginAssistantRequestForKey(sessionKey);
                  try {
                    const writingGuides = activeAssistantAskSelection ? undefined : guideChoice;
                    setGuideChoice(null);
                    const response = await onAskAssistant({
                      ...assistantInput,
                      aiOperation: {
                        ...aiApproval(modelProfileId),
                        writingGuides: activeAssistantAskSelection ? undefined : writingGuides,
                        stillCurrent: activeAssistantAskSelection
                          ? () => currentAskSnapshot.current === activeAssistantAskSelection
                          : undefined,
                      },
                    });
                    if (activeAssistantAskSelection && currentAskSnapshot.current === activeAssistantAskSelection &&
                        sessionKey === activeAssistantConversationKeyRef.current && response) {
                      setAssistantAskSelection(null);
                      setEditorSelection(null);
                    }
                    if (requestId && assistantRequestIsStopped(sessionKey, requestId)) {
                      completeAssistantRequestForKey(sessionKey, requestId);
                      return null;
                    }
                    if (requestId) {
                      completeAssistantRequestForKey(sessionKey, requestId);
                    }
                    // Hold the initiating target through tab switches and message retries.
                    if (response?.staged_edit) {
                      return {
                        ...response,
                        staged_edit: bindReviewOrigin({
                          ...response.staged_edit,
                          targetId: reviewTargetId,
                          editEvidence: bindEditEvidence(
                            response.parsed_response?.metadata,
                            aiSession.interpretationSnapshot().get(sessionKey),
                          ),
                        }, assistantInput.loadedDocument.content),
                      };
                    }
                    return response;
                  } catch (error) {
                    if (requestId && assistantRequestIsStopped(sessionKey, requestId)) {
                      completeAssistantRequestForKey(sessionKey, requestId);
                      return null;
                    }
                    if (requestId) {
                      completeAssistantRequestForKey(sessionKey, requestId);
                    }
                    throw error;
                  }
                }}
              />
            ) : (
              <ProjectWorldContextPanel
                authorPlans={workspace && !planningOwner && activeDocumentIsManuscript && activeOpenDocumentTab && (
                  <PlanningContext workspace={workspace} tab={activeOpenDocumentTab}
                    position={cursorPosition.selectionStart ?? 0} onOpenPlan={openPlanningTarget}
                    onOpenTask={id => openEditorial('notebook',id)} />
                )}
                entry={contextWorldEntry}
                category={contextWorldEntryCategory}
                details={contextWorldEntry ? activeWorldEntryDetails : null}
                loading={contextWorldEntry ? worldEntryLoading : false}
                error={contextWorldEntry ? worldEntryLoadError : null}
                workspace={workspace}
                activeDocument={activeDocument}
                activeDocumentTitle={activeDocumentTitle}
                activeDocumentContent={documentContent}
                documentDirty={documentDirty}
                activeTab={activeOpenDocumentTab}
                openDocumentTabs={openDocumentTabs}
                automaticContextCandidates={assistantContextCandidates}
                contextBudget={assistantContextBudget}
                continuityIssues={activeContinuityIssues}
                selectedContinuityIssueId={selectedContinuityIssueId}
                selectedContinuityIssue={selectedContinuityIssue}
                selectedInlineContinuityWarning={selectedInlineContinuityWarning}
                viewYear={viewYear}
                onOpenWorldEntry={openWorldEntry}
                onSetContextEntryPin={setWorldEntryPin}
                onIgnoreAutomaticEntry={ignoreAutomaticContextEntry}
                onOpenCitation={openCitation}
                focusAnchor={focusAnchor}
                sourceAnchor={sourceAnchor}
                onEntityLinksSaved={onEntityLinksSaved}
                onWorldMemorySaved={onWorldMemorySaved}
                onEditWorldMetadata={setMetadataEntryId}
                loadedDocuments={loadedSearchDocuments}
                onSelectContinuityIssue={selectContinuityIssue}
              />
            )
          ) : (
            <ContextPanel
              onStageDiff={() => setShowDiff(true)}
              initialTab={contextRevealMode ? 'context' : 'ai'}
            />
          ))}
      </div>

      <OperationControls
        progress={nativeProgress}
        tabs={openDocumentTabs}
        visibleConversation={contextVisible && rightPanelMode === 'assistant' ? activeAssistantConversationKey : null}
        onStop={(key, id) => {
          if (aiSession.progressSnapshot().get(key)?.operationId === id) stopAssistantRequestForKey(key);
        }}
        onReturn={(tabId, workflow) => {
          openFile(tabId);
          if (workflow === 'continuity') {
            setActivity('continuity');
            leaveFocusModeForWorkspacePanel();
            setSidebarVisible(true);
            closeContextPanelForLeftPanel();
          } else revealAssistantPanel();
        }}
      />
      {statusVisible && (
        <StatusBar
          activeFile={activeDocument ? activeDocumentTitle : null}
          wordCount={activeDocument?.word_count || 0}
          sceneCount={activeDocument?.scene_count || 0}
          line={cursorPosition.line}
          col={cursorPosition.column}
          aiProfile={modelProfiles.find((profile) => profile.id ===
            (assistantSessionForActiveDocument.modelProfileId || defaultAssistantModelProfileId))}
          aiWorking={nativeProgress.size > 0}
          dirty={documentDirty}
          saving={savingDocument}
          continuityIssueCount={continuityIssueCount}
          continuityAuditRan={!!continuityAuditResult}
          projectName={projectName}
          projectOpen={isRealProject}
          onOpenPalette={() => setPaletteOpen(true)}
        />
      )}

      <FeedbackTray items={notices} dismiss={dismissNotice} />

      <AuthorGuide page={guidePage} onNavigate={setGuidePage} onClose={() => setGuidePage(null)} />
      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        items={commandPaletteItems}
        onAction={handleAction}
        onDisabled={(reason) => toast(reason, 'info')}
      />
      <StoryMetadataModal
        open={!!storyMetadataStory}
        story={storyMetadataStory}
        onClose={() => setStoryMetadataStoryId(null)}
        onSave={saveStoryMetadataFromModal}
      />
      <NewStoryModal
        open={newStoryOpen}
        onClose={() => setNewStoryOpen(false)}
        onCreate={createStoryFromModal}
        onEditCalendar={() => {
          setNewStoryOpen(false);
          setCalendarOpen(true);
        }}
        projectName={projectName}
        calendar={projectCalendar}
        timelineEvents={projectTimelineEvents}
      />
      <NewChapterModal
        open={newChapterOpen}
        onClose={() => {
          setNewChapterOpen(false);
          setNewChapterStoryId(null);
        }}
        onCreate={createChapterFromModal}
        storyName={newChapterStoryForProject?.name || storyName}
      />
      <RenameChapterModal
        open={!!renameChapterTarget}
        target={renameChapterTarget}
        onClose={() => setRenameChapterTarget(null)}
        onRename={renameChapterFromModal}
      />
      {calendarOpen && (
        <CalendarModal
          guard={reviewedLibrary(workspace, workspace?.calendar_version)}
          onClose={() => setCalendarOpen(false)}
          calendar={projectCalendar}
          onSave={onSaveProjectCalendar}
        />
      )}
      {catsOpen && (
        <CategoriesModal
          guard={reviewedLibrary(workspace, workspace?.world_categories_version)}
          onClose={() => setCatsOpen(false)}
          categories={isRealProject ? projectWorldCategories : null}
          entries={isRealProject ? projectWorldEntries : null}
          onSave={isRealProject ? saveWorldCategoriesFromModal : null}
          startAdding={catsOpen === 'add'}
        />
      )}
      {metadataEntryId && workspace && (
        <WorldMetadataDialog
          key={JSON.stringify([workspace.project_id, workspace.root_path, workspace.resolved_root, metadataEntryId])}
          workspace={workspace}
          entryId={metadataEntryId}
          tabVersion={metadataTab?.diskVersion}
          blocked={!!(metadataTab && (metadataTab.dirty || metadataTab.saving || metadataTab.pendingClose || !metadataTab.diskVersion))}
          onClose={() => setMetadataEntryId(null)}
          onSaved={(record, expectedVersion) => {
            onWorldMemorySaved?.(record, expectedVersion);
            toast('Saved world entry details', 'check');
          }}
        />
      )}
      {newWorldEntryOpen && (
        <NewWorldEntryModal
          guard={reviewedLibrary(workspace, workspace?.world_categories_version)}
          onClose={() => setNewWorldEntryOpen(false)}
          categories={projectWorldCategories}
          initialCategoryId={newWorldEntryCategoryId}
          onCreate={createWorldEntryFromModal}
        />
      )}
      {PublishingDialog && workspace && (
        <PublishingDialog
          key={editorHistoryScopeKey + ':' + workspace.project_id}
          projectPath={project?.path || workspace.root_path}
          workspace={workspace}
          tabs={openDocumentTabs}
          onSaveAll={onSaveAllDocuments || (async () => false)}
          onWorkspaceChange={onImportExportWorkspaceChange}
          onClose={() => setPublication(null)}
        />
      )}
      {projectBackupOpen && (
        <ProjectBackupDialog
          key={editorHistoryScopeKey}
          daily={dailyBackup}
          projectId={workspace?.project_id}
          resolvedRoot={workspace?.resolved_root}
          projectPath={project?.path || workspace?.root_path}
          dirty={dirtyDocumentCount > 0 || !!documentDirty}
          onClose={() => setProjectBackupOpen(false)}
        />
      )}
      {restoreProjectPath && restoreProjectPath === (project?.path || workspace?.root_path) && (
        <DeletedWorkDialog
          key={restoreProjectPath}
          projectPath={restoreProjectPath}
          onClose={() => setRestoreProjectPath(null)}
          onRestored={(next) => {
            onImportExportWorkspaceChange?.(next);
            setRestoreProjectPath(null);
            toast('Restored saved work to its original location.', 'check');
          }}
        />
      )}
      <DeleteConfirmationModal
        open={!!pendingDeleteDocument}
        title={pendingDeleteDocument?.confirmation?.title || ''}
        message={pendingDeleteDocument?.confirmation?.message || ''}
        confirmLabel={pendingDeleteDocument?.confirmation?.confirmLabel || 'Delete document'}
        cancelLabel={pendingDeleteDocument?.confirmation?.cancelLabel || 'Cancel'}
        busy={deletingDocument}
        onCancel={() => {
          if (!deletingDocument) setPendingDeleteDocument(null);
        }}
        onConfirm={confirmDeleteDocument}
      />
      <DeleteConfirmationModal
        open={!!pendingDeleteStory}
        title={pendingDeleteStory?.confirmation?.title || ''}
        message={pendingDeleteStory?.confirmation?.message || ''}
        confirmLabel={pendingDeleteStory?.confirmation?.confirmLabel || 'Delete story'}
        cancelLabel={pendingDeleteStory?.confirmation?.cancelLabel || 'Cancel'}
        busy={deletingStory}
        onCancel={() => {
          if (!deletingStory) setPendingDeleteStory(null);
        }}
        onConfirm={confirmDeleteStory}
      />
      <DeleteConfirmationModal
        open={!!pendingDeleteWorldEntry}
        title={pendingDeleteWorldEntry?.confirmation?.title || ''}
        message={pendingDeleteWorldEntry?.confirmation?.message || ''}
        confirmLabel={pendingDeleteWorldEntry?.confirmation?.confirmLabel || 'Delete entry'}
        cancelLabel={pendingDeleteWorldEntry?.confirmation?.cancelLabel || 'Cancel'}
        busy={deletingWorldEntry}
        onCancel={() => {
          if (!deletingWorldEntry) setPendingDeleteWorldEntry(null);
        }}
        onConfirm={confirmDeleteWorldEntry}
      />
      {proposalOpen && activeOpenDocumentTab && (
        <ProposalTask tab={activeOpenDocumentTab} suggestion={inlineSuggestion} library={reviewLibrary}
          onClose={()=>setTaskProposal(null)}
          onSaved={()=>{setTaskProposal(null);openEditorial('queue');toast('Saved a private review task.', 'check')}} />
      )}
      {planningOwner && planningOwner === planningKey && workspace && (
        <PlanningWorkspace key={planningKey} workspace={workspace} initialStory={editorialStory}
          initialTarget={planningTarget?.owner===planningKey ? planningTarget : null} onRemember={setPlanningTarget}
          tabs={openDocumentTabs} onPublish={onPublishSceneChange} onClose={()=>setPlanningOwner(null)}
          onOpen={openCitation} onOpenEntry={openWorldEntry}
          onJump={async (card,body,start,end)=>{
            await onOpenDocument?.(card.story_id,card.chapter_id);
            // Use a bounded exact excerpt at the verified scene start even for a very long chapter.
            const limit=Math.min(end,start+180);
            setEditorScrollTarget(current=>({position:start,revision:(current?.revision||0)+1,evidence:{
              historyScopeKey:editorHistoryScopeKey,documentKey:projectDocumentKey(card.story_id,card.chapter_id),
              quote:body.slice(start,limit),before:body.slice(Math.max(0,start-24),start),after:body.slice(limit,limit+24),
              onStale:()=>toast('The scene changed. Refresh planning before navigating.', 'info')
            }}));
          }} />
      )}
      {milestoneOwner && milestoneOwner === reviewTargetId && workspace && activeOpenDocumentTab && (
        <ManuscriptMilestones workspace={workspace} activeTab={activeOpenDocumentTab} tabs={openDocumentTabs}
          onClose={()=>setMilestoneOwner(null)}
          onStage={(suggestion, expectedTab)=>{
            if (inlineSuggestion || reviewTargetId !== reviewTargetRef.current ||
                expectedTab.generation !== writingGeneration.current || expectedTab.content !== documentContentRef.current) return false;
            stageInlineSuggestion(suggestion, 'Milestone ready for review.', 'history');
            return true;
          }} />
      )}
      {writingDrafts.open && workspace && activeDocumentIsManuscript && (
        <WritingSequence
          key={reviewTargetId}
          workspace={workspace}
          storyId={activeDocument.story_id}
          title={activeDocumentTitle || activeDocument.title}
          value={writingDrafts.value}
          update={writingDrafts.update}
          blocked={inlineSuggestion ? 'Accept or reject the staged edit before reviewing another step.'
            : activeOperation ? 'Finish or stop the current request before reviewing another step.' : undefined}
          onClose={() => writingDrafts.show(false)}
          onReview={(id) => {
            if (!captureWritingTarget(true, id)) return false;
            writingDrafts.show(false);
            return true;
          }}
        />
      )}
      {writingTarget && workspace && writingTarget.owner === reviewTargetId && (
        <WritingBrief selected={writingTarget.range.text} location={activeDocumentTitle || activeDocument?.title}
          initialDraft={writingTarget.draft}
          stepNumber={writingTarget.stepNumber}
          cursorPosition={writingTarget.range.start}
          onDraft={(draft) => writingDrafts.edit(writingTarget.continuing, writingTarget.stepId, draft)}
          guides={(value, change) => (
            <WritingGuidePicker workspace={workspace} tabs={openDocumentTabs}
              selection={value ?? null} onChange={(choice) => change(choice ?? undefined)} />
          )}
          onCancel={() => setWritingTarget(null)}
          onReview={(directions, submittedDraft) => {
            setWritingTarget(null);
            void runSelectionEdit(directions.workflow, { ...writingTarget, submittedDraft }, directions);
          }}
        />
      )}
      <AiOperationReview session={aiSession} viewpoints={workspace?.world_entries} onOpenCitation={openCitation} />
      <SettingsModal
        open={settingsOpen}
        onClose={() => setSettingsOpen(false)}
        initialGroup={settingsGroup}
        onValuesChange={applyWorkspaceSettings}
        modelProfilesConfig={{
          profiles: modelProfiles,
          status: modelProfileStatus,
          error: modelProfileError,
          testResult: modelProfileTestResult,
          onSave: onSaveModelProfile || (() => undefined),
          onDelete: onDeleteModelProfile || (() => undefined),
          onTest: onTestModelProfile || (() => undefined),
          onRefresh: onRefreshModelProfiles || (() => undefined),
          onClearFeedback: onClearModelProfileFeedback || (() => undefined),
        }}
      />

      <TweaksPanel title="Tweaks">
        <TweakSection title="Palette">
          <TweakColor
            label="Accent"
            options={ACCENT_OPTIONS}
            value={tweaks.accent}
            onChange={(v) => setTweak('accent', v)}
          />
          <TweakColor
            label="Theme"
            options={PALETTE_OPTIONS}
            value={tweaks.palette}
            onChange={(v) => setTweak('palette', v)}
          />
        </TweakSection>
        <TweakSection title="Density & Type">
          <TweakRadio
            label="Density"
            options={[
              { value: 'compact', label: 'Compact' },
              { value: 'comfortable', label: 'Comfort' },
              { value: 'spacious', label: 'Spacious' },
            ]}
            value={tweaks.density}
            onChange={(v) => setTweak('density', v)}
          />
          <TweakRadio
            label="Prose font"
            options={[
              { value: 'serif', label: 'Serif' },
              { value: 'humanist', label: 'Spectral' },
              { value: 'sans', label: 'Sans' },
              { value: 'mono', label: 'Mono' },
            ]}
            value={tweaks.proseFont}
            onChange={(v) => setTweak('proseFont', v)}
          />
          <TweakSlider
            label="UI scale"
            min={85}
            max={120}
            step={5}
            value={tweaks.uiScale}
            onChange={(v) => setTweak('uiScale', v)}
            suffix="%"
          />
        </TweakSection>
        <TweakSection title="State demo">
          <TweakToggle label="Changes ready" value={showDiff} onChange={setShowDiff} />
          <TweakToggle label="Inline continuity warning" value={showWarn} onChange={setShowWarn} />
        </TweakSection>
      </TweaksPanel>
    </div>
  );
}

/**
 * Renders or coordinates item label for the Story Writer UI UI flow.
 */
function item_label(a) {
  return a
    .replace(/^[a-z]/, (c) => c.toUpperCase())
    .replace(/([A-Z])/g, ' $1')
    .trim();
}

/**
 * Renders or coordinates lookup File Meta for the Story Writer UI UI flow.
 */
function lookupFileMeta(id) {
  const entry = ENTRIES.find((e) => e.id === id);
  if (entry) {
    const cat = CATEGORIES.find((c) => c.id === entry.categoryId);
    return {
      id,
      name: id + '.md',
      icon: cat?.icon || 'doc',
      modified: false,
      entryName: entry.name,
    };
  }
  return { id, name: id + '.md', icon: 'doc' };
}

/**
 * Renders or coordinates Empty Project Mode for the Story Writer UI UI flow.
 */
function EmptyProjectMode({ title, message, icon = 'info' }) {
  return (
    <aside className="sidebar mode-aside">
      <div className="mode-panel">
        <div className="mode-head">
          <h3>{title}</h3>
          <span className="mode-sub">project data</span>
        </div>
        <div className="empty-mode">
          <Icon name={icon} size={18} />
          <p>{message}</p>
        </div>
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Project World Context Panel for the Story Writer UI UI flow.
 */
function ProjectWorldContextPanel({
  authorPlans,
  entry,
  category,
  details = null,
  loading = false,
  error = null,
  workspace = null,
  activeDocument = null,
  activeDocumentTitle = '',
  activeDocumentContent = '',
  documentDirty = false,
  activeTab = null,
  openDocumentTabs = [],
  automaticContextCandidates = [],
  contextBudget = null,
  continuityIssues = [],
  selectedContinuityIssueId = null,
  selectedContinuityIssue = null,
  selectedInlineContinuityWarning = null,
  viewYear = null,
  onOpenWorldEntry,
  onSetContextEntryPin,
  onIgnoreAutomaticEntry,
  onSelectContinuityIssue,
  onOpenCitation,
  focusAnchor,
  sourceAnchor,
  loadedDocuments,
  onEntityLinksSaved,
  onWorldMemorySaved,
  onEditWorldMetadata,
}) {
  const [scene, setScene] = useState({ mode: 'research' });
  const [pendingScene, setPendingScene] = useState(null);
  const contextModel = buildDerivedContextPanelModel({
    workspace,
    activeDocument,
    activeDocumentTitle,
    activeDocumentContent: activeDocumentContent ?? activeDocument?.content ?? '',
    documentDirty,
    activeTab,
    entry,
    category,
    details,
    loading,
    error,
    openDocumentTabs,
    automaticContextCandidates,
    contextBudget,
    continuityIssues,
    selectedContinuityIssueId,
    viewYear,
  });
  const relatedEntries = (selectedContinuityIssue?.related_entry_ids || [])
    .map((entryId) =>
      (workspace?.world_entries || []).find((worldEntry) => worldEntry.id === entryId),
    )
    .filter(Boolean);

  return (
    <DerivedContextPanelView
      model={contextModel}
      worldUsage={workspace && activeTab?.kind === 'worldEntry' && (
        <WorldUsage
          key={JSON.stringify([workspace.project_id, workspace.root_path, workspace.resolved_root, activeTab.entryId])}
          workspace={workspace}
          entryId={activeTab.entryId}
          loadedDocuments={loadedDocuments}
          onOpen={onOpenCitation}
        />
      )}
      actions={{
        onOpenWorldEntry: (entryId) => onOpenWorldEntry?.(entryId),
        onSetContextEntryPin,
        onIgnoreAutomaticEntry,
        onSelectContinuityIssue,
      }}
    >
      {authorPlans}
      {focusAnchor && ['world_entry', 'manuscript'].includes(focusAnchor.source.kind) &&
        !['body', 'title'].includes(focusAnchor.field) && <FocusedEvidence anchor={focusAnchor} />}
      {activeTab?.kind === 'worldEntry' && (
        <div className="story-memory-world">
        <ScenePolicyFields
          value={pendingScene ?? scene}
          dirty={!!pendingScene}
          viewpoints={workspace?.world_entries}
          onChange={setPendingScene}
          onApply={() => {
            if (pendingScene) setScene(pendingScene);
            setPendingScene(null);
          }}
        />
        {onEditWorldMetadata && (
          <button type="button" className="rev-act" onClick={() => onEditWorldMetadata(activeTab.entryId)}>
            Edit entry details
          </button>
        )}
        <WorldFactReview
          key={JSON.stringify([workspace.root_path, activeTab.entryId])}
          scene={scene}
          owner={workspace}
          sourceAnchor={sourceAnchor}
          loadedDocuments={loadedDocuments}
          projectPath={workspace.root_path}
          entryId={activeTab.entryId}
          dirty={documentDirty || activeTab.saving}
          diskVersion={activeTab.diskVersion}
          onSaved={(saved) => onWorldMemorySaved?.(saved, activeTab.diskVersion)}
          onOpenSource={onOpenCitation}
          focusAnchor={focusAnchor?.source.kind === 'world_fact' ? focusAnchor : null}
        />
        </div>
      )}
      {activeDocument && activeTab?.kind === 'manuscript' && (
        <EntityMentionChoices
          projectPath={workspace.root_path}
          owner={{ project_id: workspace.project_id, resolved_root: workspace.resolved_root }}
          document={activeDocument}
          text={activeDocumentContent ?? activeDocument.content}
          dirty={documentDirty || activeTab.saving}
          entries={workspace.world_entries ?? EMPTY_WORLD_ENTRIES}
          onSaved={(result) => onEntityLinksSaved?.(result, activeTab.diskVersion)}
        />
      )}
      <InlineContinuityWarningSummary
        warning={selectedInlineContinuityWarning}
        issue={selectedContinuityIssue}
        relatedEntries={relatedEntries}
      />
    </DerivedContextPanelView>
  );
}

/**
 * Renders or coordinates Empty Context Panel for the Story Writer UI UI flow.
 */
function EmptyContextPanel({ className = 'context' }) {
  return (
    <aside className={className}>
      <div className="ctx-head">
        <div>
          <h3>Context</h3>
          <div className="ctx-sub">No pinned world entries yet</div>
        </div>
      </div>
      <div className="ctx-section">
        <div className="ctx-section-head">
          <span>Pinned for AI</span>
          <span>0 items</span>
        </div>
        <div className="empty-mode compact">
          <Icon name="pin" size={16} />
          <p>Pin entries after adding worldbuilding content.</p>
        </div>
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Story Writer Home for the Story Writer UI UI flow.
 */
export function StoryWriterHome({
  recentProjects = [],
  recentProjectsError = false,
  onRetryRecentProjects = undefined,
  onOpenProject,
  onOpenRecentProject,
  onRemoveRecentProject,
  onNewStory,
  onOpenSettings = () => {},
  modelProfiles = [],
  activeModelProfileId = null,
  modelProfileStatus = null,
  modelProfileError = null,
  modelProfileTestResult = null,
  onSaveModelProfile = null,
  onSetActiveModelProfile = null,
  onDeleteModelProfile = null,
  onTestModelProfile = null,
  onRefreshModelProfiles = null,
  onClearModelProfileFeedback = null,
}) {
  const openNewProject = () => onNewStory?.();
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsGroup, setSettingsGroup] = useState(null);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [guidePage, setGuidePage] = useState(null);
  const [homeFeedback, setHomeFeedback] = useState(null);
  const [restoreProjectOpen, setRestoreProjectOpen] = useState(false);
  const aiConfigured = hasUsableModelProfile(modelProfiles, activeModelProfileId);
  const homeCommandContext = useMemo(
    () => ({
      projectOpen: false,
      activeDocument: false,
      aiConfigured,
      unsavedChanges: false,
      recentProjectCount: recentProjects.filter((project) => !project.missing).length,
      alternateDocumentCount: 0,
      openDocumentCount: 0,
      worldCategoryCount: 0,
      activeWorldEntry: false,
      activeWorldEntryPinned: false,
      pinnedContextEntryCount: 0,
    }),
    [aiConfigured, recentProjects],
  );
  const commandPaletteItems = useMemo(
    () => buildCommandPaletteItems(homeCommandContext),
    [homeCommandContext],
  );
  const openSettings = (group = null) => {
    setSettingsGroup(group);
    setSettingsOpen(true);
    onOpenSettings?.();
  };

  useEffect(() => {
    applySettingsValues(loadSettingsValues());
  }, []);

  useEffect(() => {
    const onKey = (event) => {
      if (routeModalKey(event)) return;

      const match = findKeyboardShortcutMatch(event, {
        context: homeCommandContext,
        surface: 'home',
      });
      if (!match) return;

      event.preventDefault();

      if (!match.enabled) {
        setHomeFeedback(match.disabledReason || 'Command is unavailable.');
        return;
      }

      if (match.definition.action === 'openPalette') {
        setPaletteOpen((open) => !open);
        return;
      }

      handleHomeAction(match.definition.action);
    };

    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [homeCommandContext]);

  const handleHomeAction = (action) => {
    const [key, ...rest] = String(action || '').split(':');
    const arg = rest.join(':');
    if (key === 'newStory') openNewProject();
    else if (key === 'restoreProjectBackup') setRestoreProjectOpen(true);
    else if (key === 'openProject') onOpenProject?.();
    else if (key === 'openRecent' && arg && arg !== 'none') onOpenRecentProject?.(arg);
    else if (key === 'manageRecentProjects') {
      setHomeFeedback('Recent projects can be opened, located, or removed from the Home list.');
    } else if (key === 'openPalette') setPaletteOpen(true);
    else if (key === 'openSettings') openSettings();
    else if (key === 'openModelProfiles') openSettings('ai');
    else if (key === 'showAccessibilityBasics') setGuidePage('accessibility');
    else if (key === 'help' && arg === 'shortcuts') openSettings('shortcuts');
    else if (key === 'help') setGuidePage(guidePageFor(action));
    else if (key === 'theme' && (arg === 'light' || arg === 'dark' || arg === 'system')) {
      updateStoredSettingsValues({ 'appearance.theme': arg });
    }
  };

  return (
    <div className="app is-home">
      <div className="titlebar">
        <div className="traffic-spacer" aria-hidden="true" />
        <MenuBar
          mode="home"
          onAction={handleHomeAction}
          recentProjects={recentProjects}
          recentProjectsError={recentProjectsError}
          projectOpen={false}
        />
        <div className="title">
          <Icon name="feather" size={13} />
          <span className="project">StoryWriter</span>
        </div>
        <div className="actions">
          <button className="icon-btn" title="Command palette" onClick={() => setPaletteOpen(true)}>
            <Icon name="command" size={14} />
          </button>
        </div>
      </div>
      <HomeScreen
        recentProjects={recentProjects}
        recentProjectsError={recentProjectsError}
        onRetryRecentProjects={onRetryRecentProjects}
        onOpenHelp={() => setGuidePage('start')}
        onOpenProject={onOpenProject}
        onOpenRecentProject={onOpenRecentProject || onOpenProject}
        onRemoveRecentProject={onRemoveRecentProject}
        onNewStory={openNewProject}
        onOpenSettings={openSettings}
      />
      {restoreProjectOpen && <ProjectBackupDialog onClose={() => setRestoreProjectOpen(false)} />}
      {homeFeedback && (
        <div className="feedback-center" role="status">
          {homeFeedback}
        </div>
      )}
      <AuthorGuide page={guidePage} onNavigate={setGuidePage} onClose={() => setGuidePage(null)} />
      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        items={commandPaletteItems}
        onAction={handleHomeAction}
        onDisabled={(reason) => setHomeFeedback(reason)}
      />
      <SettingsModal
        open={settingsOpen}
        onClose={() => setSettingsOpen(false)}
        initialGroup={settingsGroup}
        modelProfilesConfig={{
          profiles: modelProfiles,
          status: modelProfileStatus,
          error: modelProfileError,
          testResult: modelProfileTestResult,
          onSave: onSaveModelProfile || (() => undefined),
          onDelete: onDeleteModelProfile || (() => undefined),
          onTest: onTestModelProfile || (() => undefined),
          onRefresh: onRefreshModelProfiles || (() => undefined),
          onClearFeedback: onClearModelProfileFeedback || (() => undefined),
        }}
      />
    </div>
  );
}
