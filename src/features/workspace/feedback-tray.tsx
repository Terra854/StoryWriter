/** Session-scoped feedback. A brief notice must never displace an unresolved failure. */
import type { FeedbackToast } from './toasts-and-feedback.types';
import { Icon } from '../../app/storywriter-ui/icons';
import './feedback-tray.css';

type Notice = FeedbackToast & { operation?: string };

/** One message at a time keeps the manuscript reachable even after several errors. */
export function FeedbackTray({
  items,
  dismiss,
}: {
  items: Notice[];
  dismiss: (id: string) => void;
}) {
  const failures = items.filter((t) => t.tone === 'error');
  const latest = failures[failures.length - 1];
  return (
    <div className="toast-stack">
      {items
        .filter((t) => t.tone !== 'error')
        .map((t) => (
          <div key={t.id} className="toast" role="status" data-tone={t.tone}>
            {t.icon && <Icon name={t.icon} size={13} />}
            <span>{t.message}</span>
          </div>
        ))}
      {latest && (
        <div className="toast workspace-failure" key={latest.id} data-tone="error">
          <div role="alert">
            {failures.length > 1 && <strong>{failures.length} notices · </strong>}
            {latest.message}
          </div>
          <button type="button" className="btn-ghost" onClick={() => dismiss(latest.id)}>
            Dismiss
          </button>
        </div>
      )}
    </div>
  );
}
