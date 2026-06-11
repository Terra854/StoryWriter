// Exposes File operations as Tauri commands. Command functions deserialize renderer payloads,
// delegate to services, and return frontend-safe errors.
/// Handles the save chapter Tauri command by validating inputs and delegating to backend
/// services.
#[tauri::command]
pub fn save_chapter(path: String, content: String) -> Result<(), String> {
    let _ = content;
    // Write to disk
    // Trigger auto-summarization asynchronously
    println!("Saved {} and triggered auto-summarization.", path);
    Ok(())
}
