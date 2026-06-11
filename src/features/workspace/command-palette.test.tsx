/**
 * Tests Command palette behavior for the workspace feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app workspace shell frontend behavior for Command Palette.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { CommandPaletteView } from './command-palette';
import { buildCommandPaletteItems } from './command-palette.store';

/**
 * Covers the behavior where the app searches real commands and keeps disabled reasons visible.
 */
it('searches real commands and keeps disabled reasons visible', () => {
  const items = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: false,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 1,
  });

  render(<CommandPaletteView items={items} query="continue" />);

  expect(screen.getByLabelText('Command palette results')).toHaveTextContent(
    'Continue From Cursor',
  );
  expect(screen.getByText('Ctrl+Enter')).toBeInTheDocument();
  expect(screen.getByText('Continue From Cursor').parentElement).toHaveAttribute(
    'aria-disabled',
    'true',
  );
  expect(
    screen.getByText('Configure and validate a model profile before running AI commands.'),
  ).toBeInTheDocument();
});

/**
 * Covers the behavior where the app exposes formatting commands only when a document is open.
 */
it('exposes formatting commands only when a document is open', () => {
  const withDocument = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: true,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 1,
  });

  const bold = withDocument.find((item) => item.id === 'format.bold');
  expect(bold?.enabled).toBe(true);
  expect(bold?.action).toBe('format:bold');

  const withoutDocument = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: false,
    aiConfigured: true,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 0,
  });
  expect(withoutDocument.find((item) => item.id === 'format.bold')?.disabledReason).toBe(
    'Open a project document before using document commands.',
  );
});

/**
 * Covers the behavior where the app exposes focus mode only after a project is open.
 */
it('exposes focus mode only after a project is open', () => {
  const withProject = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: true,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 1,
  });

  expect(withProject.find((item) => item.id === 'view.focusMode')).toMatchObject({
    action: 'focusMode',
    enabled: true,
    shortcut: 'Ctrl+.',
  });
  expect(withProject.find((item) => item.id === 'view.resetPanels')).toMatchObject({
    action: 'resetWorkspacePanels',
    enabled: true,
  });

  const withoutProject = buildCommandPaletteItems({
    projectOpen: false,
    activeDocument: false,
    aiConfigured: true,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 0,
  });

  expect(withoutProject.find((item) => item.id === 'view.focusMode')?.disabledReason).toBe(
    'Open a project before changing workspace panels.',
  );
  expect(withoutProject.find((item) => item.id === 'view.resetPanels')?.disabledReason).toBe(
    'Open a project before changing workspace panels.',
  );
});

/**
 * Covers the behavior where the app keeps developer diagnostics out of the writer command palette.
 */
it('keeps developer diagnostics out of the writer command palette', () => {
  const items = buildCommandPaletteItems({
    projectOpen: true,
    activeDocument: true,
    aiConfigured: true,
    unsavedChanges: false,
    recentProjectCount: 0,
    alternateDocumentCount: 1,
  });

  expect(items.find((item) => item.id === 'ai.capabilities.check')).toBeUndefined();
  expect(items.find((item) => item.id === 'ai.instructions.view')).toBeUndefined();
  expect(items.find((item) => item.id === 'ai.responses.view')).toBeUndefined();
  expect(items.find((item) => item.id === 'ai.recovery.view')).toBeUndefined();
  expect(items.find((item) => item.id === 'stress.longFormGeneration')).toBeUndefined();
  expect(items.find((item) => item.id === 'stress.harnessObservability')).toBeUndefined();
  expect(items.find((item) => item.id === 'context.assembly.preview')).toBeUndefined();
});
