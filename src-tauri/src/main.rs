// Starts the native Tauri process and applies platform-specific webview setup before handing
// control to the shared application runner.
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Implements the main operation for Main.
fn main() {
    #[cfg(target_os = "linux")]
    configure_linux_webkit();

    storytelling_ai_canvas_lib::run()
}

/// Implements the configure linux webkit operation for Main.
#[cfg(target_os = "linux")]
fn configure_linux_webkit() {
    // WebKitGTK's DMA-BUF renderer is unstable on some Linux graphics stacks and
    // can abort during WebView teardown. Respect an explicit user override.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}
