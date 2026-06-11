/**
 * Defines shared TypeScript data contracts for Project Manifest. These contracts keep feature
 * stores, APIs, and components aligned.
 */
/**
 * Exports the primary declaration used by the projectManifest workflow.
 */
export interface ProjectManifest {
  formatVersion: string;
  id: string;
  name: string;
  createdAt: string;
  updatedAt: string;
  activeStoryId: string | null;
  activeDocumentId: string | null;
  isTestArtifact: boolean;
}
