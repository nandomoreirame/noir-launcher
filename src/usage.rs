use std::collections::BTreeMap;
use std::fmt::Write;

use crate::search::{EntryKind, SearchItem};

#[derive(Default)]
pub struct UsageStore {
    counts: BTreeMap<String, u64>,
}

impl UsageStore {
    pub fn count(&self, key: &str) -> u64 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    pub fn record(&mut self, key: &str) {
        let count = self.counts.entry(key.to_owned()).or_default();
        *count = count.saturating_add(1);
    }

    pub fn from_tsv(text: &str) -> Self {
        let counts = text
            .lines()
            .filter_map(|line| {
                let (key, count) = line.split_once('\t')?;
                if key.is_empty() {
                    return None;
                }
                Some((unescape_key(key)?, count.parse().ok()?))
            })
            .collect();
        Self { counts }
    }

    pub fn to_tsv(&self) -> String {
        let mut text = String::new();
        for (key, count) in &self.counts {
            for character in key.chars() {
                match character {
                    '\\' => text.push_str("\\\\"),
                    '\t' => text.push_str("\\t"),
                    '\n' => text.push_str("\\n"),
                    '\r' => text.push_str("\\r"),
                    character => text.push(character),
                }
            }
            writeln!(text, "\t{count}").expect("writing to a String cannot fail");
        }
        text
    }
}

fn unescape_key(key: &str) -> Option<String> {
    let mut decoded = String::with_capacity(key.len());
    let mut characters = key.chars();
    while let Some(character) = characters.next() {
        if character == '\\' {
            decoded.push(match characters.next()? {
                '\\' => '\\',
                't' => '\t',
                'n' => '\n',
                'r' => '\r',
                _ => return None,
            });
        } else {
            decoded.push(character);
        }
    }
    Some(decoded)
}

pub fn usage_key(item: &SearchItem) -> Option<String> {
    match &item.kind {
        EntryKind::App { exec, .. } => Some(format!("app:{exec}")),
        EntryKind::Script { path, .. } => Some(format!("script:{path}")),
        EntryKind::Calc { .. } | EntryKind::Submenu { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_one_count_per_launch() {
        let mut usage = UsageStore::default();
        assert_eq!(usage.count("app:ghostty"), 0);
        usage.record("app:ghostty");
        usage.record("app:ghostty");
        assert_eq!(usage.count("app:ghostty"), 2);
    }

    #[test]
    fn round_trips_counts_and_escapes_key_separators() {
        let mut usage = UsageStore::default();
        usage.record("app:ghostty");
        let script = "script:line\tbreak\nwith\\slash";
        usage.record(script);
        usage.record(script);

        let encoded = usage.to_tsv();
        assert_eq!(encoded.lines().count(), 2);
        let loaded = UsageStore::from_tsv(&encoded);
        assert_eq!(loaded.count("app:ghostty"), 1);
        assert_eq!(loaded.count(script), 2);
    }

    #[test]
    fn skips_malformed_rows_and_accepts_valid_counts() {
        let usage = UsageStore::from_tsv("missing-tab\napp:bad\tword\n\t3\napp:good\t4\n");
        assert_eq!(usage.to_tsv(), "app:good\t4\n");
    }

    #[test]
    fn derives_keys_only_for_apps_and_scripts() {
        let mut item = SearchItem {
            title: "Ghostty".into(),
            subtitle: String::new(),
            keywords: vec![],
            kind: EntryKind::App {
                exec: "ghostty".into(),
                terminal: false,
                icon: None,
            },
        };
        assert_eq!(usage_key(&item).as_deref(), Some("app:ghostty"));

        item.kind = EntryKind::Script {
            path: "example.sh".into(),
            category: "Scripts".into(),
            terminal: false,
        };
        assert_eq!(usage_key(&item).as_deref(), Some("script:example.sh"));

        item.kind = EntryKind::Calc {
            expression: "2+2".into(),
            result: "4".into(),
        };
        assert_eq!(usage_key(&item), None);

        item.kind = EntryKind::Submenu {
            category: "Apps".into(),
        };
        assert_eq!(usage_key(&item), None);
    }
}
