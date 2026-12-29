/** Order and scope a reading edition locally, without changing the project's chapter order. */
import { useEffect, useState } from 'react';
import { Icon } from '../../app/storywriter-ui/icons';
import { invokeCommand } from '../../shared/api/tauriClient';
import { sceneRanges } from '../editor/scene-boundaries';
import type { ChapterChoice } from './compile-types';

/** The shell always binds a set of chapter choices to one qualified story. */
interface Story {
  path: string;
  resolvedRoot?: string;
  project: string;
  story: string;
}

const pageSize = 30;

/** Keep navigation a bounded keyboard journey even for books with thousands of scenes. */
function Pages({
  page,
  count,
  move,
  unit,
}: {
  page: number;
  count: number;
  move: (page: number) => void;
  unit: string;
}) {
  if (count <= pageSize) return null;
  return (
    <div className="compile-inline compile-pages">
      <button type="button" className="btn-action" disabled={!page} onClick={() => move(page - 1)}>
        Previous {unit}
      </button>
      <span aria-live="polite">
        {page * pageSize + 1}–{Math.min(count, (page + 1) * pageSize)} of {count}
      </span>
      <button
        type="button"
        className="btn-action"
        disabled={(page + 1) * pageSize >= count}
        onClick={() => move(page + 1)}
      >
        Next {unit}
      </button>
    </div>
  );
}

/** Read only the expanded chapter. Never map saved scene offsets onto an unsaved editor buffer. */
function ChooseScenes({
  owner,
  item,
  change,
}: {
  owner: Story;
  item: ChapterChoice;
  change: (subset: ChapterChoice['subset']) => void;
}) {
  const [source, setSource] = useState<{ version: string; labels: string[] } | null>(null);
  const [error, setError] = useState('');
  const [page, setPage] = useState(0);
  const [retry, setRetry] = useState(0);
  const { path, project, story, resolvedRoot } = owner;
  const { id } = item.document;
  useEffect(() => {
    let current = true;
    void invokeCommand<{
      chapters: { id: string; version?: string; body?: string; error?: string }[];
    }>('read_story_scenes', { path, project, story, resolvedRoot, ids: [id], catalog: false })
      .then((result) => {
        if (!current) return;
        const chapter = result.chapters[0];
        if (chapter?.id !== id || !chapter.version || typeof chapter.body !== 'string')
          throw Error(chapter?.error || 'Saved scenes are unavailable.');
        const { body, version } = chapter;
        const labels = sceneRanges(body).map(({ start, end }) =>
          body
            .slice(start, Math.min(end, start + 88))
            .replace(/\s+/g, ' ')
            .trim(),
        );
        setSource({ version, labels });
      })
      .catch((reason) => {
        if (current) setError(String(reason));
      });
    return () => {
      current = false;
    };
  }, [path, project, story, resolvedRoot, id, retry]);
  if (error)
    return (
      <div role="alert">
        {error}{' '}
        <button
          type="button"
          className="btn-action"
          onClick={() => {
            setError('');
            setRetry(retry + 1);
          }}
        >
          Retry
        </button>
      </div>
    );
  if (!source) return <p role="status">Reading saved scenes…</p>;
  const { version, labels } = source;
  const subset = item.subset;
  if (subset && subset.version !== version)
    return (
      <div role="alert">
        The saved chapter changed.{' '}
        <button type="button" className="btn-action" onClick={() => change(null)}>
          Reset scene selection
        </button>
      </div>
    );
  if (!labels.length) return <p>No saved scenes in this chapter.</p>;
  const selected = new Set(subset?.scenes ?? labels.map((_, i) => i));
  /** Preserve narrative order when a previously excluded scene is restored. */
  function toggle(index: number) {
    if (selected.has(index)) selected.delete(index);
    else selected.add(index);
    change(
      selected.size === labels.length
        ? null
        : { version, scenes: [...selected].sort((a, b) => a - b), total: labels.length },
    );
  }
  return (
    <div className="compile-scenes">
      <div className="compile-inline">
        <span>
          Saved scenes · {selected.size} of {labels.length} included
        </span>
        {subset && (
          <button type="button" className="btn-action" onClick={() => change(null)}>
            Include all scenes
          </button>
        )}
      </div>
      {labels.slice(page * pageSize, (page + 1) * pageSize).map((text, i) => {
        const index = page * pageSize + i;
        return (
          <label className="compile-check" key={index}>
            <input
              type="checkbox"
              checked={selected.has(index)}
              disabled={selected.has(index) && selected.size === 1}
              onChange={() => toggle(index)}
            />
            <span>
              Scene {index + 1} · {text}
            </span>
          </label>
        );
      })}
      <Pages count={labels.length} page={page} move={setPage} unit="scenes" />
    </div>
  );
}

/** The review request uses this order directly, independent of filenames and repeated chapter IDs elsewhere. */
export function CompileChapters({
  owner,
  items,
  change,
  dirty,
}: {
  owner: Story;
  items: ChapterChoice[];
  change: (items: ChapterChoice[]) => void;
  dirty: Set<string>;
}) {
  const [page, setPage] = useState(0);
  const [expanded, setExpanded] = useState<string | null>(null);
  const selected = items.filter((row) => row.included).length;
  const [notice, setNotice] = useState('');
  /** Moving across a page boundary reveals the moved row on its new page. */
  function move(index: number, to: number) {
    const next = items.slice();
    const [row] = next.splice(index, 1);
    next.splice(to, 0, row);
    change(next);
    setPage(Math.floor(to / pageSize));
    setNotice(row.document.title + ' moved to position ' + (to + 1) + '.');
  }
  if (!items.length)
    return <p>This story has no chapters. Choose a different story or add a chapter first.</p>;
  return (
    <>
      <div className="compile-inline compile-summary">
        <strong>
          {selected === items.length
            ? selected + (selected === 1 ? ' chapter included' : ' chapters included')
            : selected +
              ' of ' +
              items.length +
              (items.length === 1 ? ' chapter included' : ' chapters included')}
        </strong>
        <button
          type="button"
          className="btn-action"
          onClick={() => change(items.map((row) => ({ ...row, included: true })))}
        >
          Select all
        </button>
        <button
          type="button"
          className="btn-action"
          onClick={() => change(items.map((row) => ({ ...row, included: false })))}
        >
          Select none
        </button>
      </div>
      <p className="compile-help" aria-live="polite">
        {notice || 'Changes to order and selection apply only to this edition.'}
      </p>
      <Pages count={items.length} page={page} move={setPage} unit="chapters" />
      <ol className="compile-list" start={page * pageSize + 1}>
        {items.slice(page * pageSize, (page + 1) * pageSize).map((item, offset) => {
          const index = page * pageSize + offset;
          const { document: doc, included, subset } = item;
          const isOpen = expanded === doc.id && included;
          const update = (fields: Partial<ChapterChoice>) =>
            change(items.map((row, i) => (i === index ? { ...row, ...fields } : row)));
          return (
            <li key={doc.id}>
              <div className="compile-chapter">
                <label className="compile-check">
                  <input
                    type="checkbox"
                    aria-label={'Include ' + doc.title}
                    checked={included}
                    onChange={() => update({ included: !included })}
                  />
                  <span className="compile-index">{index + 1}</span>
                  <span className="compile-title">
                    <strong>{doc.title}</strong>
                    <small>
                      {doc.status} · {doc.word_count.toLocaleString()}{' '}
                      {doc.word_count === 1 ? 'word' : 'words'}
                      {!included ? ' · Excluded' : ''}
                      {dirty.has(doc.id) && <em> · Unsaved</em>}
                    </small>
                  </span>
                </label>
                <div className="compile-inline">
                  <button
                    type="button"
                    aria-label={'Choose scenes for ' + doc.title}
                    aria-expanded={isOpen}
                    className="btn-action"
                    disabled={!included}
                    onClick={() => setExpanded(isOpen ? null : doc.id)}
                  >
                    {subset ? subset.scenes.length + ' of ' + subset.total : doc.scene_count}{' '}
                    {!subset && doc.scene_count === 1 ? 'scene' : 'scenes'}
                  </button>
                  <button
                    type="button"
                    className="btn-action compile-move"
                    aria-label={'Move ' + doc.title + ' up'}
                    disabled={!index}
                    onClick={() => move(index, index - 1)}
                  >
                    <Icon name="chevron-up" />
                  </button>
                  <button
                    type="button"
                    className="btn-action compile-move"
                    aria-label={'Move ' + doc.title + ' down'}
                    disabled={index === items.length - 1}
                    onClick={() => move(index, index + 1)}
                  >
                    <Icon name="chevron" />
                  </button>
                </div>
              </div>
              {isOpen && (
                <ChooseScenes owner={owner} item={item} change={(subset) => update({ subset })} />
              )}
            </li>
          );
        })}
      </ol>
    </>
  );
}
