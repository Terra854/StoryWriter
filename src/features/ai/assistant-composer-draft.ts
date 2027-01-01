/** Keep authored questions in the open project only. Attachments, suggested prompts and
 * decisions about what may be sent belong to the mounted composer, never the draft store. */
import { useCallback, useState, useSyncExternalStore } from 'react';

import { type DraftSession, useDraftSession } from '../workspace/private-drafts';

/** New object identity distinguishes even a retyped question with identical content. */
type Question = { text: string };

/** Unedited suggestions may refer to a particular selection. Never park them on a tab. */
type Suggestion = Question & { session: DraftSession; key: string; attachment: number | null };

const label = 'Unsent Assistant question';

// A request may outlive its panel. A fresh edit (including typing and then deleting)
// revokes its right to restore the old question. These tokens hold no manuscript text.
const pending = new WeakMap<DraftSession, Map<string, symbol>>();

/** Route all writes, including delayed review cancellation, to their initiating owner. */
export function useAssistantComposerDraft(
  owner: DraftSession | undefined,
  conversationKey: string | null,
  document: { story_id: string; document_id: string } | null,
  attachment: number | null,
) {
  const inherited = useDraftSession();
  const session = owner ?? inherited;
  const key = JSON.stringify([
    'assistant-question',
    conversationKey,
    document?.story_id,
    document?.document_id,
  ]);
  const draft = useSyncExternalStore(session.subscribe, () => session.read<Question>(key));
  const [suggested, setSuggested] = useState<Suggestion | null>(null);
  const [reviewed, setReviewed] = useState<{ draft: Question; attachment: number | null } | null>(
    null,
  );
  const suggestion =
    suggested?.session === session && suggested.key === key && suggested.attachment === attachment
      ? suggested
      : null;

  // Keep the author's draft visible on a collision. Explicitly resolving the conflict
  // prevents a previous private question from acquiring a new passage by default.
  const needsReview =
    !!draft &&
    (!!suggestion ||
      (attachment !== null && (reviewed?.draft !== draft || reviewed.attachment !== attachment)));

  const suggest = useCallback(
    (text: string) => {
      // An external suggestion is not an author edit. If review is cancelled in the
      // meantime, restore the question and let the author decide which to use.
      setSuggested({ key, session, attachment, text });
    },
    [session, key, attachment],
  );

  const edit = (text: string) => {
    pending.get(session)?.delete(key);
    const next = text ? { text } : null;
    session.update(key, label, next);
    setSuggested(null);
    setReviewed(next && attachment !== null ? { draft: next, attachment } : null);
  };

  /** Leave the submitted field empty for the next question while review is pending. */
  const take = () => {
    if (needsReview || session.read(key) !== draft || (!draft && !suggestion)) return null;
    const tokens = pending.get(session) ?? new Map<string, symbol>();
    pending.set(session, tokens);
    const token = Symbol();
    tokens.set(key, token);
    session.update(key, label, null);
    setSuggested(null);
    return {
      restore() {
        if (tokens.get(key) !== token || session.read(key)) return false;
        tokens.delete(key);
        if (draft) session.update(key, label, draft);
        else setSuggested((current) => current ?? suggestion);
        return true;
      },
      finish() {
        if (tokens.get(key) === token) tokens.delete(key);
      },
    };
  };

  return {
    question: draft?.text ?? suggestion?.text ?? '',
    needsReview,
    suggestion: suggestion?.text,
    suggest,
    edit,
    take,
    confirmDraft() {
      setSuggested(null);
      if (draft) setReviewed({ draft, attachment });
    },
    replaceWithSuggestion() {
      if (suggestion && session.read(key) === draft) session.update(key, label, null);
    },
  };
}
