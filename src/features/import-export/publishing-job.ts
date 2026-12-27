/** Scope native progress and cancellation to the initiating publication dialog. */
import { listen } from '@tauri-apps/api/event';
import { invokeCommand } from '../../shared/api/tauriClient';

/** Progress messages contain counts and a phase, never manuscript text. */
interface Progress {
  job_id: string;
  message: string;
  done: number;
  total: number;
}

/** Stop only this operation. A final result can still report an already committed item. */
export async function runPublishing<T>(
  name: string,
  request: unknown,
  signal: InstanceType<typeof window.AbortSignal>,
  onProgress: (message: string) => void,
): Promise<T> {
  const jobId = window.crypto.randomUUID();
  signal.throwIfAborted();
  const unlisten = await listen<Progress>('publishing-progress', ({ payload }) => {
    if (payload.job_id !== jobId || signal.aborted) return;
    const count = payload.total ? ` · ${payload.done} / ${payload.total}` : '';
    onProgress(payload.message + count);
  }).catch(() => undefined);
  const cancel = () => {
    void invokeCommand('cancel_publishing_job', { jobId }).catch(() => undefined);
  };
  try {
    signal.throwIfAborted();
    signal.addEventListener('abort', cancel, { once: true });
    return await invokeCommand<T>(name, { request, jobId });
  } finally {
    signal.removeEventListener('abort', cancel);
    unlisten?.();
  }
}
