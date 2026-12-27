/** Keep one desktop exchange operation alive per mounted dialog, including native pickers. */
import { useEffect, useRef, useState } from 'react';
import { runPublishing } from './publishing-job';

/** The request function binds progress and cancellation to exactly one invocation. */
type Invoke = <T>(command: string, request: unknown) => Promise<T>;

/** Make stale events harmless when switching projects, closing or interrupting a review. */
export function useExchangeJob() {
  const active = useRef<InstanceType<typeof window.AbortController> | null>(null);
  const [progress, setProgress] = useState('');
  const [error, setError] = useState('');
  const [stopping, setStopping] = useState(false);
  const [cancellable, setCancellable] = useState(false);

  useEffect(
    () => () => {
      const controller = active.current;
      active.current = null;
      controller?.abort();
    },
    [],
  );

  /** Wait for the outcome even on cancellation, since committed imports must remain visible. */
  async function start<T>(
    message: string,
    work: (invoke: Invoke) => Promise<T>,
    complete: (result: T) => void,
    mode: 'review' | 'apply' | 'local' = 'review',
  ) {
    if (active.current) return;
    const controller = new window.AbortController();
    active.current = controller;
    setError('');
    setProgress(message);
    setStopping(false);
    setCancellable(mode !== 'local');
    const invoke: Invoke = (command, request) =>
      runPublishing(command, request, controller.signal, (update) => {
        if (controller === active.current && !controller.signal.aborted)
          setProgress(update || message);
      });
    try {
      const response = await work(invoke);
      if (controller !== active.current) return;
      if (mode === 'review' && controller.signal.aborted) setError('Review cancelled.');
      else complete(response);
    } catch (reason) {
      if (controller === active.current) {
        setError(
          controller.signal.aborted
            ? 'Operation cancelled. Review again to check completed work.'
            : reason instanceof Error
              ? reason.message
              : String(reason),
        );
      }
    } finally {
      if (controller === active.current) {
        active.current = null;
        setProgress('');
        setStopping(false);
      }
    }
  }

  /** The acknowledgement belongs to the backend. Do not report cancellation prematurely. */
  function cancel() {
    if (!cancellable || !active.current) return;
    setStopping(true);
    setProgress('Stopping…');
    active.current.abort();
  }
  return {
    start,
    cancel,
    stopping,
    progress,
    error,
    busy: !!progress,
    cancellable,
    clear: () => setError(''),
  };
}
