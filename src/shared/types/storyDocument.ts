/**
 * Defines shared TypeScript data contracts for Story Document. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface Story {
  id: string;
  projectId: string;
  name: string;
  kind: string;
  status: string;
  logline: string;
  timelineAnchor?: string | null;
  displayOrder: number;
}

/**
 * Describes the Manuscript Document shape used by the Story Document workflow.
 */
export interface ManuscriptDocument {
  id: string;
  storyId: string;
  title: string;
  kind: string;
  status: string;
  contentPath: string;
  displayOrder: number;
  wordCount: number;
  sceneCount: number;
}
