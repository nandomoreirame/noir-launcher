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
    /// Pick one stdin line through a standalone window.
    Dmenu {
        placeholder: Option<String>,
        prompt: Option<String>,
        on_delete: Option<String>,
    },
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

pub const USAGE: &str =
    "Usage: noir-launcher [--background] [--emoji] [--script NAME] [--dmenu] [--help] [--version]

A small Wayland launcher. Run it to show or hide the window.

Options:
  --background  start the resident process with the window hidden
  --emoji       show the window with the emoji picker query started
  --script NAME show the window with the inline output script NAME open
  --dmenu       pick one stdin line through a standalone window
  --placeholder TEXT  entry hint for --dmenu
  --prompt TEXT badge title for --dmenu
  --on-delete CMD     command run on Del for the selected --dmenu line
  -h, --help    print this help and exit
  --version     print the version and exit";

pub fn version_line() -> String {
    format!("noir-launcher {}", env!("CARGO_PKG_VERSION"))
}

fn flag_value(value: Option<String>, flag: &str) -> Result<String, UsageError> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(UsageError(format!("missing value for {flag}"))),
    }
}

/// Matches `--flag value` and `--flag=value` against one argument, sharing
/// the missing and empty value errors across value flags.
fn match_flag_value<I>(args: &mut I, flag: &str, arg: &str) -> Option<Result<String, UsageError>>
where
    I: Iterator<Item = String>,
{
    if arg == flag {
        Some(flag_value(args.next(), flag))
    } else {
        arg.strip_prefix(format!("{flag}=").as_str())
            .map(|value| flag_value(Some(value.to_string()), flag))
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
    let mut dmenu = false;
    let mut script: Option<String> = None;
    let mut placeholder: Option<String> = None;
    let mut prompt: Option<String> = None;
    let mut on_delete: Option<String> = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--background" => background = true,
            "--emoji" => emoji = true,
            "--dmenu" => dmenu = true,
            "-h" | "--help" => help = true,
            "--version" => version = true,
            other => {
                if let Some(result) = match_flag_value(&mut args, "--script", other) {
                    script = Some(result?);
                } else if let Some(result) = match_flag_value(&mut args, "--placeholder", other) {
                    placeholder = Some(result?);
                } else if let Some(result) = match_flag_value(&mut args, "--prompt", other) {
                    prompt = Some(result?);
                } else if let Some(result) = match_flag_value(&mut args, "--on-delete", other) {
                    on_delete = Some(result?);
                } else {
                    return Err(UsageError(format!("unknown option: {other}")));
                }
            }
        }
    }
    if help {
        return Ok(Mode::Help);
    }
    if version {
        return Ok(Mode::Version);
    }
    if (placeholder.is_some() || prompt.is_some() || on_delete.is_some()) && !dmenu {
        return Err(UsageError(
            "--placeholder, --prompt and --on-delete need --dmenu".to_string(),
        ));
    }
    Ok(if background {
        Mode::Background
    } else if dmenu {
        Mode::Dmenu {
            placeholder,
            prompt,
            on_delete,
        }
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
    fn dmenu_flag_selects_the_dmenu_mode() {
        assert_eq!(
            parse(&["--dmenu"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: None,
            })
        );
        assert!(super::USAGE.contains("--dmenu"));
    }

    #[test]
    fn dmenu_takes_placeholder_and_prompt_in_both_forms() {
        assert_eq!(
            parse(&["--dmenu", "--placeholder", "Search", "--prompt", "Pick"]),
            Ok(Mode::Dmenu {
                placeholder: Some("Search".to_string()),
                prompt: Some("Pick".to_string()),
                on_delete: None,
            })
        );
        assert_eq!(
            parse(&["--dmenu", "--placeholder=Search", "--prompt=Pick"]),
            Ok(Mode::Dmenu {
                placeholder: Some("Search".to_string()),
                prompt: Some("Pick".to_string()),
                on_delete: None,
            })
        );
    }

    #[test]
    fn dmenu_values_must_not_be_empty_or_missing() {
        assert!(parse(&["--dmenu", "--placeholder"]).is_err());
        assert!(parse(&["--dmenu", "--placeholder", ""]).is_err());
        assert!(parse(&["--dmenu", "--placeholder="]).is_err());
        assert!(parse(&["--dmenu", "--prompt", "  "]).is_err());
    }

    #[test]
    fn placeholder_and_prompt_need_dmenu() {
        assert!(parse(&["--placeholder", "Search"]).is_err());
        assert!(parse(&["--prompt", "Pick", "--emoji"]).is_err());
        assert_eq!(
            parse(&["--placeholder", "Search", "--help"]),
            Ok(Mode::Help)
        );
        assert_eq!(parse(&["--prompt", "Pick", "--version"]), Ok(Mode::Version));
    }

    #[test]
    fn dmenu_sits_between_background_and_script() {
        assert_eq!(parse(&["--dmenu", "--background"]), Ok(Mode::Background));
        assert_eq!(
            parse(&["--dmenu", "--script", "Translate"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: None,
            })
        );
        assert_eq!(
            parse(&["--script", "Translate", "--dmenu"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: None,
            })
        );
        assert_eq!(
            parse(&["--dmenu", "--emoji"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: None,
            })
        );
    }

    #[test]
    fn dmenu_takes_on_delete_in_both_forms() {
        assert_eq!(
            parse(&["--dmenu", "--on-delete", "clip-pick --delete"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: Some("clip-pick --delete".to_string()),
            })
        );
        assert_eq!(
            parse(&["--dmenu", "--on-delete=clip-pick --delete"]),
            Ok(Mode::Dmenu {
                placeholder: None,
                prompt: None,
                on_delete: Some("clip-pick --delete".to_string()),
            })
        );
        assert!(parse(&["--on-delete", "cmd"]).is_err());
        assert!(parse(&["--dmenu", "--on-delete"]).is_err());
        assert!(parse(&["--dmenu", "--on-delete="]).is_err());
        assert!(super::USAGE.contains("--on-delete"));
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
