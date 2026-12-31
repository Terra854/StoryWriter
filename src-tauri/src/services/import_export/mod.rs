//! Offline exchange and publication. Renderers consume only approved public blocks.
/// Reviewed reader artifacts and publication.
pub mod compiler;
/// Author-approved editable packages.
pub mod editable;
/// Reviewed file discovery and recoverable intake.
pub mod intake;
/// Bounded Word import and rich package rendering.
pub mod office;
/// Paginated output of the approved edition.
pub mod pdf;
/// Story-specific publication preferences.
pub mod profiles;
/// Existing in-process file exchange callers.
pub mod project_content;
/// Public text projection and paragraph formatting.
mod prose;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

/// Background cancellation and progress belonging to a single desktop request.
#[derive(Clone, Default)]
pub struct Job {
    pub(crate) stopped: Arc<AtomicBool>,
    pub(crate) report: Option<Arc<dyn Fn(&str, usize, usize) + Send + Sync>>,
}

impl Job {
    /// Check between bounded units and just before the final publication boundary.
    pub fn check(&self) -> Result<(), String> {
        if self.stopped.load(Ordering::Acquire) {
            Err("Operation cancelled.".into())
        } else {
            Ok(())
        }
    }
    /// Report completed work independently of editor and model operations.
    pub fn progress(&self, message: &str, done: usize, total: usize) -> Result<(), String> {
        self.check()?;
        if let Some(report) = &self.report {
            report(message, done, total)
        }
        self.check()
    }
}

/// Format choices shared across reader outputs. No paths or private selections belong here.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub numbering: String,
    pub start: usize,
    pub show_titles: bool,
    pub indent: bool,
    pub spacing: u8,
    pub separator: String,
    pub chapter_break: bool,
    pub page_size: String,
    pub font_size: u8,
    pub header: bool,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            numbering: "none".into(),
            start: 1,
            show_titles: true,
            indent: false,
            spacing: 6,
            separator: "* * *".into(),
            chapter_break: true,
            page_size: "book".into(),
            font_size: 12,
            header: true,
        }
    }
}

/// Reusable named layout without edition or project identity.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub name: String,
    pub layout: Layout,
}

/// Public metadata is supplied explicitly. Saved layouts stay private to the project.
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub title: String,
    pub byline: String,
    pub language: String,
    pub rights: String,
    pub dedication: String,
    pub front: String,
    pub back: String,
    pub layout: Layout,
    pub presets: Vec<Preset>,
}

/// One sequence of text sharing emphasis, with literal line breaks represented by newlines.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    /// Explicit verse breaks must remain hard breaks when re-emitted as Markdown.
    pub hard_break: bool,
}
/// A paragraph or subheading. Heading level zero denotes prose.
#[derive(Clone, Debug, Default)]
pub struct Block {
    pub heading: u8,
    pub runs: Vec<Run>,
}
/// A chapter or a front/back matter section in the final reading order.
#[derive(Clone, Debug, Default)]
pub struct Section {
    pub heading: String,
    pub blocks: Vec<Block>,
}
impl Section {
    /// A visible title owns level one. Subheadings retain their depth when titles are hidden.
    pub(super) fn heading_level(&self, block: &Block) -> u8 {
        if block.heading == 0 {
            0
        } else {
            (block.heading + u8::from(!self.heading.is_empty())).min(6)
        }
    }
}
/// Approved, source-free content for all adapters. Includes front matter as the first section.
#[derive(Clone, Debug, Default)]
pub struct Edition {
    pub profile: Profile,
    pub sections: Vec<Section>,
}

/// Use the compiler's public projection for advisory checks. The resulting text lives only
/// in the native analysis job. No reader output or preview token is created here.
pub(crate) fn preflight_prose(
    source: &str,
) -> Result<(Vec<Block>, std::collections::BTreeSet<&'static str>), String> {
    let mut warnings = std::collections::BTreeSet::new();
    let blocks = prose::chapter(source, None, "", &mut warnings)?;
    Ok((blocks, warnings))
}
