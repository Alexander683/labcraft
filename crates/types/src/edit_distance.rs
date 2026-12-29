//! The Levenshtein edit distance between two texts, in Unicode scalar values.

/// The fewest single-character insertions, deletions or substitutions that turn `a` into `b`.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current: Vec<usize> = Vec::with_capacity(b.len() + 1);
    for (i, ca) in a.chars().enumerate() {
        current.clear();
        current.push(i + 1);
        for (j, cb) in b.iter().enumerate() {
            let substitute = previous.get(j).copied().unwrap_or(usize::MAX).saturating_add(usize::from(ca != *cb));
            let insert = current.get(j).copied().unwrap_or(usize::MAX).saturating_add(1);
            let delete = previous.get(j + 1).copied().unwrap_or(usize::MAX).saturating_add(1);
            current.push(substitute.min(insert).min(delete));
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous.last().copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::edit_distance;

    #[test]
    fn equal_and_empty_texts() {
        assert_eq!(edit_distance("", ""), 0);
        assert_eq!(edit_distance("", "abc"), 3);
        assert_eq!(edit_distance("abc", ""), 3);
        assert_eq!(edit_distance("voltage", "voltage"), 0);
    }

    #[test]
    fn single_and_combined_edits() {
        // One substitution, one deletion, one insertion.
        assert_eq!(edit_distance("cat", "cut"), 1);
        assert_eq!(edit_distance("voltage", "voltge"), 1);
        assert_eq!(edit_distance("voltge", "voltage"), 1);
        // Classic Levenshtein distance: k->s, e->i, +g = 3.
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        // Adjacent transposition is two edits (substitute+substitute or delete+insert).
        assert_eq!(edit_distance("query_f46", "query_f64"), 2);
        // Symmetry.
        assert_eq!(edit_distance("sitting", "kitten"), 3);
    }

    #[test]
    fn counts_unicode_scalar_values_not_bytes() {
        // `é` is two UTF-8 bytes, one character: replacing `e` with `é` is one edit.
        assert_eq!(edit_distance("cafe", "café"), 1);
        assert_eq!(edit_distance("µV", "mV"), 1);
        assert_eq!(edit_distance("αβγ", "αδγ"), 1);
    }
}
