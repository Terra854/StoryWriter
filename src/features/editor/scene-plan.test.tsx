/** Scene and story date policy never interprets a relative offset as an absolute year. */
import { it, expect, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import { ScenePlanForm } from './scene-plan';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import { suggestScene } from './scene-defaults';
import { storyAnchorYear, sceneYear } from './scene-time';

it('resolves a legacy label only when unique and uses IDs after rename', () => {
  const flood = { id: 'f', title: 'Flood', year: 1200, date_mode: 'exact' };
  const events = [flood, { ...flood, id: 'other' }];
  expect(storyAnchorYear({ timeline_anchor: 'relative:Flood:5' }, [flood])).toBe(1205);
  expect(storyAnchorYear({ timeline_anchor: 'relative:Flood:5' }, events)).toBeNull();
  expect(storyAnchorYear({ timeline_anchor: 'event:f:5' }, [{ ...flood, title: 'Storm' }])).toBe(
    1205,
  );
  expect(sceneYear({ event: 'f', offset: -5 }, events)).toBe(1195);
  expect(sceneYear({ event: 'f', year: 1200 }, events)).toBeNull();
  expect(sceneYear({ event: 'f' }, [{ ...flood, relative_to_event_id: 'other' }])).toBeNull();
  expect(sceneYear({ event: 'f', time_order: 1 }, [{ ...flood, time_order: -1 }])).toBeNull();
  expect(sceneYear({ event: 'f', offset: -2147483649 }, events)).toBeNull();
  expect(sceneYear({ event: 'f', offset: 2 }, [{ ...flood, date_mode: 'approximate' }])).toBeNull();
  expect(sceneYear({ event: 'f', offset: 2 }, [])).toBeNull();
  expect(storyAnchorYear({ timeline_anchor: 'exact:12abc' }, events)).toBeNull();
});

/** Input is only a proposal until the author approves the separate review. */
it('proposes a private dated synopsis while retaining a missing viewpoint', () => {
  const submit = vi.fn();
  render(
    <ScenePlanForm
      workspace={{ world_entries: [] } as unknown as ProjectWorkspace}
      plan={{ pov: 'retired' }}
      onReview={submit}
      onCancel={vi.fn()}
      busy={false}
    />,
  );
  fireEvent.change(screen.getByLabelText('Scene year'), { target: { value: '1200' } });
  fireEvent.change(screen.getByLabelText('Private synopsis'), { target: { value: 'Secret' } });
  expect(submit).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole('button', { name: 'Review details' }));
  expect(submit).toHaveBeenCalledWith(
    expect.objectContaining({ notes: 'Secret', year: 1200, pov: 'retired' }),
  );
});

/** A selected flashback may use its year. A selection crossing the break is mixed. */
it('keeps the correct year and selection boundaries across Windows line endings', () => {
  const choices = [
    { index: 0, year: 1420 },
    { index: 1, year: 1205 },
  ];
  const body = 'Present\r\n---\r\nPast';
  const workspace = { world_entries: [], timeline_events: [] } as unknown as ProjectWorkspace;
  expect(
    suggestScene(choices, body, { selectionStart: 12, selectionEnd: 16 }, workspace),
  ).toMatchObject({
    mixed: true,
    selectionInside: true,
    policy: { mode: 'scene', cutoff: 1205 },
  });
  expect(
    suggestScene(choices, body, { selectionStart: 2, selectionEnd: 15 }, workspace),
  ).toMatchObject({ mixed: true, selectionInside: false });
  expect(suggestScene(choices, body, { offset: 9 }, workspace)?.policy).toBeNull();
});

/** A viewpoint from an unrelated folder or a repeated identity cannot supply a scene policy. */
it('withholds foreign and ambiguous viewpoints and offers existing references for repair', () => {
  const workspace = {
    project_id: 'owner',
    world_entries: [
      { id: 'actor', name: 'Foreign', project_id: 'other' },
      { id: 'twin', name: 'Twin 1', project_id: 'owner' },
      { id: 'twin', name: 'Twin 2', project_id: 'owner' },
    ],
  } as ProjectWorkspace;
  for (const pov of ['actor', 'twin']) {
    expect(
      suggestScene([{ index: 0, year: 1400, pov }], 'First', { offset: 1 }, workspace)?.policy,
    ).toBeNull();
  }
  render(
    <ScenePlanForm
      workspace={workspace}
      plan={{ pov: 'actor' }}
      busy={false}
      onReview={vi.fn()}
      onCancel={vi.fn()}
    />,
  );
  expect(screen.getByLabelText('Viewpoint')).toHaveDisplayValue('Missing entry (actor)');
  expect(screen.queryByText('Foreign · actor')).toBeNull();
  expect(screen.queryByText('Twin 1 · twin')).toBeNull();
});

/** Exact events can order a flashback; a scene can override that order, including with zero. */
it('inherits event order across year offsets and marks different orders in one year as mixed', () => {
  const scene = { index: 0, event: 'signal', offset: -1 };
  const workspace = {
    project_id: 'p',
    timeline_events: [
      { id: 'signal', project_id: 'p', year: 6, date_mode: 'exact', time_order: 9 },
    ],
  } as ProjectWorkspace;
  const text = 'Late\n---\nEarly';
  const choices = [scene, { index: 1, year: 5, time_order: 0 }];
  expect(suggestScene(choices, text, { offset: 0 }, workspace)).toMatchObject({
    mixed: true,
    policy: { cutoff: 5, cutoff_order: 9 },
  });
  expect(suggestScene(choices, text, { offset: text.length }, workspace)?.policy).toMatchObject({
    cutoff: 5,
    cutoff_order: 0,
  });
  expect(
    suggestScene([{ ...scene, time_order: 0 }], 'Early', { offset: 0 }, workspace)?.policy
      ?.cutoff_order,
  ).toBe(0);
  workspace.timeline_events![0].time_order = 4;
  expect(suggestScene(choices, text, { offset: 0 }, workspace)?.policy?.cutoff_order).toBe(4);
  workspace.timeline_events![0].date_mode = 'approximate';
  expect(suggestScene(choices, text, { offset: 0 }, workspace)?.policy).toBeNull();
  expect(suggestScene([{ index: 0, year: 5 }], 'Legacy', { offset: 0 }, workspace)?.policy).toEqual(
    { mode: 'scene', cutoff: 5, viewpoint_id: null },
  );
});

it('reviews a scene order of zero and clears it when the date becomes unknown', () => {
  const review = vi.fn();
  render(
    <ScenePlanForm
      workspace={{} as ProjectWorkspace}
      plan={{ year: 5 }}
      onReview={review}
      onCancel={vi.fn()}
      busy={false}
    />,
  );
  const order = screen.getByLabelText('Order within year');
  fireEvent.change(order, { target: { value: '0' } });
  fireEvent.click(screen.getByText('Review details'));
  expect(review).toHaveBeenLastCalledWith(expect.objectContaining({ year: 5, time_order: 0 }));
  fireEvent.change(screen.getByLabelText('Scene year'), { target: { value: '' } });
  expect(order).toBeDisabled();
  fireEvent.click(screen.getByText('Review details'));
  expect(review).toHaveBeenLastCalledWith(
    expect.objectContaining({ year: null, time_order: null }),
  );
});
