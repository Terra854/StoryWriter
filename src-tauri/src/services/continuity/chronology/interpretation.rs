//! Conservative English checks for a model's proposed internal contradiction.
//! Inspect only the cited text. User-facing source verification is independent of these checks.
use crate::models::story_memory::EvidenceAnchor;
use regex::Regex;
use std::sync::LazyLock;

/// Story time and the speaker's knowledge can differ from a factual assertion by the narrator.
static PERSPECTIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:thought|believed|assumed|imagined|mistakenly|suspected|rumou?red|seemed|dreamed|dreamt|remembered|recalled|flashback|yesterday|tomorrow|previous|next day|years? earlier|might|perhaps|if)\b").unwrap()
});
/// An explicit transfer can reconcile different locations or holders.
static TRANSFER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:handed|gave|passed|transferred|lent|returned|delivered|received|retrieved|recovered|borrowed|moved|swapped|traded|repainted|replaced)\b").unwrap()
});

/// Keep adjectives such as east and west. Matching only the noun conflates distinct objects.
static RESTRICTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bthe ([\p{L}-]+(?: [\p{L}-]+){0,3}?) (?:(?:would|will|must|shall) )?(?:remain|remained|stay|stayed|be|was|is) (sealed|locked|closed|shut) (?:until|till) (.+)").unwrap()
});
/// An unlocking is an action on its grammatical object. A mention elsewhere is not sufficient.
static ACCESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(opened|unlocked|unsealed|opens|unlocks|unseals) the ([\p{L}-]+(?: [\p{L}-]+){0,3})",
    )
    .unwrap()
});
/// A state description can also establish the event without naming an actor.
static OPEN_STATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bthe ([\p{L}-]+(?: [\p{L}-]+){0,3}?) (?:was |is |stood )?(?:already )?(open|opened|unlocked|unsealed)\b").unwrap()
});
/// Parse one unambiguous clock. A bare "nine" could be either side of noon.
static CLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(noon|midday|midnight|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|[0-9]{1,2})(?::([0-9]{2}))?\b").unwrap()
});

/// Return minutes since midnight only if the passage supplies the time of day.
fn clock(s: &str) -> Option<u16> {
    let parsed = CLOCK.captures(s)?;
    let hour = &parsed[1];
    let minutes = parsed.get(2).map_or(Some(0), |m| m.as_str().parse::<u16>().ok())?;
    if minutes >= 60 {
        return None;
    }
    let mut h: u16 = match hour {
        "noon" | "midday" => return Some(720),
        "midnight" => return Some(0),
        _ => [
            "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
            "eleven", "twelve",
        ]
        .iter()
        .position(|&name| name == hour)
        .map(|i| i as u16)
        .or_else(|| hour.parse().ok())?,
    };
    let suffix = s[parsed[0].len()..].trim_start();
    let am = ["am", "a.m.", "that morning", "that same morning", "in the morning"]
        .iter()
        .any(|v| suffix.starts_with(v));
    let pm =
        ["pm", "p.m.", "that afternoon", "that same afternoon", "in the afternoon", "that evening"]
            .iter()
            .any(|v| suffix.starts_with(v));
    if (1..=12).contains(&h) && !(hour.starts_with('0') && parsed.get(2).is_some()) {
        if !am && !pm {
            return None;
        }
        h = h % 12 + if pm { 12 } else { 0 };
    } else if h > 23 || am || pm || parsed.get(2).is_none() {
        return None;
    }
    Some(h * 60 + minutes)
}

/// Resolve only explicit events on the restricted object, strictly before the stated end.
fn violates_window(rule: &str, event: &str) -> bool {
    let Some(boundary) = RESTRICTION.captures(rule) else { return false };
    let Some(cutoff) = clock(&boundary[3]) else { return false };
    // Do not lend a time to an action in a later sentence. In particular, the clock for a
    // different object should never make an undated action look impossibly early.
    let event = event.replace("a.m.", "am").replace("p.m.", "pm");
    event.split(['.', '!', '?', ';']).any(|clause| {
        let clause = clause.trim();
        if ["not ", "never ", "after ", "another day", "next morning"]
            .iter()
            .any(|v| clause.contains(v))
        {
            return false;
        }
        let mut times = clause
            .match_indices("at ")
            .filter(|(at, _)| *at == 0 || clause[..*at].ends_with(' '))
            .filter_map(|(at, _)| clock(&clause[at + 3..]));
        // "Before noon" is sufficient when noon is the quoted deadline. A clock at
        // the deadline itself is compatible, as are later actions.
        match (times.next(), times.next()) {
            (Some(actual), None) if actual < cutoff => {}
            (None, None) => {
                let mut before = clause
                    .match_indices("before ")
                    .filter(|(at, _)| *at == 0 || clause[..*at].ends_with(' '))
                    .filter_map(|(at, _)| clock(&clause[at + 7..]));
                if before.next() != Some(cutoff) || before.next().is_some() {
                    return false;
                }
            }
            _ => return false,
        }
        let opposed = |act: &str| {
            act.starts_with("open")
                || (act.starts_with("unlock") && &boundary[2] == "locked")
                || (act.starts_with("unseal") && &boundary[2] == "sealed")
        };
        ACCESS.captures_iter(clause).any(|action| {
            let target = action[2]
                .split_whitespace()
                .take_while(|word| !matches!(*word, "at" | "and" | "with" | "before" | "then"))
                .collect::<Vec<_>>()
                .join(" ");
            opposed(&action[1]) && target == boundary[1]
        }) || OPEN_STATE
            .captures_iter(clause)
            .any(|action| action[1] == boundary[1] && opposed(&action[2]))
    })
}

/// Track the item inside a protected container separately from the object it may open.
/// A pickup from the same location, or the mention of another item, proves no conflict.
static STORED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:locked|put|hid|stored|left|placed|kept|sealed) (?:the|her|his|their) (?:only )?([\p{L}-]+(?: [\p{L}-]+){0,3}?) (?:in|inside|into) (?:the |a )?(?:sealed|locked|closed) ([\p{L}-]+)\b").unwrap()
});
/// Require explicit identification of the same item when it reappears.
static TAKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:took|drew|pulled|produced|removed) the same ([\p{L}-]+(?: [\p{L}-]+){0,3}?) (?:out of|from) (?:her|his|their|the|a) ([\p{L}-]+)\b").unwrap()
});

/// Accept a positive custody conflict only with the same named item and a different source.
fn custody_conflict(stored: &str, taken: &str) -> bool {
    let (Some(item), Some(pickup)) = (STORED.captures(stored), TAKEN.captures(taken)) else {
        return false;
    };
    item[1] == pickup[1]
        && item[2] != pickup[2]
        && !taken.contains("after ")
        && !taken.contains("not ")
        && !stored.contains("not ")
}

/// Preserve familiar co-referential oppositions, including explicit prohibitions, and
/// parallel descriptions that differ only in a single property of the same subject.
fn opposing_claims(first: &str, second: &str) -> bool {
    fn words(s: &str) -> Vec<&str> {
        s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect()
    }
    let a = words(first);
    let b = words(second);
    // Sharing a grammatical frame alone ("owns a cat" / "owns a dog") is not a conflict.
    if a.len() == b.len() && a.len() >= 3 && a[..a.len() - 1] == b[..b.len() - 1] {
        let x = a[a.len() - 1];
        let y = b[b.len() - 1];
        let colors = [
            "red", "blue", "green", "black", "white", "pink", "yellow", "orange", "brown",
            "purple", "violet", "grey", "gray", "silver", "gold",
        ];
        if matches!(a[a.len() - 2], "is" | "was" | "were" | "are")
            && x != y
            && colors.contains(&x)
            && colors.contains(&y)
            && !matches!((x, y), ("grey", "gray") | ("gray", "grey"))
        {
            return true;
        }
        if matches!((x, y), ("alive", "dead") | ("dead", "alive")) {
            return true;
        }
    }
    // A ban on one person does not constrain a second actor performing the same action.
    let subject = |words: &[&str]| match words {
        ["in" | "during" | "year", date, ..] if date.parse::<u16>().is_ok() => 2,
        _ => 0,
    };
    let a = &a[subject(&a)..];
    let b = &b[subject(&b)..];
    let negative = |w: &&str| matches!(*w, "never" | "not" | "cannot" | "forbidden" | "unable");
    a.first() == b.first()
        && a.iter().any(negative) != b.iter().any(negative)
        && a.iter().skip(1).any(|w| {
            w.len() >= 3
                && !matches!(*w, "the" | "was" | "and" | "her" | "his" | "that" | "had")
                && b.contains(w)
        })
}

/// Downgrade uncertain inferences without losing navigation. An extra quoted sentence
/// may corroborate a conflict, but cannot make unrelated objects count as the same one.
pub(super) fn question(evidence: &[EvidenceAnchor], high: bool) -> Option<&'static str> {
    let uncertain = "Do these passages describe the same thing, at the same time, in incompatible ways? Check the context before revising.";
    // Keep the local check bounded even if a provider submits unusually large passages.
    if evidence.len() > 6 || evidence.iter().any(|a| a.quote.len() > 2048) {
        return Some(uncertain);
    }
    let quotes = evidence
        .iter()
        .map(|a| a.quote.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>();
    if quotes.iter().any(|q| PERSPECTIVE.is_match(q)) {
        return Some("Is this a current fact, a recollection or someone's belief? Check the viewpoint and timing before revising.");
    }
    if quotes.iter().any(|q| TRANSFER.is_match(q)) {
        return Some("Could a transfer or change explain the difference between these passages?");
    }
    let pair = |check: fn(&str, &str) -> bool| {
        quotes
            .iter()
            .enumerate()
            .any(|(i, a)| quotes.iter().enumerate().any(|(j, b)| i != j && check(a, b)))
    };
    if pair(custody_conflict) || pair(violates_window) {
        return None;
    }
    if quotes.iter().any(|q| {
        q.contains("until ")
            || q.contains("till ")
            || q.contains("sealed")
            || q.contains("locked")
            || q.contains("opened")
    }) {
        return Some("Which object changed state, and when? The passages may describe separate objects or compatible points in time.");
    }
    if high && !pair(opposing_claims) {
        return Some(uncertain);
    }
    None
}
