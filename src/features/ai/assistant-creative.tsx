/** Creative controls are local to a single chat. No option is written to project memory. */
import type { AssistantChatMessage, AssistantCreativeRequest } from './assistant-chat.types';
import './assistant-creative.css';

/** Legacy general chat keeps its original heuristic routing when no action is selected. */
export type ComposerAction = 'general' | AssistantCreativeRequest['action'];

/** Keep the source object for identity checks. Never resolve a stale option by its title. */
export interface ReuseSource {
  message: AssistantChatMessage;
  ordinal?: number;
  excerpt: NonNullable<AssistantCreativeRequest['reuse']>;
}

/** Render the actual excerpt before it can become part of a newly approved request. */
export function CreativeControls({
  action,
  focus,
  disabled,
  selectionAttached,
  reuse,
  onAction,
  onFocus,
  onRemove,
}: {
  action: ComposerAction;
  focus: AssistantCreativeRequest['focus'];
  disabled: boolean;
  selectionAttached: boolean;
  reuse?: ReuseSource;
  onAction: (action: ComposerAction) => void;
  onFocus: (focus: AssistantCreativeRequest['focus']) => void;
  onRemove: () => void;
}) {
  if (selectionAttached) {
    return (
      <small className="creative-note">
        Ask about selection · Advice only. Earlier turns are excluded.
      </small>
    );
  }
  return (
    <div className="creative-controls">
      <div className="creative-choices">
        <select
          aria-label="Assistant action"
          value={action}
          disabled={disabled}
          onChange={(event) => onAction(event.target.value as ComposerAction)}
        >
          <option value="general">General chat · Can propose edits</option>
          <option value="ask">Ask for advice</option>
          <option value="explore">Explore alternatives</option>
          <option value="revise">Revise</option>
        </select>
        {action !== 'general' && (
          <select
            aria-label="Creative focus"
            value={focus}
            disabled={disabled}
            onChange={(event) => onFocus(event.target.value as AssistantCreativeRequest['focus'])}
          >
            <option value="general">Any focus</option>
            <option value="plot">Plot</option>
            <option value="scene">Scene development</option>
            <option value="motivation">Character motivation</option>
          </select>
        )}
      </div>
      {action !== 'general' && (
        <small className="creative-note">
          {action === 'revise' ? 'Changes require review.' : 'Ideas only. No edits.'} Describe any
          limits on characters or events.
        </small>
      )}
      {reuse ? (
        <section aria-label="Included prior text" className="creative-excerpt">
          <strong>{reuse.excerpt.label}</strong>
          <pre>{reuse.excerpt.text}</pre>
          <small className="creative-note">All other earlier turns are excluded.</small>
          <button className="btn-ghost" type="button" disabled={disabled} onClick={onRemove}>
            Remove prior text
          </button>
        </section>
      ) : (
        <small className="creative-note">
          History stays out by default. Only unrestricted project research can include up to 12
          recent turns.
        </small>
      )}
    </div>
  );
}

/** A choice carries its own consequences. Reusing one never includes its siblings. */
export function CreativeAnswer({
  message,
  disabled,
  onReuse,
  onDismiss,
}: {
  message: AssistantChatMessage;
  disabled: boolean;
  onReuse: (source: ReuseSource) => void;
  onDismiss: (ordinal: number) => void;
}) {
  if (message.kind === 'error' || message.incomplete || !message.text.trim()) return null;
  if (message.alternatives?.length) {
    return (
      <section aria-label="Compare provisional alternatives" className="creative-options">
        <small className="creative-note">
          Provisional ideas · No changes to the draft or canon
        </small>
        {message.alternatives.map(({ ordinal, title, idea, tradeoff }) => (
          <div className="creative-option" key={ordinal}>
            <strong>
              {ordinal}. {title}
            </strong>
            <p>{idea}</p>
            <p>
              <b>Trade-off</b> {tradeoff}
            </p>
            <button
              className="btn-ghost"
              type="button"
              disabled={disabled}
              onClick={() =>
                onReuse({
                  message,
                  ordinal,
                  excerpt: {
                    label: 'Option ' + ordinal,
                    text: [title, idea, 'Trade-off: ' + tradeoff].join('\n'),
                  },
                })
              }
            >
              Use option {ordinal}
            </button>
            <button
              className="btn-ghost"
              type="button"
              disabled={disabled}
              onClick={() => onDismiss(ordinal)}
            >
              Dismiss option {ordinal}
            </button>
          </div>
        ))}
      </section>
    );
  }
  const tooLong = new globalThis.TextEncoder().encode(message.text).length > 12_000;
  return (
    <>
      {message.intent?.action === 'explore' && (
        <small className="creative-note">
          Provisional overview. No separate options available.
        </small>
      )}
      {tooLong ? (
        <small className="creative-note">
          This answer is too long to attach. Copy a shorter passage into your question.
        </small>
      ) : (
        <button
          type="button"
          className="btn-ghost"
          disabled={disabled}
          onClick={() =>
            onReuse({ message, excerpt: { label: 'Earlier answer', text: message.text } })
          }
        >
          Use answer in follow-up
        </button>
      )}
    </>
  );
}
