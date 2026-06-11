/**
 * Defines shared TypeScript data contracts for Project. These contracts keep feature stores,
 * APIs, and components aligned.
 */
export interface ProjectIdentity {
  id: string;
  name: string;
  rootPath: string;
  formatVersion: string;
  isTestArtifact: boolean;
}

/**
 * Describes the Recent Project shape used by the Project workflow.
 */
export interface RecentProject {
  projectId: string;
  name: string;
  rootPath: string;
  lastOpenedAt: string;
  lastActiveStoryId?: string | null;
  lastActiveDocumentId?: string | null;
  lastWorkspaceMode?: string | null;
  missing?: boolean;
}
