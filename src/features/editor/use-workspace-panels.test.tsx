/** Exercise project isolation, bounded restoration, and temporary focus or narrow panel swaps. */
import { renderHook, act, cleanup } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { useWorkspacePanels } from './use-workspace-panels';

const owner = { project_id: 'book', root_path: 'alias', resolved_root: 'volume/book' };
const storageKey = 'storywriter.workspacePanels.v1';

/** Simulate the actual media queries used by both the shell and the resize handler. */
function resize(width: number) {
  vi.stubGlobal('matchMedia', (query: string) => ({
    matches: width <= Number(query.match(/(\d+)px/)?.[1]),
  }));
  act(() => {
    window.dispatchEvent(new window.Event('resize'));
  });
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  localStorage.removeItem(storageKey);
});

it('restores wide intent after narrow panel changes, focus, unmount, and switching projects', () => {
  resize(1440);
  const { result, rerender, unmount } = renderHook(
    ({ project, focus }) => useWorkspacePanels(project, true, focus),
    { initialProps: { project: owner, focus: false } },
  );
  act(() => result.current.setRightPanelMode('assistant'));
  const saved = localStorage.getItem(storageKey);
  expect(saved).toContain('assistant');
  resize(920);
  expect(result.current.contextVisible).toBe(false);
  act(() =>
    result.current.applyResponsivePanelState({
      ...result.current,
      sidebarVisible: false,
      contextVisible: true,
      contextRevealMode: true,
    }),
  );
  expect(result.current).toMatchObject({ sidebarVisible: false, contextVisible: true });
  rerender({ project: owner, focus: true });
  resize(1440);
  expect(result.current).toMatchObject({ sidebarVisible: false, contextVisible: false });
  expect(localStorage.getItem(storageKey)).toBe(saved);
  rerender({ project: owner, focus: false });
  expect(result.current).toMatchObject({
    sidebarVisible: true,
    contextVisible: true,
    rightPanelMode: 'assistant',
  });
  for (const project of [
    { ...owner, project_id: 'copy' },
    { ...owner, root_path: 'copy' },
    { ...owner, resolved_root: 'new root' },
  ]) {
    rerender({ project, focus: false });
    expect(result.current.rightPanelMode).toBe('context');
  }
  unmount();
  const restored = renderHook(() => useWorkspacePanels(owner, true, false));
  expect(restored.result.current.rightPanelMode).toBe('assistant');
  act(() => restored.result.current.resetPanelIntent());
  expect(restored.result.current.rightPanelMode).toBe('context');
  expect(localStorage.getItem(storageKey)).not.toContain('assistant');
});

it('validates each restored layout, bounds retention, and tolerates a blocked storage write', () => {
  resize(1440);
  const key = JSON.stringify(Object.values(owner));
  for (const raw of [
    'x'.repeat(65537),
    'invalid',
    JSON.stringify([
      [
        key,
        {
          rightPanelMode: 'assistant',
          sidebarVisible: false,
          contextVisible: 1,
          contextRevealMode: false,
        },
      ],
    ]),
  ]) {
    localStorage.setItem(storageKey, raw);
    const view = renderHook(() => useWorkspacePanels(owner, true, false));
    expect(view.result.current).toMatchObject({
      sidebarVisible: true,
      contextVisible: true,
      rightPanelMode: 'context',
    });
    view.unmount();
  }
  const { result, rerender } = renderHook((project) => useWorkspacePanels(project, true, false), {
    initialProps: owner,
  });
  for (let i = 0; i < 15; i++) {
    rerender({ ...owner, project_id: String(i) });
    act(() => result.current.setSidebarVisible(false));
  }
  expect(JSON.parse(localStorage.getItem(storageKey)!)).toHaveLength(12);
  vi.spyOn(window.Storage.prototype, 'setItem').mockImplementation(() => {
    throw new Error('Full');
  });
  act(() => result.current.setSidebarVisible(true));
  expect(result.current.sidebarVisible).toBe(true);
});

it('does not persist an unverified workspace or collapse the wide layout when opened small', () => {
  resize(800);
  const { result } = renderHook(() =>
    useWorkspacePanels({ ...owner, resolved_root: undefined }, true, false),
  );
  expect(result.current.contextVisible).toBe(false);
  resize(1280);
  expect(result.current.contextVisible).toBe(true);
  act(() => result.current.setContextVisible(false));
  expect(localStorage.getItem(storageKey)).toBeNull();
});
