// Shares stress-runner fixtures and assertions used by related harness tests.
use storytelling_ai_canvas_lib::models::stress_runner_long_form_generation::{
    LongFormContextCombination, LongFormGenerationScenario, LongFormScenarioFixture,
    LongFormStoryPlan,
};

/// Builds a deterministic scenario fixture for harness and stress-runner tests.
pub fn scenario(id: &str, contradictions: usize) -> LongFormGenerationScenario {
    LongFormGenerationScenario {
        id: id.to_string(),
        name: format!("Scenario {id}"),
        genre: "adventure".to_string(),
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
        ],
        context_combinations: vec![LongFormContextCombination {
            name: "auto evidence".to_string(),
            mode: "auto".to_string(),
        }],
        evaluation_goals: vec!["repeatable stress output".to_string()],
        story_plan: Some(LongFormStoryPlan {
            title: format!("Story {id}"),
            premise: "A deterministic fixture checks stress infrastructure.".to_string(),
            chapter_titles: vec!["First Test".to_string(), "Second Test".to_string()],
        }),
    }
}
