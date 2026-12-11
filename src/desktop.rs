use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Parsed XDG `.desktop` application entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopApp {
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: Option<String>,
    pub terminal: bool,
}

/// Parses the `[Desktop Entry]` section of a `.desktop` file.
pub fn parse_desktop_entry(content: &str) -> Option<DesktopApp> {
    let mut in_main_section = false;
    let mut entry_type = None;
    let mut name = None;
    let mut comment = String::new();
    let mut exec = None;
    let mut icon = None;
    let mut terminal = false;
    let mut no_display = false;
    let mut hidden = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            if in_main_section {
                break;
            }
            in_main_section = line == "[Desktop Entry]";
            continue;
        }
        if !in_main_section {
            continue;
        }

        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();

        match key {
            "Type" => entry_type = Some(val.to_string()),
            "Name" => name = Some(val.to_string()),
            "Comment" | "GenericName" if comment.is_empty() => comment = val.to_string(),
            "Exec" => exec = Some(clean_exec(val)),
            "Icon" if !val.is_empty() => icon = Some(val.to_string()),
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if entry_type.as_deref() != Some("Application") || no_display || hidden {
        return None;
    }

    let name = name.filter(|s| !s.is_empty())?;
    let exec = exec.filter(|s| !s.is_empty())?;

    Some(DesktopApp {
        name,
        comment,
        exec,
        icon,
        terminal,
    })
}

/// Removes XDG desktop entry field codes (`%u`, `%U`, `%f`, `%F`, etc.) from an `Exec` line.
pub fn clean_exec(raw: &str) -> String {
    raw.split_whitespace()
        .filter(|part| {
            !matches!(
                *part,
                "%f" | "%F"
                    | "%u"
                    | "%U"
                    | "%d"
                    | "%D"
                    | "%n"
                    | "%N"
                    | "%i"
                    | "%c"
                    | "%k"
                    | "%v"
                    | "%m"
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Loads all visible `.desktop` applications from standard XDG directories.
pub fn load_desktop_apps() -> Vec<DesktopApp> {
    let mut dirs = Vec::new();
    if let Ok(xdg_data) = env::var("XDG_DATA_HOME") {
        dirs.push(PathBuf::from(xdg_data).join("applications"));
    } else if let Ok(home) = env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/share/applications"));
        dirs.push(PathBuf::from(&home).join(".local/share/flatpak/exports/share/applications"));
    }
    dirs.push(PathBuf::from("/usr/local/share/applications"));
    dirs.push(PathBuf::from("/usr/share/applications"));
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));

    let mut seen_files = HashSet::new();
    let mut apps = Vec::new();

    for dir in dirs {
        collect_desktop_dir(&dir, &mut seen_files, &mut apps);
    }

    apps.sort_by_cached_key(|a| a.name.to_lowercase());
    apps
}

fn collect_desktop_dir(dir: &Path, seen: &mut HashSet<String>, out: &mut Vec<DesktopApp>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !seen.insert(file_name.to_string()) {
            continue;
        }
        if let Ok(content) = fs::read_to_string(&path) {
            if let Some(app) = parse_desktop_entry(&content) {
                out.push(app);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_desktop_entry_and_strips_field_codes() {
        let sample = "\
[Desktop Entry]
Type=Application
Name=Ghostty
Comment=Fast terminal emulator
Exec=ghostty --gtk-single-instance=true %U
Icon=com.mitchellh.ghostty
Terminal=false

[Desktop Action new-window]
Name=New Window
Exec=ghostty
";
        let app = parse_desktop_entry(sample).expect("should parse valid desktop entry");
        assert_eq!(app.name, "Ghostty");
        assert_eq!(app.comment, "Fast terminal emulator");
        assert_eq!(app.exec, "ghostty --gtk-single-instance=true");
        assert_eq!(app.icon.as_deref(), Some("com.mitchellh.ghostty"));
        assert!(!app.terminal);
    }

    #[test]
    fn skips_hidden_or_nodisplay_entries() {
        let hidden = "\
[Desktop Entry]
Type=Application
Name=Hidden App
Exec=hidden-app
NoDisplay=true
";
        assert_eq!(parse_desktop_entry(hidden), None);

        let not_app = "\
[Desktop Entry]
Type=Link
Name=Some Link
URL=https://example.com
";
        assert_eq!(parse_desktop_entry(not_app), None);
    }
}
