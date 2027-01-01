/** Coordinates one window's local AI previews and the exact requests they authorize. */
import type { SceneSuggestion } from '../editor/scene-defaults';
import { ModelServerQueue, type ServerSlot } from './model-server-queue';
import { invokeCommand } from '../../shared/api/tauriClient';
import type { ScenePolicy, SourceExcerpt, SourceKey } from '../search/story-memory.types';
import type { OpenDocumentTab } from '../editor/multiple-document-tabs.types';
import type { AskSelectionAttachment } from './assistant-chat.types';

/** UI workflows share disclosure and approval even though their wire requests differ. */
export type AiWorkflow = 'chat' | 'rewrite' | 'expand' | 'condense' | 'continue' | 'continuity';

/** A local renderer handle. Only explicit workflow fields cross the Tauri boundary. */
export interface AiApproval {
  writingGuides?: AiScope['writing_guides'];
  excerpt?: AiScope['selection_context'];
  /** Never dispatch an insertion after the editor moves or the source is replaced. */
  stillCurrent?: () => boolean;
  scene?: SceneSuggestion;
  session: AiOperationSession;
  key: string;
  profileId: string | null;
}

/** A preview only authorizes an exact versioned envelope issued by Rust. */
interface Execution {
  version: 1;
  operation_id: string;
  profile_id: string;
  preview_id: string;
  scope_revision: number;
  route: string;
}

/** Source summaries stay local until their scope is approved. */
export interface Source {
  source?: SourceKey;
  story_name?: string | null;
  story_id?: string | null;
  status?: string;
  pinned?: boolean;
  document_id: string;
  title: string;
  reason: string;
}

/** First rendered call for the chosen route. Later calls and retries have separate budgets. */
export interface PreviewBudget {
  input_tokens: number;
  output_tokens: number;
  margin: number;
  shortfall: number;
  estimated: boolean;
  phase?: 'chat' | 'contract' | 'sections' | 'continuity' | 'continuity_section'
    | 'continue' | 'rewrite' | 'expand' | 'condense';
  section_count?: number;
  target?: { title: string; story_id: string; document_id: string } | null;
  minimum_output?: number;
  preferred_output?: number;
  instruction_tokens?: number;
  omitted_history?: number;
  omitted_evidence?: number[];
}

/** Display only settings returned by the local planner, including effective overrides. */
interface Preview {
  /** The bounded subset of owners that can supply full text on a later model pass. */
  catalog?: Array<{
    story_id: string;
    document_id: string;
    document_type: string;
    title: string;
    status: string;
    kind?: string | null;
    pinned: boolean;
  }>;
  catalog_omitted?: number;
  history?: { role: string; text: string }[];
  creative?: {
    action: string;
    focus: string;
    reuse?: { label: string; text: string } | null;
  } | null;
  writing_guidance?: { text: string } | null;
  continuation?: { max_words: number; include_following: boolean } | null;
  execution: Execution;
  expires_in_ms: number;
  destination: string;
  model: string;
  context_limit: number;
  settings: Record<string, string | number | boolean | null>;
  evidence?: SourceExcerpt[];
  /** The selected string and the separately rendered active-document excerpt. */
  selection?: {
    selected: string;
    excerpt: string;
    before_bytes: number;
    after_bytes: number;
    needs_choice: boolean;
  } | null;
  active_text?: string | null;
  target_warning?: string | null;
  included: Source[];
  omitted: Source[];
  budget: PreviewBudget;
  direct_budget?: PreviewBudget | null;
  routes: string[];
  blockers: string[];
}

/** The automatic and direct requests can have different templates and response classes. */
export function firstRequestBudget(preview: Preview, route: string) {
  return route === 'direct' && preview.direct_budget ? preview.direct_budget : preview.budget;
}

/** Replacing scope always creates a new preview and revision. */
export interface AiScope {
  writing_guides?: { version: string; ids: string[] };
  /** Keep scene-only admission separate from author research and target size. */
  strict_scene?: boolean;
  /** For this approval, permit only learned facts alongside the active manuscript target. */
  confirmed_only?: boolean;
  /** Off for every new operation, including requests that can search the whole project. */
  allow_followups?: boolean;
  allow_full_target?: boolean;
  selection_context?: 'scene' | 'selection' | 'nearby';
  /** Include local meaning matches only within the approved source set. */
  semantic?: boolean;
  mode: 'active' | 'story' | 'selected' | 'project';
  source_keys: SourceKey[];
  pinned_sources: SourceKey[];
  excluded_sources: SourceKey[];
  temporal: ScenePolicy;
  document_ids: string[];
  revision: number;
}

/** The renderer's immutable wire snapshot, shared by prepare and dispatch. */
interface WireRequest extends Record<string, unknown> {
  selection_attachment?: {
    generation: number;
    scope: AskSelectionAttachment['scope'];
    start: number;
    end: number;
    text: string;
    project_id: string;
    story_id: string;
    document_id: string;
  };
  document_id: string;
  story_id: string;
  project_path: string;
  loaded_document?: DraftSnapshot | null;
  loaded_context_documents?: DraftSnapshot[];
}

/** Approval binds both identity and the authoritative visible version, including an empty body. */
interface DraftSnapshot {
  document_id: string;
  story_id: string;
  content: string;
  title: string;
  word_count: number;
  scene_count: number;
}

/** The dialog may remain open while refreshing or reporting a local planning error. */
interface Review {
  askSelection?: { scope: AskSelectionAttachment['scope']; question: string };
  direction?: string;
  scene?: SceneSuggestion;
  id: string;
  selectedRoute?: string;
  projectPath: string;
  targetId: string;
  targetStoryId: string;
  scope: AiScope;
  expiresAt: number;
  preview?: Preview;
  error?: string;
}

/** Callers can restore unsent text without adding fake messages to chat history. */
export class AiPreviewCancelled extends Error {
  constructor() {
    super('Preview cancelled. Nothing sent.');
  }
}

/** Retain callbacks only while this window owns a pending request. */
interface Pending {
  id: string;
  selectedRoute?: string;
  binding: AiApproval;
  /** Renderer-only siblings. Rebuild the scoped wire request from these on every renewal. */
  overlays: DraftSnapshot[];
  /** Approval may precede native listener registration. Until invoke starts, edits revoke it. */
  awaitingDispatch?: Review;
  /** Pending slots may be withdrawn immediately. In-flight slots release on native settlement. */
  slot?: ServerSlot;
  /** A same-text reload or reopen still retires the original approval. */
  targetVersion?: TabVersion;
  input: WireRequest;
  workflow: AiWorkflow;
  command: string;
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
}

/** Captures are explicit and temporary. The backend owns purge and expiry. */
export interface CaptureStatus {
  enabled: boolean;
  location: string;
  expires_at: number | null;
}

/** Only project-scoped controls can opt in or remove a diagnostic capture. */
export function manageCapture(projectPath: string, action: 'status' | 'enable' | 'purge') {
  return invokeCommand<CaptureStatus>('manage_ai_capture', {
    projectPath,
    action,
    ttlSeconds: 300,
  });
}

/** Native operation events are transient and never contain an actionable edit. */
interface AiOperationEvent {
  operation_id: string;
  session_id: string;
  target_id: string;
  sequence: number;
  phase: string;
  kind: 'started' | 'progress' | 'delta' | 'warning' | 'terminal';
  payload: {
    text?: string;
    status?: 'complete' | 'failed' | 'cancelled';
    progress?: { label?: string; status?: string };
    attempt_ordinal?: number;
    max_sends?: number;
  };
}

/** Keep provisional text outside saved conversation history and review state. */
export interface AiProgress {
  operationId: string;
  sessionId: string;
  targetId: string;
  storyId?: string;
  documentTitle?: string;
  waiting?: boolean;
  attempt?: number;
  maxSends?: number;
  stepLabel?: string;
  sequence: number;
  workflow: AiWorkflow;
  phase: string;
  text: string;
  warning: string;
  terminal: 'complete' | 'failed' | 'cancelled' | null;
}

/** Ignore duplicate, late and cross-session events even when document IDs are reused. */
export function acceptAiEvent(current: AiProgress, event: AiOperationEvent): AiProgress {
  if (
    current.terminal ||
    current.operationId !== event.operation_id ||
    current.sessionId !== event.session_id ||
    current.targetId !== event.target_id ||
    !Number.isSafeInteger(event.sequence) ||
    event.sequence <= current.sequence
  )
    return current;
  const terminal = event.kind === 'terminal' ? (event.payload?.status ?? 'failed') : null;
  const text = event.payload?.text ?? '';
  const ordinal = event.payload?.attempt_ordinal;
  if (ordinal !== undefined && (!Number.isSafeInteger(ordinal) || ordinal < (current.attempt ?? 0)))
    return current;
  const newAttempt = ordinal !== undefined && ordinal !== current.attempt;
  const label = event.payload?.progress?.label;
  const stepLabel = label || current.stepLabel;
  // Attempts may contain rejected prose. Never combine it with the next section or repair.
  const previous = newAttempt || event.payload?.progress?.status === 'running' ? '' : current.text;
  const draft = event.kind === 'delta' ? previous + text : previous;
  return {
    ...current,
    sequence: event.sequence,
    terminal,
    attempt: ordinal ?? current.attempt,
    maxSends: event.payload?.max_sends ?? current.maxSends,
    stepLabel,
    phase: terminal ? event.phase : stepLabel || event.phase,
    // A bounded tail is only for the provisional display. The native result remains intact.
    text: terminal ? '' : draft.slice(-32_768),
    warning: event.kind === 'warning' ? text : current.warning,
  };
}

/** Revocation is immediate in the UI. A separate acknowledgement confirms local backend Stop. */
export class AiOperationStopped extends Error {
  constructor() {
    super('AI operation stopped.');
  }
}

/** Native event subscriptions must be ready before dispatch to avoid dropping the first delta. */
async function listenForOperation(handler: (event: AiOperationEvent) => void) {
  if (!('__TAURI_INTERNALS__' in window)) return;
  const { listen } = await import('@tauri-apps/api/event');
  return listen<AiOperationEvent>('storywriter://ai-operation', (event) => handler(event.payload));
}

/** Stable tuple encoding avoids collisions between same-ID stories, fields and projects. */
export function sourceIdentity(source: SourceKey) {
  return JSON.stringify([source.project_id, source.kind, source.story_id, source.document_id]);
}

/** Ignore operation UUIDs, list ordering and renewal counters when comparing interpretations. */
function interpretation(scope: AiScope) {
  const sorted = (keys: SourceKey[]) => keys.map(sourceIdentity).sort();
  const { mode, cutoff, cutoff_order, viewpoint_id } = scope.temporal;
  return JSON.stringify([
    scope.mode,
    scope.semantic ?? false,
    scope.strict_scene ?? false,
    scope.confirmed_only ?? false,
    scope.allow_followups ?? false,
    scope.allow_full_target ?? false,
    scope.selection_context ?? 'scene',
    sorted(scope.source_keys),
    sorted(scope.pinned_sources),
    sorted(scope.excluded_sources),
    [...scope.document_ids].sort(),
    mode,
    cutoff ?? null,
    cutoff_order ?? null,
    viewpoint_id ?? null,
  ]);
}

/** A note, its facts and two same-slug chapters grant separate permissions. */
function matchesDraft(key: SourceKey, draft: DraftSnapshot) {
  if (key.document_id !== draft.document_id) return false;
  return draft.story_id === 'world-entry'
    ? key.kind === 'world_entry'
    : key.kind === 'manuscript' && key.story_id === draft.story_id;
}

/** Keep hidden draft bodies out of IPC. Rust independently resolves and authorizes the catalog. */
function permittedOverlays(overlays: DraftSnapshot[], input: WireRequest, scope: AiScope) {
  if (scope.confirmed_only) return [];
  return overlays.filter((draft) => {
    if (draft.story_id === input.story_id && draft.document_id === input.document_id) return false;
    if (scope.strict_scene && scope.temporal.mode === 'scene' && draft.story_id === 'world-entry')
      return false;
    if (scope.excluded_sources.some((key) => matchesDraft(key, draft))) return false;
    if (scope.mode === 'project') return true;
    if (scope.mode === 'story')
      return input.story_id !== 'world-entry' && draft.story_id === input.story_id;
    if (scope.mode !== 'selected') return false;
    return (
      scope.source_keys.some((key) => matchesDraft(key, draft)) ||
      scope.document_ids.includes(draft.document_id)
    );
  });
}

/** Re-read the latest tab projection, including intentionally empty titles and bodies. */
function draftFromTab(tab: OpenDocumentTab): DraftSnapshot {
  return {
    story_id: tab.kind === 'worldEntry' ? 'world-entry' : (tab.storyId ?? ''),
    document_id: (tab.kind === 'worldEntry' ? tab.entryId : tab.documentId) ?? '',
    title: tab.title,
    content: tab.content,
    word_count: tab.wordCount,
    scene_count: tab.sceneCount,
  };
}

/** An authorized source switching between a saved body and an open editor also needs new approval. */
function changedOverlays(task: Pending, review: Review) {
  const known =
    review.preview?.included.flatMap((item) => (item.source ? [item.source] : [])) ?? [];
  const visible = (draft: DraftSnapshot) =>
    !known.length || known.some((key) => matchesDraft(key, draft));
  const previous = (task.input.loaded_context_documents ?? []).filter(visible);
  const current = permittedOverlays(task.overlays, task.input, review.scope).filter(visible);
  return (
    previous.length !== current.length ||
    previous.some(
      (old) =>
        !current.some(
          (next) =>
            old.story_id === next.story_id &&
            old.document_id === next.document_id &&
            old.content === next.content &&
            old.title === next.title,
        ),
    )
  );
}

/** Track only editor identity counters between reconciliations, never unrelated draft text. */
type TabVersion = Pick<OpenDocumentTab, 'generation' | 'undoLifetime' | 'reloadEpoch'>;

/** A session owns one modal and independent dispatches for each open target. */
export class AiOperationSession {
  readonly id = window.crypto.randomUUID();
  private readonly pending = new Map<string, Pending>();
  private readonly servers = new ModelServerQueue();
  private readonly tabVersions = new Map<string, TabVersion>();
  private readonly listeners = new Set<() => void>();
  private review: Review | null = null;
  private interpretations = new Map<string, string>();
  private readonly interpretationListeners = new Set<() => void>();

  /** Keep snapshots referentially stable until an approved interpretation changes. */
  interpretationSnapshot = (): ReadonlyMap<string, string> => this.interpretations;

  /** Notify the shell separately from token progress and temporary previews. */
  interpretationSubscribe = (listener: () => void) => {
    this.interpretationListeners.add(listener);
    return () => {
      this.interpretationListeners.delete(listener);
    };
  };
  private progress = new Map<string, AiProgress>();

  /** Keep ordered text private between paints. Closing a task also revokes its pending callback. */
  private readonly queued = new Map<string, { progress: AiProgress; frame: number }>();

  /** Coalesce only provisional updates. Changes of phase, warnings and terminal events publish now. */
  private enqueue(key: string, next: AiProgress) {
    const pending = this.queued.get(key);
    if (pending) {
      pending.progress = next;
      return;
    }
    const entry = { progress: next, frame: 0 };
    this.queued.set(key, entry);
    entry.frame = window.requestAnimationFrame(() => {
      if (this.queued.get(key) !== entry) return;
      this.queued.delete(key);
      if (this.progress.get(key)?.operationId === entry.progress.operationId)
        this.publish(key, entry.progress);
    });
  }

  /** Subscribe to progress independently of modal state, with no per-token live announcement. */
  progressSnapshot = () => this.progress;

  /** Copy on update so React can select the owning tab without stale mutable state. */
  private publish(key: string, value?: AiProgress) {
    const pending = this.queued.get(key);
    if (pending) {
      this.queued.delete(key);
      window.cancelAnimationFrame(pending.frame);
    }
    this.progress = new Map(this.progress);
    if (value) this.progress.set(key, value);
    else this.progress.delete(key);
    this.listeners.forEach((listener) => listener());
  }

  /** Stop applies only to the current tab. Never infer that remote generation ended. */
  async stop(key: string) {
    const task = this.pending.get(key);
    return task ? this.cancel(task.id) : 'already_terminal';
  }

  /** Connect React without exposing callbacks or manuscript bodies to application state. */
  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };
  /** Snapshot identity changes only when an author-facing decision changes. */
  snapshot = () => this.review;

  /** Capture the active model choice at submission, before any asynchronous work. */
  bind(key: string, profileId: string | null, scene?: SceneSuggestion): AiApproval {
    return { session: this, key, profileId, scene };
  }

  /** Publish a fresh local decision, removing the preceding approval immediately. */
  private show(review: Review | null) {
    this.review = review;
    this.listeners.forEach((listener) => listener());
  }

  /** Reserve the target before issuing a UUID so concurrent submit cannot race preparation. */
  request<T>(
    binding: AiApproval,
    workflow: AiWorkflow,
    command: string,
    input: WireRequest,
  ): Promise<T> {
    if (!binding.key || this.review || this.pending.has(binding.key))
      return Promise.reject(new Error('Finish the pending AI request first.'));
    return new Promise<T>((resolve, reject) => {
      const task: Pending = {
        id: window.crypto.randomUUID(),
        binding,
        workflow,
        command,
        input,
        overlays: input.loaded_context_documents ?? [],
        targetVersion: this.tabVersions.get(JSON.stringify([input.story_id, input.document_id])),
        resolve: (value) => resolve(value as T),
        reject,
      };
      this.pending.set(binding.key, task);
      void this.prepare(task, {
        ...(binding.writingGuides ? { writing_guides: binding.writingGuides } : {}),
        ...(binding.excerpt ? { selection_context: binding.excerpt } : {}),
        mode: 'active',
        strict_scene: true,
        source_keys: [],
        pinned_sources: [],
        excluded_sources: [],
        temporal:
          binding.scene?.policy &&
          (!binding.scene.mixed || (input.selection && binding.scene.selectionInside))
            ? binding.scene.policy
            : { mode: 'research' },
        document_ids: [],
        revision: 1,
      });
    });
  }

  /** Late planning replies cannot replace a renewed preview or a different tab's approval. */
  private async prepare(task: Pending, scope: AiScope) {
    const id = task.id;
    const attachment = task.input.selection_attachment;
    if (attachment) {
      // Passage advice has one reviewed source. A broader choice from a previous chat
      // must not carry additional prose, writing samples or hidden overlays into this one.
      scope = {
        mode: 'active',
        source_keys: [],
        pinned_sources: [],
        excluded_sources: [],
        temporal: { mode: 'research' },
        document_ids: [],
        revision: scope.revision,
      };
    }
    // Strict dates apply to supporting records, not every sentence in a selection's scene.
    if (task.input.selection && !scope.selection_context) {
      scope = {
        ...scope,
        selection_context:
          task.workflow === 'continue' || (scope.strict_scene && scope.temporal.mode === 'scene')
            ? 'selection'
            : 'scene',
      };
    }
    // Never mutate a previously reviewed payload. A scope change creates a new local snapshot.
    task.input = {
      ...task.input,
      loaded_context_documents: permittedOverlays(task.overlays, task.input, scope),
    };
    const base = {
      askSelection: attachment
        ? { scope: attachment.scope, question: String(task.input.question) }
        : undefined,
      direction: typeof task.input.instruction === 'string' ? task.input.instruction : undefined,
      id,
      scene: task.binding.scene,
      selectedRoute: task.selectedRoute,
      projectPath: task.input.project_path,
      targetId: task.input.document_id,
      targetStoryId: task.input.story_id,
      scope,
      expiresAt: 0,
    };
    this.show(base);
    const start = window.performance.now();
    try {
      const preview = await invokeCommand<Preview>('prepare_ai_operation', {
        request: {
          operation_id: id,
          session_id: this.id,
          workflow: task.workflow,
          profile_id: task.binding.profileId,
          scope,
          input: task.input,
        },
      });
      if (this.review?.id !== id) return;
      // An older or incompatible native bridge may treat an attachment as ordinary chat.
      // Never expose approval for a missing selection or an expanded default excerpt.
      if (attachment) {
        const passage = preview.selection;
        const body = task.input.loaded_document?.content;
        if (
          !passage ||
          passage.selected !== attachment.text ||
          !body?.includes(passage.excerpt) ||
          !passage.excerpt.includes(attachment.text) ||
          (attachment.scope === 'selection' && passage.excerpt !== attachment.text) ||
          (attachment.scope === 'chapter' && passage.excerpt !== body) ||
          (passage.needs_choice && !preview.blockers.length)
        )
          throw new Error('Mismatched passage preview');
      }
      if (
        preview.execution.operation_id !== id ||
        preview.execution.scope_revision !== scope.revision ||
        (task.binding.profileId && preview.execution.profile_id !== task.binding.profileId) ||
        !Number.isFinite(preview.expires_in_ms)
      )
        throw new Error('Mismatched preview');
      this.show({ ...base, preview, expiresAt: start + Math.min(300000, preview.expires_in_ms) });
    } catch {
      if (this.review?.id === id)
        this.show({
          ...base,
          error: 'Cannot prepare this request. Check the source and model settings, then refresh.',
        });
    }
  }

  /** Find only a current operation. No stale callback can select a newer one by tab alone. */
  private find(id: string) {
    return [...this.pending.values()].find((task) => task.id === id);
  }

  /** An excerpt expansion creates a new request and a fresh native approval ticket. */
  refreshAskSelection(id: string, scope: AskSelectionAttachment['scope']) {
    const task = this.find(id);
    const attachment = task?.input.selection_attachment;
    if (!task || !attachment || this.review?.id !== id) return;
    task.input = { ...task.input, selection_attachment: { ...attachment, scope } };
    this.refresh(id, this.review.scope);
  }

  /** Never bundle a renewed approval with an automatic retry. */
  refresh(id: string, scope: AiScope) {
    const task = this.find(id);
    if (!task || this.review?.id !== id) return;
    void invokeCommand('cancel_ai_operation', { operationId: id }).catch(() => {});
    task.id = window.crypto.randomUUID();
    // A decision to include an uncertain chapter belongs to the reviewed time and viewpoint.
    const changed =
      JSON.stringify(scope.temporal) !== JSON.stringify(this.review.scope.temporal) ||
      !!scope.confirmed_only !== !!this.review.scope.confirmed_only ||
      scope.strict_scene !== this.review.scope.strict_scene;
    void this.prepare(task, {
      ...scope,
      // Applying research mode explicitly retires any previous viewpoint restriction.
      ...(scope.confirmed_only && scope.temporal.mode !== 'scene' ? { confirmed_only: false } : {}),
      // A change of owners, scope or time can widen the roster. Require a fresh opt-in.
      ...(scope.allow_followups &&
      (changed ||
        scope.mode !== this.review.scope.mode ||
        scope.source_keys !== this.review.scope.source_keys ||
        scope.pinned_sources !== this.review.scope.pinned_sources ||
        scope.excluded_sources !== this.review.scope.excluded_sources)
        ? { allow_followups: false }
        : {}),
      ...(changed ? { allow_full_target: false, selection_context: undefined } : {}),
      revision: scope.revision + 1,
    });
  }

  /** Preserve an explicit route across local refreshes without granting a new permission. */
  chooseRoute(id: string, route: string) {
    const task = this.find(id);
    if (!task || this.review?.id !== id || !this.review.preview?.routes.includes(route)) return;
    task.selectedRoute = route;
    this.show({ ...this.review, selectedRoute: route });
  }

  /** Consume the visible preview synchronously before starting the asynchronous send. */
  async approve(id: string, route: string) {
    const review = this.review;
    const task = this.find(id);
    if (
      !task ||
      review?.id !== id ||
      !review.preview ||
      window.performance.now() >= review.expiresAt ||
      review.preview.blockers.length ||
      (review.selectedRoute !== undefined && review.selectedRoute !== route) ||
      !review.preview.routes.includes(route)
    )
      return;
    const execution = { ...review.preview.execution, route };
    const budget = firstRequestBudget(review.preview, route);
    if (budget.phase && (budget.shortfall > 0 || !budget.output_tokens)) return;
    task.awaitingDispatch = review;
    const slot = this.servers.reserve(review.preview.destination, review.expiresAt);
    task.slot = slot;
    const key = task.binding.key;
    this.show(null);
    this.publish(key, {
      operationId: id,
      sessionId: this.id,
      targetId: task.input.document_id,
      storyId: task.input.story_id,
      documentTitle: task.input.loaded_document?.title,
      waiting: !!slot.waiting,
      sequence: -1,
      workflow: task.workflow,
      phase: slot.waiting ? 'Waiting for model server' : 'Starting',
      text: '',
      warning: '',
      terminal: null,
    });
    let unlisten: (() => void) | undefined;
    try {
      if (slot.waiting) {
        const outcome = await slot.waiting;
        if (this.find(id) !== task || outcome === 'cancelled') return;
        if (outcome === 'expired' || window.performance.now() >= review.expiresAt)
          throw new Error('Approval expired while waiting. Review the request again before sending.');
        const progress = this.progress.get(key);
        if (progress) this.publish(key, { ...progress, waiting: false, phase: 'Starting' });
      }
      unlisten = await listenForOperation((event) => {
        const current = this.queued.get(key)?.progress ?? this.progress.get(key);
        if (!current || this.find(id) !== task) return;
        const next = acceptAiEvent(current, event);
        if (next === current) return;
        if ((event.kind === 'delta' || event.kind === 'progress') && current.phase === next.phase)
          this.enqueue(key, next);
        else this.publish(key, next);
      });
      if (this.find(id) !== task) return;
      if (window.performance.now() >= review.expiresAt)
        throw new Error('Approval expired before dispatch. Review the request again before sending.');
      if (changedOverlays(task, review) || (task.binding.stillCurrent && !task.binding.stillCurrent()))
        throw new Error('The writing target changed. Start a new request at the intended passage.');
      // A withdrawn waiter must not invalidate a previous result's interpretation.
      const signature = interpretation(review.scope);
      if (this.interpretations.get(key) !== signature) {
        this.interpretations = new Map(this.interpretations).set(key, signature);
        this.interpretationListeners.forEach((listener) => listener());
      }
      if (this.find(id) !== task) return;
      task.awaitingDispatch = undefined;
      const result = await invokeCommand(task.command, { request: task.input, execution });
      if (this.find(id) !== task) return;
      const terminal = this.progress.get(key)?.terminal;
      if (terminal && terminal !== 'complete')
        throw new Error('The response did not complete. No edit was staged.');
      task.resolve(result);
    } catch (error) {
      if (this.find(id) !== task) return;
      // Rust can reject an approval just before disclosure, even if the UI timer had time left.
      if (/preview_expired|preview_invalid/.test(String(error)) && !this.review) {
        if (slot.waiting) {
          // A background tab must never reopen a stale dialog over another chapter.
          task.reject(new Error('Approval is no longer current. Review this request again.'));
        } else this.show({ ...review, expiresAt: 0 });
        return;
      }
      if (task.awaitingDispatch) {
        void invokeCommand('cancel_ai_operation', { operationId: id }).catch(() => {});
      }
      task.reject(error);
    } finally {
      slot.release();
      task.slot = undefined;
      unlisten?.();
      if (this.progress.get(key)?.operationId === id) this.publish(key);
      if (this.find(id) === task && this.snapshot()?.id !== id)
        this.pending.delete(task.binding.key);
    }
  }

  /** Unblock the UI immediately and invalidate this operation before contacting Rust. */
  async cancel(id: string) {
    const task = this.find(id);
    if (!task) return;
    const reviewing = this.review?.id === id;
    this.pending.delete(task.binding.key);
    // A dispatched request continues to own its slot until the IPC call settles.
    if (task.awaitingDispatch) task.slot?.release();
    if (reviewing) this.show(null);
    if (this.progress.has(task.binding.key)) this.publish(task.binding.key);
    task.reject(
      reviewing || task.awaitingDispatch ? new AiPreviewCancelled() : new AiOperationStopped(),
    );
    return invokeCommand<string>('cancel_ai_operation', { operationId: id }).catch(
      () => 'unconfirmed',
    );
  }

  /** Stop affected requests on tab close. A preview is invalid after its captured draft changes. */
  reconcile(tabs: OpenDocumentTab[], activeId?: string | null) {
    this.tabVersions.clear();
    for (const tab of tabs) {
      const story = tab.kind === 'worldEntry' ? 'world-entry' : tab.storyId;
      const key = JSON.stringify([story, tab.documentId ?? tab.entryId]);
      const { generation, undoLifetime, reloadEpoch } = tab;
      this.tabVersions.set(key, { generation, undoLifetime, reloadEpoch });
    }
    for (const task of this.pending.values()) {
      const tab = tabs.find(
        (tab) =>
          (tab.documentId ?? tab.entryId) === task.input.document_id &&
          (tab.kind === 'worldEntry' ? 'world-entry' : tab.storyId) === task.input.story_id,
      );
      const prior = task.targetVersion;
      if (
        !tab ||
        (prior && (prior.undoLifetime !== tab.undoLifetime || prior.reloadEpoch !== tab.reloadEpoch))
      ) {
        void this.cancel(task.id);
        continue;
      }
      task.overlays = tabs.filter((candidate) => candidate !== tab).map(draftFromTab);
      const review = this.review?.id === task.id ? this.review : task.awaitingDispatch;
      if (!review) continue;
      const target = task.input.loaded_document;
      const attachment = task.input.selection_attachment;
      if (
        tab.pendingClose ||
        (prior && prior.generation !== tab.generation) ||
        (attachment &&
          (attachment.generation !== tab.generation ||
            (activeId !== undefined && activeId !== tab.id) ||
            tab.content.slice(attachment.start, attachment.end) !== attachment.text)) ||
        (target && (target.content !== tab.content || target.title !== tab.title)) ||
        changedOverlays(task, review)
      ) {
        void this.cancel(task.id);
      }
    }
  }

  /** Never carry an approval into a new project or window. */
  dispose() {
    this.tabVersions.clear();
    for (const task of this.pending.values()) this.cancel(task.id);
    if (this.interpretations.size) {
      this.interpretations = new Map();
      this.interpretationListeners.forEach((listener) => listener());
    }
  }
}

/** All author-facing workflow APIs require an interactive approval handle. */
export function invokeReviewed<T>(
  approval: AiApproval | undefined,
  workflow: AiWorkflow,
  command: string,
  args: { request: WireRequest },
): Promise<T> {
  if (!approval) return Promise.reject(new Error('Review the AI request before sending.'));
  return approval.session.request<T>(approval, workflow, command, args.request);
}
