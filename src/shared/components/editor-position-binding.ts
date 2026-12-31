/** Bind lightweight local editor positions to the active project and its verified document. */
import { createContext, useContext, useMemo } from 'react';
import { EditorSelection, Transaction } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { positionKey, saveViewport, savedViewport } from './editor-position-storage';
import { documentTabId, worldEntryTabId } from '../../features/editor/multiple-document-tabs.store';
import type { OpenDocumentTab } from '../../features/editor/multiple-document-tabs.types';
import type { ProjectWorkspace } from '../../features/workspace/projectWorkspace.types';

/** Only the active workspace can opt an editor into local restoration. */
export interface Scope {
  workspace?: Pick<ProjectWorkspace, 'project_id' | 'resolved_root'> | null;
  tab?: OpenDocumentTab | null;
}

/** Editors outside a workspace have no position authority. */
export const PositionContext = createContext<Scope>({});

/** These fields are in-memory only. The lifetime key in editor-state-cache isolates live drafts. */
interface Owner {
  identity: string;
  clean: boolean;
}

/** Keep storage disconnected from unknown owners and from unsaved or unverified recovery text. */
export function usePositionOwner(
  documentKey: string | null | undefined,
  value: string,
): Owner | null {
  const { workspace, tab } = useContext(PositionContext);
  const project = workspace?.project_id;
  const root = workspace?.resolved_root;
  const version = tab?.diskVersion;
  const kind = tab?.kind;
  const verified = !!(
    tab &&
    tab.id === documentKey &&
    tab.content === value &&
    (kind === 'worldEntry'
      ? tab.entryId && tab.id === worldEntryTabId(tab.entryId)
      : tab.storyId && tab.documentId && tab.id === documentTabId(tab.storyId, tab.documentId))
  );
  const clean = !!(
    tab &&
    version &&
    !tab.dirty &&
    !tab.saving &&
    !tab.recoveryDisk &&
    !tab.mergeAncestor &&
    tab.content === tab.savedContent &&
    tab.title === tab.savedTitle
  );
  return useMemo(
    () =>
      project && root && verified
        ? { identity: JSON.stringify([project, root, kind, documentKey, version]), clean }
        : null,
    [project, root, verified, kind, documentKey, version, clean],
  );
}

/** Live positions accompany the exact source in the undo cache. Never serialize this tag. */
export interface LiveViewport {
  identity: string;
  top: number;
}

/** One binding per mounted editor document. A delayed digest cannot outlive an explicit jump,
 * an input event, a tab change, or a save that gave the document a new disk version. */
export class PositionBinding {
  private readonly paper: HTMLElement;
  private owner: Owner;
  private key: string | null = null;
  private ready: Promise<string | null>;
  private loading: boolean;
  private lastTop = 0;
  private changed = false;
  private applying = false;
  private timer: number | undefined;
  private frame: number | undefined;
  private clampedTop: number | undefined;
  private listening = true;

  constructor(
    private view: EditorView,
    owner: Owner,
    live?: LiveViewport,
  ) {
    this.owner = owner;
    this.loading = owner.clean && !live;
    this.paper = view.dom.closest<HTMLElement>('.paper-wrap') ?? view.scrollDOM;
    this.paper.scrollTop = live?.top ?? 0;
    this.lastTop = this.paper.scrollTop;
    this.paper.addEventListener('scroll', this.scrolled, { passive: true });
    window.addEventListener('pagehide', this.flush);
    window.addEventListener('blur', this.flush);
    document.addEventListener('visibilitychange', this.flush);
    this.ready = this.bindKey(owner, this.loading);
    if (live) this.restoreScroll(live.top);
  }

  /** A saved version change is a new destination for subsequent updates, not a navigation. */
  update(owner: Owner | null) {
    if (!owner || !owner.clean) {
      this.edited();
      if (owner) this.owner = owner;
      return;
    }
    if (this.owner.identity === owner.identity && this.owner.clean) return;
    this.cancelRestore();
    this.owner = owner;
    this.key = null;
    this.ready = this.bindKey(owner, false);
    this.moved();
  }

  /** A digest may resolve after this tab closed or acquired a different baseline. */
  private async bindKey(owner: Owner, restore: boolean) {
    if (!owner.clean) return null;
    const key = await positionKey(owner.identity);
    if (!key || !this.listening || this.owner !== owner) return key;
    this.key = key;
    if (!restore || !this.loading) return key;
    this.loading = false;
    const point = savedViewport(key, this.view.state.doc);
    if (!point) return key;
    this.applying = true;
    try {
      this.view.dispatch({
        selection: EditorSelection.single(point.anchor, point.head),
        annotations: Transaction.addToHistory.of(false),
      });
      this.restoreScroll(point.top);
    } finally {
      this.applying = false;
    }
    return key;
  }

  /** Initial layout may not yet expose the full virtual manuscript height. Retry once on the
   * next frame, but never pull the reader back after any intentional navigation. */
  private restoreScroll(top: number) {
    this.paper.scrollTop = top;
    const applied = this.paper.scrollTop;
    this.lastTop = applied;
    if (applied !== top) {
      this.clampedTop = applied;
      this.frame = window.requestAnimationFrame(() => {
        if (this.listening && this.paper.scrollTop === applied) {
          this.paper.scrollTop = top;
          this.lastTop = this.paper.scrollTop;
        }
        this.frame = undefined;
        this.clampedTop = undefined;
      });
    }
  }

  /** Explicit jumps and edits supersede any pending asynchronous viewport work. */
  cancelRestore() {
    this.loading = false;
    if (this.frame !== undefined) window.cancelAnimationFrame(this.frame);
    this.frame = undefined;
    this.clampedTop = undefined;
  }

  /** Invalidate storage synchronously, before the renderer receives a changed draft. */
  edited() {
    this.cancelRestore();
    this.changed = false;
    if (this.owner.clean) this.owner = { ...this.owner, clean: false };
    window.clearTimeout(this.timer);
  }

  /** Observe the scroll container directly because scroll is independent of cursor updates. */
  private scrolled = () => {
    this.lastTop = this.paper.scrollTop;
    // The first, estimated text height can clamp a long jump and fire scroll before the next
    // measurement. That physical reset is ours, whereas a different offset is user navigation.
    if (this.lastTop === this.clampedTop) return;
    // Switching away from a long tab may emit a delayed reset to zero on the new document.
    if (this.loading && this.paper.scrollTop === 0) return;
    this.moved();
  };

  /** Coalesce mouse drags, key repeats and scrolling. Dirty typing never schedules a write. */
  moved() {
    if (this.applying) return;
    this.cancelRestore();
    if (!this.owner.clean) return;
    this.changed = true;
    window.clearTimeout(this.timer);
    this.timer = window.setTimeout(this.flush, 200);
  }

  /** Capture coordinates while the outgoing view still belongs to this exact version. */
  private flush = () => {
    window.clearTimeout(this.timer);
    if (!this.changed || !this.owner.clean) return;
    this.changed = false;
    const { anchor, head } = this.view.state.selection.main;
    const point = {
      anchor,
      head,
      length: this.view.state.doc.length,
      top: Math.max(0, this.paper.isConnected ? this.paper.scrollTop : this.lastTop),
    };
    if (this.key) saveViewport(this.key, point);
    else
      void this.ready.then((key) => {
        if (key) saveViewport(key, point);
      });
  };

  /** Capture the outgoing paper's scroll before setState resets the shared viewport. */
  close(): LiveViewport | undefined {
    // StrictMode mounts twice. A mount abandoned before reading storage has no live location
    // to contribute and must not overwrite the real location with its provisional zeroes.
    const loading = this.loading;
    this.listening = false;
    this.cancelRestore();
    this.flush();
    this.paper.removeEventListener('scroll', this.scrolled);
    window.removeEventListener('pagehide', this.flush);
    window.removeEventListener('blur', this.flush);
    document.removeEventListener('visibilitychange', this.flush);
    return loading
      ? undefined
      : {
          identity: this.owner.identity,
          top: this.paper.isConnected ? this.paper.scrollTop : this.lastTop,
        };
  }
}
