//! Nearest-name suggestions for unknown values, functions, types and libraries (`LC2001`–`LC2004`).
//!
//! Uses [`labcraft_types::edit_distance`] with a strict unique-minimum rule (ties produce no fix) and a deterministic
//! comparison budget so a hostile file with thousands of unknown names in a large library stays cheap.

use labcraft_types::{Edit, Fix, Span, edit_distance};

/// Names longer than this many Unicode scalar values are never matched.
pub(crate) const MAX_NAME_LEN: usize = 64;

/// A candidate set larger than this is skipped in O(1) to keep results order-independent and cheap.
pub(crate) const MAX_CANDIDATES: usize = 4_096;

/// Deterministic total work allowed across one `check` run.
pub(crate) const MAX_BUDGET: usize = 20_000_000;

/// Work charged per candidate inspected, even when its length skips an edit-distance comparison.
pub(crate) const CANDIDATE_LOOK_COST: usize = 8;

/// Character count of `text` when it is non-empty and at most `MAX_NAME_LEN`, or `None` otherwise.
fn bounded_len(text: &str) -> Option<usize> {
    if text.is_empty() || text.len() > MAX_NAME_LEN * 4 {
        return None;
    }
    let len = if text.is_ascii() { text.len() } else { text.chars().count() };
    (len <= MAX_NAME_LEN).then_some(len)
}

/// Deterministic work budget for nearest-name lookups during one check pass.
///
/// Work is charged as [`CANDIDATE_LOOK_COST`] per candidate inspected plus `query_len * candidate_len` for each
/// comparison. When a lookup cannot be paid in full, no fix is proposed and the budget is exhausted so results stay
/// independent of candidate iteration order and later lookups exit in O(1).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Budget {
    remaining: usize,
    used: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Self::new()
    }
}

impl Budget {
    pub(crate) const fn new() -> Self {
        Budget { remaining: MAX_BUDGET, used: 0 }
    }

    pub(crate) const fn can_search(&self, query: &str) -> bool {
        self.remaining > 0 && !query.is_empty() && query.len() <= MAX_NAME_LEN * 4
    }

    #[cfg(test)]
    pub(crate) const fn used(&self) -> usize {
        self.used
    }

    fn charge(&mut self, cost: usize) {
        self.remaining = self.remaining.saturating_sub(cost);
        self.used = self.used.saturating_add(cost);
    }
}

/// The single nearest candidate to `query` within one third of the longer name, or `None` if none is near enough,
/// two distinct candidates tie for the fewest edits, or the remaining budget cannot pay for the full lookup.
pub(crate) fn nearest_name<'a, I>(query: &str, candidates: I, count: usize, budget: &mut Budget) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
    I::IntoIter: Clone,
{
    if budget.remaining == 0 || count == 0 || count > MAX_CANDIDATES {
        return None;
    }
    let q_len = bounded_len(query)?;
    let look_cost = count.saturating_mul(CANDIDATE_LOOK_COST);
    if look_cost > budget.remaining {
        budget.remaining = 0;
        return None;
    }
    let iter = candidates.into_iter();
    let mut cost: usize = look_cost;
    for candidate in iter.clone() {
        if candidate == query {
            continue;
        }
        let Some(c_len) = bounded_len(candidate) else {
            continue;
        };
        let max_edits = q_len.max(c_len) / 3;
        if max_edits == 0 || q_len.abs_diff(c_len) > max_edits {
            continue;
        }
        cost = cost.saturating_add(q_len.saturating_mul(c_len));
        if cost > budget.remaining {
            budget.remaining = 0;
            return None;
        }
    }
    budget.charge(cost);
    if cost == look_cost {
        return None;
    }
    let mut best: Option<(usize, &'a str)> = None;
    let mut tied = false;
    for candidate in iter {
        if candidate == query {
            continue;
        }
        let Some(c_len) = bounded_len(candidate) else {
            continue;
        };
        let max_edits = q_len.max(c_len) / 3;
        if max_edits == 0 {
            continue;
        }
        let limit = best.map_or(max_edits, |(distance, _)| distance.min(max_edits));
        if q_len.abs_diff(c_len) > limit {
            continue;
        }
        let distance = edit_distance(query, candidate);
        if distance == 0 || distance > max_edits {
            continue;
        }
        match best {
            None => {
                best = Some((distance, candidate));
                tied = false;
            }
            Some((best_distance, _)) if distance < best_distance => {
                best = Some((distance, candidate));
                tied = false;
            }
            Some((best_distance, best_name)) if distance == best_distance && candidate != best_name => {
                tied = true;
            }
            _ => {}
        }
    }
    if tied { None } else { best.map(|(_, name)| name) }
}

/// A `did you mean \`suggested\`?` fix replacing `span` with `suggested`.
pub(crate) fn fix_for(suggested: String, span: Option<Span>) -> Fix {
    let edits = span.map(|span| vec![Edit { span, text: suggested.clone() }]).unwrap_or_default();
    Fix { title: format!("did you mean `{suggested}`?"), edits }
}

#[cfg(test)]
mod tests {
    use super::{Budget, CANDIDATE_LOOK_COST, MAX_CANDIDATES, MAX_NAME_LEN, nearest_name};

    #[test]
    fn finds_unique_nearest_name() {
        let mut budget = Budget::new();
        let names = ["voltage", "current", "limit"];
        assert_eq!(nearest_name("voltge", names, names.len(), &mut budget), Some("voltage"));
        assert_eq!(budget.used(), names.len() * CANDIDATE_LOOK_COST + 6 * 7 + 6 * 7 + 6 * 5);

        let fns = ["query_f64", "query_i32", "open", "close"];
        assert_eq!(nearest_name("query_f46", fns, fns.len(), &mut budget), Some("query_f64"));
    }

    #[test]
    fn returns_none_when_far_or_tied() {
        let mut budget = Budget::new();
        let names = ["voltage", "current"];
        assert_eq!(nearest_name("nowhere", names, names.len(), &mut budget), None);

        let tied = ["alpha", "alphe"];
        assert_eq!(nearest_name("alpho", tied, tied.len(), &mut budget), None);

        let dup = ["voltage", "voltage"];
        assert_eq!(nearest_name("voltge", dup, dup.len(), &mut budget), Some("voltage"));
    }

    #[test]
    fn respects_length_cap_and_budget() {
        let long = "a".repeat(MAX_NAME_LEN + 1);
        let mut budget = Budget::new();
        let names = [long.as_str()];
        assert_eq!(nearest_name(&long, names, names.len(), &mut budget), None);
        assert_eq!(budget.used(), 0);

        // Cost of comparing "voltge" (6) with ["voltage" (7), "current" (7), "limit" (5)] is 3 * 8 + 114 = 138.
        let three = ["voltage", "current", "limit"];
        let expected = three.len() * CANDIDATE_LOOK_COST + 6 * 7 + 6 * 7 + 6 * 5;
        let mut too_small = Budget { remaining: expected - 1, used: 0 };
        assert_eq!(nearest_name("voltge", three, three.len(), &mut too_small), None);
        assert_eq!(too_small.used(), 0);

        let mut exact = Budget { remaining: expected, used: 0 };
        assert_eq!(nearest_name("voltge", three, three.len(), &mut exact), Some("voltage"));
        assert_eq!(exact.used(), expected);

        // Length-filtered candidates still charge CANDIDATE_LOOK_COST per look so short-vs-long queries stay bounded.
        let long_candidates: Vec<String> = (0..10).map(|i| format!("{}{i:02}", "a".repeat(58))).collect();
        let long_refs: Vec<&str> = long_candidates.iter().map(String::as_str).collect();
        let mut look_budget = Budget { remaining: long_refs.len() * CANDIDATE_LOOK_COST, used: 0 };
        assert_eq!(nearest_name("short", long_refs.iter().copied(), long_refs.len(), &mut look_budget), None);
        assert_eq!(look_budget.used(), long_refs.len() * CANDIDATE_LOOK_COST);
        assert!(!look_budget.can_search("short"));

        let mut large_budget = Budget::new();
        assert_eq!(nearest_name("voltge", ["voltage"], MAX_CANDIDATES + 1, &mut large_budget), None);
        assert_eq!(large_budget.used(), 0);
    }
}
