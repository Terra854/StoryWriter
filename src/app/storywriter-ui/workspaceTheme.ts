/**
 * Implements Workspace Theme behavior for the application shell layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
/* eslint-disable */
// @ts-nocheck
const ACCENT_OPTIONS = [
  ['#d4a24c', '#e0b056'], // amber (writerly)
  ['#7aa9d6', '#a2c4e3'], // ink blue
  ['#9b8ad6', '#b4a4e3'], // violet
  ['#7fb798', '#a0cdb0'], // pine
  ['#d97a64', '#e29380'], // ember
];

/**
 * Stores the PALETTE OPTIONS value used by the Workspace Theme workflow.
 */
const PALETTE_OPTIONS = [
  ['#0d0e12', '#14161c', '#1a1d25', '#f5efe1'], // dark + paper (default)
  ['#0a0a0a', '#101010', '#161616', '#f3eee5'], // neutral graphite
  ['#0e1018', '#161a26', '#1d2230', '#eef0f8'], // ink+vellum
  ['#fafaf7', '#f1eee6', '#e8e3d4', '#fff8e8'], // full light
];

/**
 * Stores the TWEAK DEFAULTS value used by the Workspace Theme workflow.
 */
const TWEAK_DEFAULTS = /*EDITMODE-BEGIN*/ {
  accent: ['#d4a24c', '#e0b056'],
  palette: ['#0d0e12', '#14161c', '#1a1d25', '#f5efe1'],
  density: 'comfortable',
  showDiff: true,
  showWarn: true,
  proseFont: 'serif',
  uiScale: 100,
}; /*EDITMODE-END*/

/** Applies optional workspace theme tweaks without mutating the caller-owned theme object. */
function applyTweaks(t) {
  const r = document.documentElement.style;
  const accent = t.accent[0];
  r.setProperty('--accent', accent);
  r.setProperty('--accent-soft', hexToRgba(accent, 0.14));
  r.setProperty('--accent-line', hexToRgba(accent, 0.45));
  const [c0, c1, c2, paper] = t.palette;
  r.setProperty('--chrome-0', c0);
  r.setProperty('--chrome-1', c1);
  r.setProperty('--chrome-2', c2);
  r.setProperty('--chrome-3', lighten(c2, 6));
  r.setProperty('--chrome-4', lighten(c2, 12));
  r.setProperty('--chrome-5', lighten(c2, 20));
  r.setProperty('--border', lighten(c1, 8));
  r.setProperty('--border-soft', lighten(c1, 4));
  r.setProperty('--paper-bg', paper);
  r.setProperty('--paper-bg-edge', shade(paper, -4));
  r.setProperty('--paper-rule', shade(paper, -12));
  r.setProperty('--context-bg', c2);
  r.setProperty('--context-surface', c1);
  r.setProperty('--context-raised', lighten(c2, 6));
  // Flip chrome text colors when chrome is light (luminance > 0.6)
  const lum = luminance(c0);
  if (lum > 0.55) {
    r.setProperty('--text-hi', '#1a1a1a');
    r.setProperty('--text-md', '#3d3d3d');
    r.setProperty('--text-lo', '#4e4e53');
    r.setProperty('--text-mute', '#565660');
    r.setProperty('--border', shade(c1, -10));
    r.setProperty('--border-soft', shade(c1, -5));
    r.setProperty('--chrome-3', shade(c2, -3));
    r.setProperty('--chrome-4', shade(c2, -8));
    r.setProperty('--chrome-5', shade(c2, -14));
    r.setProperty('--context-bg', c2);
    r.setProperty('--context-surface', c1);
    r.setProperty('--context-raised', shade(c2, -3));
    document.documentElement.classList.add('light-chrome');
  } else {
    r.setProperty('--text-hi', '#e8eaf0');
    r.setProperty('--text-md', '#b6bccb');
    r.setProperty('--text-lo', '#a9b3c7');
    r.setProperty('--text-mute', '#9da7bb');
    document.documentElement.classList.remove('light-chrome');
  }
  // Density
  if (t.density === 'compact') {
    r.setProperty('--tab-h', '30px');
    r.setProperty('--status-h', '22px');
  } else if (t.density === 'spacious') {
    r.setProperty('--tab-h', '42px');
    r.setProperty('--status-h', '28px');
  } else {
    r.setProperty('--tab-h', '36px');
    r.setProperty('--status-h', '24px');
  }
  // Prose font
  if (t.proseFont === 'serif')
    r.setProperty(
      '--prose-font',
      "'Source Serif 4','Source Serif Pro','Iowan Old Style','Georgia',serif",
    );
  else if (t.proseFont === 'spectral') r.setProperty('--prose-font', "'Spectral','Georgia',serif");
  else if (t.proseFont === 'lora') r.setProperty('--prose-font', "'Lora','Georgia',serif");
  else if (t.proseFont === 'iowan')
    r.setProperty('--prose-font', "'Iowan Old Style','Georgia',serif");
  else if (t.proseFont === 'georgia') r.setProperty('--prose-font', "'Georgia',serif");
  else if (t.proseFont === 'humanist')
    r.setProperty('--prose-font', "'Spectral','Lora','Georgia',serif");
  else if (t.proseFont === 'sans') r.setProperty('--prose-font', "'Inter',system-ui,sans-serif");
  else if (t.proseFont === 'mono')
    r.setProperty('--prose-font', "'JetBrains Mono',ui-monospace,monospace");
  // Scale workspace chrome only. Manuscript typography has its own editor preferences.
  const scale = Number.isFinite(t.uiScale) ? Math.min(130, Math.max(85, t.uiScale)) / 100 : 1;
  r.setProperty('--ui-scale', String(scale));
  r.setProperty('font-size', 13 * scale + 'px');
}

/**
 * Performs the luminance operation used by the Workspace Theme workflow.
 */
function luminance(hex) {
  const c = hex.replace('#', '');
  const r = parseInt(c.slice(0, 2), 16) / 255;
  const g = parseInt(c.slice(2, 4), 16) / 255;
  const b = parseInt(c.slice(4, 6), 16) / 255;
  return 0.299 * r + 0.587 * g + 0.114 * b;
}
/**
 * Performs the lighten operation used by the Workspace Theme workflow.
 */
function lighten(hex, pct) {
  const c = hex.replace('#', '');
  const r = parseInt(c.slice(0, 2), 16),
    g = parseInt(c.slice(2, 4), 16),
    b = parseInt(c.slice(4, 6), 16);
  const f = pct / 100;
  const nr = Math.min(255, Math.round(r + (255 - r) * f));
  const ng = Math.min(255, Math.round(g + (255 - g) * f));
  const nb = Math.min(255, Math.round(b + (255 - b) * f));
  return `#${nr.toString(16).padStart(2, '0')}${ng.toString(16).padStart(2, '0')}${nb.toString(16).padStart(2, '0')}`;
}
/**
 * Performs the shade operation used by the Workspace Theme workflow.
 */
function shade(hex, pct) {
  const c = hex.replace('#', '');
  const r = parseInt(c.slice(0, 2), 16),
    g = parseInt(c.slice(2, 4), 16),
    b = parseInt(c.slice(4, 6), 16);
  const f = pct / 100;
  const nr = Math.max(0, Math.min(255, Math.round(r + (f > 0 ? 255 - r : r) * f)));
  const ng = Math.max(0, Math.min(255, Math.round(g + (f > 0 ? 255 - g : g) * f)));
  const nb = Math.max(0, Math.min(255, Math.round(b + (f > 0 ? 255 - b : b) * f)));
  return `#${nr.toString(16).padStart(2, '0')}${ng.toString(16).padStart(2, '0')}${nb.toString(16).padStart(2, '0')}`;
}

/**
 * Performs the hex To Rgba operation used by the Workspace Theme workflow.
 */
function hexToRgba(hex, alpha) {
  const c = hex.replace('#', '');
  const r = parseInt(c.slice(0, 2), 16);
  const g = parseInt(c.slice(2, 4), 16);
  const b = parseInt(c.slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

export { ACCENT_OPTIONS, PALETTE_OPTIONS, TWEAK_DEFAULTS, applyTweaks, luminance, lighten, shade };
