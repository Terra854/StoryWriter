/** Local reader feedback is reviewed as source-bound choices, never as manuscript edits. */

/** A saved destination and selected external file, scoped to one preview. */
export interface FeedbackSource {
  path: string;
  reviewer: string;
  story_id: string;
  document_id: string;
  disk_version: string;
}

/** Only checked identities cross the save boundary. Rust re-reads both sources under lock. */
export interface FeedbackImport {
  source: FeedbackSource;
  token: string;
  ids: string[];
}

/** A quote without a unique literal location can still be reviewed as a chapter note. */
export interface FeedbackRow {
  id: string;
  reviewer: string;
  note: string;
  quote: string;
  date: string | null;
  location: 'exact' | 'missing' | 'ambiguous' | 'chapter';
  start: number | null;
  duplicate: boolean;
}

/** Preview metadata is transient and does not grant permission to save. */
export interface FeedbackPreview {
  source: string;
  token: string;
  rows: FeedbackRow[];
  warnings: string[];
}
