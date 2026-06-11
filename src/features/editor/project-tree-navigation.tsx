/**
 * Renders the Project tree navigation interface for the editor feature. Components here
 * translate props and store state into author-facing controls.
 */
import type { ProjectTreeModel } from './project-tree-navigation.types';

/**
 * Describes the Project Tree Navigation View Props shape used by the Project tree navigation
 * workflow.
 */
interface ProjectTreeNavigationViewProps {
  tree: ProjectTreeModel;
  onOpenDocument: (id: string) => void;
}

/**
 * Renders or coordinates Project Tree Navigation View for the Project tree navigation UI flow.
 */
export function ProjectTreeNavigationView({
  tree,
  onOpenDocument,
}: ProjectTreeNavigationViewProps) {
  return (
    <nav aria-label="Project tree">
      {tree.stories.map((story) => (
        <section key={story.id}>
          <h3>{story.title}</h3>
          {story.documents.map((document) => (
            <button key={document.id} type="button" onClick={() => onOpenDocument(document.id)}>
              {document.title}
              {document.dirty ? ' *' : ''}
            </button>
          ))}
        </section>
      ))}
    </nav>
  );
}
