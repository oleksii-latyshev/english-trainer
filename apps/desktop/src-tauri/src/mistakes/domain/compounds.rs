use std::collections::HashSet;

const MIN_PIECE_CHARS: usize = 2;
const MAX_PIECES: usize = 4;

pub fn compound_runs<A: AsRef<str>, B: AsRef<str>>(words: &[A], other: &[B]) -> Vec<usize> {
    let known: HashSet<&str> = other.iter().map(AsRef::as_ref).collect();
    let mut runs = Vec::new();
    let mut start = 0;
    while start < words.len() {
        let run = (2..=MAX_PIECES)
            .rev()
            .filter(|pieces| start + pieces <= words.len())
            .find(|pieces| {
                let run = &words[start..start + pieces];
                run.iter()
                    .all(|piece| piece.as_ref().chars().count() >= MIN_PIECE_CHARS)
                    && known.contains(run.iter().map(AsRef::as_ref).collect::<String>().as_str())
            })
            .unwrap_or(1);
        runs.push(run);
        start += run;
    }
    runs
}

pub fn joined_compounds<A: AsRef<str>, B: AsRef<str>>(words: &[A], other: &[B]) -> Vec<String> {
    let mut start = 0;
    compound_runs(words, other)
        .into_iter()
        .map(|run| {
            let piece = words[start..start + run]
                .iter()
                .map(AsRef::as_ref)
                .collect::<String>();
            start += run;
            piece
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaced_pieces_join_only_where_the_other_side_has_the_joined_word() {
        assert_eq!(
            joined_compounds(&["front", "end", "work"], &["frontend", "work"]),
            ["frontend", "work"]
        );
        assert_eq!(
            joined_compounds(&["front", "end", "work"], &["front", "end", "work"]),
            ["front", "end", "work"]
        );
        assert_eq!(
            joined_compounds(&["state", "of", "the", "art"], &["stateoftheart"]),
            ["stateoftheart"]
        );
    }

    #[test]
    fn a_one_letter_piece_never_joins() {
        assert_eq!(joined_compounds(&["a", "part"], &["apart"]), ["a", "part"]);
        assert_eq!(joined_compounds(&["a", "lot"], &["alot"]), ["a", "lot"]);
    }
}
