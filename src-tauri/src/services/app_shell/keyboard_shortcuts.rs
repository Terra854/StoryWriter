// Implements backend service logic for Keyboard shortcuts. Service modules own business rules
// so command handlers remain small and predictable.
use crate::models::app_shell_keyboard_shortcuts::{
    KeyboardShortcutStatus, KeyboardShortcutsRequest, KeyboardShortcutsResponse,
};

/// Implements the keyboard shortcuts status operation for Keyboard shortcuts.
pub fn keyboard_shortcuts_status(request: KeyboardShortcutsRequest) -> KeyboardShortcutsResponse {
    let platform = normalize_platform(request.platform.as_deref());
    let shortcuts = shortcut_seeds()
        .into_iter()
        .map(|seed| {
            let (enabled, disabled_reason) = command_status(seed.action, &request);
            KeyboardShortcutStatus {
                id: seed.id.to_string(),
                command_id: seed.command_id.to_string(),
                action: seed.action.to_string(),
                title: seed.title.to_string(),
                shortcut: shortcut_label(seed.label_id, &platform).to_string(),
                enabled,
                disabled_reason: if enabled { None } else { disabled_reason.map(str::to_string) },
            }
        })
        .collect();

    KeyboardShortcutsResponse { platform, shortcuts }
}

/// Carries Shortcut Seed data across the Keyboard shortcuts backend boundary.
struct ShortcutSeed {
    id: &'static str,
    command_id: &'static str,
    action: &'static str,
    label_id: &'static str,
    title: &'static str,
}

/// Implements the shortcut seeds operation for Keyboard shortcuts.
fn shortcut_seeds() -> Vec<ShortcutSeed> {
    vec![
        seed(
            "commandPalette",
            "workspace.commandPalette",
            "openPalette",
            "commandPalette",
            "Command palette",
        ),
        seed("settings", "settings.open", "openSettings", "settings", "Open settings"),
        seed("openProject", "project.open", "openProject", "openProject", "Open project"),
        seed("newStory", "story.create", "newStory", "newStory", "Create story"),
        seed("newChapter", "chapter.create", "newChapter", "newChapter", "Create chapter"),
        seed("save", "document.save", "save", "save", "Save document"),
        seed("saveAll", "document.saveAll", "saveAll", "saveAll", "Save all documents"),
        seed("find", "document.find", "find", "find", "Find in chapter"),
        seed("findProject", "search.query", "findProject", "findProject", "Find in project"),
        seed("nextTab", "document.nextTab", "nextTab", "nextTab", "Next document tab"),
        seed(
            "previousTab",
            "document.previousTab",
            "prevTab",
            "previousTab",
            "Previous document tab",
        ),
        seed("closeTab", "document.closeTab", "closeTab", "closeTab", "Close document tab"),
        seed("focusMode", "workspace.focusMode", "focusMode", "focusMode", "Focus mode"),
        seed("runAudit", "continuity.audit", "runAudit", "runAudit", "Run continuity audit"),
        seed(
            "aiContinue",
            "ai.assistant.continue",
            "aiContinue",
            "aiContinue",
            "Continue from cursor",
        ),
        seed("aiRewrite", "ai.selection.rewrite", "aiRewrite", "aiRewrite", "Rewrite selection"),
        seed(
            "helpShortcuts",
            "help.shortcuts",
            "help:shortcuts",
            "helpShortcuts",
            "Keyboard shortcuts",
        ),
    ]
}

/// Implements the seed operation for Keyboard shortcuts.
fn seed(
    id: &'static str,
    command_id: &'static str,
    action: &'static str,
    label_id: &'static str,
    title: &'static str,
) -> ShortcutSeed {
    ShortcutSeed { id, command_id, action, label_id, title }
}

/// Implements the command status operation for Keyboard shortcuts.
fn command_status(
    action: &str,
    request: &KeyboardShortcutsRequest,
) -> (bool, Option<&'static str>) {
    let key = action.split(':').next().unwrap_or(action);

    if matches!(key, "save" | "saveAll" | "closeTab" | "newChapter") && !request.active_document {
        return (false, Some("Open a project document before using document commands."));
    }

    if key == "saveAll" && !request.unsaved_changes {
        return (false, Some("There are no unsaved document changes."));
    }

    if matches!(key, "find" | "findProject" | "runAudit") && !request.project_open {
        return (false, Some("Open a project before searching it."));
    }

    if key == "runAudit" && !request.active_document {
        return (false, Some("Open a manuscript document before running continuity audit."));
    }

    if key == "runAudit" && !request.ai_configured {
        return (
            false,
            Some("Configure and validate a model profile before running continuity audit."),
        );
    }

    if matches!(key, "nextTab" | "prevTab") && request.alternate_document_count < 2 {
        return (false, Some("There is no other document tab to switch to."));
    }

    if key.starts_with("ai") && !request.ai_configured {
        return (false, Some("Configure and validate a model profile before running AI commands."));
    }

    if key.starts_with("ai") && !request.active_document {
        return (false, Some("Open a document before running AI commands."));
    }

    (true, None)
}

/// Implements the normalize platform operation for Keyboard shortcuts.
fn normalize_platform(platform: Option<&str>) -> String {
    match platform.unwrap_or("linux").to_lowercase().as_str() {
        "mac" | "macos" | "darwin" => "mac".to_string(),
        "windows" | "win" => "windows".to_string(),
        _ => "linux".to_string(),
    }
}

/// Implements the shortcut label operation for Keyboard shortcuts.
fn shortcut_label(label_id: &str, platform: &str) -> &'static str {
    match (label_id, platform) {
        ("commandPalette", "mac") => "⌘K",
        ("settings", "mac") => "⌘,",
        ("openProject", "mac") => "⌘O",
        ("newStory", "mac") => "⌘N",
        ("newChapter", "mac") => "⌘⇧N",
        ("save", "mac") => "⌘S",
        ("saveAll", "mac") => "⌘⇧S",
        ("find", "mac") => "⌘F",
        ("findProject", "mac") => "⌘⇧F",
        ("nextTab", "mac") => "⌃Tab",
        ("previousTab", "mac") => "⌃⇧Tab",
        ("closeTab", "mac") => "⌘W",
        ("focusMode", "mac") => "⌘.",
        ("runAudit", "mac") => "⌘⇧A",
        ("aiContinue", "mac") => "⌘↵",
        ("aiRewrite", "mac") => "⌘R",
        ("helpShortcuts", "mac") => "⌘/",
        ("commandPalette", _) => "Ctrl+K",
        ("settings", _) => "Ctrl+,",
        ("openProject", _) => "Ctrl+O",
        ("newStory", _) => "Ctrl+N",
        ("newChapter", _) => "Ctrl+Shift+N",
        ("save", _) => "Ctrl+S",
        ("saveAll", _) => "Ctrl+Shift+S",
        ("find", _) => "Ctrl+F",
        ("findProject", _) => "Ctrl+Shift+F",
        ("nextTab", _) => "Ctrl+Tab",
        ("previousTab", _) => "Ctrl+Shift+Tab",
        ("closeTab", _) => "Ctrl+W",
        ("focusMode", _) => "Ctrl+.",
        ("runAudit", _) => "Ctrl+Shift+A",
        ("aiContinue", _) => "Ctrl+Enter",
        ("aiRewrite", _) => "Ctrl+R",
        ("helpShortcuts", _) => "Ctrl+/",
        _ => "",
    }
}
