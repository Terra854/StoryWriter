/**
 * Owns client-side state transitions for Outline navigation. Views use this store so loading,
 * selection, and dirty-state decisions remain centralized.
 */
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
    items: enabled ? parseOutlineNavigationItems(input.content || '') : [],
  };
}

/**
 * Performs the parse Outline Navigation Items operation used by the Outline navigation
 * workflow.
 */
export function parseOutlineNavigationItems(content: string): OutlineNavigationItem[] {
  const items: OutlineNavigationItem[] = [];
  let position = 0;
  let sceneNumber = 0;
  let inCodeFence = false;

  for (const rawLine of splitLinesPreservingOffsets(content)) {
    const text = rawLine.text;
    const trimmed = text.trim();
    const leading = text.length - text.trimStart().length;

    if (/^```/.test(trimmed)) {
      inCodeFence = !inCodeFence;
      position += rawLine.lengthWithBreak;
      continue;
    }

    if (!inCodeFence && trimmed) {
      const heading = parseHeading(text);
      if (heading) {
        items.push({
          id: `heading-${rawLine.line}-${items.length}`,
          kind: 'heading',
          level: heading.level,
          title: heading.title,
          marker: `H${heading.level}`,
          line: rawLine.line,
          position: position + leading,
        });
      } else if (isSceneBreak(trimmed)) {
        sceneNumber += 1;
        items.push({
          id: `scene-${rawLine.line}-${items.length}`,
          kind: 'scene',
          level: 2,
          title: `Scene break ${sceneNumber}`,
          marker: 'SCN',
          line: rawLine.line,
          position: position + leading,
        });
      } else {
        const scene = parsePlainSceneMarker(trimmed);
        if (scene) {
          items.push({
            id: `scene-marker-${rawLine.line}-${items.length}`,
            kind: 'scene',
            level: 2,
            title: scene,
            marker: 'SCN',
            line: rawLine.line,
            position: position + leading,
          });
        }
      }
    }

    position += rawLine.lengthWithBreak;
  }

  return items;
}

/**
 * Performs the split Lines Preserving Offsets operation used by the Outline navigation
 * workflow.
 */
function splitLinesPreservingOffsets(content: string) {
  const lines: Array<{ text: string; line: number; lengthWithBreak: number }> = [];
  const parts = content.split('\n');
  for (let index = 0; index < parts.length; index += 1) {
    const text = parts[index];
    lines.push({
      text,
      line: index + 1,
      lengthWithBreak: text.length + (index < parts.length - 1 ? 1 : 0),
    });
  }
  return lines;
}

/**
 * Performs the parse Heading operation used by the Outline navigation workflow.
 */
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

/**
 * Performs the is Scene Break operation used by the Outline navigation workflow.
 */
function isSceneBreak(line: string): boolean {
  return /^-{3,}$/.test(line) || /^\*{3,}$/.test(line) || /^#{3,}$/.test(line);
}

/**
 * Performs the readable Inline Markdown operation used by the Outline navigation workflow.
 */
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
