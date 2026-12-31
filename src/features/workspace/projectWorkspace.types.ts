/**
 * Defines TypeScript contracts for Project Workspace. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
import type { EvidenceAnchor } from '../search/story-memory.types';

export interface WorkspaceStory {
  id: string;
  project_id: string;
  name: string;
  kind: string;
  status: string;
  logline: string;
  timeline_anchor: string | null;
  display_order: number;
}

/**
 * Describes the Workspace Document shape used by the Project Workspace workflow.
 */
export interface WorkspaceDocument {
  id: string;
  story_id: string;
  title: string;
  kind: string;
  status: string;
  content_path: string;
  metadata_path: string;
  display_order: number;
  word_count: number;
  scene_count: number;
  entity_links?: WorkspaceEntityLink[];
  pinned?: boolean;
  created_at: string;
  updated_at: string;
  last_saved_at: string | null;
}

/**
 * Describes the Workspace Entity Link shape used by the Project Workspace workflow.
 */
export interface WorkspaceEntityLink {
  /** Absent on byte-based legacy metadata until revalidated by the desktop. */
  anchor?: EvidenceAnchor | null;
  status?: string;
  id: string;
  document_id: string;
  entry_id: string;
  range_start: number;
  range_end: number;
  text: string;
}

/**
 * Describes the Workspace World Category shape used by the Project Workspace workflow.
 */
export interface WorkspaceWorldCategory {
  id: string;
  project_id: string;
  name: string;
  plural_name: string;
  icon_key: string;
  accent_color: string;
  display_order: number;
  default_open: boolean;
}

/**
 * Describes the Workspace World Entry shape used by the Project Workspace workflow.
 */
export interface WorkspaceWorldEntry {
  id: string;
  project_id: string;
  category_id: string;
  name: string;
  aliases: string[];
  status: string;
  summary: string;
  notes_path: string;
  pinned: boolean;
}

/**
 * Describes the Workspace Open Document Tab shape used by the Project Workspace workflow.
 */
export interface WorkspaceOpenDocumentTab {
  id: string;
  kind?: 'manuscript' | 'world_entry';
  story_id?: string;
  document_id?: string;
  entry_id?: string | null;
}

/**
 * Describes the Workspace Project Calendar shape used by the Project Workspace workflow.
 */
export interface WorkspaceProjectCalendar {
  era_name: string;
  year_prefix: string;
  year_suffix: string;
  present_year: number;
  month_names: string[];
  days_per_year: number;
  display_format: string;
}

/**
 * Describes the Workspace Timeline Event shape used by the Project Workspace workflow.
 */
export interface WorkspaceTimelineEvent {
  id: string;
  project_id: string;
  title: string;
  description: string;
  date_mode: 'exact' | 'approximate' | 'relative' | 'unknown' | string;
  year: number | null;
  time_order?: number | null;
  relative_to_event_id?: string | null;
  tags: string[];
  created_at: string;
  updated_at: string;
}

/**
 * Describes the Project Workspace shape used by the Project Workspace workflow.
 */
export interface ProjectWorkspace {
  /** Native canonical path pinned at open, independent of the selected path's spelling. */
  resolved_root?: string;
  project_id: string;
  project_name: string;
  root_path: string;
  active_story_id: string | null;
  active_document_id: string | null;
  active_tab_id?: string | null;
  open_tabs?: WorkspaceOpenDocumentTab[];
  tabs_initialized?: boolean;
  /** A session-only failure allows safe access to the rest of the project. */
  session_warning?: string | null;
  stories: WorkspaceStory[];
  documents: WorkspaceDocument[];
  world_categories?: WorkspaceWorldCategory[];
  /** Snapshot the category editor and new-entry form were opened against. */
  world_categories_version?: string;
  world_entries?: WorkspaceWorldEntry[];
  calendar?: WorkspaceProjectCalendar;
  /** Exact saved calendar bytes or the absence marker for an older project. */
  calendar_version?: string;
  timeline_events?: WorkspaceTimelineEvent[];
}

/**
 * Describes the Project Document Content shape used by the Project Workspace workflow.
 */
export interface ProjectDocumentContent {
  /** Renderer-only revision for replacing the editor after a confirmed external reload. */
  reloadEpoch?: number;
  disk_version?: string | null;
  story_id: string;
  document_id: string;
  title: string;
  content: string;
  word_count: number;
  scene_count: number;
  entity_links?: WorkspaceEntityLink[];
  last_saved_at: string | null;
}
