/** Paint only verified notebook annotations. Provisional offsets are never moved across edits. */
import { useEffect, useState } from 'react';
import { Decoration, EditorView } from '@codemirror/view';
import type { Extension } from '@codemirror/state';
import { editorOffset } from '../editor/scene-boundaries';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import { isReviewClosed, type ReviewData } from './library';

const empty: Extension[] = [];
/** Map raw UTF-16 ranges to the LF-normalized display only for the reviewed version. */
export function annotationMarks(
  data: ReviewData,
  story: string,
  chapter: string,
  source: string,
  version: string,
) {
  const marks = data.items.flatMap((item) => {
    const a = item.anchor;
    if (
      item.kind !== 'annotation' ||
      isReviewClosed(item) ||
      item.story_id !== story ||
      item.document_id !== chapter ||
      !a ||
      a.field !== 'body' ||
      a.version !== version ||
      a.source.story_id !== story ||
      a.source.document_id !== chapter ||
      a.start < 0 ||
      a.end <= a.start ||
      a.end > source.length ||
      source.slice(a.start, a.end) !== a.quote
    )
      return [];
    const style =
      item.annotation_type === 'highlight'
        ? 'highlight'
        : item.annotation_type === 'bookmark'
          ? 'bookmark'
          : 'note';
    return [
      Decoration.mark({
        class: 'cm-editorial-' + style,
        attributes: { title: 'Editorial ' + (item.annotation_type || 'note') },
      }).range(editorOffset(source, a.start), editorOffset(source, a.end)),
    ];
  });
  return Decoration.set(marks, true);
}

/** Compute a single chapter digest after typing pauses, only while the notebook is visible.
 * A changed draft stops displaying marks immediately, even when an older hash is still pending. */
export function useAnnotationMarks(data: ReviewData | null, tab: OpenDocumentTab | null) {
  const story = tab?.storyId,
    chapter = tab?.documentId,
    source = tab?.content;
  const [proof, setProof] = useState<{
    data: ReviewData;
    story: string;
    chapter: string;
    source: string;
    extensions: Extension[];
  } | null>(null);
  useEffect(() => {
    if (
      !data ||
      !story ||
      !chapter ||
      !source ||
      !data.items.some(
        (i) => i.kind === 'annotation' && i.document_id === chapter && i.story_id === story,
      )
    ) {
      // Release references to the previous project after the panel unmounts.
      const clear = window.setTimeout(() => setProof(null), 0);
      return () => window.clearTimeout(clear);
    }
    let current = true;
    const timer = window.setTimeout(async () => {
      try {
        const hash = await globalThis.crypto.subtle.digest(
          'SHA-256',
          new globalThis.TextEncoder().encode(source),
        );
        if (!current) return;
        const version = Array.from(new Uint8Array(hash), (b) =>
          b.toString(16).padStart(2, '0'),
        ).join('');
        const marks = annotationMarks(data, story, chapter, source, version);
        // CodeMirror can receive a text change before React reconfigures the plugin.
        // Hide versioned decorations whenever the editor and the source no longer agree.
        const doc = source.replace(/\r\n?/g, '\n');
        const extensions = marks.size
          ? [
              EditorView.decorations.compute(['doc'], (state) =>
                state.doc.toString() === doc ? marks : Decoration.none,
              ),
            ]
          : empty;
        setProof({ data, story, chapter, source, extensions });
      } catch {
        if (current) setProof(null);
      }
    }, 300);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
  }, [data, story, chapter, source]);
  return proof &&
    proof.data === data &&
    proof.story === story &&
    proof.chapter === chapter &&
    proof.source === source
    ? proof.extensions
    : empty;
}
