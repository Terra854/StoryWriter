/**
 * Defines shared TypeScript data contracts for Timeline. These contracts keep feature stores,
 * APIs, and components aligned.
 */
export interface ProjectCalendar {
  era_name: string;
  year_prefix: string;
  year_suffix: string;
  present_year: number;
  month_names: string[];
  days_per_year: number;
  display_format: string;
}

/**
 * Describes the Timeline Event shape used by the Timeline workflow.
 */
export interface TimelineEvent {
  id: string;
  project_id: string;
  title: string;
  description: string;
  date_mode: 'exact' | 'approximate' | 'relative' | 'unknown' | string;
  year: number | null;
  relative_to_event_id?: string | null;
  tags: string[];
  created_at: string;
  updated_at: string;
}
