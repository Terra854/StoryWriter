/**
 * Renders the Model connection profiles interface for the ai feature. Components here
 * translate props and store state into author-facing controls.
 */
import { useEffect, useRef, useState } from 'react';

import { buildDestructiveActionConfirmation } from '../workspace/confirm-destructive-actions.store';
import { composingKey, useDialogFocus } from '../workspace/shortcut-boundary';

import {
  modelCapabilitySummary,
  modelCapabilityWarnings,
} from './model-capability-detection.store';
import { InstructionPacksView } from './instruction-packs';
import {
  createDefaultModelProfileDraft,
  draftFromProfile,
  modelProfileCanBeSaved,
  modelProfileStatusLabel,
  normalizeModelProfileDraft,
} from './model-connection-profiles.store';
import { ResponseRecoveryView } from './response-recovery';
import { StructuredResponsesView } from './structured-responses';
import type {
  ModelProfile,
  ModelProfileDraft,
  ModelProfileTestResult,
} from './model-connection-profiles.types';

/**
 * Describes the Model Connection Profiles View Props shape used by the Model connection
 * profiles workflow.
 */
interface ModelConnectionProfilesViewProps {
  profiles: ModelProfile[];
  /** A readiness link can focus this profile's Test button without initiating a request. */
  focusProfileId?: string | null;
  status?: string | null;
  error?: string | null;
  testResult?: ModelProfileTestResult | null;
  loading?: boolean;
  onSave: (draft: ModelProfileDraft) => void | Promise<void>;
  onDelete: (profileId: string) => void | Promise<void>;
  onTest: (profileId: string) => void | Promise<void>;
  onRefresh?: () => void | Promise<void>;
  onClearFeedback?: () => void;
}

/**
 * Names the Profile Form Mode contract so related code can share one typed shape.
 */
type ProfileFormMode = 'new' | 'edit';

/** Show migration failures alongside connection status, even when a test succeeded. */
function credentialStatus(profile: ModelProfile): string {
  switch (profile.credential_storage) {
    case 'native':
      return 'API key saved securely on this device';
    case 'session':
      return 'API key available for this session only';
    case 'migration_pending':
      return 'API key migration incomplete. Unlock secure storage or enter an API key for this session.';
    case 'unavailable':
      return 'API key storage unavailable. Unlock secure storage or enter an API key for this session.';
    default:
      return profile.has_credential ? 'API key configured' : 'No API key configured';
  }
}

/**
 * Renders or coordinates Model Connection Profiles View for the Model connection profiles UI
 * flow.
 */
export function ModelConnectionProfilesView({
  profiles,
  focusProfileId,
  status = null,
  error = null,
  testResult = null,
  loading = false,
  onSave,
  onDelete,
  onTest,
  onRefresh,
  onClearFeedback,
}: ModelConnectionProfilesViewProps) {
  const [draft, setDraft] = useState<ModelProfileDraft>(createDefaultModelProfileDraft);
  const [formMode, setFormMode] = useState<ProfileFormMode | null>(null);
  const [saving, setSaving] = useState(false);
  const [deletingProfileId, setDeletingProfileId] = useState<string | null>(null);
  const [pendingDeleteProfile, setPendingDeleteProfile] = useState<ModelProfile | null>(null);
  const formOpen = formMode !== null;
  const nameRef = useDialogFocus<globalThis.HTMLInputElement>(formOpen);
  const cancelRef = useDialogFocus<HTMLButtonElement>(!!pendingDeleteProfile);
  const requestedTest = useRef<HTMLButtonElement>(null);
  const focusAvailable = profiles.some((profile) => profile.id === focusProfileId);
  useEffect(() => {
    // Refreshes can replace the profile array. Only focus on entry or when the target appears.
    if (focusAvailable) requestedTest.current?.focus();
  }, [focusAvailable, focusProfileId]);
  const edited = profiles.find((profile) => profile.id === draft.id);
  const pendingMigration = edited?.credential_storage === 'migration_pending';
  const changedTarget =
    edited &&
    (normalizeModelProfileDraft(draft).model_service_address !==
      edited.model_service_address.replace(/\/+$/, '') ||
      draft.model_name.trim() !== edited.model_name);
  const requiresNewKeyChoice =
    (edited?.has_credential || edited?.credential_storage === 'unavailable') &&
    draft.credentialAction === 'keep' &&
    changedTarget;
  const canSave =
    modelProfileCanBeSaved(draft) &&
    !loading &&
    !requiresNewKeyChoice &&
    (!pendingMigration ||
      (draft.credentialAction === 'replace' && draft.sessionOnly && !changedTarget));
  const feedbackMessage = error?.trim() || status?.trim() || testResult?.message?.trim() || null;
  const feedbackClassName = error ? 'world-entry-error' : 'model-profile-status';
  const pendingDeleteProfileConfirmation = pendingDeleteProfile
    ? buildDestructiveActionConfirmation({
        type: 'deleteModelProfile',
        label: pendingDeleteProfile.name,
      })
    : null;

  useEffect(() => {
    void onRefresh?.();
    return () => {
      onClearFeedback?.();
    };
  }, [onClearFeedback, onRefresh]);

  const updateDraft = (edits: Partial<ModelProfileDraft>) => {
    setDraft((current) => ({ ...current, ...edits }));
  };
  const updateTemperatureDefaults = (edits: Partial<ModelProfileDraft['temperature_defaults']>) => {
    setDraft((current) => ({
      ...current,
      temperature_defaults: {
        ...current.temperature_defaults,
        ...edits,
      },
    }));
  };

  const openNewProfileForm = () => {
    setDraft(createDefaultModelProfileDraft());
    setFormMode('new');
  };

  const openEditProfileForm = (profile: ModelProfile) => {
    setDraft(draftFromProfile(profile));
    setFormMode('edit');
  };

  const closeProfileForm = () => {
    setDraft(createDefaultModelProfileDraft());
    setFormMode(null);
  };

  const requestDeleteProfile = (profile: ModelProfile) => {
    setPendingDeleteProfile(profile);
  };

  const confirmDeleteProfile = async () => {
    const profile = pendingDeleteProfile;
    if (!profile) return;
    setDeletingProfileId(profile.id);
    try {
      await onDelete(profile.id);
      if (draft.id === profile.id) {
        closeProfileForm();
      }
      setPendingDeleteProfile(null);
    } finally {
      setDeletingProfileId(null);
    }
  };

  const saveDraft = async () => {
    if (!canSave || saving) return;
    setSaving(true);
    try {
      const submission = normalizeModelProfileDraft(
        pendingMigration && edited
          ? {
              ...draftFromProfile(edited),
              credentialAction: 'replace',
              sessionOnly: true,
              api_key: draft.api_key,
            }
          : draft,
      );
      // Never retain the password across a failed save or a later endpoint change.
      updateDraft({ api_key: null });
      await onSave(submission);
      closeProfileForm();
    } catch {
      // Parent state owns the visible save error; keep the editor open for correction.
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="model-profiles">
      <header className="model-profiles-head">
        <div>
          <h4>Model profiles</h4>
          <p>Configure OpenAI-compatible local or hosted chat endpoints for writing workflows.</p>
        </div>
        <div className="model-profiles-head-actions">
          <span>{profiles.length} profiles</span>
          <button type="button" className="btn-primary" onClick={openNewProfileForm}>
            Add profile
          </button>
        </div>
      </header>

      {feedbackMessage && <div className={feedbackClassName}>{feedbackMessage}</div>}

      <div className="ai-harness-overview">
        <InstructionPacksView />
        <StructuredResponsesView />
        <ResponseRecoveryView />
      </div>

      <div className="model-profile-list">
        {profiles.length === 0 ? (
          <div className="assistant-empty">No model profiles yet.</div>
        ) : (
          profiles.map((profile) => {
            const warningReasons = modelCapabilityWarnings(profile);
            return (
              <article key={profile.id} className="model-profile-card">
                <div>
                  <strong>{profile.name}</strong>
                  <span>
                    {profile.model_name} · {profile.model_service_address}
                  </span>
                  <span className="model-profile-capabilities">
                    {modelCapabilitySummary(profile)}
                  </span>
                  <span>{credentialStatus(profile)}</span>
                  {profile.capability_notes?.length > 0 && (
                    <details className="model-profile-warning-details">
                      <summary>Capability evidence</summary>
                      <ul>
                        {profile.capability_notes.map((note, index) => (
                          <li key={index}>{note}</li>
                        ))}
                      </ul>
                    </details>
                  )}
                  {warningReasons.length > 0 && (
                    <details className="model-profile-warning-details">
                      <summary>
                        {warningReasons.length} capability warning
                        {warningReasons.length === 1 ? '' : 's'}
                      </summary>
                      <ul>
                        {warningReasons.map((warning) => (
                          <li key={warning}>{warning}</li>
                        ))}
                      </ul>
                    </details>
                  )}
                </div>
                <div className="model-profile-actions">
                  <span className="model-profile-chip">{modelProfileStatusLabel(profile)}</span>
                  <button
                    type="button"
                    className="btn-ghost"
                    ref={profile.id === focusProfileId ? requestedTest : undefined}
                    onClick={() => void onTest(profile.id)}
                    aria-label={`Test ${profile.name}`}
                  >
                    Test
                  </button>
                  <button
                    type="button"
                    className="btn-ghost"
                    onClick={() => openEditProfileForm(profile)}
                    aria-label={`Edit ${profile.name}`}
                  >
                    Edit
                  </button>
                  <button
                    type="button"
                    className="btn-ghost model-profile-delete"
                    onClick={() => requestDeleteProfile(profile)}
                    aria-label={`Delete ${profile.name}`}
                    disabled={deletingProfileId === profile.id}
                  >
                    Delete
                  </button>
                </div>
              </article>
            );
          })
        )}
      </div>

      {formOpen && (
        <div className="modal-backdrop model-profile-modal-backdrop">
          <section
            className="modal model-profile-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="model-profile-editor-title"
            onKeyDown={(event) => {
              if (event.key !== 'Escape' || composingKey(event.nativeEvent)) return;
              event.stopPropagation();
              event.preventDefault();
              if (!saving) closeProfileForm();
            }}
          >
            <header className="modal-head">
              <div>
                <h2 id="model-profile-editor-title">
                  {formMode === 'edit' ? 'Edit model profile' : 'New model profile'}
                </h2>
                <span className="sub">
                  {formMode === 'edit'
                    ? 'Update connection, context, and generation defaults.'
                    : 'Add a reusable endpoint and model for writing workflows.'}
                </span>
              </div>
              <button
                type="button"
                className="modal-x"
                onClick={closeProfileForm}
                title="Close model profile editor"
              >
                ×
              </button>
            </header>

            <div className="modal-body model-profile-form">
              {error && <p role="alert">{error}</p>}
              {pendingMigration && (
                <p>Until you unlock secure storage, you can only change the API key for this session.</p>
              )}
              <section className="model-profile-form-section">
                <header>
                  <h3>Connection</h3>
                  <p>OpenAI-compatible chat completion endpoint.</p>
                </header>
                <div className="model-profile-form-grid">
                  <label>
                    <span>Profile name</span>
                    <input
                      ref={nameRef}
                      aria-label="Profile name"
                      value={draft.name}
                      onChange={(event) => updateDraft({ name: event.target.value })}
                      placeholder="Local model"
                    />
                  </label>
                  <label>
                    <span>Endpoint URL</span>
                    <input
                      aria-label="Endpoint URL"
                      value={draft.model_service_address}
                      onChange={(event) =>
                        updateDraft({ model_service_address: event.target.value, api_key: null })
                      }
                      placeholder="http://localhost:1234/v1"
                    />
                  </label>
                  <label>
                    <span>Model name</span>
                    <input
                      aria-label="Model name"
                      value={draft.model_name}
                      onChange={(event) =>
                        updateDraft({ model_name: event.target.value, api_key: null })
                      }
                      placeholder="local-model"
                    />
                  </label>
                  <label>
                    <span>Request mode</span>
                    <div
                      className="model-profile-readonly-field"
                      aria-label="Request mode"
                      role="textbox"
                      aria-readonly="true"
                    >
                      Chat completions
                    </div>
                  </label>
                  <label>
                    <span>API key</span>
                    <select
                      aria-label="API key"
                      value={draft.credentialAction}
                      onChange={(event) =>
                        updateDraft({
                          credentialAction: event.target
                            .value as ModelProfileDraft['credentialAction'],
                          api_key: null,
                          sessionOnly: pendingMigration,
                        })
                      }
                    >
                      <option value="keep">
                        {edited?.has_credential ? 'Keep saved API key' : 'No API key'}
                      </option>
                      <option value="replace">Enter a new API key</option>
                      {edited && !pendingMigration && (
                        <option value="clear">Remove saved API key</option>
                      )}
                    </select>
                  </label>
                  {requiresNewKeyChoice && (
                    <p role="alert">
                      The destination changed. Enter a new API key or remove the saved API key before
                      saving.
                    </p>
                  )}
                  {draft.credentialAction === 'replace' && (
                    <>
                      <label>
                        <span>New API key</span>
                        <input
                          aria-label="New API key"
                          type="password"
                          autoComplete="new-password"
                          value={draft.api_key ?? ''}
                          onChange={(event) => updateDraft({ api_key: event.target.value })}
                        />
                      </label>
                      <label>
                        <input
                          type="checkbox"
                          checked={!!draft.sessionOnly}
                          disabled={pendingMigration}
                          onChange={(event) => updateDraft({ sessionOnly: event.target.checked })}
                        />
                        Use for this session only
                      </label>
                    </>
                  )}
                </div>
              </section>

              <section className="model-profile-form-section">
                <header>
                  <h3>Model behavior</h3>
                  <p>Defaults used by Assistant drafting, edits, audits, and probes.</p>
                </header>
                <div className="model-profile-form-grid compact model-profile-behavior-grid">
                  <label>
                    <span>Context limit</span>
                    <input
                      aria-label="Context limit"
                      type="number"
                      value={draft.context_limit}
                      min={1024}
                      step={1024}
                      onChange={(event) =>
                        updateDraft({ context_limit: Number(event.target.value) })
                      }
                    />
                  </label>
                  <label>
                    <span>Drafting temperature</span>
                    <input
                      aria-label="Drafting temperature"
                      type="number"
                      value={draft.temperature_defaults.drafting}
                      min={0}
                      max={2}
                      step={0.05}
                      onChange={(event) =>
                        updateTemperatureDefaults({ drafting: Number(event.target.value) })
                      }
                    />
                  </label>
                  <label>
                    <span>Editing temperature</span>
                    <input
                      aria-label="Editing temperature"
                      type="number"
                      value={draft.temperature_defaults.editing}
                      min={0}
                      max={2}
                      step={0.05}
                      onChange={(event) =>
                        updateTemperatureDefaults({ editing: Number(event.target.value) })
                      }
                    />
                  </label>
                  <label>
                    <span>Analysis temperature</span>
                    <input
                      aria-label="Analysis temperature"
                      type="number"
                      value={draft.temperature_defaults.analysis}
                      min={0}
                      max={2}
                      step={0.05}
                      onChange={(event) =>
                        updateTemperatureDefaults({ analysis: Number(event.target.value) })
                      }
                    />
                  </label>
                  <div className="model-profile-switch-grid">
                    <label className="model-profile-toggle-row">
                      <span>
                        JSON response format
                        <button
                          type="button"
                          className="model-profile-help"
                          aria-label="About JSON response format"
                          title="Adds OpenAI-compatible response_format=json_object to structured control requests. Disable this for endpoints that reject response_format; the app will still parse structured JSON from normal text."
                        >
                          ?
                        </button>
                      </span>
                      <input
                        aria-label="Use JSON response format"
                        type="checkbox"
                        checked={draft.supports_json_response_format}
                        onChange={(event) =>
                          updateDraft({
                            supports_json_response_format: event.target.checked,
                          })
                        }
                      />
                    </label>
                    <label className="model-profile-toggle-row">
                      <span>
                        Decompose large tasks
                        <button
                          type="button"
                          className="model-profile-help"
                          aria-label="About decomposed large tasks"
                          title="Routes large model tasks through smaller traceable phases for constrained/local models. Broad drafting rewrites currently use this route; large continuity audits and other high-context workflows are planned to use the same profile setting. Leave it off for stronger models that handle large direct requests well."
                        >
                          ?
                        </button>
                      </span>
                      <input
                        aria-label="Enable decomposed large tasks"
                        type="checkbox"
                        checked={draft.decomposition_enabled}
                        onChange={(event) =>
                          updateDraft({ decomposition_enabled: event.target.checked })
                        }
                      />
                    </label>
                  </div>
                </div>
              </section>
            </div>

            <footer className="modal-foot">
              <button type="button" className="btn-ghost" onClick={closeProfileForm}>
                Cancel
              </button>
              <button
                type="button"
                className="btn-primary"
                disabled={!canSave || saving}
                onClick={() => void saveDraft()}
              >
                {pendingMigration ? 'Use API key for this session' : 'Save profile'}
              </button>
            </footer>
          </section>
        </div>
      )}

      {pendingDeleteProfile && (
        <div className="modal-backdrop model-profile-modal-backdrop">
          <section
            className="modal model-profile-confirm-modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="model-profile-delete-title"
            onKeyDown={(event) => {
              if (event.key !== 'Escape' || composingKey(event.nativeEvent)) return;
              event.stopPropagation();
              event.preventDefault();
              if (!deletingProfileId) setPendingDeleteProfile(null);
            }}
          >
            <header className="modal-head">
              <div>
                <h2 id="model-profile-delete-title">{pendingDeleteProfileConfirmation?.title}</h2>
                <span className="sub">This removes the saved app-level endpoint profile.</span>
              </div>
              <button
                type="button"
                className="modal-x"
                ref={cancelRef}
                onClick={() => setPendingDeleteProfile(null)}
                title="Cancel delete"
                disabled={deletingProfileId === pendingDeleteProfile.id}
              >
                ×
              </button>
            </header>

            <div className="modal-body">
              <p className="delete-confirm-message">{pendingDeleteProfileConfirmation?.message}</p>
            </div>

            <footer className="modal-foot">
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setPendingDeleteProfile(null)}
                disabled={deletingProfileId === pendingDeleteProfile.id}
              >
                {pendingDeleteProfileConfirmation?.cancelLabel || 'Cancel'}
              </button>
              <button
                type="button"
                className="btn-danger"
                onClick={() => void confirmDeleteProfile()}
                disabled={deletingProfileId === pendingDeleteProfile.id}
              >
                {deletingProfileId === pendingDeleteProfile.id
                  ? 'Deleting...'
                  : pendingDeleteProfileConfirmation?.confirmLabel || 'Delete profile'}
              </button>
            </footer>
          </section>
        </div>
      )}
    </div>
  );
}
