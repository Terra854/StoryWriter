// Exercises the Diff backend feature through its command contracts and service tests.
#[cfg(test)]
mod tests {
    use storytelling_ai_canvas_lib::services::diff::generate_diff;

    /// Verifies diff generation reports the expected text changes.
    #[test]
    fn test_diff_generation() {
        let before = "Lina is brave.\n";
        let after = "Lina is very brave.\n";
        let d = generate_diff(before, after);
        assert!(d.contains("-Lina is brave."));
        assert!(d.contains("+Lina is very brave."));
    }
}
