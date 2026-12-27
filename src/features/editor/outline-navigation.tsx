/**
 * Renders the Outline navigation interface for the editor feature. Components here translate
 * props and store state into author-facing controls.
 */
import { memo } from 'react';
import type { OutlineNavigationItem, OutlineNavigationModel } from './outline-navigation.types';

/**
 * Describes the Outline Navigation View Props shape used by the Outline navigation workflow.
 */
interface OutlineNavigationViewProps {
  model: OutlineNavigationModel;
  onStory?: () => void;
  onJump: (item: OutlineNavigationItem) => void;
}

/**
 * Renders or coordinates Outline Navigation View for the Outline navigation UI flow.
 */
export const OutlineNavigationView = memo(function OutlineNavigationView({
  model,
  onJump,
  onStory,
}: OutlineNavigationViewProps) {
  const emptyTitle = model.enabled ? 'No outline yet' : 'No manuscript open';
  const emptyMessage = model.enabled
    ? 'Headings and scene breaks in the active manuscript will appear here.'
    : 'Open a manuscript document to use outline navigation.';

  return (
    <div className="outline" aria-label="Manuscript outline">
      <div className="sidebar-head outline-head">
        <div>
          <h3>Outline</h3>
          <div className="project-sub">{model.documentTitle}</div>
        </div>
        {onStory && (
          <button className="btn-ghost" type="button" onClick={onStory}>
            Story outline
          </button>
        )}
        <span className="outline-count">{model.items.length}</span>
      </div>

      {model.items.length === 0 ? (
        <div className="tree-empty-card compact">
          <strong>{emptyTitle}</strong>
          <span>{emptyMessage}</span>
        </div>
      ) : (
        <div className="outline-list">
          {model.items.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`outline-row level-${Math.min(Math.max(item.level, 1), 6)} ${item.kind}`}
              onClick={() => onJump(item)}
            >
              <span className="scene-mark">{item.marker}</span>
              <span className="outline-row-title">{item.title}</span>
              <span className="outline-row-line">Ln {item.line}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
});
