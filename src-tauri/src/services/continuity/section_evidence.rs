//! Retrieve exact manuscript excerpts for section passes and whole-draft comparisons.
use std::collections::{BTreeMap, HashMap, HashSet};

use super::continuity_audit::verified_citation;
use crate::models::continuity_audit::AuditCitation;
use crate::models::structured_response::StructuredResponse;
use crate::services::ai_harness::document_sections::{detect_document_sections, DocumentSection};

/// Keep the section identity attached to every excerpt that goes back to the model.
#[derive(Default)]
pub(super) struct Ledger<'a> {
    rows: Vec<(AuditCitation, &'a str)>,
    bytes: usize,
}

impl<'a> Ledger<'a> {
    /// Never truncate a quotation, drop its source label or split a Unicode character.
    fn add(&mut self, section: &'a DocumentSection, quote: &'a str, limit: usize) {
        let cost = section.id.len() + quote.len() + 3;
        if self.bytes + cost > limit {
            return;
        }
        let Some(citation) = verified_citation(section, quote) else { return };
        if self.includes(&citation) {
            return;
        }
        self.rows.push((citation, quote));
        self.bytes += cost;
    }

    /// Only an excerpt actually supplied to this pass can support a historical citation.
    pub(super) fn includes(&self, citation: &AuditCitation) -> bool {
        self.rows.iter().any(|(source, _)| {
            source.section_id == citation.section_id
                && source.start <= citation.start
                && citation.end <= source.end
        })
    }

    /// Return source text only. Model summaries never become evidence for a later finding.
    pub(super) fn render(&self) -> String {
        self.rows
            .iter()
            .map(|(source, text)| format!("{}: {text}", source.section_id))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Index content words once per sentence so distant scenes can be compared by subject.
struct Excerpt<'a> {
    section: &'a DocumentSection,
    text: &'a str,
    terms: Vec<String>,
}

/// Keep proper names and descriptive words. Adjacent matching terms carry extra weight.
fn terms(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.len() >= 3)
        .map(str::to_lowercase)
        .filter(|word| {
            !matches!(
                word.as_str(),
                "the"
                    | "and"
                    | "was"
                    | "had"
                    | "for"
                    | "her"
                    | "his"
                    | "she"
                    | "that"
                    | "from"
                    | "with"
                    | "but"
                    | "they"
                    | "were"
                    | "this"
                    | "there"
                    | "into"
                    | "been"
                    | "when"
                    | "him"
                    | "out"
                    | "one"
                    | "its"
                    | "would"
            )
        })
        .collect()
}

/// Surface a few pairs for the model to check, without turning similarity into a finding.
/// Only the first twelve occurrences per term participate, bounding work on common words.
pub(super) fn direct_comparisons(text: &str, limit: usize) -> String {
    let intro = "\n\nCompare these pairs of manuscript excerpts in context. Similar wording alone is not a conflict. If the same unchanged thing is described inconsistently, cite both passages in one finding.";
    if limit <= intro.len() {
        return String::new();
    }
    let sections = detect_document_sections(text);
    if sections.len() < 2 {
        return String::new();
    }
    let mut memory = SceneMemory::default();
    for section in &sections {
        memory.remember(section, None);
    }
    let mut seen: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut ranked = Vec::new();
    for (index, later) in memory.excerpts.iter().enumerate() {
        // Iterate earlier sentences in reading order to break equal scores reproducibly.
        let mut shared = BTreeMap::<usize, usize>::new();
        for word in later.terms.iter().collect::<HashSet<_>>() {
            let previous = seen.entry(word).or_default();
            for &earlier in previous.iter() {
                if memory.excerpts[earlier].section.id != later.section.id {
                    *shared.entry(earlier).or_default() += 1;
                }
            }
            if previous.len() < 12 {
                previous.push(index);
            }
        }
        for (earlier, count) in shared {
            let first = &memory.excerpts[earlier];
            if count >= 2 && first.text != later.text {
                let score = 1000 * count / (first.terms.len() + later.terms.len());
                ranked.push((std::cmp::Reverse(score), first.text, later.text));
            }
        }
    }
    ranked.sort_by_key(|row| row.0);
    let mut used = HashSet::new();
    let mut pairs = String::new();
    for (_, first, later) in ranked {
        if used.contains(first) || used.contains(later) {
            continue;
        }
        let line = format!("\n- {first} / {later}");
        if intro.len() + pairs.len() + line.len() <= limit {
            pairs.push_str(&line);
            used.extend([first, later]);
            if used.len() == 10 {
                break;
            }
        }
    }
    if pairs.is_empty() {
        pairs
    } else {
        format!("{intro}{pairs}")
    }
}

/// Only earlier authorized manuscript text enters this in-memory, per-audit index.
#[derive(Default)]
pub(super) struct SceneMemory<'a> {
    excerpts: Vec<Excerpt<'a>>,
    facts: Vec<(&'a DocumentSection, String)>,
}

impl<'a> SceneMemory<'a> {
    /// Index the actual draft even if the model omitted a detail or failed that scene.
    /// Indexing source material does not grant the scene successful audit coverage.
    pub(super) fn remember(
        &mut self,
        section: &'a DocumentSection,
        response: Option<&StructuredResponse>,
    ) {
        for sentence in section.text.split_inclusive(['.', '!', '?', '\n']).map(str::trim) {
            if sentence.is_empty() || sentence.starts_with('#') || sentence.len() > 320 {
                continue;
            }
            self.excerpts.push(Excerpt { section, text: sentence, terms: terms(sentence) });
        }
        if let Some(quotes) = response.and_then(|r| r.metadata["evidence_quotes"].as_array()) {
            self.facts.extend(
                quotes
                    .iter()
                    .filter_map(|v| v.as_str())
                    .filter(|q| q.len() <= 240 && verified_citation(section, q).is_some())
                    .take(3)
                    .map(|q| (section, q.to_owned())),
            );
        }
    }

    /// Reserve space for both salient facts and lexical matches, including details
    /// overlooked by the earlier model. Ranking only chooses context, never findings.
    pub(super) fn relevant(&self, target: &DocumentSection, limit: usize) -> Ledger<'_> {
        let words = terms(&target.text);
        let singles: HashSet<_> = words.iter().collect();
        let pairs: HashSet<_> = words.windows(2).collect();
        let mut ranked = Vec::new();
        for excerpt in &self.excerpts {
            let shared =
                excerpt.terms.iter().filter(|w| singles.contains(*w)).collect::<HashSet<_>>().len();
            if shared < 2 {
                continue;
            }
            let adjacent = excerpt.terms.windows(2).filter(|pair| pairs.contains(*pair)).count();
            ranked.push((shared + 5 * adjacent, excerpt));
        }
        ranked.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        let mut ledger = Ledger::default();
        for (_, excerpt) in ranked.iter().take(12) {
            ledger.add(excerpt.section, excerpt.text, limit / 2);
        }
        for (section, text) in &self.facts {
            ledger.add(section, text, limit);
        }
        ledger
    }
}
