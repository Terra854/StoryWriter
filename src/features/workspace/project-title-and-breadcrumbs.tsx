/**
 * Renders the Project title and breadcrumbs interface for the workspace feature. Components
 * here translate props and store state into author-facing controls.
 */
import type { ProjectTitleBreadcrumbs } from './project-title-and-breadcrumbs.types';

/**
 * Describes the Project Title Breadcrumbs View Props shape used by the Project title and
 * breadcrumbs workflow.
 */
interface ProjectTitleBreadcrumbsViewProps {
  breadcrumbs: ProjectTitleBreadcrumbs;
}

/**
 * Renders or coordinates Project Title Breadcrumbs View for the Project title and breadcrumbs
 * UI flow.
 */
export function ProjectTitleBreadcrumbsView({ breadcrumbs }: ProjectTitleBreadcrumbsViewProps) {
  return (
    <div className="title" aria-label="Project breadcrumbs">
      <span className="project">{breadcrumbs.appName}</span>
      <span className="crumb-sep">-</span>
      <span>{breadcrumbs.projectName}</span>
      <span className="crumb-sep">/</span>
      <span>{breadcrumbs.storyName}</span>
      <span className="crumb-sep">/</span>
      <span>{breadcrumbs.documentTitle}</span>
    </div>
  );
}
