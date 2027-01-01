/** Shell bindings for turning explicitly selected local observations into review tasks. */
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { SearchLoadedDocument } from '../search/project-search.types';
import type { EvidenceAnchor, SourceDependency } from '../search/story-memory.types';
import type { ProjectWorkspace } from '../workspace/projectWorkspace.types';
import type { ReviewLibrary } from './library';

/** Queue detail navigation opens the original project task, never a source rewrite. */
export interface QueueProps {
  library: ReviewLibrary;
  workspace: ProjectWorkspace;
  storyId?: string | null;
  loadedDocuments: SearchLoadedDocument[];
  onOpenItem: (id: string, storyId: string) => void;
  onOpenPlan?: (target: import('../planning/navigation').PlanningTarget) => void;
}

/** Only a confirmed import may use an open manuscript's save guard and complete draft. */
export interface ReviewImports extends QueueProps {
  tabs: OpenDocumentTab[];
}

/** Discard proposed edits, AI approval tickets and whole chapters before rendering the preview. */
export interface QueueCandidate {
  origin: 'craft' | 'continuity';
  originKey: string;
  title: string;
  body: string;
  category: string;
  provenance: string;
  /** Source ratings are independent of author-assigned task priority. */
  priority: 'normal';
  anchor: EvidenceAnchor;
  evidence: EvidenceAnchor[];
  dependencies: SourceDependency[];
}
