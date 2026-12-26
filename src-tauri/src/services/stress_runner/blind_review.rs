//! Verify comparable synthetic reports, count evidence and collect sealed local votes.
//! This module never opens a provider, writes to a project or includes prose in a report.
use crate::models::stress_runner_story_quality::{
    BlindVote, CaseEvidence, EvidenceMetrics, EvidenceRate, MaskedPair, ReviewAssignment,
    ReviewSession,
};
use crate::services::ai_harness::request_identity::fingerprint;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
use uuid::Uuid;

/// Input is the operator's run report. Do not deserialize old compatibility outputs as live data.
#[derive(Deserialize)]
struct Report {
    schema_version: u32,
    mode: String,
    synthetic_inputs: bool,
    status: String,
    scenario_revision: String,
    source_revision: String,
    evidence_revision: String,
    scoring_revision: String,
    prompt_revision: String,
    retrieval_policy: String,
    model_identity: String,
    settings_revision: String,
    route_mode: String,
    project_path: PathBuf,
    case_outputs: BTreeMap<String, String>,
    #[serde(default)]
    case_evidence: BTreeMap<String, CaseEvidence>,
    requested_tasks: usize,
    completed_tasks: usize,
    retries: usize,
    elapsed_ms: u64,
    usage: Option<crate::models::harness_execution::TokenUsage>,
}

/// Seal both the report and output bytes, since a report's relative references can be edited.
struct Input {
    report: Report,
    outputs: BTreeMap<String, String>,
    digest: String,
}

/// Reject redirected references, private projects and missing or invalid version evidence.
fn read_input(path: &Path) -> Result<Input, String> {
    let data = fs::read(path).map_err(|_| "missing_report")?;
    let report: Report = serde_json::from_slice(&data).map_err(|_| "unverified_report")?;
    if report.schema_version != 1
        || report.requested_tasks == 0
        || report.requested_tasks > 10_000
        || report.completed_tasks > report.requested_tasks
        || report.completed_tasks != report.case_outputs.len()
        || !matches!(report.status.as_str(), "completed" | "partial" | "failed" | "cancelled")
        || !report.synthetic_inputs
        || !matches!(report.mode.as_str(), "replay" | "synthetic" | "live")
        || [
            &report.scenario_revision,
            &report.source_revision,
            &report.evidence_revision,
            &report.scoring_revision,
            &report.prompt_revision,
            &report.retrieval_policy,
            &report.model_identity,
            &report.settings_revision,
            &report.route_mode,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
    {
        return Err("unverified_report".into());
    }
    let root = path.canonicalize().map_err(|_| "missing_report")?;
    let reports = root.parent().filter(|p| p.ends_with("reports")).ok_or("invalid_report_root")?;
    let root = reports.parent().ok_or("invalid_report_root")?;
    let project = report.project_path.canonicalize().map_err(|_| "invalid_test_project")?;
    if !project.starts_with(root) {
        return Err("invalid_test_project".into());
    }
    let manifest = project.join("storywriter.project.json");
    let valid = manifest.canonicalize().is_ok_and(|path| path == manifest)
        && fs::read(manifest)
            .ok()
            .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
            .is_some_and(|v| v["is_test_artifact"] == true);
    if !valid {
        return Err("private_project".into());
    }
    let mut outputs = BTreeMap::new();
    for (id, relative) in &report.case_outputs {
        if id
            .strip_prefix("chapter-")
            .and_then(|ordinal| ordinal.parse::<usize>().ok())
            .is_none_or(|n| n == 0 || n > report.requested_tasks)
            || Path::new(relative)
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return Err("invalid_case_output".into());
        }
        let file = project.join(relative).canonicalize().map_err(|_| "missing_case_output")?;
        if !file.starts_with(project.join("stories"))
            || file.extension().is_none_or(|ext| ext != "md")
        {
            return Err("invalid_case_output".into());
        }
        let text = fs::read_to_string(file).map_err(|_| "invalid_case_output")?;
        if !text.trim().is_empty() {
            outputs.insert(id.clone(), text);
        }
    }
    let digest = fingerprint(&(&data, &outputs))?;
    Ok(Input { report, outputs, digest })
}

/// Exactly one declared change is allowed. Frozen cases and rubric always outrank a winner.
fn checked_pair(
    baseline: &Path,
    candidate: &Path,
    variable: &str,
) -> Result<(Input, Input), String> {
    let left = read_input(baseline)?;
    let right = read_input(candidate)?;
    let (a, b) = (&left.report, &right.report);
    if a.mode != b.mode
        || a.source_revision != b.source_revision
        || a.scenario_revision != b.scenario_revision
        || a.scoring_revision != b.scoring_revision
        || a.evidence_revision != b.evidence_revision
        || a.settings_revision != b.settings_revision
        || a.route_mode != b.route_mode
        || a.requested_tasks != b.requested_tasks
    {
        return Err("incompatible_comparison".into());
    }
    let mut changed = Vec::new();
    if a.prompt_revision != b.prompt_revision {
        changed.push("prompt_revision");
    }
    if a.retrieval_policy != b.retrieval_policy {
        changed.push("retrieval_policy");
    }
    if a.model_identity != b.model_identity {
        changed.push("model");
    }
    if changed != [variable] {
        return Err("undeclared_or_missing_change".into());
    }
    if a.case_evidence.keys().chain(b.case_evidence.keys()).any(|id| {
        id.strip_prefix("chapter-")
            .and_then(|ordinal| ordinal.parse::<usize>().ok())
            .is_none_or(|n| n == 0 || n > a.requested_tasks)
    }) || a.case_evidence.len() != b.case_evidence.len()
        || a.case_evidence.iter().any(|(id, x)| {
            b.case_evidence
                .get(id)
                .is_none_or(|y| x.expected != y.expected || x.protected != y.protected)
        })
    {
        return Err("incompatible_evidence".into());
    }
    Ok((left, right))
}

/// Distinct matches belong in the numerator. Repeated claims still count as reports.
pub fn score_evidence(case: &CaseEvidence, prose: &str) -> Result<EvidenceMetrics, String> {
    if case.valid_edits > case.proposed_edits || case.protected.iter().any(|s| s.is_empty()) {
        return Err("invalid_evidence".into());
    }
    let canonical = |item: &crate::models::stress_runner_story_quality::EvidenceFinding| {
        let mut item = item.clone();
        item.spans.sort();
        item.spans.dedup();
        item
    };
    let expected: BTreeSet<_> = case.expected.iter().map(canonical).collect();
    if expected.iter().any(|e| {
        e.key.trim().is_empty()
            || e.spans.is_empty()
            || e.spans.iter().any(|(id, s, e)| id.is_empty() || s >= e)
    }) {
        return Err("invalid_expected_spans".into());
    }
    let mut matched = BTreeSet::new();
    let mut unsupported = Vec::new();
    for item in case.reported.iter().map(canonical) {
        if expected.contains(&item) {
            matched.insert(item);
        } else {
            // A diagnostic includes only a safe issue identifier. Malformed claims
            // can contain arbitrary prose from the model or an edited report.
            let safe = item.key.len() <= 96
                && item
                    .key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
            unsupported.push(if safe { item.key } else { "unrecognized_claim".into() });
        }
    }
    let preserved =
        case.protected.iter().filter(|passage| prose.contains(passage.as_str())).count();
    Ok(EvidenceMetrics {
        precision: rate(matched.len(), case.reported.len()),
        recall: rate(matched.len(), expected.len()),
        unsupported,
        valid_edits: rate(case.valid_edits, case.proposed_edits),
        preserved: rate(preserved, case.protected.len()),
    })
}

/// Zero eligible observations are unavailable instead of an invented zero or success.
fn rate(count: usize, eligible: usize) -> EvidenceRate {
    EvidenceRate { count, eligible, rate: (eligible > 0).then(|| count as f64 / eligible as f64) }
}

/// Resource observations come from the execution journal and never affect prose comparisons.
fn observations(input: &Input) -> Value {
    let r = &input.report;
    json!({"status":r.status,"completion":rate(r.completed_tasks,r.requested_tasks),"retries":r.retries,"elapsed_ms":r.elapsed_ms,"usage":r.usage})
}

/// The same case order drives the report and ballot, including absent completed results.
fn case_ids(left: &Input, right: &Input) -> BTreeSet<String> {
    let mut ids: BTreeSet<_> = left
        .outputs
        .keys()
        .chain(right.outputs.keys())
        .chain(left.report.case_evidence.keys())
        .cloned()
        .collect();
    // Operator chapters retain their identity when either side stops before the last dispatch.
    if ids.iter().all(|id| id.starts_with("chapter-")) {
        ids.extend((1..=left.report.requested_tasks).map(|i| format!("chapter-{i}")));
    }
    ids
}

/// Report per-case failures and evidence changes without deriving literary superiority.
pub fn compare_reports(baseline: &Path, candidate: &Path, variable: &str) -> Result<Value, String> {
    let (left, right) = checked_pair(baseline, candidate, variable)?;
    let mut cases = Vec::new();
    for id in case_ids(&left, &right) {
        let a = left.outputs.get(&id);
        let b = right.outputs.get(&id);
        let judgment = match (a, b) {
            (Some(_), None) => "regression",
            (None, Some(_)) => "gain",
            (None, None) => "insufficient",
            (Some(_), Some(_)) if a == b => "tie",
            _ => "unscored",
        };
        let mut row = json!({"case_id":id,"outcome":judgment,"baseline_complete":a.is_some(),"candidate_complete":b.is_some()});
        if let (Some(x), Some(y), Some(text_a), Some(text_b)) =
            (left.report.case_evidence.get(&id), right.report.case_evidence.get(&id), a, b)
        {
            let m = score_evidence(x, text_a)?;
            let n = score_evidence(y, text_b)?;
            let mut differences = vec![
                n.recall.count.cmp(&m.recall.count),
                m.unsupported.len().cmp(&n.unsupported.len()),
                n.preserved.count.cmp(&m.preserved.count),
            ];
            for (p, q) in [(&m.precision, &n.precision), (&m.valid_edits, &n.valid_edits)] {
                if let (Some(first), Some(second)) = (p.rate, q.rate) {
                    differences.push(second.total_cmp(&first));
                }
            }
            let outcome = match (
                differences.iter().any(|x| x.is_gt()),
                differences.iter().any(|x| x.is_lt()),
            ) {
                (true, true) => "mixed",
                (true, false) => "gain",
                (false, true) => "regression",
                (false, false) => "tie",
            };
            row["outcome"] = json!(outcome);
            row["baseline"] = json!(m);
            row["candidate"] = json!(n);
        }
        cases.push(row);
    }
    Ok(
        json!({"schema_version":1,"variable":variable,"mode":left.report.mode,"baseline":observations(&left),"candidate":observations(&right),"cases":cases,"preference_winner":null}),
    )
}

/// Create randomized, independent A/B assignments without leaking setup parameters to reviewers.
pub fn blind_create(
    baseline: &Path,
    candidate: &Path,
    variable: &str,
    output: &Path,
) -> Result<Value, String> {
    create_with_order(baseline, candidate, variable, output, || {
        Uuid::new_v4().as_bytes()[0] & 1 == 0
    })
}

/// Generate an opaque identifier independently of both the original case and its side.
fn mask_pair(
    id: &str,
    x: &str,
    y: &str,
    order: &mut impl FnMut() -> bool,
) -> (MaskedPair, ReviewAssignment) {
    let code = Uuid::new_v4().to_string();
    let first = order();
    let (a, b) = if first { (x, y) } else { (y, x) };
    (
        MaskedPair { case_id: code.clone(), a: a.into(), b: b.into() },
        ReviewAssignment { id: code, source_case: id.into(), a_is_baseline: first },
    )
}

/// A deterministic ordering source is injected by the masking and aggregation tests only.
fn create_with_order(
    baseline: &Path,
    candidate: &Path,
    variable: &str,
    output: &Path,
    mut order: impl FnMut() -> bool,
) -> Result<Value, String> {
    let (left, right) = checked_pair(baseline, candidate, variable)?;
    let mut pairs = Vec::new();
    let mut assignments = Vec::new();
    let mut missing_pairs = 0;
    let ids = case_ids(&left, &right);
    missing_pairs += left.report.requested_tasks.saturating_sub(ids.len());
    for id in ids {
        let (Some(x), Some(y)) = (left.outputs.get(&id), right.outputs.get(&id)) else {
            missing_pairs += 1;
            continue;
        };
        let (pair, assignment) = mask_pair(&id, x, y, &mut order);
        pairs.push(pair);
        assignments.push(assignment);
    }
    let packet = json!({"instructions":"Read each pair and choose A, B, a tie or insufficient evidence.","pairs":pairs});
    let session = ReviewSession {
        schema_version: 1,
        baseline: baseline.canonicalize().map_err(|_| "missing_report")?,
        candidate: candidate.canonicalize().map_err(|_| "missing_report")?,
        variable: variable.into(),
        inputs_digest: fingerprint(&(left.digest, right.digest))?,
        packet_digest: fingerprint(&packet)?,
        assignments,
        missing_pairs,
        votes: Vec::new(),
        closed: false,
    };
    fs::create_dir_all(output).map_err(|_| "review_root_unavailable")?;
    let folder = output.join(format!("review-{}", Uuid::new_v4()));
    fs::create_dir(&folder).map_err(|_| "review_unavailable")?;
    fs::create_dir(folder.join("private")).map_err(|_| "review_unavailable")?;
    fs::create_dir(folder.join("reviewer")).map_err(|_| "review_unavailable")?;
    let packet_path = folder.join("reviewer/packet.json");
    publish(&folder.join("private/session.json"), &session)?;
    publish(&packet_path, &packet)?;
    Ok(
        json!({"session":folder,"packet":packet_path,"eligible_pairs":pairs.len(),"missing_pairs":missing_pairs}),
    )
}

/// Publish whole records under the session lock. An interrupted write leaves the prior file intact.
fn publish(path: &Path, data: &impl Serialize) -> Result<(), String> {
    let temp = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)
        .map_err(|_| "review_unwritable")?;
    let result = (|| {
        let bytes = serde_json::to_vec_pretty(data).map_err(|_| "invalid_review")?;
        file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|_| "review_unwritable")?;
        drop(file);
        fs::rename(&temp, path).map_err(|_| "review_unwritable".to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

/// Lock a stable sibling, since publishing replaces the session inode. OS locks release on crash.
fn with_session(
    folder: &Path,
    mutate: impl FnOnce(&mut ReviewSession) -> Result<(), String>,
) -> Result<ReviewSession, String> {
    let folder = folder.canonicalize().map_err(|_| "invalid_review")?;
    let private = folder.join("private");
    let path = private.join("session.json");
    let packet_path = folder.join("reviewer/packet.json");
    if !path.canonicalize().is_ok_and(|p| p == path)
        || !packet_path.canonicalize().is_ok_and(|p| p == packet_path)
    {
        return Err("invalid_review".into());
    }
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(private.join("session.lock"))
        .map_err(|_| "review_unavailable")?;
    lock.try_lock().map_err(|_| "review_busy")?;
    let mut session: ReviewSession =
        serde_json::from_slice(&fs::read(&path).map_err(|_| "missing_review")?)
            .map_err(|_| "invalid_review")?;
    if session.schema_version != 1 {
        return Err("invalid_review".into());
    }
    let closed = session.closed;
    if !closed {
        let packet: Value =
            serde_json::from_slice(&fs::read(&packet_path).map_err(|_| "missing_packet")?)
                .map_err(|_| "invalid_packet")?;
        let (left, right) = checked_pair(&session.baseline, &session.candidate, &session.variable)?;
        if fingerprint(&(left.digest, right.digest))? != session.inputs_digest
            || fingerprint(&packet)? != session.packet_digest
        {
            return Err("changed_review_inputs".into());
        }
    }
    mutate(&mut session)?;
    if !closed {
        publish(&path, &session)?;
    }
    Ok(session)
}

/// One vote per reviewer and opaque case. Never indicate which side won before closure.
pub fn blind_vote(
    session: &Path,
    case_id: &str,
    reviewer: &str,
    choice: &str,
) -> Result<Value, String> {
    if reviewer.is_empty()
        || reviewer.len() > 32
        || !reviewer.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || !matches!(choice, "a" | "b" | "tie" | "insufficient")
    {
        return Err("invalid_vote".into());
    }
    with_session(session, |state| {
        if state.closed {
            return Err("review_closed".into());
        }
        if !state.assignments.iter().any(|a| a.id == case_id) {
            return Err("unknown_case".into());
        }
        if state.votes.iter().any(|v| v.case_id == case_id && v.reviewer == reviewer) {
            return Err("duplicate_vote".into());
        }
        state.votes.push(BlindVote {
            case_id: case_id.into(),
            reviewer: reviewer.into(),
            choice: choice.into(),
        });
        Ok(())
    })?;
    Ok(json!({"accepted":true}))
}

/// Seal before returning the private order. Repeated closure derives the same result without writes.
pub fn blind_close(session: &Path) -> Result<Value, String> {
    let state = with_session(session, |state| {
        state.closed = true;
        Ok(())
    })?;
    let mut reviewers = BTreeSet::new();
    let (mut baseline, mut candidate, mut ties, mut abstentions) = (0usize, 0usize, 0usize, 0usize);
    for vote in &state.votes {
        let pair =
            state.assignments.iter().find(|a| a.id == vote.case_id).ok_or("invalid_review")?;
        reviewers.insert(&vote.reviewer);
        match vote.choice.as_str() {
            "tie" => ties += 1,
            "insufficient" => abstentions += 1,
            "a" | "b" if (vote.choice == "a") == pair.a_is_baseline => baseline += 1,
            "a" | "b" => candidate += 1,
            _ => return Err("invalid_review".into()),
        }
    }
    let preference = match baseline.cmp(&candidate) {
        std::cmp::Ordering::Greater => Some("baseline"),
        std::cmp::Ordering::Less => Some("candidate"),
        _ => None,
    };
    Ok(json!({"closed":true,"mapping":state.assignments,"eligible_pairs":state.assignments.len(),
        "missing_pairs":state.missing_pairs,"reviewers":reviewers.len(),"baseline_votes":baseline,
        "candidate_votes":candidate,"ties":ties,"abstentions":abstentions,
        "sample_size":baseline+candidate,"total_votes":state.votes.len(),"preference_winner":preference}))
}

/// Production uses independent random bits. This test injects both orders and
/// ensures neither the side assignment nor the private source ID reaches a packet.
#[cfg(test)]
mod tests {
    use super::*;

    /// Distinct successive choices yield opposite orientations for identical pairs.
    #[test]
    fn independent_ordering_is_not_a_fixed_baseline_first_rule() {
        let mut bits = [true, false].into_iter();
        let mut order = || bits.next().unwrap();
        for (a, b) in [("base", "trial"), ("trial", "base")] {
            let (pair, assignment) = mask_pair("secret", "base", "trial", &mut order);
            assert_eq!((pair.a.as_str(), pair.b.as_str()), (a, b));
            assert_eq!(assignment.a_is_baseline, a == "base");
            assert_eq!(pair.case_id, assignment.id);
            assert_ne!(pair.case_id, "secret");
        }
    }
}
