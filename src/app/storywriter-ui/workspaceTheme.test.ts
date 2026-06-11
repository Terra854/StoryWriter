/**
 * Tests Workspace Theme behavior for the application shell feature. The cases describe the
 * expected contract for future changes to preserve.
 */
import { expect, it } from 'vitest';
import { readFileSync } from 'node:fs';

import { applyTweaks, PALETTE_OPTIONS, TWEAK_DEFAULTS } from './workspaceTheme';

/**
 * Covers the behavior where the app applies accent and right-panel palette variables together.
 */
it('applies accent and right-panel palette variables together', () => {
  applyTweaks({
    ...TWEAK_DEFAULTS,
    accent: ['#7aa9d6', '#a2c4e3'],
    palette: PALETTE_OPTIONS[3],
  });

  const style = document.documentElement.style;
  expect(style.getPropertyValue('--accent')).toBe('#7aa9d6');
  expect(style.getPropertyValue('--accent-soft')).toBe('rgba(122, 169, 214, 0.14)');
  expect(style.getPropertyValue('--accent-line')).toBe('rgba(122, 169, 214, 0.45)');
  expect(style.getPropertyValue('--context-bg')).toBe('#e8e3d4');
  expect(style.getPropertyValue('--context-surface')).toBe('#f1eee6');
  expect(style.getPropertyValue('--context-raised')).toBe('#e1dcce');
});

/**
 * Covers the behavior where the app keeps right-panel styles tied to theme variables instead of the default amber.
 */
it('keeps right-panel styles tied to theme variables instead of the default amber', () => {
  const css = readFileSync('src/app/theme.css', 'utf8');
  const rightPanelCss = css.slice(
    css.indexOf('/* Right context panel */'),
    css.indexOf('.model-profiles'),
  );

  expect(rightPanelCss).toContain('var(--context-bg)');
  expect(rightPanelCss).not.toMatch(
    /#d4a24c|#e0b056|rgba\(\s*212\s*,\s*162|rgba\(\s*218\s*,\s*168/,
  );
});
