//! Desktop boundary for reviewed, cancellable file exchange and book publication.
use crate::models::import_export::{
    ExportProjectContentRequest, ExportProjectContentResponse, ImportCleanProjectContentRequest,
    ImportCleanProjectContentResponse,
};
use crate::services::import_export::{compiler, editable, intake, profiles, project_content, Job};
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, LazyLock, Mutex,
};
use std::time::{Duration, Instant};
use tauri::{Emitter, WebviewWindow};

/// Preserve the existing command inventory probe.
#[tauri::command]
pub fn import_export_command_status() -> &'static str {
    "import/export commands registered"
}

/// In-process compatibility callers cannot bypass the desktop review via IPC.
pub fn export_project_content(
    request: ExportProjectContentRequest,
) -> Result<ExportProjectContentResponse, String> {
    project_content::export_project_content(request)
}

/// Preserve the Rust caller contract for automated and offline service consumers.
pub fn import_clean_project_content(
    request: ImportCleanProjectContentRequest,
) -> Result<ImportCleanProjectContentResponse, String> {
    project_content::import_clean_project_content(request)
}

/// Each desktop window can cancel only its own active operation.
type Jobs = HashMap<(String, String), Arc<AtomicBool>>;
static JOBS: LazyLock<Mutex<Jobs>> = LazyLock::new(Default::default);

/// Stop before the next checkpoint. Already committed import receipts remain valid.
#[tauri::command]
pub fn cancel_publishing_job(window: WebviewWindow, job_id: String) {
    if let Ok(active) = JOBS.lock() {
        if let Some(flag) = active.get(&(window.label().into(), job_id)) {
            flag.store(true, Ordering::Release);
        }
    }
}

/// Move disk reads, rendering and writes off the UI thread. Rate-limit repeated progress
/// within each phase so thousands of small chapters do not flood the desktop event queue.
async fn run<T: Send + 'static>(
    window: WebviewWindow,
    job_id: String,
    work: impl FnOnce(&Job) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let key = (window.label().to_owned(), job_id.clone());
    let stopped = Arc::new(AtomicBool::new(false));
    {
        let mut active = JOBS.lock().map_err(|_| "Publishing is unavailable.")?;
        if job_id.is_empty() || job_id.len() > 128 || active.contains_key(&key) || active.len() >= 8
        {
            return Err("An operation is already running. Try again shortly.".into());
        }
        active.insert(key.clone(), stopped.clone());
    }
    let phase = Mutex::new((String::new(), Instant::now()));
    let job = Job {
        stopped,
        report: Some(Arc::new(move |message, done, total| {
            if let Ok(mut last) = phase.lock() {
                if last.0 == message
                    && done != total
                    && last.1.elapsed() < Duration::from_millis(80)
                {
                    return;
                }
                *last = (message.into(), Instant::now());
                let _ = window.emit_to(
                    window.label(),
                    "publishing-progress",
                    serde_json::json!({
                        "job_id":job_id,"message":message,"done":done,"total":total
                    }),
                );
            }
        })),
    };
    let result = super::project::project_io(move || work(&job)).await;
    if let Ok(mut active) = JOBS.lock() {
        active.remove(&key);
    }
    result
}

/// Render a private artifact and return the exact reviewed content.
#[tauri::command]
pub async fn review_manuscript(
    window: WebviewWindow,
    job_id: String,
    request: compiler::Request,
) -> Result<compiler::Review, String> {
    run(window, job_id, move |job| compiler::review(request, job)).await
}

/// Recheck the source versions before publishing the reviewed artifact.
#[tauri::command]
pub async fn publish_manuscript(
    window: WebviewWindow,
    job_id: String,
    request: compiler::Destination,
) -> Result<compiler::Published, String> {
    run(window, job_id, move |job| compiler::publish(request, job)).await
}

/// Inspect the exact editable inventory and any omitted assets.
#[tauri::command]
pub async fn review_editable_export(
    window: WebviewWindow,
    job_id: String,
    request: editable::Request,
) -> Result<editable::Review, String> {
    run(window, job_id, move |job| editable::review(request, job)).await
}

/// Publish a verified, isolated package into a new folder.
#[tauri::command]
pub async fn apply_editable_export(
    window: WebviewWindow,
    job_id: String,
    request: editable::ApplyRequest,
) -> Result<ExportProjectContentResponse, String> {
    let base = registry(&window)?;
    run(window, job_id, move |job| editable::apply_tracked(request, job, Some(&base))).await
}

/// Store private stage receipts alongside other device-local recovery records.
fn registry(window: &WebviewWindow) -> Result<std::path::PathBuf, String> {
    use tauri::Manager;
    let base = match std::env::var_os("STORYWRITER_APP_DATA_DIR").filter(|s| !s.is_empty()) {
        Some(root) => std::path::PathBuf::from(root),
        None => window
            .path()
            .app_local_data_dir()
            .map_err(|_| "Cannot locate export recovery storage.")?,
    };
    Ok(base.join("editable-export-recovery"))
}

/// Inspect abandoned exports, or remove a single unchanged, explicitly reviewed stage.
#[tauri::command]
pub async fn interrupted_exports(
    window: WebviewWindow,
    job_id: String,
    request: editable::interrupted::Request,
) -> Result<Vec<editable::interrupted::Review>, String> {
    let base = registry(&window)?;
    run(window, job_id, move |job| editable::interrupted::review(&base, request, job)).await
}

/// Inspect local sources and past receipt state without creating project items.
#[tauri::command]
pub async fn review_content_import(
    window: WebviewWindow,
    job_id: String,
    request: intake::Request,
) -> Result<intake::Review, String> {
    run(window, job_id, move |job| intake::review(request, job)).await
}

/// Create selected items with their corresponding import receipts.
#[tauri::command]
pub async fn apply_content_import(
    window: WebviewWindow,
    job_id: String,
    request: intake::ApplyRequest,
) -> Result<ImportCleanProjectContentResponse, String> {
    run(window, job_id, move |job| intake::apply(request, job)).await
}

/// Release a stale preview immediately instead of waiting for automatic eviction.
#[tauri::command]
pub fn discard_manuscript(token: String) {
    compiler::discard(&token)
}

/// Opening the dialog reads the optional profile without initializing project files.
#[tauri::command]
pub async fn load_publication_profile(request: profiles::Owner) -> Result<profiles::Saved, String> {
    super::project::project_io(move || profiles::load(request)).await
}

/// Persist only the reviewed story's publication choices, guarded by the loaded version.
#[tauri::command]
pub async fn save_publication_profile(
    request: profiles::Change,
) -> Result<profiles::Saved, String> {
    super::project::project_io(move || profiles::save(request)).await
}
