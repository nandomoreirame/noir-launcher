use std::env;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::search::{EntryKind, SearchItem};

/// Executes the selected launcher item.
///
/// Returns `true` if the launcher window should close after execution,
/// or `false` if the UI should stay open (e.g., entering a submenu).
pub fn execute_item(item: &SearchItem) -> bool {
    match &item.kind {
        EntryKind::Calc { result, .. } => {
            copy_to_clipboard(result);
            true
        }
        EntryKind::App { exec, terminal, .. } => {
            spawn_command(exec, *terminal);
            true
        }
        EntryKind::Script { path, terminal, .. } => {
            let quoted = shell_quote(path);
            spawn_command(&quoted, *terminal);
            true
        }
        EntryKind::Submenu { .. } => false,
    }
}

fn copy_to_clipboard(text: &str) {
    if let Ok(mut child) = Command::new("wl-copy")
        .arg("-n")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

fn spawn_command(cmd: &str, terminal: bool) {
    if terminal {
        let term = env::var("TERMINAL").unwrap_or_else(|_| "ghostty".to_string());
        let _ = Command::new("setsid")
            .arg("-f")
            .arg(&term)
            .arg("-e")
            .arg("sh")
            .arg("-c")
            .arg(cmd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    } else {
        let _ = Command::new("setsid")
            .arg("-f")
            .arg("sh")
            .arg("-c")
            .arg(cmd)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
