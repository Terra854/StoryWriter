/** Keyboard and pointer alternatives for precise, previewed structural operations. */
import { type ComponentRef, useRef, useState } from 'react';
import { sourceOffset, type SceneRange } from './scene-boundaries';

/** A read-only chapter snapshot is sufficient to describe the resulting placement. */
interface Destination {
  id: string;
  title: string;
  body: string;
  ranges: SceneRange[];
  error?: string;
  warning?: string;
}

/** A negative index creates a new scene at the end of the selected chapter. */
export function SceneOrganizer({
  chapter,
  index,
  chapters,
  busy,
  preview,
  cancel,
}: {
  chapter: Destination;
  index: number;
  chapters: Destination[];
  busy: boolean;
  preview: (ids: string[], action: Record<string, unknown>) => void;
  cancel: () => void;
}) {
  const [dest, setDest] = useState(chapter.id);
  const [position, setPosition] = useState(index === 0 ? 1 : 0);
  const [title, setTitle] = useState('');
  const [text, setText] = useState('');
  const editor = useRef<ComponentRef<'textarea'>>(null);
  const span = chapter.ranges[index];
  const source = span ? chapter.body.slice(span.start, span.end) : '';
  const target = chapters.find((c) => c.id === dest)!;
  const slots = target.ranges.filter((_, i) => dest !== chapter.id || i !== index);
  return (
    <div className="scene-form">
      <h3>
        {chapter.title} · {index < 0 ? 'New scene' : 'Scene ' + (index + 1)}
      </h3>
      {index < 0 ? (
        <>
          <label className="scene-wide">
            Opening prose
            <textarea rows={6} value={text} onChange={(e) => setText(e.target.value)} />
          </label>
          <button
            className="btn-primary scene-wide"
            disabled={busy || !text.trim()}
            onClick={() => preview([chapter.id], { kind: 'create', text })}
          >
            Review new scene
          </button>
          <label className="scene-wide">
            Or plan without prose
            <input
              value={title}
              placeholder="Working title"
              onChange={(e) => setTitle(e.target.value)}
            />
          </label>
          <button
            className="btn-ghost scene-wide"
            disabled={busy || !title.trim() || !!text.trim()}
            onClick={() => preview([chapter.id], { kind: 'plan', unwritten: true, title })}
          >
            Review planned scene
          </button>
        </>
      ) : (
        <>
          <label>
            Destination chapter
            <select
              value={dest}
              onChange={(e) => {
                setDest(e.target.value);
                setPosition(0);
              }}
            >
              {chapters.map((c) => (
                <option key={c.id} disabled={!!c.error || !!c.warning} value={c.id}>
                  {c.title} · {c.id}
                </option>
              ))}
            </select>
          </label>
          <label>
            Placement
            <select value={position} onChange={(e) => setPosition(Number(e.target.value))}>
              {slots.map((s, i) => (
                <option key={s.start} value={i}>
                  Before {target.body.slice(s.start, Math.min(s.end, s.start + 45))}
                </option>
              ))}
              <option value={slots.length}>
                {slots.length ? 'End of chapter' : 'Start of empty chapter'}
              </option>
            </select>
          </label>
          <button
            className="btn-primary scene-wide"
            disabled={
              busy || (dest === chapter.id && (position === index || position > slots.length))
            }
            onClick={() =>
              preview(dest === chapter.id ? [dest] : [chapter.id, dest], {
                kind: 'move',
                index,
                to: position,
              })
            }
          >
            Review move
          </button>
          <label className="scene-wide">
            Place the cursor where this scene should split
            <textarea readOnly ref={editor} rows={6} value={source} />
          </label>
          <button
            className="btn-ghost"
            disabled={busy}
            onClick={() =>
              preview([chapter.id], {
                kind: 'split',
                index,
                at: span.start + sourceOffset(source, editor.current?.selectionStart ?? 0),
              })
            }
          >
            Review split
          </button>
          <button
            className="btn-ghost"
            disabled={busy || index === chapter.ranges.length - 1}
            onClick={() => preview([chapter.id], { kind: 'merge', index })}
          >
            Merge with next…
          </button>
          <p className="scene-wide">
            A split keeps the original plan on the first passage. A merge keeps the first plan and
            preserves the second in scene history.
          </p>
        </>
      )}
      <div className="scene-wide scene-actions">
        <button className="btn-ghost" disabled={busy} onClick={cancel}>
          Cancel
        </button>
      </div>
    </div>
  );
}
