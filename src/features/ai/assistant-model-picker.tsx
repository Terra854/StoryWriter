/** Keep model choice, test evidence and the Settings shortcut together at the composer. */
import { useEffect, useRef, useState } from 'react';
import type { ModelProfile } from './model-connection-profiles.types';
import { modelReadiness, type ModelReadiness } from './model-readiness';
import './assistant-model-picker.css';

/** The shell owns selection so switching models updates all approval paths together. */
interface AssistantModelPickerProps {
  profiles: readonly ModelProfile[];
  readiness: ModelReadiness;
  disabled: boolean;
  onSelect?: (id: string) => void;
  onOpenModelProfiles?: (id: string | null) => void;
}

/** Short labels fit the compact sidebar. The disclosure gives the reason and next step. */
const summaries = {
  passed: 'Passed · Chat and Continuity',
  warning: 'Warning · Chat and Continuity',
  untested: 'Untested · Chat only',
  failed: 'Failed · Test again',
  unavailable: 'API key unavailable',
  missing: 'Choose or add a profile',
} satisfies Record<ModelReadiness['status'], string>;

/** Show each candidate's own evidence, including profiles which currently cannot send. */
export function AssistantModelPicker({
  profiles,
  readiness,
  disabled,
  onSelect,
  onOpenModelProfiles,
}: AssistantModelPickerProps) {
  const root = useRef<HTMLDivElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const [expanded, setExpanded] = useState(false);
  const open = expanded && !disabled && profiles.length > 0;
  const { profile, label, status, chat, structured } = readiness;
  const settingsLabel = profile && status !== 'unavailable' ? 'Test in Settings' : 'Model settings';

  useEffect(() => {
    if (!open) return;
    const closeOutside = (event: globalThis.Event) => {
      if (!root.current?.contains(event.target as globalThis.Node)) setExpanded(false);
    };
    const selected = list.current?.querySelector<HTMLButtonElement>('[aria-selected="true"]');
    (selected ?? list.current?.querySelector('button'))?.focus();
    document.addEventListener('pointerdown', closeOutside);
    document.addEventListener('focusin', closeOutside);
    return () => {
      document.removeEventListener('pointerdown', closeOutside);
      document.removeEventListener('focusin', closeOutside);
    };
  }, [open]);

  return (
    <div className="assistant-model-choice">
      <div ref={root} className="assistant-chat-model-picker">
        <button
          ref={trigger}
          type="button"
          className="assistant-chat-model-button"
          aria-haspopup="listbox"
          aria-expanded={open}
          aria-label="Assistant model profile"
          title={label}
          disabled={disabled || !profiles.length}
          onClick={() => setExpanded(!open)}
        >
          <span>{label}</span>
          <i aria-hidden="true" />
        </button>
        {open && (
          <div
            ref={list}
            className="assistant-chat-model-menu"
            role="listbox"
            aria-label="Assistant model profiles"
            onKeyDown={(event) => {
              if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                setExpanded(false);
                trigger.current?.focus();
                return;
              }
              const options = Array.from(event.currentTarget.querySelectorAll('button'));
              const index = options.findIndex((option) => option === document.activeElement);
              const next = new Map([
                ['ArrowDown', index + 1],
                ['ArrowUp', index - 1],
                ['Home', 0],
                ['End', options.length - 1],
              ]).get(event.key);
              if (next === undefined) return;
              event.preventDefault();
              options[(next + options.length) % options.length]?.focus();
            }}
          >
            {profiles.map((candidate) => (
              <button
                key={candidate.id}
                type="button"
                role="option"
                aria-selected={profile?.id === candidate.id}
                className={profile?.id === candidate.id ? 'selected' : ''}
                onClick={() => {
                  onSelect?.(candidate.id);
                  setExpanded(false);
                  trigger.current?.focus();
                }}
              >
                <strong>{candidate.name}</strong>
                <span>
                  {candidate.model_name} · {modelReadiness([candidate], candidate.id).status}
                </span>
              </button>
            ))}
          </div>
        )}
      </div>
      <div className="assistant-model-evidence">
        <details>
          <summary>{summaries[status]}</summary>
          <p>{chat.reason}</p>
          {structured.reason !== chat.reason && <p>{structured.reason}</p>}
        </details>
        {onOpenModelProfiles && (
          <button
            type="button"
            disabled={disabled}
            onClick={() => onOpenModelProfiles(profile?.id ?? null)}
          >
            {settingsLabel}
          </button>
        )}
      </div>
    </div>
  );
}
