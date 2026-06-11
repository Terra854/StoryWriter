/**
 * Defines TypeScript contracts for Formatted markdown editing. These shapes mirror backend
 * responses, project files, or shared UI state used by the editor code.
 */
export type MarkdownFormattingCommand =
  | 'heading1'
  | 'heading2'
  | 'heading3'
  | 'heading4'
  | 'heading5'
  | 'heading6'
  | 'heading'
  | 'bold'
  | 'italic'
  | 'strikethrough'
  | 'inlineCode'
  | 'bulletList'
  | 'orderedList'
  | 'taskList'
  | 'quote'
  | 'link'
  | 'codeBlock'
  | 'sceneBreak';

/**
 * Describes the Markdown Formatting Action shape used by the Formatted markdown editing
 * workflow.
 */
export interface MarkdownFormattingAction {
  id: MarkdownFormattingCommand;
  label: string;
  title: string;
}
