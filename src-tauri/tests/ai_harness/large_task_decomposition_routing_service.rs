// Exercises Large Task Decomposition Routing service behavior below the Tauri command layer.
use storytelling_ai_canvas_lib::models::model_profile::{ModelProfile, TemperatureDefaults};
use storytelling_ai_canvas_lib::services::ai_harness::large_task_routing::{
    profile_uses_large_task_decomposition, select_large_task_route, LargeTaskRouteInput,
    LargeTaskWorkflow,
};

/// Checks that profile setting routes broad rewrites and large audits.
#[test]
fn profile_setting_routes_broad_rewrites_and_large_audits() {
    let direct_profile = profile(false);
    let decomposed_profile = profile(true);

    let broad = select_large_task_route(LargeTaskRouteInput {
        workflow: LargeTaskWorkflow::AssistantBroadRewrite,
        model_profile: Some(&decomposed_profile),
        document_chars: 500,
        context_tokens: 0,
        request_kind: Some("broad_rewrite"),
    });
    assert_eq!(broad.route_mode, "decomposed");

    let audit = select_large_task_route(LargeTaskRouteInput {
        workflow: LargeTaskWorkflow::ContinuityAudit,
        model_profile: Some(&decomposed_profile),
        document_chars: 6_000,
        context_tokens: 0,
        request_kind: Some("multi_section"),
    });
    assert_eq!(audit.route_mode, "decomposed");
    assert!(audit.large_task);

    let small_audit = select_large_task_route(LargeTaskRouteInput {
        workflow: LargeTaskWorkflow::ContinuityAudit,
        model_profile: Some(&decomposed_profile),
        document_chars: 200,
        context_tokens: 0,
        request_kind: None,
    });
    assert_eq!(small_audit.route_mode, "direct");

    let disabled = select_large_task_route(LargeTaskRouteInput {
        workflow: LargeTaskWorkflow::ContinuityAudit,
        model_profile: Some(&direct_profile),
        document_chars: 6_000,
        context_tokens: 0,
        request_kind: Some("multi_section"),
    });
    assert_eq!(disabled.route_mode, "direct");
    assert!(!disabled.decomposition_enabled);
}

/// Checks that legacy broad rewrite strategy still enables large task decomposition.
#[test]
fn legacy_broad_rewrite_strategy_still_enables_large_task_decomposition() {
    let mut legacy = profile(false);
    legacy.broad_rewrite_strategy = "decomposed_sections".to_string();
    assert!(profile_uses_large_task_decomposition(&legacy));
}

/// Builds a profile fixture used by this test module.
fn profile(decomposition_enabled: bool) -> ModelProfile {
    ModelProfile {
        id: "profile-local".to_string(),
        name: "Local".to_string(),
        model_service_address: "http://localhost:8001".to_string(),
        model_name: "local-model".to_string(),
        request_mode: "openai_compatible".to_string(),
        context_limit: 32_768,
        api_key: None,
        temperature_defaults: TemperatureDefaults::default(),
        decomposition_enabled,
        broad_rewrite_strategy: "full_document_markdown".to_string(),
        supports_json_response_format: true,
        structured_output_reliability: "unknown".to_string(),
        long_form_suitability: "unknown".to_string(),
        capability_notes: Vec::new(),
        capability_warnings: Vec::new(),
        compatibility_status: "passed".to_string(),
        created_at: "2026-06-08T00:00:00Z".to_string(),
        updated_at: "2026-06-08T00:00:00Z".to_string(),
        last_tested_at: None,
    }
}
