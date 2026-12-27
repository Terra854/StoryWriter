/** Bridge validated local passage references to the correct editor or structured record. */
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type Dispatch,
  type SetStateAction,
} from 'react';
import { validateStoryEvidence } from '../features/search/project-search.api';
import type { SearchLoadedDocument } from '../features/search/project-search.types';
import type { EvidenceAnchor } from '../features/search/story-memory.types';
import type { ManuscriptScrollTarget } from '../shared/components/ManuscriptEditor';
import { documentTabId, worldEntryTabId } from '../features/editor/multiple-document-tabs.store';

/** The shell controls panels. This hook controls the lifetime of a pending navigation request. */
interface Navigation {
  projectId: string;
  path: string;
  activeTab: string | null;
  metadata: object;
  timelineVisible: boolean;
  documents: SearchLoadedDocument[];
  openOwner: (anchor: EvidenceAnchor, current: () => boolean) => Promise<boolean>;
  onTimeline: () => void;
  onContext: () => void;
  setScroll: Dispatch<SetStateAction<ManuscriptScrollTarget | null>>;
  notify: (message: string) => void;
}

/** Never fall back to a chapter with the same slug in another story. */
function ownerTab(anchor: EvidenceAnchor) {
  const { source } = anchor;
  return source.kind === 'manuscript'
    ? documentTabId(source.story_id ?? '', source.document_id)
    : worldEntryTabId(source.document_id);
}

/** Re-read the exact version before navigation. A changed source can only be relocated for reading. */
export function useEvidenceNavigation(options: Navigation) {
  const [jump, setJump] = useState<{ anchor: EvidenceAnchor; metadata: object } | null>(null);
  const [source, setSource] = useState<{ anchor: EvidenceAnchor; path: string } | null>(null);
  const latest = useRef(options);
  const generation = useRef(0);
  const { activeTab, path, projectId, setScroll, notify } = options;
  useLayoutEffect(() => {
    latest.current = options;
  });
  useLayoutEffect(() => {
    const lifetime = generation;
    return () => {
      lifetime.current++;
    };
  }, [path]);
  const location = jump?.anchor;
  const focusAnchor =
    location &&
    location.source.project_id === projectId &&
    options.metadata === jump?.metadata &&
    (location.source.kind === 'timeline_event'
      ? options.timelineVisible
      : ownerTab(location) === activeTab)
      ? location
      : null;
  // Consume the navigation when leaving its owner so reopening a panel never replays it.
  if (jump && !focusAnchor) setJump(null);

  useEffect(() => {
    if (!focusAnchor || !['manuscript', 'world_entry'].includes(focusAnchor.source.kind)) return;
    const { start, end, quote, field } = focusAnchor;
    const onStale = () => notify('The passage changed. Refresh the results before opening it.');
    if (field === 'title') {
      const title =
        document.querySelector<InstanceType<typeof window.HTMLInputElement>>(
          '.functional-title-input',
        );
      if (
        !title ||
        title.value.slice(start, end) !== quote ||
        !title.value.slice(0, start).endsWith(focusAnchor.before) ||
        !title.value.slice(end).startsWith(focusAnchor.after)
      )
        return onStale();
      title.focus();
      title.setSelectionRange(start, end);
    } else if (field === 'body') {
      setScroll((old) => ({
        revision: (old?.revision ?? 0) + 1,
        position: start,
        evidence: {
          documentKey: ownerTab(focusAnchor),
          historyScopeKey: path,
          quote,
          before: focusAnchor.before,
          after: focusAnchor.after,
          onStale,
        },
      }));
    }
  }, [focusAnchor, path, setScroll, notify]);

  /** An intervening user action invalidates prior reads even when the requested text is identical. */
  const openCitation = async (anchor: EvidenceAnchor) => {
    const request = ++generation.current;
    const current = () =>
      request === generation.current &&
      latest.current.path === path &&
      latest.current.activeTab === activeTab &&
      latest.current.documents === options.documents &&
      latest.current.metadata === options.metadata;
    if (
      anchor.source.project_id !== projectId ||
      (anchor.source.kind === 'manuscript' && !anchor.source.story_id)
    ) {
      notify('This reference belongs to a different project or has no story. Refresh the results.');
      return;
    }
    try {
      const validation = await validateStoryEvidence(path, [anchor], [], options.documents);
      if (!current()) return;
      const result = validation.results[0];
      const resolved = result?.anchor;
      if (!resolved || !['current', 'relocated'].includes(result.status)) {
        notify(
          result?.status === 'ambiguous'
            ? 'The quote occurs in multiple places. Refresh the results and choose a passage.'
            : 'The source changed or is missing. Refresh the results before opening it.',
        );
        return;
      }
      if (resolved.source.kind === 'timeline_event') {
        options.onTimeline();
      } else {
        if (!(await options.openOwner(resolved, current)) || request !== generation.current) return;
        if (resolved.source.kind === 'world_fact' || !['body', 'title'].includes(resolved.field)) {
          options.onContext();
        }
      }
      // The author can opt in to attaching a verified quote to a later proposal.
      if (resolved.source.kind === 'manuscript' && resolved.field === 'body')
        setSource({ anchor: resolved, path });
      setJump({ anchor: { ...resolved }, metadata: options.metadata });
      if (result.status === 'relocated')
        notify('The passage moved. Its current location is selected.');
      return true;
    } catch {
      if (current()) notify('Could not verify the source. Refresh the results and try again.');
    }
  };
  return {
    focusAnchor,
    openCitation,
    sourceAnchor:
      source?.path === path && source.anchor.source.project_id === projectId ? source.anchor : null,
  };
}
