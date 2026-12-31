/** Shared offline destinations for the Help menu, quick links and command dispatch. */
export const guideTitles = {
  start: 'Getting started',
  accessibility: 'Accessibility basics',
  markdown: 'Markdown cheatsheet',
  mentions: 'World entry links',
  release: 'Release notes',
  issue: 'Report an issue',
  about: 'About StoryWriter',
};

/** A page can be opened without a project, model, or network connection. */
export type GuidePage = keyof typeof guideTitles;

/** Keep the original docs shortcut and refuse actions with no corresponding page. */
export function guidePageFor(action: string): GuidePage | null {
  if (action === 'help:docs') return 'start';
  if (!action.startsWith('help:')) return null;
  const key = action.slice('help:'.length);
  return Object.prototype.hasOwnProperty.call(guideTitles, key) ? (key as GuidePage) : null;
}
