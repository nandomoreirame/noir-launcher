use crate::search::fuzzy_score;

/// Splits piped stdin into pickable lines: strips a trailing `\r`, skips
/// blank and whitespace-only lines, and preserves the order of the rest.
pub fn parse_lines(input: &str) -> Vec<String> {
    input
        .lines()
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// Ranks stdin lines against the typed query: an empty query returns every
/// line in input order, otherwise fuzzy matches sort by score with input
/// order breaking ties.
pub fn rank_lines(query: &str, lines: &[String]) -> Vec<String> {
    let query = query.trim();
    if query.is_empty() {
        return lines.to_vec();
    }
    let mut scored: Vec<(i32, usize)> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| fuzzy_score(query, line).map(|score| (score, index)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored
        .into_iter()
        .map(|(_, index)| lines[index].clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn parse_lines_strips_carriage_returns_and_skips_blanks() {
        assert_eq!(
            parse_lines("alpha\r\n\r\n  \nbeta\r\ngamma\n"),
            lines(&["alpha", "beta", "gamma"])
        );
    }

    #[test]
    fn rank_lines_returns_input_order_for_an_empty_query() {
        let input = lines(&["beta", "alpha", "gamma"]);
        assert_eq!(rank_lines("", &input), input);
        assert_eq!(rank_lines("   ", &input), input);
    }

    #[test]
    fn rank_lines_sorts_fuzzy_matches_with_stable_ties() {
        let input = lines(&["clip one", "clip two", "clear clip"]);
        assert_eq!(
            rank_lines("clip", &input),
            lines(&["clip one", "clip two", "clear clip"])
        );
    }

    #[test]
    fn rank_lines_drops_non_matches() {
        let input = lines(&["firefox", "ghostty"]);
        assert_eq!(rank_lines("fire", &input), lines(&["firefox"]));
    }
}
