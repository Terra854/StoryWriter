/**
 * Tests Instruction packs behavior for the ai feature. The cases describe the expected
 * contract for future changes to preserve.
 */
/**
 * Covers the behavior where the app AI workflow frontend behavior for Instruction Packs.
 */
import { render, screen } from '@testing-library/react';
import { expect, it } from 'vitest';

import { InstructionPacksView } from './instruction-packs';
import { BUILT_IN_INSTRUCTION_PACKS, instructionPackSummary } from './instruction-packs.store';

/**
 * Covers the behavior where the app summarizes workflow-specific instruction packs.
 */
it('summarizes workflow-specific instruction packs', () => {
  expect(instructionPackSummary(BUILT_IN_INSTRUCTION_PACKS)).toBe(
    '9 workflow-specific instruction packs',
  );

  render(<InstructionPacksView />);

  expect(screen.getByText('Instruction packs')).toBeInTheDocument();
  expect(screen.getByText('9 workflow-specific instruction packs')).toBeInTheDocument();
  expect(screen.getByText('assistant_chat')).toBeInTheDocument();
});
