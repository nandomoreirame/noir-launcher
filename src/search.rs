use crate::calc;

/// Kind of actionable item displayed in the launcher results list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    Calc {
        expression: String,
        result: String,
    },
    App {
        exec: String,
        terminal: bool,
        icon: Option<String>,
    },
    Script {
        path: String,
        category: String,
        terminal: bool,
    },
    Submenu {
        category: String,
    },
}

/// Unified searchable entry in the launcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchItem {
    pub title: String,
    pub subtitle: String,
    pub keywords: Vec<String>,
    pub kind: EntryKind,
}

/// Computes a fuzzy match score for `query` against `target`.
///
/// Higher scores indicate better matches (prefix > word boundary > scattered subsequence).
pub fn fuzzy_score(query: &str, target: &str) -> Option<i32> {
    let q: Vec<char> = query.trim().to_lowercase().chars().collect();
    if q.is_empty() {
        return Some(0);
    }
    let t: Vec<char> = target.to_lowercase().chars().collect();
    if t.is_empty() {
        return None;
    }

    let mut qi = 0;
    let mut score = 0i32;
    let mut prev_match: Option<usize> = None;

    for (ti, &tc) in t.iter().enumerate() {
        if qi < q.len() && tc == q[qi] {
            score += 10;
            if ti == 0 {
                score += 25;
            } else {
                let prev = t[ti - 1];
                if prev == ' ' || prev == '-' || prev == '_' || prev == '.' {
                    score += 15;
                }
            }
            if let Some(pm) = prev_match {
                if ti == pm + 1 {
                    score += 12;
                }
            }
            prev_match = Some(ti);
            qi += 1;
        }
    }

    if qi != q.len() {
        return None;
    }

    // Prefer tighter / shorter targets on ties.
    score -= (t.len() as i32 - q.len() as i32).min(40);
    Some(score)
}

/// Ranks items against `query`, prepending an inline calculator result when applicable.
pub fn rank_items(query: &str, items: &[SearchItem], limit: usize) -> Vec<SearchItem> {
    let trimmed = query.trim();
    let mut results = Vec::new();

    if let Some(calc_result) = calc::evaluate(trimmed) {
        results.push(SearchItem {
            title: format!("= {calc_result}"),
            subtitle: format!("Calculate {trimmed} (Enter copies)"),
            keywords: vec![],
            kind: EntryKind::Calc {
                expression: trimmed.to_string(),
                result: calc_result,
            },
        });
    }

    rank_matches(trimmed, items, limit, results)
}

fn rank_matches(
    query: &str,
    items: &[SearchItem],
    limit: usize,
    mut results: Vec<SearchItem>,
) -> Vec<SearchItem> {
    if query.is_empty() {
        results.extend(items.iter().take(limit).cloned());
        return results;
    }
    let mut scored: Vec<(i32, &SearchItem)> = items
        .iter()
        .filter_map(|item| {
            let title_score = fuzzy_score(query, &item.title).map(|s| s + 20);
            let sub_score = fuzzy_score(query, &item.subtitle);
            let kw_score = item
                .keywords
                .iter()
                .filter_map(|kw| fuzzy_score(query, kw))
                .max();
            let best = [title_score, sub_score, kw_score]
                .into_iter()
                .flatten()
                .max()?;
            Some((best, item))
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(&b.1.title)));

    let remaining = limit.saturating_sub(results.len());
    results.extend(
        scored
            .into_iter()
            .take(remaining)
            .map(|(_, item)| item.clone()),
    );
    results
}

/// Returns the category entries for top-level browsing, in catalog order.
pub fn top_level_entries(items: &[SearchItem]) -> Vec<SearchItem> {
    items
        .iter()
        .filter(|item| matches!(item.kind, EntryKind::Submenu { .. }))
        .cloned()
        .collect()
}

/// Filters items belonging to a given submenu category (`Apps`, `Scripts`, `Install`, `Webapps`, `System`).
pub fn filter_by_category(category: &str, items: &[SearchItem]) -> Vec<SearchItem> {
    items
        .iter()
        .filter(|item| match &item.kind {
            EntryKind::App { .. } => category.eq_ignore_ascii_case("Apps"),
            EntryKind::Script { category: cat, .. } => cat.eq_ignore_ascii_case(category),
            EntryKind::Calc { .. } | EntryKind::Submenu { .. } => false,
        })
        .cloned()
        .collect()
}

/// Lists all category items when browsing and ranks only those items for a query.
pub fn submenu_entries(
    query: &str,
    category: &str,
    catalog: &[SearchItem],
    limit: usize,
) -> Vec<SearchItem> {
    let items = filter_by_category(category, catalog);
    let query = query.trim();
    if query.is_empty() {
        items
    } else {
        rank_matches(query, &items, limit, Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(title: &str) -> SearchItem {
        SearchItem {
            title: title.into(),
            subtitle: String::new(),
            keywords: vec![],
            kind: EntryKind::App {
                exec: "example".into(),
                terminal: false,
                icon: None,
            },
        }
    }

    #[test]
    fn filter_by_category_matches_script_tags_case_insensitively() {
        let installer = SearchItem {
            title: "Package installer".into(),
            subtitle: String::new(),
            keywords: vec![],
            kind: EntryKind::Script {
                path: "installer".into(),
                category: "Install".into(),
                terminal: false,
            },
        };
        let items = [app("Browser"), installer.clone()];

        for category in ["Install", "install"] {
            assert_eq!(filter_by_category(category, &items), [installer.clone()]);
        }
        assert!(filter_by_category("Webapps", &items).is_empty());
        assert!(filter_by_category("Scripts", &items).is_empty());
        assert_eq!(filter_by_category("Apps", &items), [items[0].clone()]);
    }

    #[test]
    fn submenu_entries_browses_all_apps_and_caps_typed_queries() {
        let mut items: Vec<_> = (1..=12)
            .map(|index| app(&format!("Demo app {index:02}")))
            .collect();
        let apps = items.clone();
        items.push(SearchItem {
            title: "Demo app installer".into(),
            subtitle: String::new(),
            keywords: vec![],
            kind: EntryKind::Script {
                path: "installer".into(),
                category: "Install".into(),
                terminal: false,
            },
        });

        assert_eq!(submenu_entries(" ", "Apps", &items, 8), apps);
        assert_eq!(submenu_entries("demo", "Apps", &items, 8), apps[..8]);
        assert!(submenu_entries("2+2", "Apps", &items, 8).is_empty());
    }

    #[test]
    fn top_level_entries_returns_only_categories_in_catalog_order() {
        let categories = ["Apps", "Scripts", "Install", "Webapps", "System"];
        let mut items: Vec<_> = categories
            .iter()
            .map(|&category| SearchItem {
                title: category.into(),
                subtitle: String::new(),
                keywords: vec![],
                kind: EntryKind::Submenu {
                    category: category.into(),
                },
            })
            .collect();
        items.insert(2, app("Browser"));

        let entries = top_level_entries(&items);
        let titles: Vec<_> = entries.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, categories);
    }

    #[test]
    fn prioritizes_prefix_and_word_boundary_matches() {
        let prefix = fuzzy_score("gho", "Ghostty").unwrap();
        let mid = fuzzy_score("gho", "Big Host").unwrap();
        assert!(prefix > mid);
        assert_eq!(fuzzy_score("xyz", "Ghostty"), None);
    }

    #[test]
    fn puts_calc_result_first_when_query_is_math() {
        let items = vec![SearchItem {
            title: "2048".to_string(),
            subtitle: "Game".to_string(),
            keywords: vec![],
            kind: EntryKind::App {
                exec: "2048".to_string(),
                terminal: false,
                icon: None,
            },
        }];
        let ranked = rank_items("2+2", &items, 8);
        assert!(!ranked.is_empty());
        assert_eq!(
            ranked[0].kind,
            EntryKind::Calc {
                expression: "2+2".to_string(),
                result: "4".to_string(),
            }
        );
    }
}
