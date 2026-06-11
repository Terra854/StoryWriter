// Runs Tauri build-time setup so native resources and generated configuration are available
// during packaging.
fn main() {
    tauri_build::build()
}
