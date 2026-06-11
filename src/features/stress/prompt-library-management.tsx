/**
 * Renders the Prompt library management interface for the stress feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useMemo, useState } from 'react';

import { Icon } from '../../app/storywriter-ui/icons';
import { formatRecoverableError } from '../workspace/error-recovery.store';
import { listPromptLibraryTemplates } from './prompt-library-management.api';
import { summarizePromptLibrary } from './prompt-library-management.store';
import type {
  PromptLibraryListRequest,
  PromptLibraryListResult,
  PromptLibraryTemplateSummary,
} from './prompt-library-management.types';

/**
 * Describes the Prompt Library Management View Props shape used by the Prompt library
 * management workflow.
 */
interface PromptLibraryManagementViewProps {
  request?: PromptLibraryListRequest;
  templates?: PromptLibraryTemplateSummary[];
  loading?: boolean;
  error?: string | null;
  onLoad?: (
    request: PromptLibraryListRequest,
  ) => Promise<PromptLibraryListResult> | PromptLibraryListResult;
}

/**
 * Renders or coordinates Prompt Library Management View for the Prompt library management UI
 * flow.
 */
export function PromptLibraryManagementView({
  request = {},
  templates = [],
  loading = false,
  error = null,
  onLoad,
}: PromptLibraryManagementViewProps) {
  const [localTemplates, setLocalTemplates] = useState<PromptLibraryTemplateSummary[]>(templates);
  const [localLoading, setLocalLoading] = useState(false);
  const [localError, setLocalError] = useState<string | null>(null);
  const activeTemplates = templates.length > 0 ? templates : localTemplates;
  const running = loading || localLoading;
  const view = useMemo(() => summarizePromptLibrary(activeTemplates), [activeTemplates]);

  const loadTemplates = async () => {
    setLocalLoading(true);
    setLocalError(null);
    try {
      const result = await (onLoad ? onLoad(request) : listPromptLibraryTemplates(request));
      setLocalTemplates(result.templates);
    } catch (err: unknown) {
      setLocalError(
        formatRecoverableError({
          error: err,
          fallbackMessage: 'Prompt library could not be loaded.',
          fallbackRecovery: ['Check the built-in prompt registry and response contracts.'],
        }),
      );
    } finally {
      setLocalLoading(false);
    }
  };

  return (
    <aside className="sidebar mode-aside stress-harness-panel" aria-label="Prompt library">
      <div className="ctx-head">
        <div>
          <h3>Stress Harness</h3>
          <div className="ctx-sub">Prompt library</div>
        </div>
      </div>
      <div className="ctx-body">
        <section className="stress-harness-card" aria-label="Prompt library status">
          <div className="stress-harness-title">
            <Icon name="book" size={16} />
            <div>
              <strong>{view.title}</strong>
              <span>{view.statusLabel}</span>
            </div>
          </div>
          <button type="button" className="btn-primary" disabled={running} onClick={loadTemplates}>
            {running ? 'Loading...' : 'Load templates'}
          </button>
          {(error || localError) && <div className="world-entry-error">{error ?? localError}</div>}
        </section>

        <div className="stress-harness-stats" aria-label="Prompt library summary">
          <HarnessStat label="Templates" value={view.templateLabel} />
          <HarnessStat label="Categories" value={view.categoryLabel} />
          <HarnessStat label="Report" value={view.reportLabel} />
        </div>

        {activeTemplates.length > 0 && (
          <section className="stress-harness-card" aria-label="Prompt templates">
            <div className="stress-harness-section-head">
              <span>Templates</span>
              <small>{activeTemplates.length}</small>
            </div>
            <div className="stress-harness-findings">
              {activeTemplates.map((template) => (
                <article key={template.id}>
                  <span>{template.category}</span>
                  <strong>{template.title}</strong>
                  <p>{template.purpose}</p>
                  <small>
                    {template.workflow} · {template.version} ·{' '}
                    {template.expected_response_contract_id}
                  </small>
                </article>
              ))}
            </div>
          </section>
        )}
      </div>
    </aside>
  );
}

/**
 * Renders or coordinates Harness Stat for the Prompt library management UI flow.
 */
function HarnessStat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stress-harness-stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
