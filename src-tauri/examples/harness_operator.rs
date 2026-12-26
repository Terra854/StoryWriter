//! Manual, local operator interface. Never forward arbitrary errors or CLI values to stderr.
use clap::{Parser, Subcommand};
use serde_json::{json, Value};
use std::{path::PathBuf, process::ExitCode};
use storytelling_ai_canvas_lib::services::stress_runner::story_quality as quality;
use storytelling_ai_canvas_lib::{
    harness_cli::{
        long_form_generation::run_with_execution_cli,
        stress_batch::{continue_run_cli, inspect_run_report_cli},
    },
    models::stress_runner_long_form_generation::{
        LongFormGenerationRequest, LongFormGenerationResult, RunnerExecution,
    },
};

/// Only explicit commands perform work. Inspection is always read-only.
#[derive(Parser)]
struct Operator {
    #[command(subcommand)]
    action: Action,
}

/// A run requires an explicit mode even when a stored profile exists.
#[derive(Subcommand)]
enum Action {
    /// Generate an isolated diagnostic run.
    Run {
        #[arg(long,value_parser=["synthetic","replay","live"])]
        mode: String,
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long)]
        fixture: Option<PathBuf>,
        #[arg(long)]
        interrupt_fixture: Option<PathBuf>,
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        confirm_endpoint: Option<String>,
        #[arg(long)]
        runtime_manifest: Option<PathBuf>,
        #[arg(long)]
        model_file: Option<PathBuf>,
        #[arg(long)]
        max_chapters: Option<usize>,
        #[arg(long)]
        max_words: Option<usize>,
    },

    /// Continue from durable work. An uncertain send needs an explicit retry decision.
    Resume {
        #[arg(long)]
        report: PathBuf,
        #[arg(long)]
        retry_uncertain: Option<String>,
        #[arg(long)]
        confirm_endpoint: Option<String>,
        #[arg(long)]
        runtime_manifest: Option<PathBuf>,
        #[arg(long)]
        model_file: Option<PathBuf>,
    },
    /// Compare compatible reports varying one declared dimension.
    Compare {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        candidate: PathBuf,
        #[arg(long)]
        variable: String,
    },
    /// Create masked held-out pairs and a separate private mapping.
    BlindCreate {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        candidate: PathBuf,
        #[arg(long)]
        variable: String,
        #[arg(long)]
        output: PathBuf,
    },
    /// Record a single anonymous judgement.
    BlindVote {
        #[arg(long)]
        session: PathBuf,
        #[arg(long)]
        case: String,
        #[arg(long)]
        reviewer: String,
        #[arg(long,value_parser=["a","b","tie","insufficient"])]
        choice: String,
    },
    /// Freeze the session before revealing aggregates.
    BlindClose {
        #[arg(long)]
        session: PathBuf,
    },
    /// Read only the safe summary from an existing run.
    Inspect {
        #[arg(long)]
        report: PathBuf,
    },
}

/// Dispatch through the same library boundary used by integrations.
fn execute(action: Action) -> Result<(Value, u8), String> {
    match action {
        Action::Resume {
            report,
            retry_uncertain,
            confirm_endpoint,
            runtime_manifest,
            model_file,
        } => run_summary(continue_run_cli(
            &report,
            retry_uncertain.as_deref(),
            confirm_endpoint.as_deref(),
            runtime_manifest.as_deref(),
            model_file.as_deref(),
        )?),
        Action::Compare { baseline, candidate, variable } => {
            Ok((quality::compare_reports(&baseline, &candidate, &variable)?, 0))
        }
        Action::BlindCreate { baseline, candidate, variable, output } => {
            Ok((quality::blind_create(&baseline, &candidate, &variable, &output)?, 0))
        }
        Action::BlindVote { session, case, reviewer, choice } => {
            Ok((quality::blind_vote(&session, &case, &reviewer, &choice)?, 0))
        }
        Action::BlindClose { session } => Ok((quality::blind_close(&session)?, 0)),
        Action::Inspect { report } => Ok((inspect_run_report_cli(&report)?, 0)),
        Action::Run {
            mode,
            scenario,
            output,
            fixture,
            interrupt_fixture,
            profile,
            confirm_endpoint,
            runtime_manifest,
            model_file,
            max_chapters,
            max_words,
        } => {
            let live = [
                profile.is_some(),
                confirm_endpoint.is_some(),
                runtime_manifest.is_some(),
                model_file.is_some(),
            ];
            if (mode == "replay") != fixture.is_some()
                || (mode != "replay" && interrupt_fixture.is_some())
                || live.iter().any(|present| *present != (mode == "live"))
                || max_chapters == Some(0)
                || max_words == Some(0)
            {
                return Err("invalid_options".into());
            }
            let request:LongFormGenerationRequest=serde_json::from_value(json!({
                "scenario_path":scenario,"output_dir":output,"max_chapters":max_chapters,"max_words":max_words,
            })).map_err(|_|"invalid_request")?;
            let options:RunnerExecution=serde_json::from_value(json!({
                "schema_version":1,"mode":mode,"fixture":fixture,"interrupt_fixture":interrupt_fixture,"profile":profile,
                "confirm_endpoint":confirm_endpoint,"runtime_manifest":runtime_manifest,"model_file":model_file,
            })).map_err(|_|"invalid_options")?;
            let result = run_with_execution_cli(request, Some(options))?;
            run_summary(result)
        }
    }
}

/// Return only safe execution metadata for both a new and a continued run.
fn run_summary(result: LongFormGenerationResult) -> Result<(Value, u8), String> {
    let mut summary = serde_json::to_value(&result.totals).map_err(|_| "invalid_summary")?;
    summary["run_id"] = json!(result.run_id);
    summary["mode"] = json!(result.mode);
    summary["status"] = json!(result.status);
    summary["reason"] = json!(result.reason);
    summary["report_path"] = json!(result.outputs.run_report_path);
    Ok((summary, if result.status == "completed" { 0 } else { 3 }))
}

/// Clap normally includes offending input, which could accidentally echo a secret.
fn main() -> ExitCode {
    let operator = match Operator::try_parse() {
        Ok(command) => command,
        Err(error) if !error.use_stderr() => {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(_) => {
            eprintln!("Invalid operator arguments. See --help.");
            return ExitCode::from(2);
        }
    };
    let resume_path = match &operator.action {
        Action::Resume { report, .. } => Some(report.clone()),
        _ => None,
    };
    match execute(operator.action) {
        Ok((summary, code)) => {
            println!("{summary}");
            ExitCode::from(code)
        }
        Err(error) => {
            if let Some(id) = error.strip_prefix("uncertain_send:").filter(|id| {
                !id.is_empty()
                    && id.len() <= 128
                    && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            }) {
                // Only expose a run identifier validated by the read-only report parser.
                let run = resume_path
                    .and_then(|path| inspect_run_report_cli(&path).ok())
                    .map(|summary| summary["run_id"].clone());
                println!(
                    "{}",
                    json!({"run_id":run,"status":"partial","reason":"uncertain_send","attempt_id":id})
                );
                return ExitCode::from(4);
            }
            if let Some(id) =
                error.strip_prefix("run_failed:").and_then(|id| uuid::Uuid::parse_str(id).ok())
            {
                println!("{}", json!({"run_id":id,"status":"failed","reason":"run_failed"}));
                eprintln!("Run failed after allocation. Check local output storage.");
                return ExitCode::from(3);
            }
            eprintln!("Invalid or incompatible request. Check mode, inputs and approved runtime.");
            ExitCode::from(2)
        }
    }
}
