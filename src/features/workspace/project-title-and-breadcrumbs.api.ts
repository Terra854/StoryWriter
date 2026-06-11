/**
 * Wraps Tauri command calls for Project title and breadcrumbs. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { ProjectTitleBreadcrumbs } from './project-title-and-breadcrumbs.types';

/**
 * Describes the Project Title Breadcrumbs Response shape used by the Project title and
 * breadcrumbs workflow.
 */
interface ProjectTitleBreadcrumbsResponse {
  app_name: string;
  project_name: string;
  story_name: string;
  document_title: string;
}

/** Calls the backend command that performs the get project title breadcrumbs workflow. */
export async function getProjectTitleBreadcrumbs(
  projectPath: string,
): Promise<ProjectTitleBreadcrumbs> {
  const response = await invokeCommand<ProjectTitleBreadcrumbsResponse>(
    'project_title_breadcrumbs',
    {
      projectPath,
    },
  );
  return {
    appName: response.app_name,
    projectName: response.project_name,
    storyName: response.story_name,
    documentTitle: response.document_title,
  };
}
