// Exercises the Project backend feature through its command contracts and service tests.
/// Includes performance guard tests for Document Save.
#[path = "project_store/document_save_perf.rs"]
mod document_save_perf;

/// Includes performance guard tests for Project Open.
#[path = "project_store/project_open_perf.rs"]
mod project_open_perf;

#[cfg(test)]
/// Keeps direct project-model serialization tests close to project performance guards.
mod tests {
    use serde_json::json;
    use storytelling_ai_canvas_lib::models::project::Project;
    use uuid::Uuid;

    /// Verifies project metadata serializes with the expected shape.
    #[test]
    fn test_project_serialization() {
        let proj = Project {
            id: Uuid::new_v4(),
            path: "/fake/path".to_string(),
            name: "Test Project".to_string(),
            metadata: json!({"author": "AI"}),
        };

        let serialized = serde_json::to_string(&proj).unwrap();
        assert!(serialized.contains("Test Project"));
        assert!(serialized.contains("/fake/path"));

        let deserialized: Project = serde_json::from_str(&serialized).unwrap();
        assert_eq!(proj.name, deserialized.name);
        assert_eq!(proj.path, deserialized.path);
    }
}
