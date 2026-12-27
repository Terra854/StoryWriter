/** Public book details and reusable layout choices, separate from file destinations and contents. */
import { useState } from 'react';
import type { Format, Layout, Profile } from './compile-types';

/** A draft profile affects this edition until explicitly saved for this story. */
interface EditorProps {
  profile: Profile;
  change: (profile: Profile) => void;
  save: (profile: Profile) => void;
}

/** Only information entered in these fields is promoted to publication metadata. */
export function BookDetails({ profile, change, save }: EditorProps) {
  return (
    <>
      <p className="compile-help">
        These details appear in the reading copy. Leave optional fields blank to omit them.
      </p>
      <div className="compile-grid">
        <label>
          Book title
          <input
            required
            value={profile.title}
            onChange={(e) => change({ ...profile, title: e.target.value })}
          />
        </label>
        <label>
          Byline
          <input
            placeholder="Author or pen name"
            value={profile.byline}
            onChange={(e) => change({ ...profile, byline: e.target.value })}
          />
        </label>
        <label>
          Language code
          <input
            placeholder="en"
            value={profile.language}
            onChange={(e) => change({ ...profile, language: e.target.value })}
          />
        </label>
        <label>
          Copyright
          <input
            value={profile.rights}
            onChange={(e) => change({ ...profile, rights: e.target.value })}
          />
        </label>
        <label className="compile-wide">
          Dedication
          <textarea
            rows={2}
            value={profile.dedication}
            onChange={(e) => change({ ...profile, dedication: e.target.value })}
          />
        </label>
        <label>
          Front matter
          <textarea
            rows={4}
            value={profile.front}
            onChange={(e) => change({ ...profile, front: e.target.value })}
          />
        </label>
        <label>
          Back matter
          <textarea
            rows={4}
            value={profile.back}
            onChange={(e) => change({ ...profile, back: e.target.value })}
          />
        </label>
      </div>
      <div className="compile-inline compile-save">
        <button type="button" className="btn-action" onClick={() => save(profile)}>
          Save details and layout
        </button>
        <small>Keep these choices with this story.</small>
      </div>
    </>
  );
}

/** Preserve valid numeric choices while allowing the author to select and replace digits. */
function Measure({
  name,
  value,
  min,
  max,
  change,
}: {
  name: string;
  value: number;
  min: number;
  max: number;
  change: (value: number) => void;
}) {
  return (
    <label>
      {name}
      <input
        type="number"
        min={min}
        max={max}
        step="1"
        required
        value={Number.isNaN(value) ? '' : value}
        onChange={(e) => change(e.currentTarget.valueAsNumber)}
      />
    </label>
  );
}

/** Text formats expose only the choices their renderers apply. Presets contain no author, paths or scope. */
export function BookLayout({ profile, change, save, format }: EditorProps & { format: Format }) {
  const [name, setName] = useState('');
  const { layout, presets } = profile;
  const update = (patch: Partial<Layout>) =>
    change({ ...profile, layout: { ...layout, ...patch } });
  const exists = presets.some((item) => item.name === name.trim());
  const rich = format === 'docx' || format === 'pdf' || format === 'epub';
  const paged = format === 'docx' || format === 'pdf';
  const remaining = presets.filter((item) => item.name !== name.trim());
  return (
    <>
      <div className="compile-grid">
        <label>
          Chapter numbering
          <select
            aria-label="Chapter numbering"
            value={layout.numbering}
            onChange={(e) => update({ numbering: e.target.value as Layout['numbering'] })}
          >
            <option value="none">No numbers</option>
            <option value="arabic">1, 2, 3</option>
            <option value="roman">I, II, III</option>
          </select>
        </label>
        {layout.numbering !== 'none' && (
          <Measure
            name="Start at"
            min={1}
            max={9999}
            value={layout.start}
            change={(start) => update({ start })}
          />
        )}
        <label>
          Scene separator
          <input value={layout.separator} onChange={(e) => update({ separator: e.target.value })} />
        </label>
        <label className="compile-check">
          <input
            type="checkbox"
            checked={layout.show_titles}
            onChange={(e) => update({ show_titles: e.target.checked })}
          />
          Show chapter titles
        </label>
        {format !== 'md' && (
          <label className="compile-check">
            <input
              type="checkbox"
              checked={layout.indent}
              onChange={(e) => update({ indent: e.target.checked })}
            />
            Indent first lines
          </label>
        )}
        {rich ? (
          <>
            <Measure
              name="Paragraph spacing (pt)"
              min={0}
              max={36}
              value={layout.spacing}
              change={(spacing) => update({ spacing })}
            />
            <Measure
              name="Font size (pt)"
              min={9}
              max={24}
              value={layout.font_size}
              change={(font_size) => update({ font_size })}
            />
          </>
        ) : (
          <label className="compile-check">
            <input
              type="checkbox"
              checked={layout.spacing >= 18}
              onChange={(e) => update({ spacing: e.target.checked ? 18 : 6 })}
            />
            Extra blank line between paragraphs
          </label>
        )}
        {paged && (
          <>
            <label>
              Page size
              <select
                aria-label="Page size"
                value={layout.page_size}
                onChange={(e) => update({ page_size: e.target.value as Layout['page_size'] })}
              >
                <option value="book">Book (6 × 9 in)</option>
                <option value="a4">A4</option>
                <option value="letter">US Letter</option>
              </select>
            </label>
          </>
        )}
        <label className="compile-check">
          <input
            type="checkbox"
            checked={layout.chapter_break}
            onChange={(e) => update({ chapter_break: e.target.checked })}
          />
          {rich ? 'Start chapters on new pages' : 'Extra blank line before chapters'}
        </label>
        {format === 'pdf' && (
          <label className="compile-check">
            <input
              type="checkbox"
              checked={layout.header}
              onChange={(e) => update({ header: e.target.checked })}
            />
            Show running header
          </label>
        )}
      </div>
      <div className="compile-inline compile-save">
        <button type="button" className="btn-action" onClick={() => save(profile)}>
          Save details and layout
        </button>
        {!rich && <small>Choose DOCX, EPUB or PDF for typography options.</small>}
      </div>
      <div className="compile-presets">
        <h3>Layout presets</h3>
        <p className="compile-help">
          A preset stores formatting only. Saving it also saves the current book details and layout
          for this story.
        </p>
        {presets.length > 0 && (
          <div className="compile-inline">
            {presets.map((item) => (
              <button
                type="button"
                className="btn-action"
                aria-label={'Apply preset ' + item.name}
                key={item.name}
                onClick={() => {
                  change({ ...profile, layout: item.layout });
                  setName(item.name);
                }}
              >
                {item.name}
              </button>
            ))}
          </div>
        )}
        <div className="compile-inline">
          <label>
            Preset name
            <input value={name} onChange={(e) => setName(e.target.value)} />
          </label>
          <button
            type="button"
            className="btn-action"
            disabled={!name.trim()}
            onClick={() =>
              save({ ...profile, presets: [...remaining, { name: name.trim(), layout }] })
            }
          >
            {exists ? 'Update preset' : 'Save preset'}
          </button>
          {exists && (
            <button
              type="button"
              className="btn-action"
              onClick={() => change({ ...profile, presets: remaining })}
            >
              Remove from layout
            </button>
          )}
        </div>
      </div>
    </>
  );
}
