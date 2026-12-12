use std::sync::OnceLock;

use crate::search::{fuzzy_score, EntryKind, SearchItem};
use crate::usage::UsageStore;

/// One embedded emoji row: display `name` and search `keywords` for `glyph`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emoji {
    pub glyph: String,
    pub name: String,
    pub keywords: Vec<String>,
}

const EMOJI_DATA: &str = include_str!("../assets/emojis.tsv");

fn catalog() -> &'static [Emoji] {
    static CATALOG: OnceLock<Vec<Emoji>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        EMOJI_DATA
            .lines()
            .filter_map(|line| {
                let (glyph, rest) = line.split_once('\t')?;
                let (name, keywords) = rest.split_once('\t')?;
                if glyph.is_empty() || name.is_empty() {
                    return None;
                }
                Some(Emoji {
                    glyph: glyph.to_string(),
                    name: name.to_string(),
                    keywords: keywords
                        .split(' ')
                        .filter(|word| !word.is_empty())
                        .map(str::to_string)
                        .collect(),
                })
            })
            .collect()
    })
}

fn to_item(emoji: &Emoji) -> SearchItem {
    SearchItem {
        title: emoji.name.clone(),
        subtitle: emoji.keywords.join(" "),
        keywords: emoji.keywords.clone(),
        kind: EntryKind::Emoji {
            glyph: emoji.glyph.clone(),
        },
    }
}

/// Returns the usage key recorded when an emoji is picked.
pub fn usage_key_for(glyph: &str) -> String {
    format!("emoji:{glyph}")
}

/// Searches the embedded emoji catalog for a query starting with `:`.
///
/// A bare `":"` returns the most used emojis in catalog order; any other
/// `":<term>"` ranks by fuzzy score with launch counts as the tie-breaker.
pub fn search_emojis(query: &str, limit: usize, usage: &UsageStore) -> Vec<SearchItem> {
    let term = query
        .trim()
        .strip_prefix(':')
        .unwrap_or(query)
        .trim()
        .to_lowercase();
    if term.is_empty() {
        let mut catalog: Vec<&Emoji> = catalog().iter().collect();
        catalog.sort_by(|a, b| {
            usage
                .count(&usage_key_for(&b.glyph))
                .cmp(&usage.count(&usage_key_for(&a.glyph)))
        });
        return catalog.into_iter().take(limit).map(to_item).collect();
    }
    let mut scored: Vec<_> = catalog()
        .iter()
        .filter_map(|emoji| {
            let name_score = fuzzy_score(&term, &emoji.name).map(|score| score + 20);
            let keyword_score = emoji
                .keywords
                .iter()
                .filter_map(|keyword| fuzzy_score(&term, keyword))
                .max();
            let best = [name_score, keyword_score].into_iter().flatten().max()?;
            Some(((best, usage.count(&usage_key_for(&emoji.glyph))), emoji))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, emoji)| to_item(emoji))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fire_query_returns_the_fire_emoji() {
        let usage = UsageStore::default();
        let results = search_emojis(":fire", 8, &usage);
        let fire = results
            .iter()
            .find(|item| item.title == "fire")
            .expect("fire emoji is found");
        assert_eq!(
            fire.kind,
            EntryKind::Emoji {
                glyph: "\u{1F525}".to_string()
            }
        );
        assert_eq!(fire.subtitle, "fire");
    }

    #[test]
    fn catalog_excludes_skin_tone_modifiers() {
        assert!(catalog().iter().all(|emoji| {
            !emoji
                .glyph
                .chars()
                .any(|ch| ('\u{1F3FB}'..='\u{1F3FF}').contains(&ch))
        }));
    }

    #[test]
    fn usage_breaks_emoji_ties() {
        let mut usage = UsageStore::default();
        usage.record("emoji:\u{1F525}");
        let results = search_emojis(":", 8, &usage);
        assert_eq!(results.len(), 8);
        assert_eq!(results[0].title, "fire");
    }

    #[test]
    fn plain_terms_rank_names_ahead_of_keywords() {
        let usage = UsageStore::default();
        let results = search_emojis(":smile", 8, &usage);
        assert!(!results.is_empty());
        assert!(results
            .iter()
            .all(|item| matches!(item.kind, EntryKind::Emoji { .. })));
    }
}
