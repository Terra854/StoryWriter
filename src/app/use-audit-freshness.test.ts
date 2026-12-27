/** Ensure a late evidence check cannot authorize actions in another document or interpretation. */
import { act, renderHook, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import type { ContinuityIssue } from '../features/continuity/continuity-audit.types';
import {
  validateContinuityIssue,
  validateContinuityIssues,
} from '../features/continuity/continuity-audit.api';
import { useAuditFreshness } from './use-audit-freshness';

vi.mock('../features/continuity/continuity-audit.api', () => ({
  validateContinuityIssue: vi.fn(),
  validateContinuityIssues: vi.fn(),
}));

it('blocks disputed evidence, edited support, and a late result after changing the audit', async () => {
  const issue = { id: 'a', verification: 'verified' } as ContinuityIssue;
  const disputed = { id: 'b', verification: 'disputed' } as ContinuityIssue;
  const documents = [{ storyId: 'a', documentId: 'intro', title: 'Intro', content: '' }];
  const validate = vi.mocked(validateContinuityIssue);
  validate.mockResolvedValue(true);
  const audit = { issues: [issue, disputed] };
  const { result, rerender } = renderHook(
    ({ snapshot }) => useAuditFreshness('project', snapshot, documents),
    { initialProps: { snapshot: audit } },
  );
  expect(await result.current.check([disputed])).toBe(false);
  await waitFor(() => expect(validate).toHaveBeenCalledWith('project', issue, documents));
  validate.mockResolvedValueOnce(false);
  await act(async () => {
    expect(await result.current.check([issue])).toBe(false);
  });
  expect(result.current.staleIssueIds).toContain('a');
  let resume!: (value: boolean) => void;
  validate.mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        resume = resolve;
      }),
  );
  const pending = result.current.check([issue]);
  rerender({ snapshot: { issues: [] } });
  resume(true);
  expect(await pending).toBe(false);
});

/** One expired dependency marks only its own finding and a later action performs another check. */
it('keeps overlapping evidence decisions separate in a batch', async () => {
  const issues = ['a', 'b'].map((id) => ({ id, verification: 'verified' }) as ContinuityIssue);
  const audit = { issues };
  const docs: never[] = [];
  const batch = vi.mocked(validateContinuityIssues).mockResolvedValue([true, false]);
  const { result } = renderHook(() => useAuditFreshness('book', audit, docs));
  await act(async () => {
    expect(await result.current.check(issues)).toBe(false);
  });
  expect(result.current.staleIssueIds).toEqual(['b']);
  expect(batch).toHaveBeenCalledWith('book', issues, docs);
  await act(async () => {
    await result.current.check(issues);
  });
  expect(batch).toHaveBeenCalledTimes(2);
});
