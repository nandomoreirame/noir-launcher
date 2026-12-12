use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::config;
use crate::scripts::validated_script_path;
use crate::search::{EntryKind, SearchItem};

/// Picks the terminal for `terminal: true` scripts: `TERMINAL` wins when set
/// and non-empty, then the config file, then the `ghostty` default.
fn resolve_terminal(env: Option<&str>, config: Option<&str>) -> String {
    if let Some(terminal) = env.filter(|value| !value.is_empty()) {
        return terminal.to_string();
    }
    if let Some(terminal) = config {
        return terminal.to_string();
    }
    "ghostty".to_string()
}

/// Builds the command vector to open `path` in `$VISUAL` or `$EDITOR` inside
/// the configured terminal, falling back to `xdg-open` when neither is set.
fn resolve_editor_command(
    visual: Option<&str>,
    editor: Option<&str>,
    terminal: &str,
    path: &Path,
) -> Vec<String> {
    let chosen = visual
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .or_else(|| editor.map(str::trim).filter(|value| !value.is_empty()));
    let target = path.to_string_lossy().into_owned();
    match chosen {
        Some(cmd) => vec![
            terminal.to_string(),
            "-e".to_string(),
            "sh".to_string(),
            "-c".to_string(),
            format!("{cmd} \"$1\""),
            "_".to_string(),
            target,
        ],
        None => vec!["xdg-open".to_string(), target],
    }
}

#[derive(PartialEq, Eq)]
pub enum Execution {
    KeepOpen,
    Dismiss,
    Launched,
}

/// Executes an item and reports whether a launch process was started.
pub fn execute_item(item: &SearchItem) -> Execution {
    match &item.kind {
        EntryKind::Calc { result, .. } => {
            if let Err(error) = copy_to_clipboard(result) {
                eprintln!("{}", copy_error_message(&error));
            }
            Execution::Dismiss
        }
        EntryKind::App { exec, terminal, .. } => spawn_command(exec, *terminal),
        EntryKind::Script { path, terminal, .. } => {
            let resolved = validated_script_path(Path::new(path));
            if let Some(target) = resolved.as_deref().and_then(Path::to_str) {
                let quoted = shell_quote(target);
                spawn_command(&quoted, *terminal)
            } else {
                eprintln!("noir-launcher: refused to run invalid script path {path:?}");
                Execution::Dismiss
            }
        }
        EntryKind::Emoji { glyph } => {
            if let Err(error) = copy_to_clipboard(glyph) {
                eprintln!("noir-launcher: could not copy emoji: {error}");
                return Execution::Dismiss;
            }
            Execution::Launched
        }
        EntryKind::Copy { text } => {
            if let Err(error) = copy_to_clipboard(text) {
                eprintln!("noir-launcher: could not copy row: {error}");
            }
            Execution::Dismiss
        }
        EntryKind::Submenu { .. } => Execution::KeepOpen,
        EntryKind::Settings => open_config_in_editor(),
    }
}

fn open_config_in_editor() -> Execution {
    let Some(path) = config::resolved_config_path() else {
        eprintln!("noir-launcher: could not resolve config path");
        return Execution::Dismiss;
    };
    if let Err(error) = config::ensure_config_file(&path) {
        eprintln!(
            "noir-launcher: could not create {}: {error}",
            path.display()
        );
        return Execution::Dismiss;
    }
    let term = resolve_terminal(
        env::var("TERMINAL").ok().as_deref(),
        Some(config::get().terminal.as_str()),
    );
    let args = resolve_editor_command(
        env::var("VISUAL").ok().as_deref(),
        env::var("EDITOR").ok().as_deref(),
        &term,
        &path,
    );
    if Command::new("setsid")
        .arg("-f")
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
    {
        Execution::Launched
    } else {
        Execution::Dismiss
    }
}

fn copy_to_clipboard(text: &str) -> io::Result<()> {
    let mut child = Command::new("wl-copy")
        .arg("-n")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let write_result = child
        .stdin
        .take()
        .expect("wl-copy stdin is piped")
        .write_all(text.as_bytes());
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!("wl-copy exited with {status}")));
    }
    write_result
}

/// Runs a dotfiles script with `query` as its argument and returns the
/// non-empty trimmed stdout lines. Refuses paths outside the configured
/// script directories and reports spawn and exit failures.
pub fn run_inline_script(path: &Path, query: &str) -> Result<Vec<String>, String> {
    let resolved = validated_script_path(path).ok_or_else(|| {
        format!(
            "noir-launcher: refused to run invalid script path {}",
            path.display()
        )
    })?;
    let output = Command::new(&resolved)
        .arg(query)
        .output()
        .map_err(|error| format!("noir-launcher: could not run inline script: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "noir-launcher: inline script exited with {}",
            output.status
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}

fn copy_error_message(error: &io::Error) -> String {
    format!("noir-launcher: could not copy calculator result: {error}")
}

fn spawn_command(cmd: &str, terminal: bool) -> Execution {
    let mut command = Command::new("setsid");
    command.arg("-f");
    if terminal {
        let term = resolve_terminal(
            env::var("TERMINAL").ok().as_deref(),
            Some(config::get().terminal.as_str()),
        );
        command.arg(term).arg("-e");
    }
    if command
        .arg("sh")
        .arg("-c")
        .arg(cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
    {
        Execution::Launched
    } else {
        Execution::Dismiss
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usage::usage_key;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDir(std::path::PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("noir-exec-{}-{id}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn script(&self, name: &str, body: &str) -> std::path::PathBuf {
            let path = self.0.join(name);
            fs::write(&path, body).unwrap();
            let mut permissions = fs::metadata(&path).unwrap().permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(&path, permissions).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    struct ScriptDirsGuard {
        previous: Option<String>,
    }

    impl ScriptDirsGuard {
        fn point_at(dir: &std::path::Path) -> Self {
            let previous = std::env::var_os("NOIR_LAUNCHER_SCRIPT_DIRS")
                .map(|value| value.to_string_lossy().into_owned());
            std::env::set_var("NOIR_LAUNCHER_SCRIPT_DIRS", dir);
            Self { previous }
        }
    }

    impl Drop for ScriptDirsGuard {
        fn drop(&mut self) {
            match self.previous.take() {
                Some(value) => std::env::set_var("NOIR_LAUNCHER_SCRIPT_DIRS", value),
                None => std::env::remove_var("NOIR_LAUNCHER_SCRIPT_DIRS"),
            }
        }
    }

    #[test]
    fn resolve_terminal_prefers_env_then_config_then_default() {
        assert_eq!(
            resolve_terminal(Some("alacritty"), Some("kitty")),
            "alacritty"
        );
        assert_eq!(resolve_terminal(Some(""), Some("kitty")), "kitty");
        assert_eq!(resolve_terminal(None, Some("kitty")), "kitty");
        assert_eq!(resolve_terminal(None, None), "ghostty");
        assert_eq!(resolve_terminal(Some(""), None), "ghostty");
    }

    #[test]
    fn resolve_editor_command_prefers_visual_then_editor_then_xdg_open() {
        let path = Path::new("/tmp/config.json");
        assert_eq!(
            resolve_editor_command(Some("hx"), Some("nvim"), "ghostty", path),
            vec![
                "ghostty",
                "-e",
                "sh",
                "-c",
                "hx \"$1\"",
                "_",
                "/tmp/config.json"
            ]
        );
        assert_eq!(
            resolve_editor_command(Some("  "), Some("nvim"), "kitty", path),
            vec![
                "kitty",
                "-e",
                "sh",
                "-c",
                "nvim \"$1\"",
                "_",
                "/tmp/config.json"
            ]
        );
        assert_eq!(
            resolve_editor_command(None, None, "ghostty", path),
            vec!["xdg-open", "/tmp/config.json"]
        );
    }

    #[test]
    fn copy_error_message_includes_the_failure_reason() {
        let error = io::Error::new(io::ErrorKind::NotFound, "wl-copy not found");
        assert_eq!(
            copy_error_message(&error),
            "noir-launcher: could not copy calculator result: wl-copy not found"
        );
    }

    #[test]
    fn copy_rows_carry_no_usage_key() {
        let item = SearchItem {
            title: "translated".into(),
            subtitle: "Translate".into(),
            keywords: vec![],
            kind: EntryKind::Copy {
                text: "translated".into(),
            },
        };
        assert_eq!(usage_key(&item), None);
    }

    static SCRIPT_DIRS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn inline_runner_returns_trimmed_stdout_lines() {
        let _lock = SCRIPT_DIRS_LOCK.lock().unwrap();
        let temp = TempDir::new();
        let script = temp.script("echoer", "#!/bin/sh\nprintf '  one  \\n\\n%s\\n' \"$1\"\n");
        let _guard = ScriptDirsGuard::point_at(&temp.0);
        assert_eq!(
            run_inline_script(&script, "query text").unwrap(),
            ["one", "query text"]
        );
    }

    #[test]
    fn inline_runner_rejects_failures_and_outside_paths() {
        let _lock = SCRIPT_DIRS_LOCK.lock().unwrap();
        let temp = TempDir::new();
        let failing = temp.script("failing", "#!/bin/sh\nexit 3\n");
        let _guard = ScriptDirsGuard::point_at(&temp.0);
        assert!(run_inline_script(&failing, "query").is_err());
        assert!(run_inline_script(std::path::Path::new("/bin/true"), "query").is_err());
    }
}
