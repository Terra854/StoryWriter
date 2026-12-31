/** Reader advice has a positive, one-passage scope and never offers an editor action. */
import { useEffect, useRef, useState } from 'react';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { planningOwner } from './library';

interface Preview {
  destination: string;
  execution: { operation_id: string };
  body: {
    model: string;
    messages: { role: string; content: string }[];
    max_tokens: number;
    temperature: number;
  };
}

/** A callback from the still-mounted reader validates the book, cutoff and disclosed evidence. */
export interface Release {
  text: string;
  recheck: () => Promise<boolean>;
}

/** A provider or file error may quote private material. Only display fixed guidance. */
function adviceError(reason: unknown) {
  const detail = String(reason);
  if (/stale|changed|preview_invalid|current response|verified/i.test(detail))
    return 'The release or its approval changed. Reopen reader view and review it again.';
  if (/shorter reader disclosure/i.test(detail)) return 'Choose a shorter release for advice.';
  return 'Reader advice is unavailable. Check the active model in Settings and review the release again.';
}

/** Authorize the rendered request once. Closing revokes the ticket and drops any late response. */
export function Advice({
  workspace,
  version,
  release,
  close,
}: {
  workspace: ProjectWorkspace;
  version: string;
  release: Release;
  close: () => void;
}) {
  const [preview, setPreview] = useState<Preview>(),
    [reply, setReply] = useState(''),
    [error, setError] = useState(''),
    [sending, setSending] = useState(false);
  const { project_id, root_path, resolved_root } = workspace;
  const active = useRef(''),
    locked = useRef(false);
  useEffect(() => {
    const operation_id = globalThis.crypto.randomUUID();
    active.current = operation_id;
    const prepare = async () => {
      if (!(await release.recheck())) throw Error('The release changed. Reopen reader view.');
      if (active.current !== operation_id) return;
      const result = await invokeCommand<Preview>('preview_reader_advice', {
        request: {
          owner: { project_id, project_path: root_path, resolved_root: resolved_root || root_path },
          version,
          text: release.text,
          operation_id,
        },
      });
      if (active.current !== operation_id) return;
      if (
        !result?.body?.model ||
        result.execution?.operation_id !== operation_id ||
        result.body.messages?.length !== 2 ||
        result.body.messages[1].content !== release.text
      )
        throw Error('The disclosure could not be verified.');
      setPreview(result);
    };
    void prepare().catch((reason) => {
      if (active.current === operation_id) setError(adviceError(reason));
    });
    return () => {
      active.current = '';
      void invokeCommand('cancel_ai_operation', { operationId: operation_id }).catch(() => {});
    };
  }, [release, version, project_id, root_path, resolved_root]);
  const send = async () => {
    if (!preview || locked.current || active.current !== preview.execution.operation_id) return;
    const operation_id = active.current;
    locked.current = true;
    setSending(true);
    try {
      if (!(await release.recheck())) throw Error('The release changed. Reopen reader view.');
      if (active.current !== operation_id) return;
      const result = await invokeCommand<string>('send_reader_advice', {
        request: { owner: planningOwner(workspace), version, text: release.text, operation_id },
        execution: preview.execution,
      });
      if (active.current !== operation_id) return;
      if (!result?.trim() || !(await release.recheck()))
        throw Error('No current response. Review the release again.');
      if (active.current === operation_id) setReply(result);
    } catch (reason) {
      if (active.current === operation_id) setError(adviceError(reason));
    } finally {
      if (active.current === operation_id) setSending(false);
    }
  };
  return (
    <section className="planning-advice" aria-label="Reader advice">
      <h3>Reader advice</h3>
      {error ? (
        <p role="alert">{error}</p>
      ) : reply ? (
        <div role="status">
          <h4>Model response</h4>
          <p>{reply}</p>
        </div>
      ) : preview ? (
        <>
          <p>
            Only these messages will go to <strong>{preview.body.model}</strong> at{' '}
            {preview.destination}. No other chapters, pins or history are attached.
          </p>
          {preview.body.messages.map((message) => (
            <div key={message.role}>
              <strong>{message.role === 'system' ? 'Instructions' : 'Released information'}</strong>
              <p>{message.content}</p>
            </div>
          ))}
          <p>
            Up to {preview.body.max_tokens} output tokens · Temperature{' '}
            {Number(preview.body.temperature.toFixed(4))}
          </p>
          <button className="btn-primary" disabled={sending} onClick={() => void send()}>
            {sending ? 'Waiting for the model…' : 'Approve and send'}
          </button>
        </>
      ) : (
        <p role="status">Checking the release…</p>
      )}
      <button className="btn-ghost" onClick={close}>
        {sending ? 'Stop advice' : 'Back to reader view'}
      </button>
    </section>
  );
}
