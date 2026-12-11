use std::env;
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
    pub path: String,
}

/// Parses `# @launcher.*` headers from the top of a script file.
pub fn parse_script_metadata(path: &Path, content: &str) -> Option<ScriptEntry> {
    let mut title = None;
    let mut description = String::new();
    let mut category = "Scripts".to_string();
    let mut keywords = Vec::new();
    let mut terminal = false;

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
        }
    }

    let title = title?;
    Some(ScriptEntry {
        title,
        description,
        category,
        keywords,
        terminal,
        path: path.to_string_lossy().to_string(),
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

/// Scans `~/.dotfiles/bin/sys`, `~/.dotfiles/bin/utils`, and `~/.dotfiles/configs/launcher/scripts`
/// for scripts annotated with `# @launcher.title`.
pub fn load_scripts() -> Vec<ScriptEntry> {
    let Ok(home) = env::var("HOME") else {
        return Vec::new();
    };
    let dotfiles = PathBuf::from(home).join(".dotfiles");
    let dirs = [
        dotfiles.join("bin/sys"),
        dotfiles.join("bin/utils"),
        dotfiles.join("configs/launcher/scripts"),
    ];

    let mut scripts = Vec::new();
    for dir in &dirs {
        scan_dir(dir, 2, &mut scripts);
    }
    scripts.sort_by_cached_key(|a| a.title.to_lowercase());
    scripts
}

fn scan_dir(dir: &Path, depth: u8, out: &mut Vec<ScriptEntry>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, depth - 1, out);
            continue;
        }
        if let Ok(content) = fs::read_to_string(&path) {
            if let Some(script) = parse_script_metadata(&path, &content) {
                out.push(script);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
