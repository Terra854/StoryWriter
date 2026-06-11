/**
 * Tests Focus mode behavior for the editor feature. The cases describe the expected contract
 * for future changes to preserve.
 */
/**
 * Covers the behavior where the app editor workflow frontend behavior for Focus Mode.
 */
import { expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { buildFocusModeState, focusModeFeedback } from './focus-mode.store';

/**
 * Covers the behavior where the app collapses nonessential panels while preserving editor availability.
 */
it('collapses nonessential panels while preserving editor availability', () => {
  const state = buildFocusModeState({
    enabled: true,
    projectOpen: true,
    activeDocument: true,
    layout: {
      sidebarVisible: true,
      contextVisible: true,
      contextRevealMode: true,
      rightPanelMode: 'assistant',
    },
  });

  expect(state).toMatchObject({
    enabled: true,
    sidebarVisible: false,
    contextVisible: false,
    contextRevealMode: false,
    editorAvailable: true,
    exitLabel: 'Exit focus mode',
  });
  expect(focusModeFeedback(state)).toBe('Focus mode enabled');
});

/**
 * Covers the behavior where the app keeps focus mode unavailable before a project is open.
 */
it('keeps focus mode unavailable before a project is open', () => {
  const state = buildFocusModeState({
    enabled: true,
    projectOpen: false,
    activeDocument: false,
    layout: {
      sidebarVisible: false,
      contextVisible: false,
      contextRevealMode: false,
      rightPanelMode: 'context',
    },
  });

  expect(state.enabled).toBe(false);
  expect(state.disabledReason).toBe('Open a project before using focus mode.');
  expect(focusModeFeedback(state)).toBe('Open a project before using focus mode.');
});

/**
 * Covers the behavior where the app keeps the menu bar interactive while focus mode is active.
 */
it('keeps the menu bar interactive while focus mode is active', () => {
  const css = readFileSync(join(process.cwd(), 'src/app/theme.css'), 'utf8');
  const mbarRule = css.match(/\.app\.focus-mode \.mbar\s*\{([^}]*)\}/);

  expect(css).not.toMatch(
    /\.app\.focus-mode \.mbar,\s*\.app\.focus-mode \.activity\s*\{[^}]*pointer-events:\s*none/s,
  );
  expect(mbarRule?.[1]).toContain('pointer-events: auto');
});
