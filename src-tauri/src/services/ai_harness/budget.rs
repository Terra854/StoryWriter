//! Local, deterministic budget calculation shared by author previews and transport admission.
//! Byte counts intentionally overestimate common tokenizers when no verified tokenizer is present.
use crate::models::{
    ai_harness_assistant_chat::AssistantModelMessage,
    context::{BudgetComponent, ContextAssemblyPlan, ContextItem, OutputClass, TokenBudget},
    context_pin_context_entries::ContextEntryCandidate,
};
use std::collections::HashMap;

/// Compute the reserve without overflowing when a provider reports an unreasonable limit.
/// Saturating deficits represent impossible requests. A cap below minimum is never increased.
pub fn plan_budget(
    window: usize,
    input: usize,
    class: OutputClass,
    preferred: Option<usize>,
) -> TokenBudget {
    let minimum = class.minimum();
    let preferred = preferred.unwrap_or(minimum);
    let margin = 64.max(window.div_ceil(20));
    let available = window.saturating_sub(margin).saturating_sub(input);
    let shortfall = if preferred < minimum {
        minimum - preferred
    } else if available < minimum {
        input
            .saturating_sub(window.saturating_sub(margin))
            .saturating_add(margin.saturating_sub(window))
            .saturating_add(minimum - available)
    } else {
        0
    };
    TokenBudget {
        class,
        window,
        input,
        minimum,
        preferred,
        margin,
        shortfall,
        granted: if shortfall > 0 { 0 } else { preferred.min(available) },
        estimated: true,
        components: Vec::new(),
    }
}

/// Budget the complete rendered list, including role delimiters and reply priming.
/// Counting never makes a network call, even when a profile advertises tokenization.
pub fn estimate_messages(messages: &[AssistantModelMessage]) -> Result<usize, String> {
    if messages.is_empty() {
        return Err("budget_exceeded: no rendered input to count".into());
    }
    messages.iter().try_fold(3usize, |total, message| {
        total
            .checked_add(8)
            .and_then(|count| count.checked_add(message.role.len()))
            .and_then(|count| count.checked_add(message.content.len()))
            .ok_or_else(|| "budget_exceeded: input size is unknown".to_string())
    })
}

/// Retain the current instruction and target. Strip old conversation turns before
/// evidence, including an orphaned assistant reply that would lose its question.
pub fn trim_history(
    messages: &mut Vec<AssistantModelMessage>,
    window: usize,
    class: OutputClass,
    preferred: Option<usize>,
) -> usize {
    let original = messages.len();
    if original <= 2 {
        return 0;
    }
    let Ok(mut cost) = estimate_messages(messages) else {
        return 0;
    };
    let mut first = 1;
    while first + 1 < original {
        let plan = plan_budget(window, cost, class, preferred);
        if plan.shortfall == 0
            && plan.granted == plan.preferred
            && (first == 1 || messages[first].role != "assistant")
        {
            break;
        }
        let old = &messages[first];
        cost = cost.saturating_sub(8 + old.role.len() + old.content.len());
        first += 1;
    }
    messages.drain(1..first);
    first - 1
}

/// Compute cost on the final body, attaching only anonymous per-message origins.
pub fn rendered_budget(
    window: usize,
    messages: &[AssistantModelMessage],
    class: OutputClass,
    preferred: Option<usize>,
) -> Result<TokenBudget, String> {
    let input = estimate_messages(messages)?;
    let mut plan = plan_budget(window, input, class, preferred);
    plan.components.push(BudgetComponent { origin: "framing".into(), tokens: 3, omitted: None });
    for (index, m) in messages.iter().enumerate() {
        let origin = if index == 0 && m.role == "system" {
            "instructions"
        } else if index + 1 == messages.len() {
            "request"
        } else {
            "history"
        };
        plan.components.push(BudgetComponent {
            origin: origin.into(),
            tokens: 8 + m.role.len() + m.content.len(),
            omitted: None,
        });
    }
    Ok(plan)
}

/// Required evidence is preserved even when it blocks the request. An explicit
/// duplicate can upgrade a suggestion to a pin, never downgrade an existing pin.
pub fn required(candidate: &ContextEntryCandidate) -> bool {
    candidate.source == "pinned" || candidate.inclusion == "guaranteed"
}

/// Pack sources deterministically. The preview can still explain an oversized pin
/// and show the full draft. The final rendered budget is independently enforced.
pub fn pack_candidates(
    id: &str,
    workflow: &str,
    base_cost: usize,
    candidates: &[ContextEntryCandidate],
    window: usize,
    class: OutputClass,
) -> (ContextAssemblyPlan, Vec<ContextEntryCandidate>) {
    let mut unique: Vec<&ContextEntryCandidate> = Vec::new();
    let mut positions = HashMap::<(&str, &str), usize>::new();
    for item in candidates {
        let key = (item.item_type.as_str(), item.id.as_str());
        if let Some(&index) = positions.get(&key) {
            if required(item) && !required(unique[index]) {
                unique[index] = item;
            }
        } else {
            positions.insert(key, unique.len());
            unique.push(item);
        }
    }
    unique.sort_by_key(|item| (!required(item), item.priority));
    let mut selected = Vec::new();
    let mut included = Vec::new();
    let mut excluded = Vec::new();
    let mut components =
        vec![BudgetComponent { origin: "target".into(), tokens: base_cost, omitted: None }];
    let mut cost = base_cost;
    for candidate in unique {
        let tokens = candidate
            .content
            .len()
            .saturating_add(candidate.title.len())
            .saturating_add(candidate.reason.len())
            .saturating_add(candidate.source.len())
            .saturating_add(candidate.inclusion.len())
            .saturating_add(16);
        let projected = cost.saturating_add(tokens);
        let omit =
            !required(candidate) && plan_budget(window, projected, class, None).shortfall > 0;
        let reason = if omit {
            "Omitted to fit the context budget.".into()
        } else {
            candidate.reason.clone()
        };
        components.push(BudgetComponent {
            origin: if required(candidate) { "pin" } else { "evidence" }.into(),
            tokens,
            omitted: omit.then(|| reason.clone()),
        });
        let item = ContextItem {
            item_type: candidate.item_type.clone(),
            id: candidate.id.clone(),
            title: candidate.title.clone(),
            content: candidate.content.clone(),
            reason,
            priority: candidate.priority,
        };
        if omit {
            excluded.push(item);
        } else {
            cost = projected;
            included.push(item);
            selected.push(candidate.clone());
        }
    }
    let mut budget = plan_budget(window, cost, class, None);
    budget.components = components;
    (
        ContextAssemblyPlan {
            id: format!("context_plan_{id}_{workflow}"),
            workflow: workflow.into(),
            included,
            excluded,
            truncated: Vec::new(),
            estimated_input_tokens: cost,
            limit: window,
            budget: Some(budget),
        },
        selected,
    )
}

/// Canonical rendering for evidence shared by chat, broad rewrites and continuity.
pub fn evidence_block(candidates: &[ContextEntryCandidate]) -> String {
    let records = if candidates.is_empty() {
        "None".to_owned()
    } else {
        candidates
            .iter()
            .map(|candidate| {
                format!(
                    "- [{} / {}] {}: {} ({})",
                    candidate.source,
                    candidate.inclusion,
                    candidate.title,
                    candidate.content,
                    candidate.reason
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let scope = super::disclosure::approved_scene();
    if scope.mode == "scene" {
        if let Some(year) = scope.cutoff {
            // A viewpoint identifier is an author-side preference, never permission
            // to send that person's name, aliases, private sources or inferred secrets.
            let position = scope
                .cutoff_order
                .map_or_else(String::new, |order| format!(", within-year order {order}"));
            if super::disclosure::confirmed_only() {
                return format!("Scene cutoff year {year}{position}. Confirmed viewpoint knowledge only. Treat only the listed learned facts as established knowledge. Do not infer additional knowledge from the target prose.\n{records}");
            }
            return format!("Scene cutoff year {year}{position}. Viewpoint knowledge is unknown unless a record explicitly confirms it. Treat undated narrative as unverified.\n{records}");
        }
    }
    records
}

/// Re-render the last user message after each omission. The callback owns the
/// template, so even source text identical to a delimiter cannot change the target.
pub fn fit_rendered<F>(
    plan: &mut ContextAssemblyPlan,
    messages: &mut Vec<AssistantModelMessage>,
    candidates: &mut Vec<ContextEntryCandidate>,
    class: OutputClass,
    preferred: Option<usize>,
    render: F,
) where
    F: Fn(&str) -> String,
{
    let window = plan.limit;
    let mut omitted = Vec::new();
    messages.push(AssistantModelMessage {
        role: "user".into(),
        content: render(&evidence_block(candidates)),
    });
    let old_cost = estimate_messages(messages).unwrap_or(usize::MAX);
    // The chat completion cap can equal the whole context window. Reserve a quarter
    // for a useful reply before sacrificing optional evidence or history. Transport
    // still grants all remaining space up to the real cap and enforces the minimum.
    let reserve = if class == OutputClass::Chat {
        preferred.map(|cap| cap.min((window / 4).max(class.minimum())))
    } else {
        preferred
    };
    if trim_history(messages, window, class, reserve) > 0 {
        omitted.push(BudgetComponent {
            origin: "history".into(),
            tokens: old_cost.saturating_sub(estimate_messages(messages).unwrap_or(usize::MAX)),
            omitted: Some("Removed oldest conversation turns for the output reserve.".into()),
        });
    }
    while let Ok(mut budget) = rendered_budget(window, messages, class, preferred) {
        let drop = candidates
            .iter()
            .enumerate()
            .filter(|(_, c)| !required(c))
            .max_by_key(|(_, c)| c.priority)
            .map(|(i, _)| i);
        if drop.is_none()
            || (budget.granted >= reserve.unwrap_or(budget.minimum) && budget.shortfall == 0)
        {
            budget.components.extend(omitted);
            plan.estimated_input_tokens = budget.input;
            plan.budget = Some(budget);
            break;
        }
        let candidate = candidates.remove(drop.unwrap());
        if let Some(i) = plan
            .included
            .iter()
            .position(|item| item.item_type == candidate.item_type && item.id == candidate.id)
        {
            let mut item = plan.included.remove(i);
            item.reason = "Omitted for final rendered request budget.".into();
            omitted.push(BudgetComponent {
                origin: "evidence".into(),
                tokens: item.content.len(),
                omitted: Some(item.reason.clone()),
            });
            plan.excluded.push(item);
        }
        messages.last_mut().unwrap().content = render(&evidence_block(candidates));
    }
}
