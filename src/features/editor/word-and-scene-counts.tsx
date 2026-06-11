/**
 * Renders the Word and scene counts interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ManuscriptMetrics } from './word-and-scene-counts.types';

/**
 * Describes the Word And Scene Counts View Props shape used by the Word and scene counts
 * workflow.
 */
interface WordAndSceneCountsViewProps {
  metrics: ManuscriptMetrics;
}

/**
 * Renders or coordinates Word And Scene Counts View for the Word and scene counts UI flow.
 */
export function WordAndSceneCountsView({ metrics }: WordAndSceneCountsViewProps) {
  return (
    <span>
      {metrics.wordCount.toLocaleString()} words · {metrics.sceneCount} scenes
    </span>
  );
}
