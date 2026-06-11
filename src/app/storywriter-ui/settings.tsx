/**
 * Renders the Settings interface for the application shell feature. Components here translate
 * props and store state into author-facing controls.
 */
/* eslint-disable */
// @ts-nocheck
import * as React from 'react';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { ModelConnectionProfilesView } from '../../features/ai/model-connection-profiles';
import { APP_VERSION_LABEL } from '../sourceConfig';
import {
  loadAppSettingsValues,
  loadLocalSettingsValues,
  persistAppSettingsValues,
  persistLocalSettingsValues,
} from '../../features/settings/settings-management.api';
import { Icon } from './icons';
import { applyTweaks, lighten, PALETTE_OPTIONS, TWEAK_DEFAULTS } from './workspaceTheme';

const { useState, useEffect, useMemo } = React;

// ----- settings.jsx -----
// Each setting has: id, label, desc, kind, value, options?, min?, max?, step?, suffix?
const SETTINGS_SCHEMA = [
  {
    group: 'general',
    label: 'General',
    icon: 'gear',
    settings: [
      {
        id: 'general.autosave',
        label: 'Autosave',
        desc: 'Save changes automatically as you write.',
        kind: 'select',
        value: 'after-delay',
        options: [
          ['off', 'Off'],
          ['after-delay', 'After delay (1s)'],
          ['focus-change', 'On focus change'],
          ['manual', `Manual (${shortcutLabel('save')} only)`],
        ],
      },
      {
        id: 'general.confirmDelete',
        label: 'Confirm before deleting files',
        desc: 'Show a dialog when a manuscript or world entry is deleted.',
        kind: 'toggle',
        value: true,
      },
      {
        id: 'general.recentCount',
        label: 'Recent project count',
        desc: 'How many projects to keep in the File → Open Recent list.',
        kind: 'slider',
        value: 8,
        min: 0,
        max: 20,
        step: 1,
      },
      {
        id: 'general.startup',
        label: 'On launch',
        desc: 'What to open when StoryWriter starts.',
        kind: 'select',
        value: 'last',
        options: [
          ['last', 'Reopen last project'],
          ['welcome', 'Show welcome screen'],
          ['empty', 'Empty workspace'],
        ],
      },
      {
        id: 'general.checkUpdates',
        label: 'Check for updates automatically',
        desc: 'Look for new versions weekly. Updates are never installed without your confirmation.',
        kind: 'toggle',
        value: true,
      },
    ],
  },

  {
    group: 'appearance',
    label: 'Appearance',
    icon: 'feather',
    settings: [
      {
        id: 'appearance.theme',
        label: 'Color theme',
        desc: 'Affects the whole IDE.',
        kind: 'select',
        value: 'dark',
        options: [
          ['dark', 'Dark · ink'],
          ['dark-graphite', 'Dark · graphite'],
          ['dark-vellum', 'Dark · vellum'],
          ['light', 'Light · paper'],
          ['system', 'Match system'],
        ],
      },
      {
        id: 'appearance.accent',
        label: 'Accent color',
        desc: 'Used for active tabs, pins, and primary buttons.',
        kind: 'swatch',
        value: '#d4a24c',
        options: ['#d4a24c', '#7aa9d6', '#9b8ad6', '#7fb798', '#d97a64', '#c9a4d6'],
      },
      {
        id: 'appearance.density',
        label: 'Density',
        desc: 'Controls toolbar and tab heights across the IDE.',
        kind: 'radio',
        value: 'comfortable',
        options: [
          ['compact', 'Compact'],
          ['comfortable', 'Comfortable'],
          ['spacious', 'Spacious'],
        ],
      },
      {
        id: 'appearance.uiScale',
        label: 'UI scale',
        desc: 'Zoom level for chrome and panels. Does not affect the manuscript page.',
        kind: 'slider',
        value: 100,
        min: 85,
        max: 130,
        step: 5,
        suffix: '%',
      },
      { id: 'appearance.statusBar', label: 'Show status bar', kind: 'toggle', value: true },
      {
        id: 'appearance.minimap',
        label: 'Show minimap',
        desc: 'Tiny scrolling preview alongside the manuscript.',
        kind: 'toggle',
        value: false,
      },
    ],
  },

  {
    group: 'editor',
    label: 'Editor',
    icon: 'doc',
    settings: [
      {
        id: 'editor.proseFont',
        label: 'Manuscript font',
        kind: 'select',
        value: 'source-serif',
        options: [
          ['source-serif', 'Source Serif 4'],
          ['spectral', 'Spectral'],
          ['lora', 'Lora'],
          ['iowan', 'Iowan Old Style'],
          ['georgia', 'Georgia'],
          ['jetbrains', 'JetBrains Mono'],
        ],
      },
      {
        id: 'editor.fontSize',
        label: 'Font size',
        kind: 'slider',
        value: 18,
        min: 12,
        max: 24,
        step: 1,
        suffix: 'px',
      },
      {
        id: 'editor.lineHeight',
        label: 'Line height',
        kind: 'slider',
        value: 1.75,
        min: 1.2,
        max: 2.2,
        step: 0.05,
      },
      {
        id: 'editor.measure',
        label: 'Line measure (characters)',
        desc: 'Comfortable reading is 60–75 characters per line.',
        kind: 'slider',
        value: 84,
        min: 50,
        max: 100,
        step: 1,
        suffix: 'ch',
      },
      {
        id: 'editor.typewriter',
        label: 'Typewriter scrolling',
        desc: 'Keep the active line in the vertical center of the page.',
        kind: 'toggle',
        value: false,
      },
      { id: 'editor.lineNumbers', label: 'Show line numbers', kind: 'toggle', value: true },
      {
        id: 'editor.sceneMarkers',
        label: 'Show scene markers',
        desc: 'Ornaments above each # heading.',
        kind: 'toggle',
        value: true,
      },
      {
        id: 'editor.invisibles',
        label: 'Show invisibles',
        desc: 'Render whitespace, paragraph marks, and non-breaking spaces.',
        kind: 'toggle',
        value: false,
      },
      { id: 'editor.smartQuotes', label: 'Smart quotes', kind: 'toggle', value: true },
      { id: 'editor.emDash', label: "Auto em-dash on '--'", kind: 'toggle', value: true },
      { id: 'editor.wikiLinks', label: 'Auto-link [[wiki]] syntax', kind: 'toggle', value: true },
      { id: 'editor.spellcheck', label: 'Spellcheck', kind: 'toggle', value: true },
      {
        id: 'editor.dictionary',
        label: 'Dictionary',
        desc: 'Used for spellcheck and AI prompts.',
        kind: 'select',
        value: 'en-us',
        options: [
          ['en-us', 'English (US)'],
          ['en-gb', 'English (UK)'],
          ['en-au', 'English (AU)'],
          ['fr', 'French'],
          ['de', 'German'],
          ['es', 'Spanish'],
          ['custom', 'Custom word list…'],
        ],
      },
    ],
  },

  { group: 'ai', label: 'AI', icon: 'sparkles', settings: [] },

  {
    group: 'canon',
    label: 'Canon & Continuity',
    icon: 'shield',
    settings: [
      { id: 'canon.autoAudit', label: 'Run continuity audit on save', kind: 'toggle', value: true },
      {
        id: 'canon.inlineWarnings',
        label: 'Inline warnings',
        desc: 'Highlight contradictions directly in the manuscript.',
        kind: 'toggle',
        value: true,
      },
      {
        id: 'canon.warnLevel',
        label: 'Warning threshold',
        kind: 'radio',
        value: 'medium',
        options: [
          ['low', 'Show all'],
          ['medium', 'Medium & high'],
          ['high', 'High only'],
        ],
      },
      {
        id: 'canon.honorEra',
        label: 'Honor view-era when AI generates',
        desc: 'AI will not reference entries born after the active view year.',
        kind: 'toggle',
        value: true,
      },
      {
        id: 'canon.promoteOnAccept',
        label: 'Promote AI drafts to canon on accept',
        kind: 'toggle',
        value: false,
      },
    ],
  },

  {
    group: 'shortcuts',
    label: 'Keyboard shortcuts',
    icon: 'command',
    settings: [
      {
        id: 'kb.continue',
        label: 'Continue from cursor',
        kind: 'shortcut',
        value: shortcutLabel('aiContinue'),
      },
      {
        id: 'kb.rewrite',
        label: 'Rewrite selection',
        kind: 'shortcut',
        value: shortcutLabel('aiRewrite'),
      },
      {
        id: 'kb.palette',
        label: 'Command palette',
        kind: 'shortcut',
        value: shortcutLabel('commandPalette'),
      },
      { id: 'kb.find', label: 'Find in chapter', kind: 'shortcut', value: shortcutLabel('find') },
      {
        id: 'kb.findProj',
        label: 'Find in project',
        kind: 'shortcut',
        value: shortcutLabel('findProject'),
      },
      {
        id: 'kb.audit',
        label: 'Run continuity audit',
        kind: 'shortcut',
        value: shortcutLabel('runAudit'),
      },
      {
        id: 'kb.pin',
        label: 'Pin to AI context',
        kind: 'shortcut',
        value: shortcutLabel('pinContext'),
      },
      { id: 'kb.focus', label: 'Focus mode', kind: 'shortcut', value: shortcutLabel('focusMode') },
      {
        id: 'kb.split',
        label: 'Split editor',
        kind: 'shortcut',
        value: shortcutLabel('splitEditor'),
      },
    ],
  },

  {
    group: 'backup',
    label: 'Backup & Sync',
    icon: 'history',
    settings: [
      {
        id: 'backup.local',
        label: 'Local snapshots',
        desc: 'Every accepted edit creates an immutable snapshot.',
        kind: 'toggle',
        value: true,
      },
      {
        id: 'backup.snapInterval',
        label: 'Snapshot interval',
        kind: 'select',
        value: '5m',
        options: [
          ['1m', 'Every 1 minute'],
          ['5m', 'Every 5 minutes'],
          ['15m', 'Every 15 minutes'],
          ['60m', 'Hourly'],
          ['save', 'On save only'],
        ],
      },
      {
        id: 'backup.retain',
        label: 'Retain snapshots for',
        kind: 'select',
        value: '90',
        options: [
          ['7', '7 days'],
          ['30', '30 days'],
          ['90', '90 days'],
          ['365', 'One year'],
          ['forever', 'Forever'],
        ],
      },
      {
        id: 'backup.git',
        label: 'Git integration',
        desc: 'Auto-commit accepted AI edits to the active branch.',
        kind: 'toggle',
        value: false,
      },
      {
        id: 'backup.cloud',
        label: 'Cloud sync',
        kind: 'select',
        value: 'off',
        options: [
          ['off', 'Disabled'],
          ['icloud', 'iCloud Drive'],
          ['dropbox', 'Dropbox'],
          ['s3', 'S3-compatible'],
        ],
      },
    ],
  },

  {
    group: 'privacy',
    label: 'Privacy',
    icon: 'shield',
    settings: [
      {
        id: 'privacy.telemetry',
        label: 'Anonymous usage telemetry',
        desc: 'Helps us prioritise features. Never includes your manuscript or world data.',
        kind: 'toggle',
        value: false,
      },
      { id: 'privacy.crash', label: 'Send crash reports', kind: 'toggle', value: true },
      {
        id: 'privacy.localOnly',
        label: 'Local-only mode',
        desc: 'Block all outbound network calls (including AI). Useful for sensitive drafts.',
        kind: 'toggle',
        value: false,
      },
    ],
  },

  {
    group: 'advanced',
    label: 'Advanced',
    icon: 'wand',
    settings: [
      { id: 'adv.devTools', label: 'Show developer tools menu', kind: 'toggle', value: false },
      {
        id: 'adv.experimental',
        label: 'Enable experimental features',
        kind: 'toggle',
        value: false,
      },
      {
        id: 'adv.logLevel',
        label: 'Log level',
        kind: 'select',
        value: 'info',
        options: [
          ['error', 'Error'],
          ['warn', 'Warn'],
          ['info', 'Info'],
          ['debug', 'Debug'],
          ['trace', 'Trace'],
        ],
      },
      {
        id: 'adv.workspaceJson',
        label: 'Open workspace settings (storywriter.json)',
        kind: 'action',
        value: 'Open file',
      },
      {
        id: 'adv.reset',
        label: 'Reset all settings to defaults',
        kind: 'action',
        value: 'Reset…',
        danger: true,
      },
    ],
  },
];

/**
 * Renders or coordinates create Settings Default Values for the Settings UI flow.
 */
function createSettingsDefaultValues() {
  const values = {};
  SETTINGS_SCHEMA.forEach((group) =>
    group.settings.forEach((setting) => {
      values[setting.id] = setting.value;
    }),
  );
  return values;
}

/**
 * Renders or coordinates load Settings Values for the Settings UI flow.
 */
function loadSettingsValues() {
  return loadLocalSettingsValues(createSettingsDefaultValues());
}

/** Loads persisted settings through the app command path instead of local fallback storage. */
async function loadSettingsValuesFromApp() {
  return loadAppSettingsValues(createSettingsDefaultValues());
}

/**
 * Renders or coordinates persist Settings Values for the Settings UI flow.
 */
function persistSettingsValues(values) {
  persistLocalSettingsValues(values);
  void persistAppSettingsValues(values);
}

/**
 * Renders or coordinates update Stored Settings Values for the Settings UI flow.
 */
function updateStoredSettingsValues(edits) {
  const next = { ...loadSettingsValues(), ...edits };
  persistSettingsValues(next);
  applySettingsValues(next);
  return next;
}

/**
 * Renders or coordinates palette For Setting for the Settings UI flow.
 */
function paletteForSetting(theme) {
  if (theme === 'dark-graphite') return PALETTE_OPTIONS[1];
  if (theme === 'dark-vellum') return PALETTE_OPTIONS[2];
  if (theme === 'light') return PALETTE_OPTIONS[3];
  if (theme === 'system') {
    const wantsLight =
      typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: light)').matches;
    return wantsLight ? PALETTE_OPTIONS[3] : PALETTE_OPTIONS[0];
  }
  return PALETTE_OPTIONS[0];
}

/**
 * Renders or coordinates prose Font For Setting for the Settings UI flow.
 */
function proseFontForSetting(font) {
  if (font === 'spectral' || font === 'lora') return 'humanist';
  if (font === 'jetbrains') return 'mono';
  return 'serif';
}

/**
 * Renders or coordinates tweaks From Settings for the Settings UI flow.
 */
function tweaksFromSettings(values) {
  const accent = values['appearance.accent'] || TWEAK_DEFAULTS.accent[0];
  return {
    ...TWEAK_DEFAULTS,
    accent: [accent, lighten(accent, 8)],
    palette: paletteForSetting(values['appearance.theme']),
    density: values['appearance.density'] || TWEAK_DEFAULTS.density,
    proseFont: proseFontForSetting(values['editor.proseFont']),
    uiScale: values['appearance.uiScale'] || TWEAK_DEFAULTS.uiScale,
  };
}

/**
 * Renders or coordinates apply Settings Values for the Settings UI flow.
 */
function applySettingsValues(values) {
  if (typeof document === 'undefined') return;
  applyTweaks(tweaksFromSettings(values));
  const r = document.documentElement.style;
  r.setProperty('--manuscript-font-size', `${values['editor.fontSize'] || 18}px`);
  r.setProperty('--manuscript-line-height', `${values['editor.lineHeight'] || 1.75}`);
  r.setProperty('--prose-measure', `${values['editor.measure'] || 84}ch`);
}

/**
 * Renders or coordinates Setting for the Settings UI flow.
 */
function Setting({ s, value, onChange }) {
  return (
    <div className="setting-row">
      <div className="setting-head">
        <span className="setting-label">{s.label}</span>
        <span className="setting-id">{s.id}</span>
      </div>
      {s.desc && <p className="setting-desc">{s.desc}</p>}
      <div className="setting-control">{renderControl(s, value, onChange)}</div>
    </div>
  );
}

/**
 * Renders or coordinates render Control for the Settings UI flow.
 */
function renderControl(s, value, onChange) {
  switch (s.kind) {
    case 'toggle':
      return (
        <button className={'swc' + (value ? ' on' : '')} onClick={() => onChange(!value)}>
          <span className="swc-knob" />
          <span className="swc-label">{value ? 'On' : 'Off'}</span>
        </button>
      );
    case 'radio':
      return (
        <div className="set-seg">
          {s.options.map(([v, l]) => (
            <button
              key={v}
              className={'set-seg-btn' + (value === v ? ' on' : '')}
              onClick={() => onChange(v)}
            >
              {l}
            </button>
          ))}
        </div>
      );
    case 'select':
      return (
        <select className="set-select" value={value} onChange={(e) => onChange(e.target.value)}>
          {s.options.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </select>
      );
    case 'swatch':
      return (
        <div className="swatches">
          {s.options.map((c) => (
            <button
              key={c}
              className={'swatch' + (value === c ? ' on' : '')}
              style={{ background: c }}
              onClick={() => onChange(c)}
              title={c}
            />
          ))}
        </div>
      );
    case 'slider':
      return (
        <div className="slider-row">
          <input
            type="range"
            min={s.min}
            max={s.max}
            step={s.step || 1}
            value={value}
            onChange={(e) => onChange(Number(e.target.value))}
          />
          <span className="slider-val">
            {value}
            {s.suffix || ''}
          </span>
        </div>
      );
    case 'text':
      return (
        <input className="set-text" value={value} onChange={(e) => onChange(e.target.value)} />
      );
    case 'secret':
      return (
        <input
          className="set-text"
          type="password"
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder="••••••••"
        />
      );
    case 'shortcut':
      return (
        <div className="kb-row">
          <kbd className="kb">{value}</kbd>
          <button className="link">Change…</button>
        </div>
      );
    case 'action':
      return (
        <button
          className={'btn-action' + (s.danger ? ' danger' : '')}
          onClick={() => onChange(value)}
        >
          {value}
        </button>
      );
    default:
      return null;
  }
}

/**
 * Renders or coordinates Settings Modal for the Settings UI flow.
 */
function SettingsModal({ open, onClose, initialGroup, onValuesChange, modelProfilesConfig }) {
  const [activeGroup, setActiveGroup] = useState(initialGroup || 'general');
  React.useEffect(() => {
    if (open && initialGroup) setActiveGroup(initialGroup);
  }, [open, initialGroup]);
  const [query, setQuery] = useState('');
  const [values, setValues] = useState(loadSettingsValues);
  const settingsEditRevisionRef = React.useRef(0);

  const resetSettings = () => {
    settingsEditRevisionRef.current += 1;
    const defaults = createSettingsDefaultValues();
    persistSettingsValues(defaults);
    applySettingsValues(defaults);
    setValues(defaults);
    onValuesChange?.(defaults);
  };

  useEffect(() => {
    if (open) {
      let cancelled = false;
      const revisionAtStart = settingsEditRevisionRef.current;
      const loaded = loadSettingsValues();
      setValues(loaded);
      applySettingsValues(loaded);
      onValuesChange?.(loaded);
      void loadSettingsValuesFromApp().then((appValues) => {
        if (cancelled || settingsEditRevisionRef.current !== revisionAtStart) return;
        setValues(appValues);
        applySettingsValues(appValues);
        onValuesChange?.(appValues);
      });
      return () => {
        cancelled = true;
      };
    }
  }, [open, onValuesChange]);

  const updateSetting = (id, value) => {
    if (id === 'adv.reset') {
      resetSettings();
      return;
    }
    if (id === 'adv.workspaceJson') return;
    settingsEditRevisionRef.current += 1;
    setValues((previous) => {
      const next = { ...previous, [id]: value };
      persistSettingsValues(next);
      applySettingsValues(next);
      onValuesChange?.(next);
      return next;
    });
  };

  const groups = useMemo(() => {
    if (!query.trim()) return SETTINGS_SCHEMA;
    const q = query.toLowerCase();
    return SETTINGS_SCHEMA.map((g) => ({
      ...g,
      settings: g.settings.filter(
        (s) =>
          s.label.toLowerCase().includes(q) ||
          s.id.toLowerCase().includes(q) ||
          (s.desc || '').toLowerCase().includes(q),
      ),
    })).filter((g) => g.settings.length > 0 || g.label.toLowerCase().includes(q));
  }, [query]);

  const shown = query.trim() ? groups : groups.filter((g) => g.group === activeGroup);

  if (!open) return null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal settings-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-title"
        onKeyDown={(event) => {
          if (event.key === 'Escape') onClose();
        }}
        style={{ width: 'min(1080px, 96vw)', height: 'min(720px, 92vh)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="gear" size={18} />
          </span>
          <h2 id="settings-title">Settings</h2>
          <span className="sub">{Object.keys(values).length} settings · stored locally</span>
          <div className="modal-head-search">
            <Icon name="search" size={12} />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search settings…"
              aria-label="Search settings"
            />
            {query && (
              <button
                className="clear-q"
                onClick={() => setQuery('')}
                aria-label="Clear settings search"
              >
                ×
              </button>
            )}
          </div>
          <button className="modal-x" onClick={onClose} title="Close" aria-label="Close settings">
            <Icon name="x" size={14} />
          </button>
        </div>

        <div className="settings-body">
          {!query.trim() && (
            <aside className="settings-nav">
              {SETTINGS_SCHEMA.map((g) => (
                <button
                  key={g.group}
                  className={'snav-btn' + (activeGroup === g.group ? ' on' : '')}
                  onClick={() => setActiveGroup(g.group)}
                >
                  <Icon name={g.icon} size={13} />
                  <span>{g.label}</span>
                </button>
              ))}
              <div className="snav-divider" />
              <div className="snav-foot">
                <div className="snav-foot-line">
                  <span>StoryWriter</span>
                  <span className="snav-foot-v">{APP_VERSION_LABEL}</span>
                </div>
                <div className="snav-foot-line muted">
                  <span>Profile</span>
                  <span>Default</span>
                </div>
              </div>
            </aside>
          )}

          <section className="settings-content">
            {shown.length === 0 && (
              <div className="settings-empty">
                <Icon name="search" size={18} />
                <p>No settings match "{query}".</p>
              </div>
            )}
            {shown.map((g) => (
              <div key={g.group} className="settings-group">
                <header className="settings-group-head">
                  <Icon name={g.icon} size={14} />
                  <h3>{g.label}</h3>
                  <span className="settings-group-count">{g.customCount ?? g.settings.length}</span>
                </header>
                {g.group === 'ai' && modelProfilesConfig && (
                  <ModelConnectionProfilesView {...modelProfilesConfig} />
                )}
                {g.settings.map((s) => (
                  <Setting
                    key={s.id}
                    s={s}
                    value={values[s.id]}
                    onChange={(v) => updateSetting(s.id, v)}
                  />
                ))}
              </div>
            ))}
          </section>
        </div>
      </div>
    </div>
  );
}

export {
  SettingsModal,
  applySettingsValues,
  createSettingsDefaultValues,
  loadSettingsValues,
  persistSettingsValues,
  tweaksFromSettings,
  updateStoredSettingsValues,
};
