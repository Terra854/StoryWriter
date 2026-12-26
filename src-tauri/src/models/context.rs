// Defines serialized Rust models for Context. These serde types are part of the JSON boundary
// between TypeScript, project files, and backend services.
use serde::{Deserialize, Serialize};

/// Carries Context Item data across the Context backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextItem {
    pub item_type: String,
    pub id: String,
    pub title: String,
    pub content: String,
    pub reason: String,
    pub priority: i32,
}

/// Carries Context Assembly Plan data across the Context backend boundary.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextAssemblyPlan {
    pub id: String,
    pub workflow: String,
    pub included: Vec<ContextItem>,
    pub excluded: Vec<ContextItem>,
    pub truncated: Vec<ContextItem>,
    pub estimated_input_tokens: usize,
    pub limit: usize,
    /// Retain old reports as unverified when they predate enforced budgets.
    #[serde(default)]
    pub budget: Option<TokenBudget>,
}

/// Purpose survives repairs and format fallbacks so retries cannot claim a smaller reserve.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutputClass {
    Probe,
    Chat,
    Selection,
    Analysis,
    Prose,
}

impl OutputClass {
    /// A result shorter than this class allowance cannot be assumed useful.
    pub fn minimum(self) -> usize {
        match self {
            Self::Probe => 64,
            Self::Chat => 256,
            Self::Selection | Self::Analysis => 512,
            Self::Prose => 1024,
        }
    }
}

/// Explain each cost without putting source text or document titles into diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BudgetComponent {
    pub origin: String,
    pub tokens: usize,
    pub omitted: Option<String>,
}

/// A local conservative estimate. A zero grant is a blocking decision, never an unlimited send.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenBudget {
    pub class: OutputClass,
    pub window: usize,
    pub input: usize,
    pub minimum: usize,
    pub preferred: usize,
    pub margin: usize,
    pub granted: usize,
    pub shortfall: usize,
    pub estimated: bool,
    pub components: Vec<BudgetComponent>,
}

impl TokenBudget {
    /// Used by final admission, where a missing allowance must stop before any service contact.
    pub fn require_fit(&self) -> Result<usize, String> {
        if self.shortfall > 0 || self.granted < self.minimum {
            let reason =
                if self.preferred < self.minimum { "output cap" } else { "context window" };
            return Err(format!("budget_exceeded: {reason} is {} tokens short. Reduce optional sources, enable splitting or select a larger verified window.", self.shortfall));
        }
        Ok(self.granted)
    }
}
