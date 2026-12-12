/// How the process was asked to run.
#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    /// Show or hide the window, starting the resident process if needed.
    Normal,
    /// Start the resident process with the window hidden.
    Background,
    /// Show the window with the emoji picker query started.
    Emoji,
    /// Show the window with an inline output script open.
    Script(String),
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

pub const USAGE: &str =
    "Usage: noir-launcher [--background] [--emoji] [--script NAME] [--help] [--version]

A small Wayland launcher. Run it to show or hide the window.

Options:
  --background  start the resident process with the window hidden
  --emoji       show the window with the emoji picker query started
  --script NAME show the window with the inline output script NAME open
  -h, --help    print this help and exit
  --version     print the version and exit";

pub fn version_line() -> String {
    format!("noir-launcher {}", env!("CARGO_PKG_VERSION"))
}

fn script_value(value: Option<String>) -> Result<String, UsageError> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(UsageError("missing value for --script".to_string())),
    }
}

/// Parses the arguments after the program name.
pub fn parse_args<I>(args: I) -> Result<Mode, UsageError>
where
    I: IntoIterator<Item = String>,
{
    let mut background = false;
    let mut emoji = false;
    let mut help = false;
    let mut version = false;
    let mut script: Option<String> = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--background" => background = true,
            "--emoji" => emoji = true,
            "-h" | "--help" => help = true,
            "--version" => version = true,
            "--script" => script = Some(script_value(args.next())?),
            other => match other.strip_prefix("--script=") {
                Some(value) => script = Some(script_value(Some(value.to_string()))?),
                None => return Err(UsageError(format!("unknown option: {other}"))),
            },
        }
    }
    Ok(if help {
        Mode::Help
    } else if version {
        Mode::Version
    } else if background {
        Mode::Background
    } else if let Some(name) = script {
        Mode::Script(name)
    } else if emoji {
        Mode::Emoji
    } else {
        Mode::Normal
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Mode, UsageError> {
        parse_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn no_arguments_start_the_normal_mode() {
        assert_eq!(parse(&[]), Ok(Mode::Normal));
    }

    #[test]
    fn background_flag_selects_the_background_mode() {
        assert_eq!(parse(&["--background"]), Ok(Mode::Background));
    }

    #[test]
    fn help_and_version_flags_are_recognized() {
        assert_eq!(parse(&["--help"]), Ok(Mode::Help));
        assert_eq!(parse(&["-h"]), Ok(Mode::Help));
        assert_eq!(parse(&["--version"]), Ok(Mode::Version));
    }

    #[test]
    fn help_wins_over_other_flags() {
        assert_eq!(parse(&["--background", "--help"]), Ok(Mode::Help));
    }

    #[test]
    fn emoji_flag_selects_the_emoji_mode() {
        assert_eq!(parse(&["--emoji"]), Ok(Mode::Emoji));
        assert!(super::USAGE.contains("--emoji"));
    }

    #[test]
    fn emoji_loses_to_help_version_and_background() {
        assert_eq!(parse(&["--emoji", "--help"]), Ok(Mode::Help));
        assert_eq!(parse(&["--emoji", "--version"]), Ok(Mode::Version));
        assert_eq!(parse(&["--emoji", "--background"]), Ok(Mode::Background));
        assert_eq!(parse(&["--background", "--emoji"]), Ok(Mode::Background));
    }

    #[test]
    fn script_flag_selects_the_script_mode() {
        let expected = Ok(Mode::Script("Translate".to_string()));
        assert_eq!(parse(&["--script", "Translate"]), expected);
        assert_eq!(parse(&["--script=Translate"]), expected);
        assert!(super::USAGE.contains("--script"));
    }

    #[test]
    fn script_flag_requires_a_non_empty_value() {
        assert!(parse(&["--script"]).is_err());
        assert!(parse(&["--script", ""]).is_err());
        assert!(parse(&["--script="]).is_err());
    }

    #[test]
    fn script_loses_to_help_version_and_background() {
        assert_eq!(parse(&["--script", "Translate", "--help"]), Ok(Mode::Help));
        assert_eq!(
            parse(&["--script", "Translate", "--version"]),
            Ok(Mode::Version)
        );
        assert_eq!(
            parse(&["--script", "Translate", "--background"]),
            Ok(Mode::Background)
        );
    }

    #[test]
    fn unknown_flags_are_usage_errors() {
        assert_eq!(
            parse(&["--bogus"]),
            Err(UsageError("unknown option: --bogus".to_string()))
        );
        assert!(parse(&["--background", "extra"]).is_err());
    }
}
