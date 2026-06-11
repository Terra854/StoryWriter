// Shares stress-runner fixtures and assertions used by related harness tests.
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationScenario, LongFormScenarioFixture,
    LongFormStoryPlan,
};

/// Builds a deterministic scenario fixture for harness and stress-runner tests.
pub fn scenario(id: &str, contradictions: usize) -> LongFormGenerationScenario {
    LongFormGenerationScenario {
        id: id.to_string(),
        name: format!("Context Refinement {id}"),
        genre: "fantasy".to_string(),
        target_length_words: 500,
        story_count: 1,
        worldbuilding_density: "medium".to_string(),
        timeline_complexity: "linear".to_string(),
        fixture: LongFormScenarioFixture {
            mode: "generate".to_string(),
            seed: format!("{id}-seed"),
            required_categories: vec!["characters".to_string(), "locations".to_string()],
            intentional_contradictions: contradictions,
        },
        workflows: vec![
            "create_fixture".to_string(),
            "draft_chapters".to_string(),
            "quality_evaluate".to_string(),
            "compatibility_report".to_string(),
        ],
        context_combinations: vec![
            LongFormContextCombination { name: "Auto".to_string(), mode: "auto".to_string() },
            LongFormContextCombination { name: "Pinned".to_string(), mode: "pinned".to_string() },
        ],
        evaluation_goals: vec!["compare context strategy".to_string()],
        story_plan: Some(LongFormStoryPlan {
            title: "Context Refinement Story".to_string(),
            premise: "A repeatable scenario tests context routing.".to_string(),
            chapter_titles: vec!["Opening".to_string()],
        }),
    }
}
