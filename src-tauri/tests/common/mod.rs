// Locates shared fixture directories for backend integration tests.
use std::path::PathBuf;

/// Returns the repository fixture path shared by backend integration tests.
pub fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures")
}
