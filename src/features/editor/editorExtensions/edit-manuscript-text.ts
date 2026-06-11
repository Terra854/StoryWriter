/**
 * Implements Edit manuscript text behavior for the editor layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { markdown } from '@codemirror/lang-markdown';
import type { Extension } from '@codemirror/state';

/**
 * Performs the edit Manuscript Text Extensions operation used by the Edit manuscript text
 * workflow.
 */
export function editManuscriptTextExtensions(): Extension[] {
  return [markdown()];
}
