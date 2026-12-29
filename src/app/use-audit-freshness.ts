/** Keep review actions bound to the exact audit and all supporting open or saved fields. */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import {
  validateContinuityIssue,
  validateContinuityIssues,
} from '../features/continuity/continuity-audit.api';
import type { ContinuityIssue } from '../features/continuity/continuity-audit.types';
import { hasContinuityProof } from '../features/continuity/continuity-proof';
import type { SearchLoadedDocument } from '../features/search/project-search.types';

/** Recheck after edits and window focus, and always check again before a decision or edit. */
export function useAuditFreshness(
  path: string,
  audit: { issues?: ContinuityIssue[] } | null,
  documents: SearchLoadedDocument[],
  metadata?: object,
) {
  const [outdated, setOutdated] = useState<Set<ContinuityIssue>>(new Set());
  const staleIssueIds = useMemo(
    () => (audit?.issues ?? []).filter((issue) => outdated.has(issue)).map((issue) => issue.id),
    [audit, outdated],
  );
  const current = useRef({ path, audit, documents, metadata });
  useLayoutEffect(() => {
    current.current = { path, audit, documents, metadata };
  }, [path, audit, documents, metadata]);
  const check = useCallback(
    async (issues: ContinuityIssue[]) => {
      if (
        !audit ||
        !issues.length ||
        issues.some((issue) => !hasContinuityProof(issue) || !audit.issues?.includes(issue))
      )
        return false;
      const valid =
        issues.length === 1
          ? [await validateContinuityIssue(path, issues[0], documents).catch(() => false)]
          : await validateContinuityIssues(path, issues, documents).catch(() => []);
      const latest = current.current;
      if (
        latest.path !== path ||
        latest.audit !== audit ||
        latest.documents !== documents ||
        latest.metadata !== metadata
      )
        return false;
      const stale = issues.filter((_, index) => !valid[index]);
      if (stale.length)
        setOutdated(
          (previous) =>
            new Set([...(audit.issues ?? []).filter((issue) => previous.has(issue)), ...stale]),
        );
      return !stale.length;
    },
    [audit, documents, metadata, path],
  );

  useEffect(() => {
    // Location-only findings remain visible without a decision or a freshness check.
    const verified = audit?.issues?.filter(hasContinuityProof);
    if (!verified?.length) return;
    // Avoid launching projection reads for each keystroke. Action checks never debounce.
    const refresh = () => {
      void check(verified);
    };
    const timer = window.setTimeout(refresh, 180);
    window.addEventListener('focus', refresh);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener('focus', refresh);
    };
  }, [audit, check]);
  return { staleIssueIds, check };
}
