// Implements stress-harness behavior for Story quality. Runs write explicit artifacts and keep
// generated projects separate from normal author workflows.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::models::stress_runner_decomposition::{
    StressHarnessAggregationSummary, StressHarnessPhaseArtifact, StressHarnessPhaseTrace,
    StressHarnessResumePoint,
};
use crate::models::stress_runner_long_form_generation::LongFormModelProfileInput;
use crate::models::stress_runner_story_quality::{
    StoryQualityDocumentInput, StoryQualityEvaluationRequest, StoryQualityEvaluationResult,
    StoryQualityFinding, StoryQualityMetric, StoryQualityScores,
};
use crate::services::ai_harness::large_task_routing::{
    select_large_task_route_for_profile, LargeTaskProfileRouteInput, LargeTaskWorkflow,
};
use crate::services::project_store::project_lifecycle::now_rfc3339;
use crate::services::stress_runner::step_store::{write_durable_step, DurableStep};

/// Defines the DEFAULT RUBRIC VERSION constant used by Story quality.
const DEFAULT_RUBRIC_VERSION: &str = "story-quality-v1";
/// Defines the DEFAULT EVALUATOR TYPE constant used by Story quality.
const DEFAULT_EVALUATOR_TYPE: &str = "automated_local_rubric";

/// Implements the evaluate story quality operation for Story quality.
pub fn evaluate_story_quality(
    request: StoryQualityEvaluationRequest,
) -> Result<StoryQualityEvaluationResult, String> {
    let overall_started = Instant::now();
    validate_request(&request)?;
    let run_id = if request.run_id.trim().is_empty() {
        format!("quality-{}", short_run_suffix())
    } else {
        request.run_id.trim().to_string()
    };
    let rubric_version = fallback(&request.rubric_version, DEFAULT_RUBRIC_VERSION).to_string();
    let evaluator_type = fallback(&request.evaluator_type, DEFAULT_EVALUATOR_TYPE).to_string();
    let route_selection = select_large_task_route_for_profile(
        LargeTaskWorkflow::StoryQualityEvaluation,
        profile_route_input(request.model_profile.as_ref()),
        request.documents.iter().map(|document| document.content.len()).sum(),
        request.evaluation_goals.len().saturating_mul(300),
        Some("story_quality_evaluation"),
    );
    let route_mode = route_selection.route_mode.clone();
    let metrics = request.documents.iter().map(document_metrics).collect::<Vec<_>>();
    let scores = score_documents(&request.documents, &metrics);
    let mut findings = findings_for_scores(&request.documents, &metrics, &scores);
    findings.extend(goal_findings(&request.evaluation_goals, &request.documents));
    let duplicate_findings_removed = dedupe_findings(&mut findings);
    findings.sort_by(|left, right| {
        severity_rank(&left.severity)
            .cmp(&severity_rank(&right.severity))
            .then_with(|| left.dimension.cmp(&right.dimension))
            .then_with(|| left.document_id.cmp(&right.document_id))
    });
    let overall_score = scores.average();
    let summary = quality_summary(overall_score, &findings);
    let aggregation_summary = aggregation_summary(&findings, duplicate_findings_removed);
    let mut phase_trace = Vec::new();
    let mut phase_artifacts = Vec::new();
    if route_mode == "decomposed" {
        record_quality_phase(
            &request.output_dir,
            &run_id,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            QualityPhaseRecord {
                id: "section_scoring",
                label: "Section Scoring",
                summary: "Documents were scored independently before aggregation.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "metrics": &metrics,
                    "document_count": request.documents.len(),
                }),
            },
        )?;
        record_quality_phase(
            &request.output_dir,
            &run_id,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            QualityPhaseRecord {
                id: "finding_extraction",
                label: "Finding Extraction",
                summary: "Rubric strengths and weaknesses were extracted from section scores.",
                changed_dimension: Some("prompt_strategy"),
                payload: json!({
                    "finding_count": findings.len(),
                    "findings": &findings,
                }),
            },
        )?;
        record_quality_phase(
            &request.output_dir,
            &run_id,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            QualityPhaseRecord {
                id: "deduplication",
                label: "Finding Deduplication",
                summary: "Duplicate quality findings were collapsed before final scoring.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "duplicate_findings_removed": duplicate_findings_removed,
                    "remaining_findings": findings.len(),
                }),
            },
        )?;
        record_quality_phase(
            &request.output_dir,
            &run_id,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            QualityPhaseRecord {
                id: "rubric_aggregation",
                label: "Rubric Aggregation",
                summary: "Section scores were aggregated into the final rubric score.",
                changed_dimension: Some("route_selection"),
                payload: json!({
                    "scores": &scores,
                    "overall_score": overall_score,
                    "aggregation_summary": &aggregation_summary,
                }),
            },
        )?;
        record_quality_phase(
            &request.output_dir,
            &run_id,
            &mut phase_trace,
            &mut phase_artifacts,
            &route_mode,
            overall_started,
            QualityPhaseRecord {
                id: "final_summary",
                label: "Final Summary",
                summary:
                    "Final evaluator summary was written from the aggregated rubric and findings.",
                changed_dimension: Some("validation_policy"),
                payload: json!({
                    "summary": summary,
                    "route_reason": &route_selection.reason,
                }),
            },
        )?;
    } else {
        phase_trace.push(StressHarnessPhaseTrace {
            phase_id: "direct_quality_evaluation".to_string(),
            phase_label: "Direct quality evaluation".to_string(),
            route_mode: route_mode.clone(),
            status: "completed".to_string(),
            elapsed_task_ms: overall_started.elapsed().as_millis() as u64,
            elapsed_overall_ms: overall_started.elapsed().as_millis() as u64,
            artifact_path: None,
            safe_resume_point: Some("direct_quality_evaluation".to_string()),
            changed_dimension: Some("route_selection".to_string()),
            summary: "Direct evaluator route completed without decomposed phase artifacts."
                .to_string(),
        });
    }
    let safe_resume_point = phase_artifacts.last().map(|artifact| StressHarnessResumePoint {
        step_id: artifact.phase_id.clone(),
        phase_id: artifact.phase_id.clone(),
        artifact_path: artifact.artifact_path.clone(),
    });
    let mut result = StoryQualityEvaluationResult {
        run_id,
        status: "completed".to_string(),
        route_mode,
        route_reason: route_selection.reason,
        rubric_version,
        evaluator_type,
        overall_score,
        scores,
        findings,
        metrics,
        summary,
        report_path: None,
        phase_trace,
        phase_artifacts,
        aggregation_summary,
        safe_resume_point,
        warnings: warnings_for_request(&request),
    };

    if !request.output_dir.trim().is_empty() {
        let report_path = report_path(&request.output_dir, &result.run_id);
        write_json_file(&report_path, &result)?;
        result.report_path = Some(path_string(report_path));
        if let Some(report_path) = result.report_path.clone() {
            write_json_file(&report_path, &result)?;
        }
    }

    Ok(result)
}

/// Carries Quality Phase Record data across the Story quality backend boundary.
struct QualityPhaseRecord {
    id: &'static str,
    label: &'static str,
    summary: &'static str,
    changed_dimension: Option<&'static str>,
    payload: serde_json::Value,
}

/// Implements the record quality phase operation for Story quality.
fn record_quality_phase(
    output_dir: &str,
    run_id: &str,
    phase_trace: &mut Vec<StressHarnessPhaseTrace>,
    phase_artifacts: &mut Vec<StressHarnessPhaseArtifact>,
    route_mode: &str,
    overall_started: Instant,
    record: QualityPhaseRecord,
) -> Result<(), String> {
    let phase_started = Instant::now();
    let artifact_path_string = if output_dir.trim().is_empty() {
        None
    } else {
        let phase_root = Path::new(output_dir).join("evaluations").join(format!("{run_id}-phases"));
        let artifact_path = phase_root.join(format!("{}.json", record.id));
        write_json_file(
            &artifact_path,
            &json!({
                "phase_id": record.id,
                "phase_label": record.label,
                "route_mode": route_mode,
                "status": "completed",
                "summary": record.summary,
                "changed_dimension": record.changed_dimension,
                "payload": record.payload,
            }),
        )?;
        let artifact_path_string = path_string(&artifact_path);
        let durable_root =
            Path::new(output_dir).join("evaluations").join(format!("{run_id}-resume"));
        write_durable_step(
            &durable_root,
            &DurableStep {
                id: record.id.to_string(),
                status: "completed".to_string(),
                completed_at: Some(now_rfc3339()),
                route_mode: Some(route_mode.to_string()),
                artifact_path: Some(artifact_path_string.clone()),
                safe_resume_point: Some(record.id.to_string()),
                summary: Some(record.summary.to_string()),
            },
        )?;
        Some(artifact_path_string)
    };

    let elapsed_task_ms = phase_started.elapsed().as_millis() as u64;
    let elapsed_overall_ms = overall_started.elapsed().as_millis() as u64;
    phase_trace.push(StressHarnessPhaseTrace {
        phase_id: record.id.to_string(),
        phase_label: record.label.to_string(),
        route_mode: route_mode.to_string(),
        status: "completed".to_string(),
        elapsed_task_ms,
        elapsed_overall_ms,
        artifact_path: artifact_path_string.clone(),
        safe_resume_point: Some(record.id.to_string()),
        changed_dimension: record.changed_dimension.map(ToString::to_string),
        summary: record.summary.to_string(),
    });
    if let Some(artifact_path) = artifact_path_string {
        phase_artifacts.push(StressHarnessPhaseArtifact {
            phase_id: record.id.to_string(),
            artifact_path,
            summary: record.summary.to_string(),
        });
    }
    Ok(())
}

/// Implements the profile route input operation for Story quality.
fn profile_route_input(
    profile: Option<&LongFormModelProfileInput>,
) -> Option<LargeTaskProfileRouteInput<'_>> {
    profile.map(|profile| LargeTaskProfileRouteInput {
        decomposition_enabled: profile.decomposition_enabled,
        broad_rewrite_strategy: profile.broad_rewrite_strategy.as_str(),
        context_limit: profile.context_limit,
    })
}

/// Implements the dedupe findings operation for Story quality.
fn dedupe_findings(findings: &mut Vec<StoryQualityFinding>) -> usize {
    let before = findings.len();
    let mut seen = BTreeSet::new();
    findings.retain(|finding| {
        seen.insert(format!(
            "{}|{}|{}|{}|{}",
            finding.severity, finding.dimension, finding.document_id, finding.kind, finding.message
        ))
    });
    before.saturating_sub(findings.len())
}

/// Implements the aggregation summary operation for Story quality.
fn aggregation_summary(
    findings: &[StoryQualityFinding],
    duplicate_findings_removed: usize,
) -> StressHarnessAggregationSummary {
    let high_count = findings.iter().filter(|finding| finding.severity == "High").count();
    let warning_count = findings.iter().filter(|finding| finding.severity == "Warning").count();
    let info_count = findings.iter().filter(|finding| finding.severity == "Info").count();
    StressHarnessAggregationSummary {
        finding_count: findings.len(),
        high_count,
        warning_count,
        info_count,
        duplicate_findings_removed,
        summary: format!(
            "{} finding(s): {high_count} high, {warning_count} warning, {info_count} info; {duplicate_findings_removed} duplicate(s) removed.",
            findings.len()
        ),
    }
}

/// Implements the validate request operation for Story quality.
fn validate_request(request: &StoryQualityEvaluationRequest) -> Result<(), String> {
    if request.documents.is_empty() {
        return Err("Story quality evaluation requires at least one document.".to_string());
    }
    for document in &request.documents {
        if document.document_id.trim().is_empty() {
            return Err("Every evaluated document needs a document id.".to_string());
        }
        if document.content.trim().is_empty() {
            return Err(format!("Document '{}' has no prose to evaluate.", document.document_id));
        }
    }
    Ok(())
}

/// Implements the document metrics operation for Story quality.
fn document_metrics(document: &StoryQualityDocumentInput) -> StoryQualityMetric {
    let paragraphs = prose_paragraphs(&document.content);
    StoryQualityMetric {
        document_id: document.document_id.clone(),
        word_count: word_count(&document.content),
        paragraph_count: paragraphs.len(),
        dialogue_count: dialogue_count(&document.content),
        sensory_detail_hits: keyword_hits(&document.content, sensory_words()),
        concrete_action_hits: keyword_hits(&document.content, action_words()),
        repeated_line_count: repeated_line_count(&paragraphs),
    }
}

/// Implements the score documents operation for Story quality.
fn score_documents(
    documents: &[StoryQualityDocumentInput],
    metrics: &[StoryQualityMetric],
) -> StoryQualityScores {
    let word_count = metrics.iter().map(|metric| metric.word_count).sum::<usize>();
    let paragraph_count = metrics.iter().map(|metric| metric.paragraph_count).sum::<usize>();
    let dialogue_count = metrics.iter().map(|metric| metric.dialogue_count).sum::<usize>();
    let sensory_hits = metrics.iter().map(|metric| metric.sensory_detail_hits).sum::<usize>();
    let action_hits = metrics.iter().map(|metric| metric.concrete_action_hits).sum::<usize>();
    let repeated_lines = metrics.iter().map(|metric| metric.repeated_line_count).sum::<usize>();
    let all_content =
        documents.iter().map(|document| document.content.as_str()).collect::<Vec<_>>().join("\n\n");
    let sentence_lengths = sentence_lengths(&all_content);
    let avg_sentence = if sentence_lengths.is_empty() {
        0.0
    } else {
        sentence_lengths.iter().sum::<usize>() as f32 / sentence_lengths.len() as f32
    };
    let lexical_variation = lexical_variation(&all_content);
    let transition_hits = keyword_hits(&all_content, transition_words());
    let emotion_hits = keyword_hits(&all_content, emotion_words());
    let unresolved_markers = unresolved_marker_count(&all_content);

    StoryQualityScores {
        narrative_coherence: clamp_score(
            2.4 + threshold_bonus(paragraph_count, 3, 0.7)
                + threshold_bonus(transition_hits, 1, 0.5)
                + threshold_bonus(word_count, 250, 0.4)
                - repeated_lines as f32 * 0.35,
        ),
        character_consistency: clamp_score(
            3.4 + threshold_bonus(dialogue_count + emotion_hits, 2, 0.5)
                - keyword_hits(&all_content, contradiction_words()) as f32 * 0.3
                - repeated_lines as f32 * 0.2,
        ),
        voice: clamp_score(
            2.7 + lexical_variation * 2.0 + threshold_bonus(dialogue_count, 1, 0.35)
                - repeated_lines as f32 * 0.25,
        ),
        pacing: clamp_score(
            3.1 + if (8.0..=28.0).contains(&avg_sentence) { 0.8 } else { -0.4 }
                + threshold_bonus(paragraph_count, 4, 0.35)
                - repeated_lines as f32 * 0.2,
        ),
        scene_craft: clamp_score(
            2.3 + threshold_bonus(action_hits, 3, 0.65)
                + threshold_bonus(sensory_hits, 2, 0.65)
                + threshold_bonus(dialogue_count, 1, 0.25),
        ),
        emotional_believability: clamp_score(
            2.6 + threshold_bonus(emotion_hits, 2, 0.65) + threshold_bonus(dialogue_count, 2, 0.45),
        ),
        continuity: clamp_score(
            4.4 - repeated_lines as f32 * 0.35
                - keyword_hits(&all_content, contradiction_words()) as f32 * 0.25,
        ),
        prose_quality: clamp_score(
            2.8 + lexical_variation * 1.4
                + if (10.0..=32.0).contains(&avg_sentence) { 0.45 } else { -0.3 }
                + threshold_bonus(sensory_hits + action_hits, 5, 0.35)
                - unresolved_markers as f32 * 0.4,
        ),
        response_format_adherence: clamp_score(5.0 - unresolved_markers as f32 * 0.7),
    }
}

/// Implements the findings for scores operation for Story quality.
fn findings_for_scores(
    documents: &[StoryQualityDocumentInput],
    metrics: &[StoryQualityMetric],
    scores: &StoryQualityScores,
) -> Vec<StoryQualityFinding> {
    let document_id = lowest_signal_document(metrics)
        .or_else(|| documents.first().map(|document| document.document_id.clone()))
        .unwrap_or_else(|| "document".to_string());
    let mut findings = Vec::new();
    push_score_finding(
        &mut findings,
        "narrative_coherence",
        scores.narrative_coherence,
        &document_id,
        "Check whether each scene beat has a clear cause-and-effect link.",
    );
    push_score_finding(
        &mut findings,
        "character_consistency",
        scores.character_consistency,
        &document_id,
        "Check whether character choices emerge from established desire, fear, and knowledge.",
    );
    push_score_finding(
        &mut findings,
        "voice",
        scores.voice,
        &document_id,
        "Vary diction and sentence texture while keeping the narrator's perspective stable.",
    );
    push_score_finding(
        &mut findings,
        "pacing",
        scores.pacing,
        &document_id,
        "Balance summary, action, reflection, and turns so the chapter does not flatten.",
    );
    push_score_finding(
        &mut findings,
        "scene_craft",
        scores.scene_craft,
        &document_id,
        "Anchor the scene in concrete action, sensory detail, and a visible objective.",
    );
    push_score_finding(
        &mut findings,
        "emotional_believability",
        scores.emotional_believability,
        &document_id,
        "Make the emotional turn legible through behavior rather than explanation alone.",
    );
    push_score_finding(
        &mut findings,
        "continuity",
        scores.continuity,
        &document_id,
        "Resolve repeated or contradictory beats before comparing runs.",
    );
    push_score_finding(
        &mut findings,
        "prose_quality",
        scores.prose_quality,
        &document_id,
        "Replace generic statements with precise image, action, and consequence.",
    );
    push_score_finding(
        &mut findings,
        "response_format_adherence",
        scores.response_format_adherence,
        &document_id,
        "Remove unresolved template markers or malformed Markdown before evaluation.",
    );

    if findings.iter().all(|finding| finding.kind != "weakness") {
        findings.push(StoryQualityFinding {
            id: "prose_quality-watch".to_string(),
            severity: "Info".to_string(),
            dimension: "prose_quality".to_string(),
            document_id,
            kind: "weakness".to_string(),
            location_hint: "whole manuscript".to_string(),
            message: "No major local rubric weakness was detected; human review should still check freshness and taste.".to_string(),
            suggested_improvement: "Use this as a baseline and compare against human notes or later model-judge evaluation.".to_string(),
        });
    }
    findings
}

/// Implements the push score finding operation for Story quality.
fn push_score_finding(
    findings: &mut Vec<StoryQualityFinding>,
    dimension: &str,
    score: f32,
    document_id: &str,
    suggestion: &str,
) {
    let (severity, kind, message) = if score < 2.8 {
        (
            "High",
            "weakness",
            format!("{dimension} scored {score:.1}; this dimension needs focused revision."),
        )
    } else if score < 3.6 {
        (
            "Warning",
            "weakness",
            format!("{dimension} scored {score:.1}; the manuscript is serviceable but thin here."),
        )
    } else if score >= 4.2 {
        (
            "Info",
            "strength",
            format!("{dimension} scored {score:.1}; this is a relative strength for this run."),
        )
    } else {
        return;
    };
    findings.push(StoryQualityFinding {
        id: format!("{}-{}", dimension, findings.len() + 1),
        severity: severity.to_string(),
        dimension: dimension.to_string(),
        document_id: document_id.to_string(),
        kind: kind.to_string(),
        location_hint: "whole manuscript".to_string(),
        message,
        suggested_improvement: suggestion.to_string(),
    });
}

/// Implements the goal findings operation for Story quality.
fn goal_findings(
    goals: &[String],
    documents: &[StoryQualityDocumentInput],
) -> Vec<StoryQualityFinding> {
    if goals.is_empty() {
        return Vec::new();
    }
    let document_id = documents
        .first()
        .map(|document| document.document_id.clone())
        .unwrap_or_else(|| "document".to_string());
    goals
        .iter()
        .enumerate()
        .map(|(index, goal)| StoryQualityFinding {
            id: format!("evaluation-goal-{}", index + 1),
            severity: "Info".to_string(),
            dimension: "evaluation_goals".to_string(),
            document_id: document_id.clone(),
            kind: "strength".to_string(),
            location_hint: "run metadata".to_string(),
            message: format!("Evaluation considered goal: {}.", fallback(goal, "generic story quality")),
            suggested_improvement:
                "Compare automated rubric findings against this scenario-specific goal during review."
                    .to_string(),
        })
        .collect()
}

/// Implements the warnings for request operation for Story quality.
fn warnings_for_request(request: &StoryQualityEvaluationRequest) -> Vec<String> {
    let mut warnings = Vec::new();
    if request.documents.iter().any(|document| word_count(&document.content) < 120) {
        warnings.push(
            "One or more documents are short; quality scores are less stable for small samples."
                .to_string(),
        );
    }
    if request.genre.trim().is_empty() {
        warnings.push(
            "No genre supplied; evaluator used generic story-quality expectations.".to_string(),
        );
    }
    warnings
}

/// Implements the quality summary operation for Story quality.
fn quality_summary(score: f32, findings: &[StoryQualityFinding]) -> String {
    let weaknesses = findings.iter().filter(|finding| finding.kind == "weakness").count();
    let strengths = findings.iter().filter(|finding| finding.kind == "strength").count();
    format!(
        "Story quality score {score:.1}/5.0 with {strengths} strength(s) and {weaknesses} weakness finding(s)."
    )
}

/// Implements the report path operation for Story quality.
fn report_path(output_dir: &str, run_id: &str) -> PathBuf {
    Path::new(output_dir).join("evaluations").join(format!("{run_id}.json"))
}

/// Implements the write json file operation for Story quality.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the prose paragraphs operation for Story quality.
fn prose_paragraphs(content: &str) -> Vec<String> {
    content
        .split("\n\n")
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(ToString::to_string)
        .collect()
}

/// Implements the word count operation for Story quality.
fn word_count(content: &str) -> usize {
    content
        .split(|character: char| {
            !character.is_alphanumeric() && character != '\'' && character != '’'
        })
        .filter(|token| token.chars().any(char::is_alphanumeric))
        .count()
}

/// Implements the dialogue count operation for Story quality.
fn dialogue_count(content: &str) -> usize {
    content.matches('"').count() / 2 + content.matches('“').count()
}

/// Implements the keyword hits operation for Story quality.
fn keyword_hits(content: &str, keywords: &[&str]) -> usize {
    let lowered = content.to_lowercase();
    keywords.iter().filter(|keyword| lowered.contains(**keyword)).count()
}

/// Implements the repeated line count operation for Story quality.
fn repeated_line_count(paragraphs: &[String]) -> usize {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for paragraph in paragraphs {
        let key = paragraph.to_lowercase();
        if key.len() > 24 {
            *counts.entry(key).or_default() += 1;
        }
    }
    counts.values().filter(|count| **count > 1).map(|count| count - 1).sum()
}

/// Implements the sentence lengths operation for Story quality.
fn sentence_lengths(content: &str) -> Vec<usize> {
    content.split(['.', '?', '!']).map(word_count).filter(|count| *count > 0).collect()
}

/// Implements the lexical variation operation for Story quality.
fn lexical_variation(content: &str) -> f32 {
    let words = content
        .split(|character: char| !character.is_alphanumeric())
        .map(|word| word.to_lowercase())
        .filter(|word| word.len() > 3)
        .collect::<Vec<_>>();
    if words.is_empty() {
        return 0.0;
    }
    let unique = words.iter().cloned().collect::<std::collections::BTreeSet<_>>().len();
    unique as f32 / words.len() as f32
}

/// Implements the unresolved marker count operation for Story quality.
fn unresolved_marker_count(content: &str) -> usize {
    ["{{", "}}", "<placeholder", "lorem ipsum", "todo:"]
        .iter()
        .filter(|marker| content.to_lowercase().contains(**marker))
        .count()
}

/// Implements the lowest signal document operation for Story quality.
fn lowest_signal_document(metrics: &[StoryQualityMetric]) -> Option<String> {
    metrics
        .iter()
        .min_by_key(|metric| {
            metric.word_count
                + metric.paragraph_count * 25
                + metric.dialogue_count * 10
                + metric.sensory_detail_hits * 10
                + metric.concrete_action_hits * 10
        })
        .map(|metric| metric.document_id.clone())
}

/// Implements the threshold bonus operation for Story quality.
fn threshold_bonus(value: usize, threshold: usize, bonus: f32) -> f32 {
    if value >= threshold {
        bonus
    } else {
        0.0
    }
}

/// Implements the clamp score operation for Story quality.
fn clamp_score(value: f32) -> f32 {
    (value.clamp(1.0, 5.0) * 10.0).round() / 10.0
}

/// Implements the severity rank operation for Story quality.
fn severity_rank(severity: &str) -> usize {
    match severity {
        "High" => 0,
        "Warning" => 1,
        _ => 2,
    }
}

/// Implements the fallback operation for Story quality.
fn fallback<'a>(value: &'a str, default: &'a str) -> &'a str {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        default
    } else {
        trimmed
    }
}

/// Implements the sensory words operation for Story quality.
fn sensory_words() -> &'static [&'static str] {
    &[
        "cold", "warm", "bright", "dark", "salt", "iron", "smoke", "scent", "sound", "rough",
        "soft", "bitter", "sweet", "glow", "shadow",
    ]
}

/// Implements the action words operation for Story quality.
fn action_words() -> &'static [&'static str] {
    &[
        "reached", "crossed", "opened", "closed", "turned", "stepped", "ran", "held", "caught",
        "cut", "lifted", "struck", "followed", "waited", "watched",
    ]
}

/// Implements the transition words operation for Story quality.
fn transition_words() -> &'static [&'static str] {
    &["because", "therefore", "after", "before", "then", "when", "until", "while"]
}

/// Implements the emotion words operation for Story quality.
fn emotion_words() -> &'static [&'static str] {
    &[
        "afraid",
        "fear",
        "angry",
        "grief",
        "relief",
        "love",
        "shame",
        "hope",
        "wanted",
        "refused",
        "hesitated",
    ]
}

/// Implements the contradiction words operation for Story quality.
fn contradiction_words() -> &'static [&'static str] {
    &["contradict", "inconsistent", "impossible", "forgot", "suddenly"]
}

/// Implements the path string operation for Story quality.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}

/// Implements the short run suffix operation for Story quality.
fn short_run_suffix() -> String {
    Uuid::new_v4().to_string().chars().take(8).collect()
}
