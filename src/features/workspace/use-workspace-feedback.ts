/** Session-scoped feedback. A brief notice must never displace an unresolved failure. */
import { useCallback, useEffect, useRef, useState } from 'react';
import { createFeedbackToast } from './toasts-and-feedback.store';
import type { FeedbackToast } from './toasts-and-feedback.types';

type Notice = FeedbackToast & { operation?: string };

/** Async callbacks retain the notification function from their originating workspace. */
export function useWorkspaceFeedback() {
  const [items, setItems] = useState<Notice[]>([]);
  const timers = useRef(new Map<string, number>());
  const active = useRef(true);
  useEffect(() => {
    active.current = true;
    const pool = timers.current;
    return () => {
      active.current = false;
      pool.forEach((timer) => window.clearTimeout(timer));
      pool.clear();
    };
  }, []);
  const dismiss = useCallback((id: string) => {
    window.clearTimeout(timers.current.get(id));
    timers.current.delete(id);
    setItems((all) => all.filter((item) => item.id !== id));
  }, []);
  const notify = useCallback(
    (message: string, icon = 'info', operation?: string) => {
      if (!active.current) return;
      const entry = {
        ...createFeedbackToast({
          message,
          icon,
          tone: icon === 'x' ? 'error' : icon === 'check' ? 'success' : 'info',
        }),
        operation,
      };
      setItems((all) => {
        // An acknowledged retry supersedes only a failure for the same operation and document.
        const others = all.filter((item) =>
          operation
            ? item.operation !== operation
            : item.operation || item.message !== entry.message,
        );
        const failures = others.filter((item) => item.tone === 'error');
        return [...failures, ...others.filter((item) => item.tone !== 'error').slice(-2), entry];
      });
      if (entry.tone !== 'error')
        timers.current.set(
          entry.id,
          window.setTimeout(() => dismiss(entry.id), entry.ttlMs),
        );
    },
    [dismiss],
  );
  const resolve = useCallback(
    (operation: string) => setItems((all) => all.filter((item) => item.operation !== operation)),
    [],
  );
  return { items, notify, dismiss, resolve };
}
