use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::scripts::validated_script_path;
use crate::search::{EntryKind, SearchItem};

/// Executes the selected launcher item.
///
/// Returns `true` if the launcher window should close after execution,
/// or `false` if the UI should stay open (e.g., entering a submenu).
pub fn execute_item(item: &SearchItem) -> bool {
    match &item.kind {
        EntryKind::Calc { result, .. } => {
            if let Err(error) = copy_to_clipboard(result) {
                eprintln!("{}", copy_error_message(&error));
            }
            true
        }
        EntryKind::App { exec, terminal, .. } => {
            spawn_command(exec, *terminal);
            true
        }
        EntryKind::Script { path, terminal, .. } => {
            let resolved = validated_script_path(Path::new(path));
            if let Some(target) = resolved.as_deref().and_then(Path::to_str) {
                let quoted = shell_quote(target);
                spawn_command(&quoted, *terminal);
            } else {
                eprintln!("noir-launcher: refused to run invalid script path {path:?}");
            }
            true
        }
        EntryKind::Submenu { .. } => false,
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

fn copy_error_message(error: &io::Error) -> String {
    format!("noir-launcher: could not copy calculator result: {error}")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_error_message_includes_the_failure_reason() {
        let error = io::Error::new(io::ErrorKind::NotFound, "wl-copy not found");
        assert_eq!(
            copy_error_message(&error),
            "noir-launcher: could not copy calculator result: wl-copy not found"
        );
    }
}
