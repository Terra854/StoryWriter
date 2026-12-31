/**
 * Renders the Context panel redesign interface for the context feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ReactNode } from 'react';
import { Icon } from '../../app/storywriter-ui/icons';
import { ContextBudgetAwarenessView } from './context-budget-awareness';
import type {
  DerivedContextPanelActions,
  DerivedContextPanelItem,
  DerivedContextPanelModel,
  DerivedContextPanelSection,
} from './context-panel-redesign.types';

/**
 * Describes the Derived Context Panel View Props shape used by the Context panel redesign
 * workflow.
 */
interface DerivedContextPanelViewProps {
  model: DerivedContextPanelModel;
  actions?: DerivedContextPanelActions;
  children?: ReactNode;
  /** Saved usage is fetched on demand and kept outside the synchronous context model. */
  worldUsage?: ReactNode;
}

/**
 * Renders or coordinates Derived Context Panel View for the Context panel redesign UI flow.
 */
export function DerivedContextPanelView({
  model,
  actions = {},
  children,
  worldUsage,
}: DerivedContextPanelViewProps) {
  return (
    <aside className="context derived-context-panel" aria-label="Context panel">
      <div className="ctx-head">
        <div>
          <h3>{model.title}</h3>
          <div className="ctx-sub">{model.subtitle}</div>
        </div>
      </div>
      <div className="ctx-body project-context-panel derived-context-body">
        <ContextHero item={model.hero} actions={actions} />
        {children}
        {model.sections.map((section) =>
          section.id === 'story-usage' && model.mode === 'world_entry' && worldUsage ? (
            <section key={section.id} className="ctx-section">
              <h4>{section.title}</h4>
              {worldUsage}
            </section>
          ) : (
            <ContextSection key={section.id} section={section} actions={actions} />
          ),
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Context Hero for the Context panel redesign UI flow.
 */
function ContextHero({
  item,
  actions,
}: {
  item: DerivedContextPanelItem;
  actions: DerivedContextPanelActions;
}) {
  return (
    <section className="ctx-section derived-context-hero">
      <ContextItem item={item} actions={actions} hero />
    </section>
  );
}

/**
 * Renders or coordinates Context Section for the Context panel redesign UI flow.
 */
function ContextSection({
  section,
  actions,
}: {
  section: DerivedContextPanelSection;
  actions: DerivedContextPanelActions;
}) {
  return (
    <section className={`ctx-section derived-context-section derived-context-${section.id}`}>
      <div className="ctx-section-head">
        <span>{section.title}</span>
        {section.meta && <span>{section.meta}</span>}
      </div>
      {section.budget && <ContextBudgetAwarenessView budget={section.budget} />}
      {section.items.some((item) => item.actionLabel === 'Hide suggestion') && (
        <p className="derived-context-empty">
          Hiding only affects this panel. Exclude the source in the request preview to keep it out
          of a send.
        </p>
      )}
      {section.items.length > 0 ? (
        <div className="derived-context-list">
          {section.items.map((item) => (
            <ContextItem key={item.id} item={item} actions={actions} />
          ))}
        </div>
      ) : (
        <p className="derived-context-empty">{section.empty || 'Nothing to show yet.'}</p>
      )}
    </section>
  );
}

/**
 * Renders or coordinates Context Item for the Context panel redesign UI flow.
 */
function ContextItem({
  item,
  actions,
  hero = false,
}: {
  item: DerivedContextPanelItem;
  actions: DerivedContextPanelActions;
  hero?: boolean;
}) {
  const clickable = !!item.entryId || !!item.issueId;
  const className = [
    hero
      ? 'project-context-card derived-context-item hero'
      : 'project-context-card derived-context-item',
    item.selected ? 'selected' : '',
    item.severity ? severityClass(item.severity) : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className={className}>
      <button
        type="button"
        className="derived-context-main"
        disabled={!clickable}
        onClick={() => {
          if (item.issueId) actions.onSelectContinuityIssue?.(item.issueId);
          else if (item.entryId) actions.onOpenWorldEntry?.(item.entryId);
        }}
      >
        <span className="project-context-icon" style={{ color: item.accent || undefined }}>
          <Icon name={item.icon || 'doc'} size={14} />
        </span>
        <span className="derived-context-copy">
          <strong>{item.title}</strong>
          {item.subtitle && <span>{item.subtitle}</span>}
          {item.detail && <em>{item.detail}</em>}
        </span>
      </button>
      {item.actionLabel && item.entryId && (
        <button
          type="button"
          className="derived-context-action"
          onClick={() => {
            if (item.actionLabel === 'Hide suggestion')
              actions.onIgnoreAutomaticEntry?.(item.entryId!);
            else
              actions.onSetContextEntryPin?.(item.entryId!, item.actionLabel !== 'Unpin context');
          }}
        >
          {item.actionLabel}
        </button>
      )}
    </div>
  );
}

/**
 * Renders or coordinates severity Class for the Context panel redesign UI flow.
 */
function severityClass(severity: string): string {
  if (severity === 'High') return 'sev-high';
  if (severity === 'Info') return 'sev-info';
  return 'sev-warning';
}
