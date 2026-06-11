/**
 * Owns client-side state transitions for Project tree navigation. Views use this store so
 * loading, selection, and dirty-state decisions remain centralized.
 */
import { documentTabId } from './multiple-document-tabs.store';
import type { ProjectTreeBuildInput, ProjectTreeModel } from './project-tree-navigation.types';

/**
 * Performs the build Project Tree Model operation used by the Project tree navigation
 * workflow.
 */
export function buildProjectTreeModel(input: ProjectTreeBuildInput): ProjectTreeModel {
  const workspace = input.workspace;
  if (!workspace) return { stories: [], worldEntryCount: 0 };
  const dirty = new Set(input.dirtyTabIds ?? []);

  return {
    stories: workspace.stories.map((story) => {
      const documents = workspace.documents
        .filter((document) => document.story_id === story.id)
        .map((document) => {
          const id = documentTabId(document.story_id, document.id);
          return {
            id,
            storyId: document.story_id,
            documentId: document.id,
            title: document.title,
            active: id === input.activeTabId,
            dirty: dirty.has(id),
          };
        });

      return {
        id: story.id,
        title: story.name,
        active: story.id === workspace.active_story_id,
        documents,
      };
    }),
    worldEntryCount: 0,
  };
}
