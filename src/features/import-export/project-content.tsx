/**
 * Renders the Project content interface for the import export feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useState } from 'react';
import { open as openDialog } from '@tauri-apps/plugin-dialog';

import { Icon } from '../../app/storywriter-ui/icons';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { exportProjectContent, importCleanProjectContent } from './project-content.api';
import {
  exportProjectContentStatus,
  importCleanProjectContentStatus,
} from './project-content.store';
import type { ImportExportNotice } from './project-content.types';

/**
 * Describes the Project Content Dialog Props shape used by the Project content workflow.
 */
interface ProjectContentDialogProps {
  open: boolean;
  onClose: () => void;
  projectPath: string;
  workspace: ProjectWorkspace | null;
  onWorkspaceChange?: (workspace: ProjectWorkspace) => void;
}

/**
 * Renders or coordinates Project Content Export Dialog for the Project content UI flow.
 */
export function ProjectContentExportDialog({
  open,
  onClose,
  projectPath,
  workspace,
  onWorkspaceChange,
}: ProjectContentDialogProps) {
  const [exportPath, setExportPath] = useState('');
  const [includeManuscripts, setIncludeManuscripts] = useState(true);
  const [includeWorld, setIncludeWorld] = useState(true);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [notices, setNotices] = useState<ImportExportNotice[]>([]);

  if (!open) return null;

  const chooseExportFolder = async () => {
    try {
      const selected = await openDialog({ directory: true, multiple: false });
      if (typeof selected === 'string') setExportPath(selected);
    } catch (error) {
      setMessage(String(error));
    }
  };

  const runExport = async () => {
    if (busy) return;
    setBusy(true);
    setMessage(null);
    setNotices([]);
    try {
      const result = await exportProjectContent({
        projectPath,
        targetPath: exportPath,
        includeManuscripts,
        includeWorldEntries: includeWorld,
      });
      setMessage(exportProjectContentStatus(result));
      setNotices(result.skipped || []);
      onWorkspaceChange?.(result.workspace);
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <section
        className="modal import-export-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="export-project-title"
      >
        <div className="modal-head">
          <Icon name="doc" size={16} />
          <h2 id="export-project-title">Export Project Content</h2>
          <button className="modal-x" onClick={onClose} title="Close" aria-label="Close export">
            <Icon name="x" size={14} />
          </button>
        </div>
        <div className="modal-body">
          <div className="import-export-panel">
            <section className="import-export-card">
              <header>
                <h4>Export project content</h4>
                <span>
                  {workspace?.documents?.length || 0} manuscripts ·{' '}
                  {workspace?.world_entries?.length || 0} world entries
                </span>
              </header>
              <label className="import-export-field">
                <span>Export folder</span>
                <div className="import-export-inline">
                  <input
                    className="set-text"
                    value={exportPath}
                    onChange={(event) => setExportPath(event.target.value)}
                    placeholder="/path/to/export-folder"
                  />
                  <button className="btn-action" type="button" onClick={chooseExportFolder}>
                    Choose...
                  </button>
                </div>
              </label>
              <div className="import-export-options">
                <button
                  className={`swc${includeManuscripts ? ' on' : ''}`}
                  type="button"
                  onClick={() => setIncludeManuscripts((value) => !value)}
                >
                  <span className="swc-knob" />
                  <span className="swc-label">Manuscripts</span>
                </button>
                <button
                  className={`swc${includeWorld ? ' on' : ''}`}
                  type="button"
                  onClick={() => setIncludeWorld((value) => !value)}
                >
                  <span className="swc-knob" />
                  <span className="swc-label">World entries</span>
                </button>
              </div>
            </section>
            {message && (
              <div className="import-export-message" role="status">
                {message}
              </div>
            )}
            <ImportExportNotices notices={notices} />
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" type="button" disabled={busy} onClick={onClose}>
            Close
          </button>
          <button
            className="btn-primary"
            type="button"
            disabled={!exportPath.trim() || (!includeManuscripts && !includeWorld) || busy}
            onClick={runExport}
          >
            {busy ? 'Exporting...' : 'Export content'}
          </button>
        </div>
      </section>
    </div>
  );
}

/**
 * Renders or coordinates Project Content Import Dialog for the Project content UI flow.
 */
export function ProjectContentImportDialog({
  open,
  onClose,
  projectPath,
  workspace,
  onWorkspaceChange,
}: ProjectContentDialogProps) {
  const [sourcePathsText, setSourcePathsText] = useState('');
  const [importAs, setImportAs] = useState<'manuscript' | 'world_entry'>('manuscript');
  const [targetStoryId, setTargetStoryId] = useState('');
  const [targetCategoryId, setTargetCategoryId] = useState('');
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [notices, setNotices] = useState<ImportExportNotice[]>([]);
  const stories = workspace?.stories || [];
  const categories = workspace?.world_categories || [];
  const defaultTargetStoryId = workspace?.active_story_id || stories[0]?.id || '';
  const defaultTargetCategoryId = categories[0]?.id || '';
  const selectedTargetStoryId = targetStoryId || defaultTargetStoryId;
  const selectedTargetCategoryId = targetCategoryId || defaultTargetCategoryId;

  if (!open) return null;

  const chooseImportFiles = async () => {
    try {
      const selected = await openDialog({
        multiple: true,
        filters: [{ name: 'Clean text', extensions: ['md', 'markdown', 'txt'] }],
      });
      if (Array.isArray(selected)) setSourcePathsText(selected.join('\n'));
      else if (typeof selected === 'string') setSourcePathsText(selected);
    } catch (error) {
      setMessage(String(error));
    }
  };

  const runImport = async () => {
    if (busy) return;
    const sourcePaths = sourcePathsText
      .split(/\n+/)
      .map((path) => path.trim())
      .filter(Boolean);
    setBusy(true);
    setMessage(null);
    setNotices([]);
    try {
      const result = await importCleanProjectContent({
        projectPath,
        sourcePaths,
        importAs,
        targetStoryId: importAs === 'manuscript' ? selectedTargetStoryId || null : null,
        worldCategoryId: importAs === 'world_entry' ? selectedTargetCategoryId || null : null,
      });
      setMessage(importCleanProjectContentStatus(result));
      setNotices(result.skipped || []);
      onWorkspaceChange?.(result.workspace);
    } catch (error) {
      setMessage(String(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <section
        className="modal import-export-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="import-project-title"
      >
        <div className="modal-head">
          <Icon name="files" size={16} />
          <h2 id="import-project-title">Import Clean Files</h2>
          <button className="modal-x" onClick={onClose} title="Close" aria-label="Close import">
            <Icon name="x" size={14} />
          </button>
        </div>
        <div className="modal-body">
          <div className="import-export-panel">
            <section className="import-export-card">
              <header>
                <h4>Import clean files</h4>
                <span>Markdown or text only</span>
              </header>
              <label className="import-export-field">
                <span>Source files</span>
                <div className="import-export-inline">
                  <textarea
                    className="set-text import-export-paths"
                    value={sourcePathsText}
                    onChange={(event) => setSourcePathsText(event.target.value)}
                    placeholder={'/path/to/file.md\n/path/to/another.txt'}
                  />
                  <button className="btn-action" type="button" onClick={chooseImportFiles}>
                    Choose...
                  </button>
                </div>
              </label>
              <label className="import-export-field compact">
                <span>Import as</span>
                <select
                  className="set-select"
                  value={importAs}
                  onChange={(event) =>
                    setImportAs(event.target.value as 'manuscript' | 'world_entry')
                  }
                >
                  <option value="manuscript">Manuscript chapters</option>
                  <option value="world_entry">World entries</option>
                </select>
              </label>
              {importAs === 'manuscript' && (
                <label className="import-export-field compact">
                  <span>Target story</span>
                  <select
                    className="set-select"
                    value={selectedTargetStoryId}
                    onChange={(event) => setTargetStoryId(event.target.value)}
                  >
                    {stories.map((story) => (
                      <option key={story.id} value={story.id}>
                        {story.name}
                      </option>
                    ))}
                  </select>
                </label>
              )}
              {importAs === 'world_entry' && (
                <label className="import-export-field compact">
                  <span>Target category</span>
                  <select
                    className="set-select"
                    value={selectedTargetCategoryId}
                    onChange={(event) => setTargetCategoryId(event.target.value)}
                  >
                    {categories.length === 0 && <option value="">Create Imported category</option>}
                    {categories.map((category) => (
                      <option key={category.id} value={category.id}>
                        {category.name}
                      </option>
                    ))}
                  </select>
                </label>
              )}
            </section>
            {message && (
              <div className="import-export-message" role="status">
                {message}
              </div>
            )}
            <ImportExportNotices notices={notices} />
          </div>
        </div>
        <div className="modal-foot">
          <button className="btn-ghost" type="button" disabled={busy} onClick={onClose}>
            Close
          </button>
          <button
            className="btn-primary"
            type="button"
            disabled={!sourcePathsText.trim() || busy}
            onClick={runImport}
          >
            {busy ? 'Importing...' : 'Import files'}
          </button>
        </div>
      </section>
    </div>
  );
}

/**
 * Renders or coordinates Import Export Notices for the Project content UI flow.
 */
function ImportExportNotices({ notices }: { notices: ImportExportNotice[] }) {
  if (!notices.length) return null;
  return (
    <div className="import-export-notices">
      {notices.map((notice, index) => (
        <div key={`${notice.path || notice.item_id || index}-${index}`}>
          <strong>{notice.path || notice.item_id || 'Skipped'}</strong>
          <span>{notice.reason}</span>
        </div>
      ))}
    </div>
  );
}
