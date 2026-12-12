use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use gtk4::glib::KeyFile;

/// Parsed XDG `.desktop` application entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopApp {
    pub name: String,
    pub generic_name: Option<String>,
    pub keywords: Vec<String>,
    pub comment: String,
    pub exec: String,
    pub icon: Option<String>,
    pub terminal: bool,
    pub webapp: bool,
}

/// Parses the `[Desktop Entry]` section of a `.desktop` file.
pub fn parse_desktop_entry(content: &str) -> Option<DesktopApp> {
    let mut in_main_section = false;
    let mut entry_type = None;
    let mut name = None;
    let mut generic_name = None;
    let mut keywords = Vec::new();
    let mut comment = String::new();
    let mut exec = None;
    let mut icon = None;
    let mut terminal = false;
    let mut no_display = false;
    let mut hidden = false;
    let mut webapp_marker = false;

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
            "GenericName" if !val.is_empty() => generic_name = Some(val.to_string()),
            "Keywords" if !val.contains('\0') => keywords = parse_keywords(val),
            "Comment" if comment.is_empty() => comment = val.to_string(),
            "Exec" => exec = Some(clean_exec(val)),
            "Icon" if !val.is_empty() => icon = Some(val.to_string()),
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "X-Webappbar-Id" if !val.is_empty() => webapp_marker = true,
            "Categories"
                if val
                    .split(';')
                    .any(|c| c.trim().eq_ignore_ascii_case("WebApp")) =>
            {
                webapp_marker = true
            }
            _ => {}
        }
    }

    if entry_type.as_deref() != Some("Application") || no_display || hidden {
        return None;
    }

    let name = name.filter(|s| !s.is_empty())?;
    let exec = exec.filter(|s| !s.is_empty())?;

    let webapp = webapp_marker
        || exec.contains("--app=")
        || exec.contains("--app-id=")
        || exec.contains("webapp-launch");

    Some(DesktopApp {
        name,
        generic_name,
        keywords,
        comment,
        exec,
        icon,
        terminal,
        webapp,
    })
}

fn parse_keywords(value: &str) -> Vec<String> {
    let key_file = KeyFile::new();
    key_file.set_value("Desktop Entry", "Keywords", value);
    key_file
        .string_list("Desktop Entry", "Keywords")
        .map(|keywords| {
            keywords
                .iter()
                .map(|keyword| keyword.trim())
                .filter(|keyword| !keyword.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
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
    let home = env::var_os("HOME");
    let data_home = env::var_os("XDG_DATA_HOME");
    let data_dirs = env::var_os("XDG_DATA_DIRS");
    load_from_dirs(application_dirs(
        home.as_deref().map(Path::new),
        data_home.as_deref().map(Path::new),
        data_dirs.as_deref(),
    ))
}

fn application_dirs(
    home: Option<&Path>,
    data_home: Option<&Path>,
    data_dirs: Option<&OsStr>,
) -> Vec<PathBuf> {
    let data_home = data_home
        .filter(|path| path.is_absolute())
        .map(Path::to_path_buf)
        .or_else(|| {
            home.filter(|path| path.is_absolute())
                .map(|path| path.join(".local/share"))
        });
    let data_dirs = data_dirs
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| OsStr::new("/usr/local/share:/usr/share"));

    data_home
        .into_iter()
        .chain(env::split_paths(data_dirs).filter(|path| path.is_absolute()))
        .map(|path| path.join("applications"))
        .collect()
}

fn load_from_dirs(dirs: impl IntoIterator<Item = PathBuf>) -> Vec<DesktopApp> {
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
    fn application_dirs_use_home_and_preserve_xdg_order() {
        assert_eq!(
            application_dirs(
                Some(Path::new("/users/example")),
                None,
                Some(OsStr::new("/a:/b"))
            ),
            [
                "/users/example/.local/share/applications",
                "/a/applications",
                "/b/applications"
            ]
            .map(PathBuf::from)
        );
    }

    #[test]
    fn application_dirs_handle_defaults_and_invalid_relative_paths() {
        assert_eq!(
            application_dirs(None, Some(Path::new("/data")), Some(OsStr::new(""))),
            [
                "/data/applications",
                "/usr/local/share/applications",
                "/usr/share/applications"
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            application_dirs(
                Some(Path::new("/users/example")),
                Some(Path::new("relative")),
                Some(OsStr::new("relative:/apps::"))
            ),
            [
                "/users/example/.local/share/applications",
                "/apps/applications"
            ]
            .map(PathBuf::from)
        );
        assert_eq!(
            application_dirs(None, None, None),
            ["/usr/local/share/applications", "/usr/share/applications"].map(PathBuf::from)
        );
    }

    #[test]
    fn application_dirs_keep_the_first_entry_with_a_given_name() {
        let root =
            env::temp_dir().join(format!("noir-launcher-desktop-test-{}", std::process::id()));
        let first = root.join("first");
        let second = root.join("second");
        for (dir, name) in [(&first, "Primary"), (&second, "Duplicate")] {
            fs::create_dir_all(dir).unwrap();
            fs::write(
                dir.join("example.desktop"),
                format!("[Desktop Entry]\nType=Application\nName={name}\nExec=example\n"),
            )
            .unwrap();
        }

        let apps = load_from_dirs([first, second]);
        fs::remove_dir_all(root).unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].name, "Primary");
    }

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
        assert_eq!(app.generic_name, None);
        assert!(app.keywords.is_empty());
        assert_eq!(app.exec, "ghostty --gtk-single-instance=true");
        assert_eq!(app.icon.as_deref(), Some("com.mitchellh.ghostty"));
        assert!(!app.terminal);
    }

    #[test]
    fn parses_generic_name_and_keywords() {
        let app = parse_desktop_entry(
            "[Desktop Entry]\nType=Application\nName=Example\nGenericName=Web Browser\nComment=Browse the web\nExec=example\nKeywords=internet;www;web\\;app;\n",
        ).unwrap();

        assert_eq!(app.comment, "Browse the web");
        assert_eq!(app.generic_name.as_deref(), Some("Web Browser"));
        assert_eq!(app.keywords, ["internet", "www", "web;app"]);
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

    #[test]
    fn detects_webapp_desktop_entries() {
        let entry = |extra: &str, exec: &str| {
            format!("[Desktop Entry]\nType=Application\nName=Demo\nExec={exec}\n{extra}\n")
        };
        for (extra, exec) in [
            ("X-Webappbar-Id=Gemini", "launcher --app=https://x.test"),
            ("Categories=Network;WebApp;", "launcher"),
            ("", "chromium --app=https://example.com"),
            ("", "chrome --app-id=abc"),
            ("", "webapp-launch https://x.test"),
        ] {
            let app = parse_desktop_entry(&entry(extra, exec)).unwrap();
            assert!(app.webapp, "{extra} {exec}");
        }
        let regular = entry("Categories=Network;WebBrowser;", "firefox %u");
        assert!(!parse_desktop_entry(&regular).unwrap().webapp);
    }
}
