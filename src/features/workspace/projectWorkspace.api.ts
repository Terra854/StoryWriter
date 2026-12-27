/**
 * Wraps Tauri command calls for Project Workspace. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';

import type { ProjectDocumentContent, ProjectWorkspace } from './projectWorkspace.types';

/**
 * Performs the get Workspace Summary operation used by the Project Workspace workflow.
 */
export function getWorkspaceSummary(path: string): Promise<ProjectWorkspace> {
  return invokeCommand<ProjectWorkspace>('get_workspace_summary', { path });
}

/**
 * Performs the read Active Document operation used by the Project Workspace workflow.
 */
export function readActiveDocument(path: string): Promise<ProjectDocumentContent | null> {
  return invokeCommand<ProjectDocumentContent | null>('read_active_document', { path });
}

/**
 * Performs the read Project Document operation used by the Project Workspace workflow.
 */
export function readProjectDocument(
  path: string,
  storyId: string,
  documentId: string,
): Promise<ProjectDocumentContent> {
  return invokeCommand<ProjectDocumentContent>('read_project_document', {
    path,
    storyId,
    documentId,
  });
}

/**
 * Performs the focus Project Document operation used by the Project Workspace workflow.
 */
export function focusProjectDocument(
  path: string,
  storyId: string,
  documentId: string,
): Promise<ProjectDocumentContent> {
  return invokeCommand<ProjectDocumentContent>('focus_project_document', {
    path,
    storyId,
    documentId,
  });
}

/**
 * Performs the save Project Document operation used by the Project Workspace workflow.
 */
export function saveProjectDocument(
  path: string,
  storyId: string,
  documentId: string,
  content: string,
  expectedDiskVersion: string,
): Promise<ProjectDocumentContent> {
  return invokeCommand<ProjectDocumentContent>('save_project_document', {
    path,
    storyId,
    documentId,
    content,
    expectedDiskVersion,
  });
}

/**
 * Performs the save Workspace Open Tabs operation used by the Project Workspace workflow.
 */
export function saveWorkspaceOpenTabs(
  path: string,
  tabs: Array<{
    kind?: 'manuscript' | 'worldEntry';
    storyId?: string | null;
    documentId?: string | null;
    entryId?: string | null;
  }>,
  activeTabId: string | null,
): Promise<ProjectWorkspace> {
  return invokeCommand<ProjectWorkspace>('save_workspace_open_tabs', {
    path,
    openTabs: tabs.map((tab) => ({
      id:
        tab.kind === 'worldEntry'
          ? `world-entry:${tab.entryId}`
          : `${tab.storyId}:${tab.documentId}`,
      kind: tab.kind === 'worldEntry' ? 'world_entry' : 'manuscript',
      story_id: tab.storyId ?? '',
      document_id: tab.documentId ?? '',
      entry_id: tab.entryId ?? null,
    })),
    activeTabId,
  });
}
