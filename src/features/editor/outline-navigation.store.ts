/**
 * Owns client-side state transitions for Outline navigation. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
import { sceneRanges } from './scene-boundaries';
import type {
  OutlineNavigationBuildInput,
  OutlineNavigationItem,
  OutlineNavigationModel,
} from './outline-navigation.types';

/**
 * Performs the build Outline Navigation Model operation used by the Outline navigation
 * workflow.
 */
export function buildOutlineNavigationModel(
  input: OutlineNavigationBuildInput,
): OutlineNavigationModel {
  const enabled = input.enabled !== false;
  return {
    documentKey: input.documentKey ?? null,
    documentTitle: input.documentTitle?.trim() || 'Untitled document',
    enabled,
    ...(enabled ? parseOutline(input.content || '') : { items: [], scenes: [] }),
  };
}

/**
 * Performs the parse Outline Navigation Items operation used by the Outline navigation
 * workflow.
 */
export function parseOutlineNavigationItems(content: string): OutlineNavigationItem[] {
  return parseOutline(content).items;
}

/** Keep only the most recent raw source. Counts and navigation consume the
 * same immutable projection, including the original CRLF offsets. */
let latest:
  | { content: string; items: OutlineNavigationItem[]; scenes: ReturnType<typeof sceneRanges> }
  | undefined;

/** Build landmarks and actual passage ranges together in a single pass. */
export function parseOutline(content: string) {
  if (latest?.content === content) return { items: latest.items, scenes: latest.scenes };
  const items: OutlineNavigationItem[] = [];
  let sceneNumber = 0;
  const scenes = sceneRanges(content, (text, line, position, separator) => {
    const trimmed = text.trim();
    // Ordinary prose still contributes to its scene, but cannot produce a navigation item.
    if (!separator && !/^(?:#|scene|chapter)/i.test(trimmed)) return;
    const leading = text.length - text.trimStart().length;
    const heading = parseHeading(text);
    if (heading) {
      items.push({
        id: `heading-${line}-${items.length}`,
        kind: 'heading',
        level: heading.level,
        title: heading.title,
        marker: `H${heading.level}`,
        line: line,
        position: position + leading,
      });
    } else if (separator) {
      sceneNumber += 1;
      items.push({
        id: `scene-${line}-${items.length}`,
        kind: 'scene',
        level: 2,
        title: `Scene break ${sceneNumber}`,
        marker: 'SCN',
        line: line,
        position: position + leading,
      });
    } else {
      const scene = parsePlainSceneMarker(trimmed);
      if (scene) {
        items.push({
          id: `scene-marker-${line}-${items.length}`,
          kind: 'scene',
          level: 2,
          title: scene,
          marker: 'SCN',
          line: line,
          position: position + leading,
        });
      }
    }
  });
  latest = { content, items, scenes };
  return { items, scenes };
}

/** Parse a Markdown heading for the visible document outline. */
function parseHeading(line: string): { level: number; title: string } | null {
  const match = line.trimStart().match(/^(#{1,6})\s+(.+?)\s*$/);
  if (!match) return null;
  const title = readableInlineMarkdown(match[2].replace(/\s+#+\s*$/, '').trim());
  if (!title) return null;
  return { level: match[1].length, title };
}

/**
 * Performs the parse Plain Scene Marker operation used by the Outline navigation workflow.
 */
function parsePlainSceneMarker(line: string): string | null {
  const match = line.match(/^(scene|chapter)\s+([0-9ivxlcdm]+)(?:\s*[:.-]\s*(.+))?$/i);
  if (!match) return null;
  const label = [capitalize(match[1]), match[2], match[3]].filter(Boolean).join(' ');
  return readableInlineMarkdown(label);
}

/** Remove display markup from a navigation label. */
function readableInlineMarkdown(value: string): string {
  return value
    .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
    .replace(/(\*\*|__)(.*?)\1/g, '$2')
    .replace(/(\*|_)(.*?)\1/g, '$2')
    .replace(/~~(.*?)~~/g, '$1')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/\s+/g, ' ')
    .trim();
}

/**
 * Performs the capitalize operation used by the Outline navigation workflow.
 */
function capitalize(value: string): string {
  return value.slice(0, 1).toUpperCase() + value.slice(1).toLowerCase();
}

/**
 * Performs the outline Navigation Feedback operation used by the Outline navigation workflow.
 */
export function outlineNavigationFeedback(model: OutlineNavigationModel): string | null {
  if (!model.enabled) return 'Open a manuscript document before using outline navigation.';
  if (model.items.length === 0) {
    return 'Add headings or scene breaks to populate the manuscript outline.';
  }
  return null;
}
