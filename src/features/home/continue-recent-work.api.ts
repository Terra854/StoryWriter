/**
 * Wraps Tauri command calls for Continue recent work. Keeping backend invocations here makes
 * payload changes visible and keeps React components free of command names.
 */
/**
 * Re-exports workspace document calls used by the continue-recent-work flow so the home feature
 * depends on a narrow API surface.
 */
export {
  getWorkspaceSummary,
  readActiveDocument,
  saveProjectDocument,
} from '../workspace/projectWorkspace.api';
