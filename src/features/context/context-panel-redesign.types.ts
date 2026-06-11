/**
 * Defines TypeScript contracts for Context panel redesign. These shapes mirror backend
 * responses, project files, or shared UI state used by the context code.
 */
import type { ContextBudgetAwarenessResult } from './context-budget-awareness.types';

/**
 * Names the Derived Context Panel Mode contract so related code can share one typed shape.
 */
export type DerivedContextPanelMode = 'manuscript' | 'world_entry' | 'project';

/**
 * Describes the Derived Context Panel Item shape used by the Context panel redesign workflow.
 */
export interface DerivedContextPanelItem {
  id: string;
  title: string;
  subtitle?: string;
  detail?: string;
  icon?: string;
  accent?: string;
  entryId?: string;
  issueId?: string;
  documentKey?: string;
  severity?: 'High' | 'Warning' | 'Info' | string;
  selected?: boolean;
  actionLabel?: string;
}

/**
 * Describes the Derived Context Panel Section shape used by the Context panel redesign
 * workflow.
 */
export interface DerivedContextPanelSection {
  id: string;
  title: string;
  meta?: string;
  empty?: string;
  items: DerivedContextPanelItem[];
  budget?: ContextBudgetAwarenessResult | null;
}

/**
 * Describes the Derived Context Panel Model shape used by the Context panel redesign workflow.
 */
export interface DerivedContextPanelModel {
  mode: DerivedContextPanelMode;
  title: string;
  subtitle: string;
  hero: DerivedContextPanelItem;
  sections: DerivedContextPanelSection[];
}

/**
 * Describes the Derived Context Panel Actions shape used by the Context panel redesign
 * workflow.
 */
export interface DerivedContextPanelActions {
  onOpenWorldEntry?: (entryId: string) => void;
  onSetContextEntryPin?: (entryId: string, pinned: boolean) => void;
  onIgnoreAutomaticEntry?: (entryId: string) => void;
  onSelectContinuityIssue?: (issueId: string) => void;
}
