/** Choose one verified written scene by number. Never put private IDs or titles in reader controls. */
import { useMemo, useState } from 'react';
import type { Position } from './reader';

/** A very large chapter must not allocate tens of thousands of native option elements. */
function NumberChoice({
  label,
  choices,
  value,
  onChange,
}: {
  label: string;
  choices: { index: number; text: string }[];
  value: number;
  onChange: (index: number) => void;
}) {
  return (
    <label>
      {label}
      {choices.length > 250 ? (
        <>
          <input
            type="number"
            min={1}
            step={1}
            aria-label={label}
            defaultValue={value < 0 ? '' : value + 1}
            onChange={(e) => onChange(e.target.value === '' ? -1 : e.target.valueAsNumber - 1)}
          />
          <small>
            Enter a number from {choices[0].index + 1} to {choices[choices.length - 1].index + 1}.
            Only scenes with verified identities are available.
          </small>
        </>
      ) : (
        <select value={value} onChange={(e) => onChange(Number(e.target.value))}>
          <option value={-1}>Choose…</option>
          {choices.map((option) => (
            <option key={option.index} value={option.index}>
              {option.text}
            </option>
          ))}
        </select>
      )}
    </label>
  );
}

/** Start with the first eligible chapter, but require an explicit scene choice. */
export function ScenePosition({
  positions,
  value,
  choose,
  author = false,
}: {
  positions: Position[];
  value: number;
  choose: (index: number) => void;
  author?: boolean;
}) {
  const [book, setBook] = useState(positions[value]?.book ?? positions[0]?.book ?? -1);
  const [chapter, setChapter] = useState(positions[value]?.chapter ?? positions[0]?.chapter ?? -1);
  // Typing in the query or release must not rescan a large outline per keystroke.
  const { books, chapters, scenes, indices } = useMemo(() => {
    const books = new Set<number>(),
      chapters = new Map<number, string>();
    const scenes: { index: number; text: string }[] = [];
    const indices = new Map<number, number>();
    positions.forEach((point, i) => {
      books.add(point.book);
      if (point.book !== book) return;
      chapters.set(
        point.chapter,
        'Chapter ' + (point.chapter + 1) + (author ? ' · ' + point.card.chapter_title : ''),
      );
      if (point.chapter !== chapter) return;
      indices.set(point.card.index!, i);
      scenes.push({
        index: point.card.index!,
        text: 'Scene ' + (point.card.index! + 1) + (author ? ' · ' + point.card.label : ''),
      });
    });
    return { books, chapters, scenes, indices };
  }, [positions, book, chapter, author]);
  if (!positions.length)
    return (
      <p>
        No verified scene positions are available. Assign scene identities on the storyboard first.
      </p>
    );
  return (
    <div className="series-fields">
      <NumberChoice
        label="Book"
        value={book}
        choices={Array.from(books, (index) => ({ index, text: 'Book ' + (index + 1) }))}
        onChange={(n) => {
          setBook(n);
          setChapter(positions.find((p) => p.book === n)?.chapter ?? -1);
          choose(-1);
        }}
      />
      <NumberChoice
        label="Chapter"
        key={'chapter-' + book}
        value={chapter}
        choices={Array.from(chapters, ([index, text]) => ({ index, text }))}
        onChange={(n) => {
          setChapter(n);
          choose(-1);
        }}
      />
      <NumberChoice
        label={author ? 'Release scene' : 'Read through scene'}
        key={'scene-' + book + '-' + chapter}
        choices={scenes}
        value={positions[value]?.card.index ?? -1}
        onChange={(index) => choose(indices.get(index) ?? -1)}
      />
    </div>
  );
}
