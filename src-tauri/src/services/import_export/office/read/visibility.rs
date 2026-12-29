//! Resolve only visibility properties from local Word styles. Fonts, hyperlinks and
//! unrelated formatting never need to be loaded to decide whether to expose a run.
use super::{child, enabled, parse, value, warn, word_name, Node, BAD, LIMIT, STRICT, WORD};
use std::collections::HashMap;

/// A missing switch inherits its prior value. Explicit false can reveal a hidden base style.
#[derive(Clone, Copy, Default)]
struct Switches([Option<bool>; 3]);

impl Switches {
    /// Keep each kind of hidden text independent so one false does not clear another property.
    fn read(props: Option<Node<'_, '_>>) -> Self {
        Self(
            ["vanish", "webHidden", "specVanish"]
                .map(|key| props.and_then(|p| child(p, key).map(|_| enabled(p, key)))),
        )
    }

    /// Later scopes override only the properties they explicitly specify.
    fn overlay(&mut self, next: Self) {
        for (current, new) in self.0.iter_mut().zip(next.0) {
            *current = new.or(*current);
        }
    }
}

/// Local style references, with conditional table rules handled conservatively.
struct Rule {
    parent: Option<String>,
    flags: Switches,
    conditional: bool,
}

/// Parsed once per document. No external resource or linked template is consulted.
#[derive(Default)]
pub(super) struct Styles {
    rules: HashMap<String, Rule>,
    defaults: HashMap<String, String>,
    base: Switches,
}

/// Read qualified attributes without assuming the document uses a particular XML prefix.
fn attr<'a>(node: Node<'a, '_>, key: &str) -> Option<&'a str> {
    node.attribute((WORD, key)).or_else(|| node.attribute((STRICT, key)))
}

impl Styles {
    /// Reject duplicate style definitions and cap lookup work independently of XML length.
    pub(super) fn parse(xml: &str) -> Result<Self, String> {
        let document = parse(xml)?;
        let root = document.root_element();
        if word_name(root) != "styles" {
            return Err(BAD.into());
        }
        let mut styles = Self::default();
        let defaults = child(root, "docDefaults")
            .and_then(|n| child(n, "rPrDefault"))
            .and_then(|n| child(n, "rPr"));
        styles.base = Switches::read(defaults);
        for node in root.children().filter(|n| word_name(*n) == "style") {
            let id = attr(node, "styleId").ok_or(BAD)?;
            if id.len() > 512 || styles.rules.len() >= 8192 {
                return Err(LIMIT.into());
            }
            let conditional = node
                .children()
                .filter(|n| word_name(*n) == "tblStylePr")
                .any(|n| Switches::read(child(n, "rPr")).0.contains(&Some(true)));
            let rule = Rule {
                parent: child(node, "basedOn").map(|n| value(n).to_owned()),
                flags: Switches::read(child(node, "rPr")),
                conditional,
            };
            if styles.rules.insert(id.into(), rule).is_some() {
                return Err(BAD.into());
            }
            if matches!(attr(node, "default"), Some("1" | "true" | "on")) {
                styles.defaults.insert(attr(node, "type").ok_or(BAD)?.into(), id.into());
            }
        }
        Ok(styles)
    }

    /// Walk at most 32 ancestors, applying the base first. A cyclic or incomplete chain
    /// cannot safely disclose text, even when its final style has no local visibility switch.
    fn inherit(&self, id: &str, flags: &mut Switches, depth: u8) -> bool {
        let Some(rule) = self.rules.get(id) else { return false };
        if depth >= 32
            || rule.conditional
            || rule.parent.as_deref().is_some_and(|parent| !self.inherit(parent, flags, depth + 1))
        {
            return false;
        }
        flags.overlay(rule.flags);
        true
    }

    /// Follow only scopes that the bounded paragraph and table reader has already accepted.
    pub(super) fn hidden(&self, run: Node<'_, '_>, warnings: &mut Vec<String>) -> bool {
        let mut flags = self.base;
        for (scope, props, reference, kind) in [
            ("tbl", "tblPr", "tblStyle", "table"),
            ("p", "pPr", "pStyle", "paragraph"),
            ("r", "rPr", "rStyle", "character"),
        ] {
            let Some(owner) = run.ancestors().find(|n| word_name(*n) == scope) else { continue };
            let id = child(owner, props)
                .and_then(|n| child(n, reference))
                .map(value)
                .or_else(|| self.defaults.get(kind).map(String::as_str));
            let Some(id) = id else { continue };
            if !self.rules.contains_key(id) {
                // Many Word producers use built-in headings without a styles part.
                warn(warnings, "Some Word styles are missing. Check visible text against the original before importing.");
            } else if !self.inherit(id, &mut flags, 0) {
                warn(warnings, "Text with unresolved or conditional visibility is omitted. Check the original Word document.");
                return true;
            }
        }
        flags.overlay(Switches::read(child(run, "rPr")));
        if flags.0.contains(&Some(true)) {
            warn(warnings, "Hidden runs are omitted.");
            return true;
        }
        false
    }
}
