use crate::search::fuzzy_score;

const ICON_MARKER: &str = "\0icon\x1f";

/// One parsed `--dmenu` candidate line with optional Lucide icon hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmenuEntry {
    pub text: String,
    pub icon: Option<String>,
}

/// Splits piped stdin into pickable entries: strips a trailing `\r`, extracts
/// optional `\0icon\x1f<name>` metadata, skips blank lines, and preserves order.
pub fn parse_lines(input: &str) -> Vec<DmenuEntry> {
    input
        .lines()
        .filter_map(|raw| {
            let line = raw.strip_suffix('\r').unwrap_or(raw);
            let (text, icon) = match line.split_once(ICON_MARKER) {
                Some((text, icon)) => {
                    let icon = icon.trim();
                    (text, (!icon.is_empty()).then(|| icon.to_string()))
                }
                None => (line, None),
            };
            if text.trim().is_empty() {
                return None;
            }
            Some(DmenuEntry {
                text: text.to_string(),
                icon,
            })
        })
        .collect()
}

/// Ranks stdin entries against the typed query: an empty query returns every
/// entry in input order, otherwise fuzzy matches on `text` sort by score with
/// input order breaking ties.
pub fn rank_lines(query: &str, entries: &[DmenuEntry]) -> Vec<DmenuEntry> {
    let query = query.trim();
    if query.is_empty() {
        return entries.to_vec();
    }
    let mut scored: Vec<(i32, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| fuzzy_score(query, &entry.text).map(|score| (score, index)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored
        .into_iter()
        .map(|(_, index)| entries[index].clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(values: &[&str]) -> Vec<DmenuEntry> {
        values
            .iter()
            .map(|value| DmenuEntry {
                text: value.to_string(),
                icon: None,
            })
            .collect()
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
    fn parse_lines_extracts_optional_icon_metadata() {
        let parsed = parse_lines(
            "hello\0icon\x1fclipboard\n[[ binary data 12 KiB png ]]\0icon\x1fimage\nplain\n",
        );
        assert_eq!(
            parsed,
            vec![
                DmenuEntry {
                    text: "hello".to_string(),
                    icon: Some("clipboard".to_string()),
                },
                DmenuEntry {
                    text: "[[ binary data 12 KiB png ]]".to_string(),
                    icon: Some("image".to_string()),
                },
                DmenuEntry {
                    text: "plain".to_string(),
                    icon: None,
                },
            ]
        );
    }

    #[test]
    fn rank_lines_matches_text_not_icon_metadata() {
        let parsed = parse_lines("alpha\0icon\x1fclipboard\nbeta\0icon\x1fimage\n");
        assert!(rank_lines("clipboard", &parsed).is_empty());
        assert_eq!(rank_lines("alp", &parsed).len(), 1);
    }

    #[test]
    fn rank_lines_prefers_exact_slash_command_prefix() {
        let parsed = parse_lines(
            "https://akitaonrails.com/2026/04/20/clean-code-para-agentes-de-ia/\n/clear - Clear clipboard history\n",
        );
        let ranked = rank_lines("/clear", &parsed);
        assert_eq!(ranked[0].text, "/clear - Clear clipboard history");
    }

    #[test]
    fn rank_lines_drops_non_matches() {
        let input = lines(&["firefox", "ghostty"]);
        assert_eq!(rank_lines("fire", &input), lines(&["firefox"]));
    }
}
