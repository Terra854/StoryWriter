// Implements backend service logic for Diff. Service modules own business rules so command
// handlers remain small and predictable.
pub fn generate_diff(_original: &str, _modified: &str) -> String {
    // Scaffolded mock diff
    "--- original\n+++ modified\n-Lina is brave.\n+Lina is very brave.\n".to_string()
}
