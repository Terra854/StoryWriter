/** Session-only review identity and current decisions, independent of model-supplied IDs. */
import type { InlineSuggestionReviewSuggestion as Proposal } from './inline-suggestion-review.types';

// Symbols survive the local copies made when adjusting hunks. Neither provider JSON nor
// reopened project files can supply an origin, a completed decision or a placement proof.
const origin = Symbol('local review origin');
const occurrence = Symbol('repeated source placement');
// React keys only. The origin object's identity, never this number, binds a decision.
let nextReview = 0;
interface ReviewOrigin {
  serial: number;
  corrections: Map<string, { base: string; text: string }>;
}
/** Render a terminal message without offering a second opportunity to apply its old text. */
export const reviewOutcome = Symbol('review outcome');
type Outcome = 'accepted' | 'rejected';
type Tracked = Proposal & {
  [origin]?: ReviewOrigin;
  [reviewOutcome]?: Outcome | 'unavailable';
};
type Hunk = Proposal['hunks'][number] & {
  [occurrence]?: { start: number; precedingCopy: boolean; before: string; after: string };
};

/** A formerly repeated passage can become unique because the intended occurrence was
 * deleted. Pin its original neighborhood so the surviving copy never inherits the edit. */
function pin(content: string, hunk: Hunk): Hunk {
  const { originalText, rangeStart, rangeEnd } = hunk;
  if (!originalText) return hunk;
  const first = content.indexOf(originalText);
  if (first < 0 || content.indexOf(originalText, first + 1) < 0) return hunk;
  return {
    ...hunk,
    [occurrence]: {
      start: rangeStart,
      precedingCopy: first < rangeStart,
      before: content.slice(Math.max(0, rangeStart - 48), rangeStart),
      after: content.slice(rangeEnd, rangeEnd + 48),
    },
  };
}

/** Check the exact range as well as neighboring raw UTF-16 text, including line separators. */
export function matchesOccurrence(content: string, hunk: Hunk) {
  const proof = hunk[occurrence];
  if (!proof) return true;
  return (
    hunk.rangeStart === proof.start &&
    content.slice(hunk.rangeStart, hunk.rangeEnd) === hunk.originalText &&
    // Two identical paragraphs can also share their visible neighborhood. Fail
    // closed when the second occurrence that established ambiguity disappears.
    (proof.precedingCopy
      ? content.indexOf(hunk.originalText) < proof.start
      : content.indexOf(hunk.originalText, proof.start + 1) >= 0) &&
    content.slice(Math.max(0, hunk.rangeStart - 48), hunk.rangeStart) === proof.before &&
    content.slice(hunk.rangeEnd, hunk.rangeEnd + 48) === proof.after
  );
}

/** Bind responses to the draft originally sent, before even the first interactive preview.
 * The same local token follows partial decisions and author corrections. */
export function bindReviewOrigin<T extends Tracked>(proposal: T, content: string): T {
  if (proposal[origin]) return proposal;
  return {
    ...proposal,
    [origin]: { serial: ++nextReview, corrections: new Map() },
    hunks: proposal.hunks.map((h) => pin(content, h)),
  };
}

/** Keep a local correction only on its own reply, hunk and original replacement. The
 * returned key also forces a remount when the provider reuses the same hunk ID. */
export function correctionDraft(proposal: Tracked, id: string, base: string) {
  const owner = proposal[origin];
  const saved = owner?.corrections.get(id);
  return {
    key: owner?.serial,
    text: saved?.base === base ? saved.text : null,
    update(text: string | null) {
      if (text === null || text === base) owner?.corrections.delete(id);
      else owner?.corrections.set(id, { base, text });
    },
  };
}

/** Rebase the retained placements only on text produced by the author's exact acceptance.
 * Ordinary manuscript edits and reopening a message never take this path. */
export function rebaseOccurrences(proposal: Proposal, content: string): Proposal {
  return {
    ...proposal,
    hunks: proposal.hunks.map((h: Hunk) => {
      const next = { ...h };
      delete next[occurrence];
      return pin(content, next);
    }),
  };
}

/** One active diff per open tab. Inactive message history can reopen only its own latest
 * remainder, never the original response. Dropping the last message releases its weak key. */
export class ReviewProgress {
  private visible = new Map<string, Tracked>();
  private progress = new WeakMap<object, Tracked | Outcome>();

  /** Keep a new or manually revised preview before its animation frame is scheduled. */
  remember(proposal: Tracked) {
    if (!proposal.targetId) return;
    this.visible.set(proposal.targetId, proposal);
    if (proposal[origin]) this.progress.set(proposal[origin], proposal);
  }

  /** Complete the review even if a stale copy of its chat message arrives later. */
  finish(proposal: Tracked, outcome: Outcome) {
    if (proposal[origin]) {
      proposal[origin].corrections.clear();
      this.progress.set(proposal[origin], outcome);
    }
    if (proposal.targetId && this.active(proposal.targetId) === proposal)
      this.hide(proposal.targetId);
  }

  /** Hiding an invalid preview does not constitute an author decision. */
  hide(target: string) {
    this.visible.delete(target);
  }

  /** A live tab can return to its exact pending preview, including its previous join checks. */
  active(target: string | null) {
    return target ? (this.visible.get(target) ?? null) : null;
  }

  /** Tab closure or a reload retires the previous lifetime even if filenames stay the same. */
  retain(live: ReadonlySet<string>) {
    for (const owner of this.visible.keys()) if (!live.has(owner)) this.visible.delete(owner);
  }

  /** Resolve an old chat button against current progress and the destination tab lifetime. */
  reopen(proposal: Tracked, target: string | null) {
    if (!target || proposal.targetId !== target || proposal[reviewOutcome]) return null;
    const latest = proposal[origin] && this.progress.get(proposal[origin]);
    return typeof latest === 'string' ? null : (latest ?? proposal);
  }

  /** Present corrected counts and terminal states without mutating conversation history. */
  messages(messages: Record<string, Tracked>, target: string | null): Record<string, Tracked> {
    return Object.fromEntries(
      Object.entries(messages).map(([key, proposal]) => {
        const current = this.reopen(proposal, target);
        if (current) return [key, current];
        const status = proposal[origin] && this.progress.get(proposal[origin]);
        const result =
          target === proposal.targetId && typeof status === 'string' ? status : 'unavailable';
        return [key, { ...proposal, [reviewOutcome]: result }];
      }),
    );
  }
}
