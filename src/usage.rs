use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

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

    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Self::from_tsv(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn persist_launch(&mut self, path: &Path, key: &str) -> io::Result<()> {
        let dir = path.parent().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage file has no parent directory",
            )
        })?;
        fs::create_dir_all(dir)?;
        // Lock a separate file so the lock stays valid when usage.tsv is replaced.
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path.with_extension("lock"))?;
        lock.lock()?;

        let mut updated = Self::load(path)?;
        updated.record(key);
        let (mut file, temporary_path) = create_temp_file(path)?;
        let result = file
            .write_all(updated.to_tsv().as_bytes())
            .and_then(|()| file.sync_all())
            .and_then(|()| fs::rename(&temporary_path, path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary_path);
        }
        result?;
        *self = updated;
        Ok(())
    }
}

fn create_temp_file(path: &Path) -> io::Result<(File, PathBuf)> {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let temporary_path = path.with_extension(format!("{}.{id}.tmp", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary_path)
        {
            Ok(file) => return Ok((file, temporary_path)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
}

pub fn state_file(state_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf> {
    state_home
        .filter(|path| path.is_absolute())
        .map(Path::to_path_buf)
        .or_else(|| {
            home.filter(|path| path.is_absolute())
                .map(|path| path.join(".local/state"))
        })
        .map(|path| path.join("noir-launcher/usage.tsv"))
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
        EntryKind::Emoji { glyph } => Some(crate::emojis::usage_key_for(glyph)),
        EntryKind::Calc { .. }
        | EntryKind::Copy { .. }
        | EntryKind::Submenu { .. }
        | EntryKind::Settings => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("noir-usage-{}-{id}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn state_file_prefers_absolute_xdg_state_home() {
        let temp = TempDir::new();
        let xdg = temp.0.join("state");
        let home = temp.0.join("home");
        let expected = home.join(".local/state/noir-launcher/usage.tsv");

        assert_eq!(
            state_file(Some(&xdg), Some(&home)),
            Some(xdg.join("noir-launcher/usage.tsv"))
        );
        assert_eq!(state_file(None, Some(&home)), Some(expected.clone()));
        assert_eq!(
            state_file(Some(Path::new("relative")), Some(&home)),
            Some(expected)
        );
        assert_eq!(state_file(None, None), None);
    }

    #[test]
    fn loads_missing_state_as_empty_and_persists_private_counts() {
        let temp = TempDir::new();
        let path = temp.0.join("state/usage.tsv");
        let mut usage = UsageStore::load(&path).unwrap();
        assert_eq!(usage.count("app:example"), 0);
        assert!(!path.exists());

        usage.persist_launch(&path, "app:example").unwrap();
        usage.persist_launch(&path, "script:example").unwrap();
        let restored = UsageStore::load(&path).unwrap();
        assert_eq!(restored.count("app:example"), 1);
        assert_eq!(restored.count("script:example"), 1);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 2);
    }

    #[test]
    fn concurrent_launches_preserve_every_count() {
        let temp = TempDir::new();
        let path = temp.0.join("usage.tsv");
        std::thread::scope(|scope| {
            for _ in 0..4 {
                let path = &path;
                scope.spawn(move || {
                    let mut usage = UsageStore::default();
                    for _ in 0..8 {
                        usage.persist_launch(path, "app:example").unwrap();
                    }
                });
            }
        });
        assert_eq!(UsageStore::load(&path).unwrap().count("app:example"), 32);
    }

    #[test]
    fn failed_save_preserves_existing_counts() {
        let temp = TempDir::new();
        let blocked = temp.0.join("not-a-directory");
        fs::write(&blocked, "data").unwrap();
        let mut usage = UsageStore::from_tsv("app:example\t2\n");
        assert!(usage
            .persist_launch(&blocked.join("usage.tsv"), "app:example")
            .is_err());
        assert_eq!(usage.count("app:example"), 2);
    }

    #[test]
    fn derives_keys_for_emojis() {
        let item = SearchItem {
            title: "fire".into(),
            subtitle: "fire".into(),
            keywords: vec!["fire".into()],
            kind: EntryKind::Emoji {
                glyph: "\u{1F525}".into(),
            },
        };
        assert_eq!(usage_key(&item).as_deref(), Some("emoji:\u{1F525}"));
    }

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
            output: false,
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
