/** Offline issue reporting. No project reads, diagnostic capture, log collection or upload. */
import { useRef, useState } from 'react';
import { APP_ABOUT_LABEL, SOURCE_CONFIG } from '../../app/sourceConfig';
import { hasTauriRuntime } from '../settings/settings-management.api';

/** Construct only fixed labels and known build metadata. The bridge marker indicates presence,
 * never successful native initialization. Do not serialize runtime objects or error messages. */
function supportSummary() {
  return [
    APP_ABOUT_LABEL,
    `Desktop bridge: ${hasTauriRuntime() ? 'detected' : 'not detected'}`,
    `Project format: ${SOURCE_CONFIG.projectFormat}`,
  ].join('\n');
}

/** Keep the text stable through preview and copy, even if runtime state changes while open. */
export function SupportSummary() {
  const [summary] = useState(supportSummary);
  const [result, setResult] = useState<'idle' | 'copying' | 'copied' | 'manual'>('idle');
  const preview = useRef<globalThis.HTMLTextAreaElement>(null);

  /** A packaged webview can deny clipboard access. Preserve a selectable local alternative. */
  async function copy() {
    setResult('copying');
    try {
      await window.navigator.clipboard.writeText(summary);
      setResult('copied');
    } catch {
      preview.current?.focus();
      preview.current?.select();
      setResult('manual');
    }
  }

  return (
    <>
      <p>
        Save your work first. Try to reproduce the issue in a new project with invented text.
        Describe the steps, what you expected and what happened.
      </p>
      <label>
        Support summary
        <textarea
          ref={preview}
          readOnly
          rows={4}
          value={summary}
          style={{
            display: 'block',
            boxSizing: 'border-box',
            width: '100%',
            marginTop: 6,
            padding: 9,
            fontFamily: 'var(--mono-font)',
            color: 'var(--text-hi)',
            background: 'var(--chrome-1)',
            border: '1px solid var(--border)',
            borderRadius: 4,
            resize: 'vertical',
            userSelect: 'text',
          }}
        />
      </label>
      <div>
        <button type="button" className="btn-action" disabled={result === 'copying'} onClick={copy}>
          Copy support summary
        </button>
        <p role="status">
          {result === 'copied' && 'Support summary copied.'}
          {result === 'manual' && 'Clipboard unavailable. Copy the selected text manually.'}
        </p>
      </div>
      <p>
        Only the text shown above is copied. StoryWriter sends nothing. If you choose to post a
        public report, visit{' '}
        <strong style={{ overflowWrap: 'anywhere', userSelect: 'text' }}>
          github.com/Terra854/StoryWriter/issues
        </strong>{' '}
        in your browser. Leave out manuscript text, screenshots with personal details, file paths,
        model addresses, logs and API keys.
      </p>
    </>
  );
}
