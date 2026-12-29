/** Build a conservative three-way preview without writing a file or normalizing manuscript text. */
import type { EditorDraft } from './edit-manuscript-text.api';
import type { OpenDocumentTab } from './multiple-document-tabs.types';

/** A recovered body can use the current tab's ancestor only when the disk versions match.
 * Keep an explicit null across checkpoints so legacy records cannot acquire a made-up ancestor. */
export function recoveryAncestor(tab: OpenDocumentTab, draft: EditorDraft, reviewed?: EditorDraft) {
  const source =
    reviewed ?? (draft.diskVersion && draft.diskVersion === tab.diskVersion ? tab : draft);
  const trusted =
    !!reviewed ||
    source === tab ||
    (!!draft.diskVersion &&
      draft.baselineVersion === draft.diskVersion &&
      typeof draft.savedContent === 'string' &&
      typeof draft.savedTitle === 'string');
  return {
    baselineVersion: trusted ? undefined : null,
    // Cleanliness is always measured against the latest disk snapshot. An older base
    // belongs only to the merge algorithm and the next private checkpoint.
    savedTitle: reviewed?.title ?? tab.savedTitle,
    savedContent: reviewed?.content ?? tab.savedContent,
    mergeAncestor:
      trusted && source === draft && !reviewed
        ? { title: draft.savedTitle!, content: draft.savedContent! }
        : undefined,
    recoveryDisk:
      !reviewed && draft.diskVersion !== tab.diskVersion
        ? {
            diskVersion: tab.diskVersion,
            metadataVersion: tab.metadataVersion,
            factsVersion: tab.factsVersion,
          }
        : undefined,
    metadataVersion: source.metadataVersion ?? undefined,
    factsVersion: source.factsVersion ?? undefined,
  };
}

/** Each unresolved region requires its own decision. An empty string is a deletion. */
export type MergeChoice = 'draft' | 'saved';
interface Region {
  draft: string;
  saved: string;
  index: number;
  line: number;
}

/** Literal parts include all independent edits. Regions retain exact source bytes. */
export interface MergePlan {
  title: string | Region;
  parts: (string | Region)[];
  regions: Region[];
}

/** A half-open range in base line numbers, with an exact replacement from one side. */
interface Edit {
  from: number;
  to: number;
  text: string;
  side: MergeChoice;
  ambiguous: boolean;
}

/** Index unique complete lines. A repeated match cannot anchor two distant edits safely. */
function positions(lines: string[]) {
  const index = new Map<string, number>();
  lines.forEach((line, n) => index.set(line, index.has(line) ? -1 : n));
  return index;
}

/** Use only unique matches that do not cross any other unique match. This bounds comparison
 * work even on repetitive drafts and turns uncertain alignments into explicit choices. */
function changes(
  base: string[],
  original: Map<string, number>,
  variant: string[],
  side: MergeChoice,
) {
  const updated = positions(variant);
  const pairs: { i: number; j: number; ordered: boolean }[] = [];
  let highest = -1;
  base.forEach((line, i) => {
    const j = updated.get(line) ?? -1;
    if (j < 0 || original.get(line) !== i) return;
    pairs.push({ i, j, ordered: j > highest });
    highest = Math.max(highest, j);
  });
  let lowest = variant.length;
  for (let n = pairs.length - 1; n >= 0; n--) {
    pairs[n].ordered &&= pairs[n].j < lowest;
    lowest = Math.min(lowest, pairs[n].j);
  }
  const edits: Edit[] = [];
  let start = 0;
  let other = 0;
  pairs.push({ i: base.length, j: variant.length, ordered: true });
  for (const { i, j, ordered } of pairs) {
    if (!ordered) continue;
    const limit = Math.min(i - start, j - other);
    let prefix = 0;
    while (prefix < limit && base[start + prefix] === variant[other + prefix]) prefix++;
    if (prefix !== i - start || prefix !== j - other) {
      let suffix = 0;
      while (suffix < limit && base[i - 1 - suffix] === variant[j - 1 - suffix]) suffix++;
      const ambiguous = prefix + suffix > limit;
      if (ambiguous) prefix = suffix = 0;
      edits.push({
        from: start + prefix,
        to: i - suffix,
        text: variant.slice(other + prefix, j - suffix).join(''),
        side,
        ambiguous,
      });
    }
    start = i + 1;
    other = j + 1;
  }
  return edits;
}

/** Keep each separator attached to its line, including mixed line endings and a final bare CR. */
function lines(text: string) {
  const result: string[] = [];
  for (const match of text.matchAll(/[^\r\n]*(?:\r\n|\r|\n)|[^\r\n]+$/g)) {
    if (result.length >= 50_000) return null;
    result.push(match[0]);
  }
  return result;
}

/** Merge only an identified, versioned pair. Linked offsets and chapter renames still
 * require separate review because a text choice cannot establish a new link position. */
export function buildMergePlan(tab: OpenDocumentTab, disk: EditorDraft): MergePlan | null {
  if (tab.mergeAncestor) {
    tab = { ...tab, savedContent: tab.mergeAncestor.content, savedTitle: tab.mergeAncestor.title };
  }
  const world = tab.kind === 'worldEntry';
  if (
    (world
      ? !tab.entryId ||
        !tab.metadataVersion ||
        !tab.factsVersion ||
        !disk.metadataVersion ||
        !disk.factsVersion
      : !tab.storyId || !tab.documentId) ||
    tab.id !== disk.id ||
    !tab.dirty ||
    tab.saving ||
    tab.pendingClose ||
    !tab.diskVersion ||
    !disk.diskVersion ||
    tab.diskVersion === disk.diskVersion ||
    (tab.baselineVersion !== undefined && tab.baselineVersion !== tab.diskVersion) ||
    tab.entityLinks?.length ||
    disk.entityLinks?.length ||
    (!world &&
      (tab.title !== tab.savedTitle ||
        disk.title !== tab.savedTitle ||
        tab.savedContent === tab.content ||
        tab.savedContent === disk.content)) ||
    Math.max(tab.savedContent.length, tab.content.length, disk.content.length) > 8_000_000
  )
    return null;
  const base = lines(tab.savedContent),
    local = lines(tab.content),
    external = lines(disk.content);
  if (!base || !local || !external) return null;
  const anchors = positions(base);
  const edits = [
    ...changes(base, anchors, local, 'draft'),
    ...changes(base, anchors, external, 'saved'),
  ].sort((a, b) => a.from - b.from || a.to - b.to);
  const regions: Region[] = [];
  function choice(draft: string, saved: string, line: number) {
    const region = { draft, saved, line, index: regions.length };
    regions.push(region);
    return region;
  }
  const title =
    tab.title === tab.savedTitle
      ? disk.title
      : disk.title === tab.savedTitle || tab.title === disk.title
        ? tab.title
        : choice(tab.title, disk.title, 0);
  const parts: MergePlan['parts'] = [];
  let cursor = 0;
  for (let n = 0; n < edits.length; ) {
    const from = edits[n].from;
    let to = edits[n].to;
    const group = [edits[n++]];
    // Adjacent replacements are independent. An insertion at either boundary is a tie.
    let insertionAtEnd = from === to;
    while (n < edits.length) {
      const next = edits[n];
      if (next.from > to || (next.from === to && next.from !== next.to && !insertionAtEnd)) break;
      group.push(next);
      n++;
      if (next.to >= to) {
        to = next.to;
        insertionAtEnd = next.from === next.to;
      }
    }
    parts.push(base.slice(cursor, from).join(''));
    cursor = to;
    if (group.length === 1 && !group[0].ambiguous) {
      parts.push(group[0].text);
      continue;
    }
    // Reconstruct each side across the entire overlap, including unchanged intervening lines.
    const render = (side: MergeChoice) => {
      const output: string[] = [];
      let at = from;
      for (const change of group) {
        if (change.side !== side) continue;
        output.push(base.slice(at, change.from).join(''), change.text);
        at = change.to;
      }
      return output.join('') + base.slice(at, to).join('');
    };
    const a = render('draft'),
      b = render('saved');
    parts.push(a === b ? a : choice(a, b, from + 1));
    if (regions.length > 64) return null;
  }
  parts.push(base.slice(cursor).join(''));
  return { title, parts, regions };
}

/** No preview becomes adoptable while any region still needs an author decision. */
export function resolveMerge(plan: MergePlan, choices: MergeChoice[]) {
  if (plan.regions.some((region) => !choices[region.index])) return null;
  const select = (part: string | Region) =>
    typeof part === 'string' ? part : part[choices[part.index]];
  return { title: select(plan.title), content: plan.parts.map(select).join('') };
}

/** Return the automatic preview only when no author choice is needed. */
export function previewConflictMerge(tab: OpenDocumentTab, disk: EditorDraft) {
  const plan = buildMergePlan(tab, disk);
  return plan ? (resolveMerge(plan, [])?.content ?? null) : null;
}
