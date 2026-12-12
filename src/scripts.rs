use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

/// Dotfiles script annotated with `# @launcher.*` metadata headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptEntry {
    pub title: String,
    pub description: String,
    pub category: String,
    pub keywords: Vec<String>,
    pub terminal: bool,
    pub output: bool,
    pub path: String,
}

/// Parses `# @launcher.*` headers from the top of a script file.
pub fn parse_script_metadata(path: &Path, content: &str) -> Option<ScriptEntry> {
    let mut title = None;
    let mut description = String::new();
    let mut category = "Scripts".to_string();
    let mut keywords = Vec::new();
    let mut terminal = false;
    let mut output = false;

    for line in content.lines().take(40) {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix('#').map(str::trim) else {
            if !trimmed.is_empty() {
                break;
            }
            continue;
        };
        let Some(meta) = rest.strip_prefix("@launcher.") else {
            continue;
        };

        if let Some(val) = meta.strip_prefix("title ") {
            let v = val.trim();
            if !v.is_empty() {
                title = Some(v.to_string());
            }
        } else if let Some(val) = meta.strip_prefix("description ") {
            description = val.trim().to_string();
        } else if let Some(val) = meta.strip_prefix("category ") {
            let v = val.trim();
            if !v.is_empty() {
                category = v.to_string();
            }
        } else if let Some(val) = meta.strip_prefix("keywords ") {
            keywords = parse_keywords(val.trim());
        } else if let Some(val) = meta.strip_prefix("terminal ") {
            terminal = val.trim().eq_ignore_ascii_case("true");
        } else if let Some(val) = meta.strip_prefix("output ") {
            output = val.trim().eq_ignore_ascii_case("true");
        }
    }

    let title = title?;
    Some(ScriptEntry {
        title,
        description,
        category,
        keywords,
        terminal,
        output,
        path: path.to_str()?.to_owned(),
    })
}

fn parse_keywords(raw: &str) -> Vec<String> {
    let inner = raw.trim().trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn script_dirs(home: Option<&Path>, override_value: Option<&OsStr>) -> Vec<PathBuf> {
    if let Some(value) = override_value {
        return env::split_paths(value)
            .filter(|path| !path.as_os_str().is_empty())
            .collect();
    }
    let Some(home) = home else {
        return Vec::new();
    };
    let dotfiles = home.join(".dotfiles");
    vec![
        dotfiles.join("bin/sys"),
        dotfiles.join("bin/utils"),
        dotfiles.join("configs/launcher/scripts"),
        home.join(".local/share/noir-launcher/scripts"),
    ]
}

/// Picks the script directories: `NOIR_LAUNCHER_SCRIPT_DIRS` wins when set
/// (even empty, which disables scripts), then the config file, then the
/// default dotfiles directories.
fn resolve_script_dirs(
    env: Option<&OsStr>,
    config: Option<&[PathBuf]>,
    defaults: Vec<PathBuf>,
) -> Vec<PathBuf> {
    if let Some(value) = env {
        return env::split_paths(value)
            .filter(|path| !path.as_os_str().is_empty())
            .collect();
    }
    if let Some(dirs) = config {
        return dirs.to_vec();
    }
    defaults
}

fn configured_script_dirs() -> Vec<PathBuf> {
    let home = env::var_os("HOME").filter(|value| !value.is_empty());
    let home = home.as_deref().map(Path::new);
    let override_value = env::var_os("NOIR_LAUNCHER_SCRIPT_DIRS");
    let defaults = script_dirs(home, None);
    let config = crate::config::get();
    resolve_script_dirs(
        override_value.as_deref(),
        config.script_dirs.as_deref(),
        defaults,
    )
}

/// Scans the configured directories for scripts annotated with `# @launcher.title`.
///
/// `NOIR_LAUNCHER_SCRIPT_DIRS` replaces the default dotfiles directories when set.
pub fn load_scripts() -> Vec<ScriptEntry> {
    scan_scripts(&configured_script_dirs())
}

fn scan_scripts(dirs: &[PathBuf]) -> Vec<ScriptEntry> {
    let roots = canonical_roots(dirs);
    let mut scripts = Vec::new();
    for dir in dirs {
        scan_dir(&roots, dir, 2, &mut scripts);
    }
    scripts.sort_by_cached_key(|a| a.title.to_lowercase());
    scripts
}

fn canonical_roots(dirs: &[PathBuf]) -> Vec<PathBuf> {
    dirs.iter()
        .filter_map(|dir| dir.canonicalize().ok())
        .filter(|dir| dir.is_dir())
        .collect()
}

fn is_inside(roots: &[PathBuf], canonical_path: &Path) -> bool {
    roots.iter().any(|root| canonical_path.starts_with(root))
}

/// Revalidate the indexed path and return the resolved target for execution.
pub fn validated_script_path(path: &Path) -> Option<PathBuf> {
    resolve_script_path(&canonical_roots(&configured_script_dirs()), path)
}

fn resolve_script_path(roots: &[PathBuf], path: &Path) -> Option<PathBuf> {
    let resolved = path.canonicalize().ok()?;
    (is_inside(roots, &resolved) && resolved.is_file()).then_some(resolved)
}

fn scan_dir(roots: &[PathBuf], dir: &Path, depth: u8, out: &mut Vec<ScriptEntry>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(resolved) = path.canonicalize() else {
            continue;
        };
        if !is_inside(roots, &resolved) {
            continue;
        }
        let Ok(metadata) = resolved.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            scan_dir(roots, &path, depth - 1, out);
        } else if metadata.is_file() {
            let Ok(content) = fs::read_to_string(&resolved) else {
                continue;
            };
            // Keep the indexed alias so execution can detect if it was retargeted.
            if let Some(script) = parse_script_metadata(&path, &content) {
                out.push(script);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SCRIPT: &str = "#!/bin/sh\n# @launcher.title Test Script\nexit 0\n";

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = env::temp_dir().join(format!("noir-scripts-{}-{id}", std::process::id()));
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
    fn indexes_scripts_under_a_symlinked_root() {
        let temp = TempDir::new();
        let root = temp.0.join("scripts");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("inside"), SCRIPT).unwrap();
        let alias = temp.0.join("configured");
        symlink(&root, &alias).unwrap();

        let scripts = scan_scripts(std::slice::from_ref(&alias));
        assert_eq!(scripts.len(), 1);
        assert_eq!(scripts[0].path, alias.join("inside").to_str().unwrap());
    }

    #[test]
    fn skips_file_and_directory_symlinks_outside_the_roots() {
        let temp = TempDir::new();
        let root = temp.0.join("scripts");
        let outside = temp.0.join("scripts-other");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&outside).unwrap();
        fs::write(root.join("inside"), SCRIPT).unwrap();
        fs::write(outside.join("outside"), SCRIPT).unwrap();
        symlink(outside.join("outside"), root.join("escaped-file")).unwrap();
        symlink(&outside, root.join("escaped-dir")).unwrap();

        let scripts = scan_scripts(std::slice::from_ref(&root));
        assert_eq!(scripts.len(), 1);
        assert_eq!(scripts[0].path, root.join("inside").to_str().unwrap());
    }

    #[test]
    fn rejects_an_indexed_script_retargeted_outside_the_roots() {
        let temp = TempDir::new();
        let root = temp.0.join("scripts");
        fs::create_dir(&root).unwrap();
        let inside = root.join("inside");
        let outside = temp.0.join("outside");
        let alias = root.join("alias");
        fs::write(&inside, SCRIPT).unwrap();
        fs::write(&outside, SCRIPT).unwrap();
        symlink(&inside, &alias).unwrap();

        let dirs = [root];
        let scripts = scan_scripts(&dirs);
        let indexed = scripts
            .iter()
            .find(|script| Path::new(&script.path) == alias)
            .unwrap();
        let indexed_path = Path::new(&indexed.path);
        let roots = canonical_roots(&dirs);
        assert_eq!(
            resolve_script_path(&roots, indexed_path).unwrap(),
            inside.canonicalize().unwrap()
        );

        fs::remove_file(&alias).unwrap();
        symlink(&outside, &alias).unwrap();
        assert!(resolve_script_path(&roots, indexed_path).is_none());
    }

    #[test]
    fn resolve_script_dirs_prefers_env_then_config_then_defaults() {
        let defaults = vec![PathBuf::from("/defaults")];
        let config = vec![PathBuf::from("/config")];
        assert_eq!(
            resolve_script_dirs(Some(OsStr::new("/a:/b")), Some(&config), defaults.clone()),
            [PathBuf::from("/a"), PathBuf::from("/b")]
        );
        assert!(
            resolve_script_dirs(Some(OsStr::new("")), Some(&config), defaults.clone()).is_empty()
        );
        assert_eq!(
            resolve_script_dirs(None, Some(&config), defaults.clone()),
            config
        );
        assert_eq!(resolve_script_dirs(None, None, defaults.clone()), defaults);
    }

    #[test]
    fn script_dirs_defaults_to_dotfiles() {
        let home = env::temp_dir().join("noir-test-home");
        assert_eq!(
            script_dirs(Some(&home), None),
            [
                home.join(".dotfiles/bin/sys"),
                home.join(".dotfiles/bin/utils"),
                home.join(".dotfiles/configs/launcher/scripts"),
                home.join(".local/share/noir-launcher/scripts"),
            ]
        );
    }

    #[test]
    fn script_dirs_override_replaces_defaults_and_skips_empty_segments() {
        let home = env::temp_dir().join("noir-test-home");
        for value in ["/a:/b", "/a::/b"] {
            assert_eq!(
                script_dirs(Some(&home), Some(value.as_ref())),
                [PathBuf::from("/a"), PathBuf::from("/b")]
            );
        }
        assert!(script_dirs(Some(&home), Some("".as_ref())).is_empty());
        assert_eq!(
            script_dirs(None, Some("/a".as_ref())),
            [PathBuf::from("/a")]
        );
    }

    #[test]
    fn parses_launcher_headers_from_script() {
        let script = "\
#!/usr/bin/env bash
# @launcher.title Create WebApp
# @launcher.description Installs a site as an isolated browser app
# @launcher.category Webapps
# @launcher.keywords [\"webapp\", \"chrome\", \"site\"]
# @launcher.terminal true
echo 'hello'
";
        let entry = parse_script_metadata(Path::new("~/.dotfiles/bin/utils/webapp"), script)
            .expect("should parse script metadata");
        assert_eq!(entry.title, "Create WebApp");
        assert_eq!(
            entry.description,
            "Installs a site as an isolated browser app"
        );
        assert_eq!(entry.category, "Webapps");
        assert_eq!(entry.keywords, vec!["webapp", "chrome", "site"]);
        assert!(entry.terminal);
    }

    #[test]
    fn ignores_scripts_without_launcher_title() {
        let script = "#!/usr/bin/env bash\necho 'plain helper'\n";
        assert_eq!(
            parse_script_metadata(Path::new("/tmp/helper.sh"), script),
            None
        );
    }

    #[test]
    fn indexes_valid_metadata_with_unknown_fields() {
        let temp = TempDir::new();
        let script = "# @launcher.title Example\n# @launcher.foo ignored\n";
        fs::write(temp.0.join("example"), script).unwrap();
        let scripts = scan_scripts(std::slice::from_ref(&temp.0));
        assert_eq!(scripts.len(), 1);
        assert_eq!(scripts[0].title, "Example");
    }

    #[test]
    fn parses_keywords_with_or_without_brackets() {
        for keywords in [r#"["one", "two"]"#, r#""one", "two""#] {
            let script = format!("# @launcher.title Example\n# @launcher.keywords {keywords}\n");
            let metadata = parse_script_metadata(Path::new("example"), &script).unwrap();
            assert_eq!(metadata.keywords, ["one", "two"]);
        }
    }

    #[test]
    fn parses_output_header_for_inline_scripts() {
        let script = "#!/bin/sh\n# @launcher.title Translate\n# @launcher.output true\n";
        let metadata = parse_script_metadata(Path::new("example"), script).unwrap();
        assert!(metadata.output);
    }

    #[test]
    fn defaults_output_to_false() {
        for header in [
            "",
            "# @launcher.output false\n",
            "# @launcher.output False\n",
        ] {
            let script = format!("# @launcher.title Example\n{header}");
            let metadata = parse_script_metadata(Path::new("example"), &script).unwrap();
            assert!(!metadata.output);
        }
    }

    #[test]
    fn defaults_terminal_to_false() {
        for terminal in [
            "",
            "# @launcher.terminal false\n",
            "# @launcher.terminal False\n",
        ] {
            let script = format!("# @launcher.title Example\n{terminal}");
            let metadata = parse_script_metadata(Path::new("example"), &script).unwrap();
            assert!(!metadata.terminal);
        }
    }

    #[test]
    fn ignores_headers_beyond_line_forty() {
        let script = format!("{}# @launcher.title Example\n", "# Padding\n".repeat(40));
        assert!(parse_script_metadata(Path::new("example"), &script).is_none());
    }

    #[test]
    fn skips_non_utf8_files() {
        let temp = TempDir::new();
        fs::write(temp.0.join("invalid"), b"# @launcher.title Invalid\n\xff").unwrap();
        fs::write(temp.0.join("valid"), SCRIPT).unwrap();

        let scripts = scan_scripts(std::slice::from_ref(&temp.0));
        assert_eq!(scripts.len(), 1);
        assert_eq!(scripts[0].title, "Test Script");
    }
}
