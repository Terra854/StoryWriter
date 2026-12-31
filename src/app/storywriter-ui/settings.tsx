/**
 * Renders the Settings interface for the application shell feature. Components here translate
 * props and store state into author-facing controls.
 */
/* eslint-disable */
// @ts-nocheck
import * as React from 'react';
import { shortcutLabel } from '../../shared/platformShortcuts';
import { keyboardShortcutDefinitions } from '../../features/workspace/keyboard-shortcuts.store';
import { composingKey, useDialogFocus } from '../../features/workspace/shortcut-boundary';
import { ModelConnectionProfilesView } from '../../features/ai/model-connection-profiles';
import { APP_VERSION_LABEL } from '../sourceConfig';
import { settingsStore } from '../../features/settings/settings-management.store';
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
        desc: 'After delay saves after one idle second. On focus change saves when you leave the editor. Manual and Off keep private crash recovery but do not save to your project automatically.',
        kind: 'select',
        value: 'after-delay',
        options: [
          ['off', 'Off'],
          ['after-delay', 'After delay (1s)'],
          ['focus-change', 'On focus change'],
          ['manual', `Manual (${shortcutLabel('save')} only)`],
        ],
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
    ],
  },

  { group: 'ai', label: 'AI', icon: 'sparkles', settings: [] },

  {
    group: 'canon',
    label: 'Continuity',
    icon: 'shield',
    settings: [],
    note: 'Continuity audits start only when you request them. Automatic audits on save and automatic promotion of facts are unavailable.',
  },

  {
    group: 'shortcuts',
    label: 'Keyboard shortcuts',
    note: 'Shortcuts are read-only. Shortcut customization is unavailable.',
    icon: 'command',
    // Only advertise shortcuts actually registered in the key handler.
    settings: keyboardShortcutDefinitions.map(({ id, title, labelId }) => ({
      id: 'kb.' + id,
      label: title,
      kind: 'shortcut',
      value: shortcutLabel(labelId),
    })),
  },

  {
    group: 'backup',
    label: 'Backup & Sync',
    icon: 'history',
    settings: [],
    note: 'Use the File menu in an open project to create or restore a local backup. Save history stays inside the project. Scheduled backups, retention rules, automatic commits and cloud sync are unavailable.',
  },
  {
    group: 'privacy',
    label: 'Privacy',
    icon: 'shield',
    note: 'Telemetry and crash reporting are unavailable. No reports are sent.',
    settings: [
      {
        id: 'privacy.localOnly',
        label: 'Local-only mode',
        kind: 'toggle',
        value: false,
        desc: 'Block model requests and connection checks, including servers on this computer. The change applies to new requests after it is saved.',
      },
    ],
  },
  {
    group: 'advanced',
    label: 'Advanced',
    icon: 'wand',
    settings: [],
    note: 'These application preferences apply across projects on this device. Each project also contains its own settings.json file. Editing that file here is unavailable.',
  },
];

/**
 * Renders or coordinates create Settings Default Values for the Settings UI flow.
 */
function createSettingsDefaultValues() {
  const values = {};
  SETTINGS_SCHEMA.forEach((group) =>
    group.settings.forEach((setting) => {
      if (setting.kind !== 'shortcut') values[setting.id] = setting.value;
    }),
  );
  return values;
}

/** The desktop never paints an independent browser copy, even while startup is pending. */
function loadSettingsValues() {
  return settingsStore.getState().acknowledged?.values ?? createSettingsDefaultValues();
}

/** Share the serialized settings queue with commands in both workspace menus. */
function updateStoredSettingsValues(edits) {
  const store = settingsStore.getState();
  if (store.phase === 'idle') store.initialize(createSettingsDefaultValues());
  settingsStore.getState().edit(edits);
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
  if (['spectral', 'lora', 'iowan', 'georgia'].includes(font)) return font;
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
        <button
          role="switch"
          aria-label={s.label}
          aria-checked={Boolean(value)}
          className={'swc' + (value ? ' on' : '')}
          onClick={() => onChange(!value)}
        >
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
              aria-pressed={value === v}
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
        <select
          aria-label={s.label}
          className="set-select"
          value={value}
          onChange={(e) => onChange(e.target.value)}
        >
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
              aria-label={s.label + ' ' + c}
              aria-pressed={value === c}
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
            aria-label={s.label}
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
    case 'shortcut':
      return (
        <div className="kb-row">
          <kbd className="kb">{s.value}</kbd>
        </div>
      );
    default:
      return null;
  }
}

/**
 * Renders or coordinates Settings Modal for the Settings UI flow.
 */
function SettingsModal({
  open,
  onClose,
  initialGroup = null,
  onValuesChange = undefined,
  modelProfilesConfig = undefined,
}) {
  const [activeGroup, setActiveGroup] = useState(initialGroup || 'general');
  const searchRef = useDialogFocus(open);
  React.useEffect(() => {
    if (open && initialGroup) {
      setQuery('');
      setActiveGroup(initialGroup);
    }
  }, [open, initialGroup]);
  const [query, setQuery] = useState('');
  const {
    acknowledged,
    pending,
    phase,
    error,
    warnings,
    retry,
    discard,
    dismissWarnings,
    initialize,
    edit,
  } = settingsStore();
  const values = { ...acknowledged?.values, ...pending };

  useEffect(() => {
    if (open) initialize(createSettingsDefaultValues());
  }, [open, initialize]);

  // Acknowledgements also arrive while the dialog is closed, including at startup.
  useEffect(() => {
    if (!acknowledged) return;
    applySettingsValues(acknowledged.values);
    onValuesChange?.(acknowledged.values);
  }, [acknowledged, onValuesChange]);

  const notice = error ? (
    <div role="alert" className="setting-desc">
      <span>
        {acknowledged
          ? 'Changes not saved. The previous settings still apply.'
          : 'Settings unavailable. Autosave is paused. Model requests require readable privacy settings.'}{' '}
        {error}{' '}
        {acknowledged && 'privacy.localOnly' in pending && (
          <strong>
            {acknowledged.values['privacy.localOnly']
              ? 'Local-only is still on. Model requests are blocked.'
              : 'Local-only is still off. Model requests may leave this device.'}
          </strong>
        )}
      </span>
      <button className="btn-action" onClick={retry}>
        Retry
      </button>
      {acknowledged && (
        <button className="btn-action" onClick={discard}>
          Discard pending changes
        </button>
      )}
    </div>
  ) : null;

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
    })).filter(
      (g) =>
        g.settings.length > 0 ||
        g.label.toLowerCase().includes(q) ||
        g.note?.toLowerCase().includes(q),
    );
  }, [query]);

  const shown = query.trim() ? groups : groups.filter((g) => g.group === activeGroup);

  if (!open)
    return notice || warnings.length ? (
      <div
        className="modal"
        style={{
          position: 'fixed',
          right: 12,
          bottom: 30,
          maxWidth: 440,
          zIndex: 500,
          padding: 12,
        }}
      >
        {notice || (
          <>
            <p role="alert">{warnings.join(' ')}</p>
            <button className="btn-action" onClick={dismissWarnings}>
              Dismiss warnings
            </button>
          </>
        )}
      </div>
    ) : null;

  return (
    <div className="modal-backdrop">
      <div
        className="modal settings-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-title"
        onKeyDown={(event) => {
          if (event.key !== 'Escape' || composingKey(event.nativeEvent) || event.defaultPrevented) return;
          // A model profile editor or confirmation is a separate modal inside Settings.
          if (event.target.closest('[aria-modal="true"]') !== event.currentTarget) return;
          event.preventDefault();
          event.stopPropagation();
          onClose();
        }}
        style={{ width: 'min(1080px, 96vw)', height: 'min(720px, 92vh)' }}
      >
        <div className="modal-head">
          <span className="ico">
            <Icon name="gear" size={18} />
          </span>
          <h2 id="settings-title">Settings</h2>
          <span className="sub" role="status">
            {phase === 'saving'
              ? 'Saving application settings…'
              : phase === 'ready'
                ? warnings.length
                  ? 'Application settings · review warnings'
                  : 'Application settings · saved on this device'
                : phase === 'error'
                  ? 'Application settings · unsaved'
                  : 'Loading application settings…'}
          </span>
          <div className="modal-head-search">
            <Icon name="search" size={12} />
            <input
              ref={searchRef}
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

        {(notice || warnings.length > 0) && (
          <div style={{ padding: '8px 16px' }}>
            {notice}
            {warnings.map((warning) => (
              <p className="setting-desc" role="alert" key={warning}>
                {warning}
              </p>
            ))}
          </div>
        )}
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
                  <span>Scope</span>
                  <span>This device</span>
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
                  {g.settings.length > 0 && (
                    <span className="settings-group-count">{g.settings.length}</span>
                  )}
                </header>
                {g.note && <p className="setting-desc">{g.note}</p>}
                {g.group === 'ai' && modelProfilesConfig && (
                  <ModelConnectionProfilesView {...modelProfilesConfig} />
                )}
                {acknowledged &&
                  g.settings.map((s) => (
                    <Setting
                      key={s.id}
                      s={s}
                      value={values[s.id]}
                      onChange={(v) => edit({ [s.id]: v })}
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
  tweaksFromSettings,
  updateStoredSettingsValues,
};
