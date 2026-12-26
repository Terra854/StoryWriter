// Implements stress-harness behavior for Prompt library. Runs write explicit artifacts and
// keep generated projects separate from normal author workflows.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::models::ai_harness_instruction_packs::InstructionPackDetail;
use crate::models::stress_runner_prompt_library::{
    PromptLibraryListRequest, PromptLibraryListResult, PromptLibraryReport,
    PromptLibraryReportRequest, PromptLibraryTemplateDetail, PromptLibraryTemplateRequest,
    PromptLibraryTemplateSummary, PromptLibraryValidationIssue,
};
use crate::services::ai_harness::instruction_packs::{
    instruction_pack_for_workflow, instruction_templates,
};

/// Implements the list prompt library templates operation for Prompt library.
pub fn list_prompt_library_templates(request: PromptLibraryListRequest) -> PromptLibraryListResult {
    let workflow_filter = normalize_filter(request.workflow.as_deref());
    let category_filter = normalize_filter(request.category.as_deref());
    let templates = instruction_templates()
        .into_iter()
        .filter(|pack| {
            workflow_filter.as_ref().is_none_or(|workflow| pack.template.workflow == *workflow)
        })
        .filter(|pack| {
            category_filter
                .as_ref()
                .is_none_or(|category| category_for_path(&pack.template.template_path) == *category)
        })
        .map(|pack| summary_from_pack(&pack, request.include_body))
        .collect();
    PromptLibraryListResult { templates }
}

/// Implements the get prompt library template operation for Prompt library.
pub fn get_prompt_library_template(
    request: PromptLibraryTemplateRequest,
) -> Result<PromptLibraryTemplateDetail, String> {
    let pack = if let Some(id) = request.id.as_deref().map(str::trim).filter(|id| !id.is_empty()) {
        instruction_templates()
            .into_iter()
            .find(|pack| pack.template.id == id)
            .ok_or_else(|| format!("No prompt template is registered with id {id}."))?
    } else if let Some(workflow) =
        request.workflow.as_deref().map(str::trim).filter(|workflow| !workflow.is_empty())
    {
        instruction_pack_for_workflow(workflow)?
    } else {
        return Err("Prompt template lookup requires an id or workflow.".to_string());
    };

    Ok(PromptLibraryTemplateDetail {
        template: summary_from_pack(&pack, true),
        system_prompt: pack.system_prompt,
        response_contract: pack.response_contract,
    })
}

/// Implements the export prompt library report operation for Prompt library.
pub fn export_prompt_library_report(
    request: PromptLibraryReportRequest,
) -> Result<PromptLibraryReport, String> {
    let templates = list_prompt_library_templates(PromptLibraryListRequest {
        workflow: None,
        category: None,
        include_body: request.include_body,
    })
    .templates;
    let categories = templates
        .iter()
        .map(|template| template.category.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let validation_issues = validate_prompt_library();
    let mut report = PromptLibraryReport {
        status: if validation_issues.iter().any(|issue| issue.severity == "High") {
            "warning".to_string()
        } else {
            "ready".to_string()
        },
        template_count: templates.len(),
        categories,
        templates,
        validation_issues,
        report_path: None,
        warnings: warnings_for_report_request(&request),
    };

    if !request.output_dir.trim().is_empty() {
        let path = report_path(&request.output_dir);
        write_json_file(&path, &report)?;
        report.report_path = Some(path_string(path));
        if let Some(path) = report.report_path.clone() {
            write_json_file(path, &report)?;
        }
    }

    Ok(report)
}

/// Implements the validate prompt library operation for Prompt library.
fn validate_prompt_library() -> Vec<PromptLibraryValidationIssue> {
    instruction_templates()
        .into_iter()
        .flat_map(|pack| {
            let mut issues = Vec::new();
            if pack.template.id.trim().is_empty() {
                issues.push(issue("High", &pack.template.id, "Template id is required."));
            }
            if pack.template.workflow.trim().is_empty() {
                issues.push(issue("High", &pack.template.id, "Workflow is required."));
            }
            if pack.template.version.trim().is_empty() {
                issues.push(issue("High", &pack.template.id, "Version is required."));
            }
            if !pack.template.template_path.starts_with("prompts/") {
                issues.push(issue(
                    "High",
                    &pack.template.id,
                    "Template path must point inside src-tauri/prompts.",
                ));
            }
            if pack.template.expected_response_contract_id != pack.response_contract.id {
                issues.push(issue(
                    "High",
                    &pack.template.id,
                    "Expected response contract id does not match registered contract.",
                ));
            }
            if pack.system_prompt.trim().is_empty() {
                issues.push(issue("High", &pack.template.id, "Prompt body is empty."));
            }
            if pack.template.purpose.trim().is_empty() {
                issues.push(issue("Warning", &pack.template.id, "Purpose is missing."));
            }
            issues
        })
        .collect()
}

/// Implements the summary from pack operation for Prompt library.
fn summary_from_pack(
    pack: &InstructionPackDetail,
    include_body: bool,
) -> PromptLibraryTemplateSummary {
    PromptLibraryTemplateSummary {
        id: pack.template.id.clone(),
        workflow: pack.template.workflow.clone(),
        version: pack.template.version.clone(),
        title: pack.template.title.clone(),
        purpose: pack.template.purpose.clone(),
        template_path: pack.template.template_path.clone(),
        expected_response_contract_id: pack.template.expected_response_contract_id.clone(),
        category: category_for_path(&pack.template.template_path),
        model_notes: pack.template.model_notes.clone(),
        body_preview: if include_body {
            Some(pack.system_prompt.clone())
        } else {
            Some(prompt_preview(&pack.system_prompt))
        },
    }
}

/// Implements the category for path operation for Prompt library.
fn category_for_path(path: &str) -> String {
    path.strip_prefix("prompts/")
        .and_then(|rest| rest.split('/').next())
        .filter(|category| !category.trim().is_empty())
        .unwrap_or("uncategorized")
        .to_string()
}

/// Implements the prompt preview operation for Prompt library.
fn prompt_preview(prompt: &str) -> String {
    let normalized = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() <= 180 {
        normalized
    } else {
        format!("{}...", normalized.chars().take(177).collect::<String>())
    }
}

/// Implements the normalize filter operation for Prompt library.
fn normalize_filter(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|value| !value.is_empty()).map(ToString::to_string)
}

/// Implements the warnings for report request operation for Prompt library.
fn warnings_for_report_request(request: &PromptLibraryReportRequest) -> Vec<String> {
    if request.include_body {
        Vec::new()
    } else {
        vec!["Report includes prompt previews only; request include_body for full prompt text."
            .to_string()]
    }
}

/// Implements the issue operation for Prompt library.
fn issue(severity: &str, template_id: &str, message: &str) -> PromptLibraryValidationIssue {
    PromptLibraryValidationIssue {
        severity: severity.to_string(),
        template_id: template_id.to_string(),
        message: message.to_string(),
    }
}

/// Implements the report path operation for Prompt library.
fn report_path(output_dir: &str) -> PathBuf {
    Path::new(output_dir).join("reports").join("prompt-library.json")
}

/// Implements the write json file operation for Prompt library.
fn write_json_file(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let contents = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(path, format!("{contents}\n")).map_err(|error| error.to_string())
}

/// Implements the path string operation for Prompt library.
fn path_string(path: impl AsRef<Path>) -> String {
    path.as_ref().to_string_lossy().to_string()
}

/// Bind the revision to the real template and repair policy. Fixed substitutions separate a
/// change in the instructions from a change in the author-supplied scenario or chapter.
pub fn chapter_revision() -> Result<String, String> {
    let template = crate::services::ai_harness::instruction_packs::chapter_prompt(
        1,
        "{title}",
        100,
        "{premise}",
    );
    crate::services::ai_harness::request_identity::fingerprint(&(
        "draft_chapters",
        template,
        "repair-structure-v1",
    ))
}

/// Record the effective composition and ordered reference identities without copying text,
/// addresses or credential material into the default diagnostic stream.
pub fn chapter_provenance(
    prompt: &str,
    scenario: &crate::models::stress_runner_long_form_generation::LongFormGenerationScenario,
    context: &crate::models::stress_runner_long_form_generation::LongFormContextChoice,
    request: &crate::models::stress_runner_long_form_generation::LongFormGenerationRequest,
    mode: crate::models::harness_execution::ExecutionMode,
    route: &str,
) -> Result<serde_json::Value, String> {
    use crate::services::ai_harness::request_identity::fingerprint;
    let references = context.included.iter().map(fingerprint).collect::<Result<Vec<_>, _>>()?;
    Ok(serde_json::json!({
        "revision":chapter_revision()?,
        "composed_digest":fingerprint(prompt)?,
        "inputs_digest":fingerprint(&(&scenario.story_plan,&scenario.fixture,request.max_chapters,request.max_words))?,
        "references":references,
        "runtime":mode,
        "settings_digest":fingerprint(&request.model_profile)?,
        "phase":"draft_chapters",
        "route":route,
    }))
}
