/**
 * Defines TypeScript contracts for Start from home. These shapes mirror backend responses,
 * project files, or shared UI state used by the home code.
 */
export interface StartFromHomeRecentProject {
  project_id: string;
  name: string;
  root_path: string;
  last_opened_at: string;
  last_active_story_id: string | null;
  last_active_document_id: string | null;
  last_workspace_mode: string;
  missing: boolean;
  word_count: number;
  story_count: number;
  active_branch: string | null;
}

/**
 * Describes the Start From Home State shape used by the Start from home workflow.
 */
export interface StartFromHomeState {
  recentProjects: StartFromHomeRecentProject[];
  loading: boolean;
  error: string | null;
}

/**
 * Describes the Manage Recent Projects Request shape used by the Start from home workflow.
 */
export interface ManageRecentProjectsRequest {
  include_missing?: boolean;
}

/**
 * Describes the Manage Recent Projects Response shape used by the Start from home workflow.
 */
export interface ManageRecentProjectsResponse {
  recent_projects: StartFromHomeRecentProject[];
  visible_count: number;
  missing_count: number;
  max_recent_count: number;
}

/**
 * Describes the Remove Recent Project Request shape used by the Start from home workflow.
 */
export interface RemoveRecentProjectRequest {
  root_path: string;
}

/**
 * Describes the Remove Recent Project Response shape used by the Start from home workflow.
 */
export interface RemoveRecentProjectResponse {
  recent_projects: StartFromHomeRecentProject[];
  removed_root_path: string;
  project_files_preserved: boolean;
}
