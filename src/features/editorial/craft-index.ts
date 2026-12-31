/** Bounded, local manuscript observations. Executed in a worker so prose analysis never blocks typing. */
import { sceneRanges } from '../editor/scene-boundaries';
import type { EvidenceAnchor } from '../search/story-memory.types';

/** A single immutable chapter, with the native evidence digest of its unmodified body. */
export interface ChapterText {
  projectId: string;
  storyId: string;
  storyName: string;
  documentId: string;
  title: string;
  text: string;
  version: string;
}

/** The displayed excerpt is the same quote used for verified navigation and optional advice. */
export interface Passage {
  scene: number;
  anchor: EvidenceAnchor;
}

/** Only actionable observations retain examples. Interpretations are prompts for the author. */
export interface Finding {
  kind: 'scene' | 'repeat' | 'density' | 'thread' | 'topic';
  title: string;
  detail: string;
  passages: Passage[];
}

/** Findings and visible limits from completed chapters, including a paused review. */
export interface CraftReport {
  findings: Finding[];
  limits: string[];
}

/** Partial coverage of a chapter is never presented as a complete result. */
export interface ChapterResult {
  scenes: number;
  words: number;
  omission?: string;
}

type Hit = { book: ChapterText; scene: number; start: number; end: number };
type Thread = { key: string; first: Hit; last?: Hit };
type Repeat = { first: Hit; last: Hit; count: number };
type Scene = { opening: Hit; dialogue?: Hit; words: number; spoken: number };

const words = /[\p{L}\p{N}][\p{L}\p{M}\p{N}]*(?:['’][\p{L}\p{M}\p{N}]+)*/gu;
const cues =
  /\b(?:promis(?:e|ed|es)|sw(?:ear|ore)|vow(?:ed|s)?|one day|foreshadow(?:ed|s)?|owed|must find|will return)\b[^.!?\r\n]{1,160}/giu;
const filler = new Set(
  'this that they them their with when will would must from about only never have should your what into some back bring return before'.split(
    ' ',
  ),
);

/** Keep a clipped quote selectable and attachable in the editor, including around CRLF. */
function hit(book: ChapterText, scene: number, start: number, end: number): Hit {
  end = Math.min(end, start + 180);
  if (/[\uD800-\uDBFF]/.test(book.text[end - 1])) end--;
  if (book.text[end - 1] === '\r' && book.text[end] === '\n') end--;
  return { book, scene, start, end };
}

/** Match the 24-scalar context in native make_anchor, preserving raw UTF-16 coordinates. */
function passage({ book, scene, start, end }: Hit): Passage {
  const { text } = book;
  return {
    scene,
    anchor: {
      source: {
        project_id: book.projectId,
        story_id: book.storyId,
        document_id: book.documentId,
        kind: 'manuscript',
      },
      title: book.title,
      story_name: book.storyName,
      field: 'body',
      version: book.version,
      start,
      end,
      quote: text.slice(start, end),
      before: Array.from(text.slice(Math.max(0, start - 48), start))
        .slice(-24)
        .join(''),
      after: Array.from(text.slice(end, end + 48))
        .slice(0, 24)
        .join(''),
    },
  };
}

/** A literal author topic may include punctuation. It is never interpreted as a pattern. */
function literal(value: string) {
  return value ? new RegExp(value.replace(/[.*+?^$()|[\]\\]/g, '\\$&'), 'giu') : null;
}

/** One worker owns one index. Caps keep phrase memory and report size independent of novel length. */
export class CraftIndex {
  private readonly phrases = new Map<string, Repeat>();
  private readonly threads: Thread[] = [];
  private readonly pending = new Map<string, Thread[]>();
  private readonly dense: Finding[] = [];
  private readonly scenes: Scene[] = [];
  private readonly limits = new Set<string>();
  private readonly topic: RegExp | null;
  private mentions?: Repeat;
  private units = 0;

  /** Store the optional author-selected topic independently of the English setup heuristic. */
  constructor(private readonly subject: string) {
    this.topic = literal(subject.trim().slice(0, 80));
  }

  /** Nothing from a skipped chapter can leak into the index or a later source quote. */
  add(book: ChapterText): ChapterResult {
    const omit = (omission: string) => ({ scenes: 0, words: 0, omission });
    if (book.text.length > 8 * 1024 * 1024) return omit('Chapter text exceeds the review limit.');
    if (this.units + book.text.length > 16 * 1024 * 1024)
      return omit('This review reached its text limit. Review this chapter separately.');
    // A separator on every other line could otherwise allocate millions of scene ranges.
    let lines = 1;
    const newline = /\r\n?|\n/g;
    while (newline.test(book.text))
      if (++lines > 100000) return omit('Over 100,000 lines in one chapter.');
    const spans = sceneRanges(book.text);
    if (!spans.length) return omit('No prose scenes found.');
    if (this.scenes.length + spans.length > 4000)
      return omit('Over 4,000 scenes in this review. Try a smaller scope.');
    this.units += book.text.length;
    let total = 0;
    spans.forEach(({ start, end }, index) => {
      const scene = index + 1;
      const opening = hit(book, scene, start, end);
      let dialogue: Hit | undefined;
      const text = book.text.slice(start, end);
      let count = 0,
        spoken = 0;
      for (const quote of text.matchAll(/“[^“”\r\n]*”|"[^"\r\n]*"|«[^«»\r\n]*»/gu)) {
        const prior = spoken;
        for (const token of quote[0].matchAll(words)) if (token[0]) spoken++;
        if (!dialogue && spoken > prior) {
          const at = start + quote.index!;
          dialogue = hit(book, scene, at, at + quote[0].length);
        }
      }
      if (this.topic)
        for (const match of text.matchAll(this.topic)) {
          const location = hit(
            book,
            scene,
            start + match.index!,
            start + match.index! + match[0].length,
          );
          if (!this.mentions) this.mentions = { first: location, last: location, count: 1 };
          else {
            this.mentions.count++;
            this.mentions.last = location;
          }
        }
      // Add new promises after looking up previous ones. A cue cannot satisfy itself.
      let paragraph = 0,
        begin = 0,
        previous = 0;
      const window: { word: string; position: number }[] = [];
      const finish = (to: number) => {
        if (paragraph < 120) return;
        if (this.dense.length >= 60) {
          this.limits.add('Only the first 60 dense paragraphs are shown.');
          return;
        }
        this.dense.push({
          kind: 'density',
          title: 'Long paragraph',
          detail: paragraph + ' words between blank lines. Would a break shift the emphasis?',
          passages: [passage(hit(book, scene, start + begin, start + to))],
        });
      };
      for (const match of text.matchAll(words)) {
        const position = match.index!,
          endWord = position + match[0].length;
        if (/[\r\n][ \t]*[\r\n]/.test(text.slice(previous, position).replace(/\r\n/g, '\n'))) {
          finish(previous);
          paragraph = 0;
          window.length = 0;
        }
        if (!paragraph) begin = position;
        count++;
        paragraph++;
        previous = endWord;
        if (match[0].length > 48) {
          window.length = 0;
          continue;
        }
        const word = match[0].toLowerCase();
        const waiting = this.pending.get(word);
        if (waiting) {
          const echo = hit(book, scene, start + position, end);
          for (const item of waiting) item.last = echo;
          this.pending.delete(word);
        }
        window.push({ word, position });
        if (window.length > 4) window.shift();
        if (window.length === 4 && endWord - window[0].position <= 160) {
          const phrase = window.map((t) => t.word).join(' ');
          const prior = this.phrases.get(phrase);
          const from = start + window[0].position;
          if (prior) {
            if (prior.last.book === book && prior.last.end > from) continue;
            prior.last = hit(book, scene, from, start + endWord);
            prior.count++;
          } else if (this.phrases.size < 80000) {
            const first = hit(book, scene, from, start + endWord);
            this.phrases.set(phrase, { first, last: first, count: 1 });
          } else
            this.limits.add(
              'Tracked the first 80,000 distinct four-word phrases. Other signals still cover the reviewed scenes.',
            );
        }
      }
      finish(previous);
      for (const cue of text.matchAll(cues)) {
        if (this.threads.length >= 80) {
          this.limits.add('Only the first 80 potential setups are tracked.');
          break;
        }
        const key = Array.from(cue[0].matchAll(words), (m) => m[0].toLowerCase())
          .slice(1)
          .reverse()
          .find((k) => k.length >= 4 && k.length <= 48 && !filler.has(k));
        if (!key) continue;
        const item = {
          key,
          first: hit(book, scene, start + cue.index!, start + cue.index! + cue[0].length),
        };
        this.threads.push(item);
        this.pending.set(key, [...(this.pending.get(key) ?? []), item]);
      }
      this.scenes.push({ opening, dialogue, words: count, spoken });
      total += count;
    });
    return { scenes: spans.length, words: total };
  }

  /** Recalculate comparisons on pause or finish. A partial result cannot predict unscanned text. */
  report(): CraftReport {
    const findings: Finding[] = [];
    const limits = [...this.limits];
    const lengths = this.scenes.map((s) => s.words).sort((a, b) => a - b);
    const half = Math.floor(lengths.length / 2);
    const median = lengths.length % 2 ? lengths[half] : (lengths[half - 1] + lengths[half]) / 2;
    if (this.mentions) {
      const { first, last, count } = this.mentions;
      findings.push({
        kind: 'topic',
        title: 'Topic · ' + this.subject,
        detail:
          count +
          ' literal ' +
          (count === 1
            ? 'mention. No later mention found.'
            : 'mentions. Compare the first and last.'),
        passages: first === last ? [passage(first)] : [passage(first), passage(last)],
      });
    } else if (this.topic) limits.push('No literal match for the chosen topic in reviewed scenes.');
    const repeats = [...this.phrases.values()]
      .filter((p) => p.count >= 2)
      .sort((a, b) => b.count - a.count);
    if (repeats.length > 60) limits.push('Showing the 60 most frequent repeated phrases.');
    for (const { first, last, count } of repeats.slice(0, 60)) {
      findings.push({
        kind: 'repeat',
        title: 'Repeated phrase',
        detail: count + ' non-overlapping uses. Compare the first and last.',
        passages: [passage(first), passage(last)],
      });
    }
    for (const { first, last, key } of this.threads) {
      findings.push({
        kind: 'thread',
        title: last ? 'Possible payoff' : 'Unresolved thread?',
        detail: last
          ? '“' + key + '” returns in a later scene. Is the setup paid off?'
          : 'No later reviewed scene repeats “' + key + '”. Is the thread still open?',
        passages: last ? [passage(first), passage(last)] : [passage(first)],
      });
    }
    findings.push(...this.dense);
    for (const { opening, dialogue, words, spoken } of this.scenes) {
      const share = words ? Math.round((spoken / words) * 100) : 0;
      findings.push({
        kind: 'scene',
        title: 'Scene length and dialogue',
        detail:
          words +
          ' words · ' +
          share +
          '% in quotes (' +
          spoken +
          ' words). Median scene length so far is ' +
          median +
          ' words.',
        passages:
          dialogue && dialogue.end > opening.end
            ? [passage(opening), passage(dialogue)]
            : [passage(opening)],
      });
    }
    return { findings, limits };
  }
}
