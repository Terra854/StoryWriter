/** Local compilation choices and the desktop's immutable review response. */
import type { WorkspaceDocument } from '../workspace/projectWorkspace.types';

/** Extensions are also the command's format identifiers. */
export const formats = {
  md: 'Markdown',
  txt: 'Plain text',
  docx: 'DOCX',
  epub: 'EPUB',
  pdf: 'PDF',
};
/** Only supported formats are selectable and can become a suggested extension. */
export type Format = keyof typeof formats;

/** A subset always refers to the exact saved chapter that supplied its scene boundaries. */
export interface ChapterChoice {
  document: WorkspaceDocument;
  included: boolean;
  subset: { version: string; scenes: number[]; total: number } | null;
}

/** Reusable presentation options deliberately exclude the destination and disclosure choices. */
export interface Layout {
  numbering: 'none' | 'arabic' | 'roman';
  start: number;
  show_titles: boolean;
  indent: boolean;
  spacing: number;
  separator: string;
  chapter_break: boolean;
  page_size: 'book' | 'a4' | 'letter';
  font_size: number;
  header: boolean;
}

/** Story-local metadata is the only source of a public byline. */
export interface Profile {
  title: string;
  byline: string;
  language: string;
  rights: string;
  dedication: string;
  front: string;
  back: string;
  layout: Layout;
  presets: { name: string; layout: Layout }[];
}

/** Save with the exact version returned by load or the most recent successful write. */
export interface SavedProfile {
  profile: Profile;
  version: string;
}

/** UTF-16 positions in the public proof, independent of the author's raw Markdown offsets. */
export interface ProofSpan {
  start: number;
  end: number;
  heading: number;
  bold: boolean;
  italic: boolean;
  strike: boolean;
  code: boolean;
}

/** The token points to short-lived, reviewed bytes, including the precise PDF shown in preview. */
export interface Review {
  token: string;
  /** Only the native public projection may supply a suggested file name. */
  public_title: string;
  styles: ProofSpan[];
  preview: string;
  pdf: string | null;
  warnings: string[];
  words: number;
  chapters: number;
}
