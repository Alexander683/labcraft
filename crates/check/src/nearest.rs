//! Nearest-name suggestions for unknown values, functions, types and libraries (`LC2001`–`LC2004`).
//!
//! Uses [`labcraft_types::edit_distance`] with a strict unique-minimum rule (ties produce no fix) and a deterministic
//! comparison budget so a hostile file with thousands of unknown names in a large library stays cheap.

use labcraft_types::{Edit, Fix, Span, edit_distance};

/// Names longer than this many Unicode scalar values are never matched.
pub(crate) const MAX_NAME_LEN: usize = 64;

/// A candidate set larger than this is skipped in O(1) to keep results order-independent and cheap.
pub(crate) const MAX_CANDIDATES: usize = 4_096;

/// Deterministic total candidate checks allowed across one `check` run.
pub(crate) const MAX_BUDGET: usize = 256_000;

/// Deterministic work budget for nearest-name lookups during one check pass.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Budget {
    remaining: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Self::new()
    }
}

impl Budget {
    pub(crate) const fn new() -> Self {
        Budget { remaining: MAX_BUDGET }
    }

    fn allow(&mut self, count: usize) -> bool {
        if count == 0 || count > MAX_CANDIDATES || count > self.remaining {
            return false;
        }
        self.remaining -= count;
        true
    }
}

/// The single nearest candidate to `query` within one third of the longer name, or `None` if none is near enough or
/// two distinct candidates tie for the fewest edits.
pub(crate) fn nearest_name<'a, I>(query: &str, candidates: I, count: usize, budget: &mut Budget) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    let q_len = query.chars().count();
    if q_len == 0 || q_len > MAX_NAME_LEN || !budget.allow(count) {
        return None;
    }
    let mut best: Option<(usize, &'a str)> = None;
    let mut tied = false;
    for candidate in candidates {
        if candidate == query {
            continue;
        }
        let c_len = candidate.chars().count();
        if c_len == 0 || c_len > MAX_NAME_LEN {
            continue;
        }
        let longest = q_len.max(c_len);
        let max_edits = longest / 3;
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
    use super::{Budget, MAX_CANDIDATES, MAX_NAME_LEN, nearest_name};

    #[test]
    fn finds_unique_nearest_name() {
        let mut budget = Budget::new();
        let names = ["voltage", "current", "limit"];
        assert_eq!(nearest_name("voltge", names, names.len(), &mut budget), Some("voltage"));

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

        let mut tiny = Budget { remaining: 2 };
        let three = ["voltage", "current", "limit"];
        assert_eq!(nearest_name("voltge", three, three.len(), &mut tiny), None);

        let mut large_budget = Budget::new();
        assert_eq!(nearest_name("voltge", ["voltage"], MAX_CANDIDATES + 1, &mut large_budget), None);
    }
}
