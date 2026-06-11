/**
 * Defines TypeScript contracts for Word and scene counts. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
export interface ManuscriptMetrics {
  wordCount: number;
  sceneCount: number;
  line: number;
  column: number;
}

/**
 * Describes the Word And Scene Counts Request shape used by the Word and scene counts
 * workflow.
 */
export interface WordAndSceneCountsRequest {
  content: string;
  cursor_offset?: number | null;
}

/**
 * Describes the Word And Scene Counts Response shape used by the Word and scene counts
 * workflow.
 */
export interface WordAndSceneCountsResponse {
  word_count: number;
  scene_count: number;
  line: number;
  column: number;
}
