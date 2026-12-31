/** Run cold alias matching away from the editor, processing one saved chapter at a time. */
import type {
  ProjectDocumentContent,
  WorkspaceWorldEntry,
} from '../workspace/projectWorkspace.types';
import { usageInChapter } from './world-usage-index';

let catalog: WorkspaceWorldEntry[] = [];
let entryId = '';

/** One worker lives for one page and one owner, including on cancellation or project switch. */
type Message =
  | { catalog: WorkspaceWorldEntry[]; entryId: string }
  | { chapter: ProjectDocumentContent; storyName: string | null };
globalThis.onmessage = ({ data }: { data: Message }) => {
  if ('catalog' in data) {
    catalog = data.catalog;
    entryId = data.entryId;
    return;
  }
  void usageInChapter(catalog, entryId, data.chapter, data.storyName).then(
    (report) => globalThis.postMessage(report),
    () => globalThis.postMessage(null),
  );
};
