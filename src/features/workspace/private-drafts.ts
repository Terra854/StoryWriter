/** Project-session-only form drafts and leave guards. Nothing here enters saved project data,
 * manuscript recovery, model requests, or browser storage. */
import {
  createContext,
  useCallback,
  useContext,
  useId,
  useLayoutEffect,
  useState,
  useSyncExternalStore,
} from 'react';

/** One instance belongs to one opened project, even when reopening exactly the same folder. */
export class DraftSession {
  private entries = new Map<string, { label: string; value: unknown }>();
  private listeners = new Set<() => void>();
  private writes = 0;
  revision = 0;

  /** Invalidate a pending close decision when an existing modal form changes. */
  touch() {
    this.revision++;
  }

  /** Capture only form names in the close prompt, never private field values. */
  labels() {
    return Array.from(this.entries.values(), (entry) => entry.label);
  }

  /** A completion can arrive after an activity switch, so pending work outlives its form. */
  get saving() {
    return this.writes > 0;
  }

  /** Reserve synchronously before native dispatch and release exactly once in finally. */
  beginWrite() {
    this.writes++;
    this.revision++;
    let done = false;
    return () => {
      if (done) return;
      done = true;
      this.writes--;
      this.revision++;
    };
  }

  /** Keep subscriptions local to the mounted forms. Typing never rerenders the workspace. */
  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  /** The owner and form key determine the one type that can be stored in this slot. */
  read<T>(key: string): T | null {
    return (this.entries.get(key)?.value as T | undefined) ?? null;
  }

  /** Discard only the reviewed version. A delayed receipt cannot clear newer edits. */
  update<T>(key: string, label: string, value: T | null) {
    if (this.read(key) === value) return;
    if (value === null) this.entries.delete(key);
    else this.entries.set(key, { label, value });
    this.revision++;
    this.listeners.forEach((listener) => listener());
  }
}

/** Tests and independently rendered tools can use their own short-lived session. */
export const DraftSessionContext = createContext<DraftSession | null>(null);

/** The App supplies one shared instance, replaced only when opening or closing succeeds. */
export function useDraftSession() {
  const owner = useContext(DraftSessionContext);
  const [local] = useState(() => new DraftSession());
  return owner ?? local;
}

/** Park a form across unmounts under its qualified owner, and clear it on confirmed success. */
export function usePrivateDraft<T>(key: string, label: string) {
  const session = useDraftSession();
  const draft = useSyncExternalStore(session.subscribe, () => session.read<T>(key));
  const set = useCallback(
    (value: T | null) => session.update(key, label, value),
    [key, label, session],
  );
  const clear = useCallback(() => {
    if (session.read<T>(key) === draft) set(null);
  }, [session, key, draft, set]);
  return [draft, set, clear] as const;
}

/** A mounted modal already guards its own navigation. Register its pending decision with App
 * and recheck even keystrokes made during an asynchronous project switch. */
export function useSurfaceDraft(active: boolean, label: string) {
  const session = useDraftSession();
  const key = useId();
  useLayoutEffect(() => {
    if (!active) return;
    session.update(key, label, true);
    return () => session.update(key, label, null);
  }, [session, key, label, active]);
  return () => {
    if (active) session.touch();
  };
}
