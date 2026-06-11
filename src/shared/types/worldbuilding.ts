/**
 * Defines shared TypeScript data contracts for Worldbuilding. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface WorldCategory {
  id: string;
  name: string;
  pluralName: string;
  iconKey: string;
  accentColor: string;
  displayOrder: number;
  defaultOpen: boolean;
}

/**
 * Describes the World Entry shape used by the Worldbuilding workflow.
 */
export interface WorldEntry {
  id: string;
  categoryId: string;
  name: string;
  aliases: string[];
  status: string;
  summary: string;
  notesPath: string;
  pinned: boolean;
}

/**
 * Describes the World Fact shape used by the Worldbuilding workflow.
 */
export interface WorldFact {
  id: string;
  entryId: string;
  predicate: string;
  value: string;
  source: string;
  status: string;
  validFrom?: number | null;
  validTo?: number | null;
  confidence: number;
}
