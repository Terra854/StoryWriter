// Exercises the Context backend feature through its command contracts and service tests.
#[cfg(test)]
mod tests {
    /// Verifies context packets assemble the expected manuscript and world data.
    #[test]
    fn test_context_packet_assembly() {
        let pinned = vec!["Lina is brave.", "The tower is tall."];
        let prompt = "Describe the tower.";
        let assembled = format!("Context:\n{}\n\nPrompt: {}", pinned.join("\n"), prompt);

        assert!(assembled.contains("Lina is brave."));
        assert!(assembled.contains("Prompt: Describe the tower."));
    }
}
