use crate::i18n::{self, Language};
use std::path::PathBuf;

/// Parsed non-interactive or interactive CLI command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCommand {
    Tui,
    Summary {
        json: bool,
    },
    Scan {
        include_cache: bool,
        json: bool,
    },
    Duplicates {
        dir: PathBuf,
        min_bytes: u64,
        json: bool,
    },
    Large {
        dir: PathBuf,
        min_mb: u64,
        limit: usize,
        json: bool,
    },
    Presets {
        json: bool,
    },
    Version,
    Help,
}

/// Extracts `--lang <en|ko|ja>` or `--lang=<en|ko|ja>` from CLI arguments and returns
/// the parsed language along with the remaining arguments.
pub fn extract_lang_flag(args: &[String]) -> Result<(Option<Language>, Vec<String>), String> {
    let mut lang: Option<Language> = None;
    let mut rest = Vec::with_capacity(args.len());
    let mut idx = 0;
    while idx < args.len() {
        let arg = &args[idx];
        if arg == "--lang" {
            let value = args
                .get(idx + 1)
                .ok_or_else(|| "missing value for --lang (expected: en, ko, ja)".to_string())?;
            let parsed = Language::from_code(value).ok_or_else(|| {
                format!("unsupported language '{value}' for --lang (expected: en, ko, ja)")
            })?;
            lang = Some(parsed);
            idx += 2;
        } else if let Some(value) = arg.strip_prefix("--lang=") {
            let parsed = Language::from_code(value).ok_or_else(|| {
                format!("unsupported language '{value}' for --lang (expected: en, ko, ja)")
            })?;
            lang = Some(parsed);
            idx += 1;
        } else {
            rest.push(arg.clone());
            idx += 1;
        }
    }
    Ok((lang, rest))
}

/// Parses command-line arguments (excluding `argv[0]`).
pub fn parse_cli_args(args: &[String]) -> Result<CliCommand, String> {
    let (_, filtered) = extract_lang_flag(args)?;
    let args = filtered.as_slice();
    if args.is_empty() {
        return Ok(CliCommand::Tui);
    }

    let json = args.iter().any(|a| a == "--json");
    let first = args[0].as_str();

    match first {
        "--help" | "-h" => Ok(CliCommand::Help),
        "--version" | "-V" => Ok(CliCommand::Version),
        "--summary" => Ok(CliCommand::Summary { json }),
        "--scan" => {
            let include_cache = args.iter().any(|a| a == "--include-cache");
            Ok(CliCommand::Scan { include_cache, json })
        }
        "--presets" => Ok(CliCommand::Presets { json }),
        "--duplicates" => {
            let dir = args
                .get(1)
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| "missing <dir> argument for --duplicates".to_string())?;
            let min_bytes = parse_flag_u64(args, "--min-bytes")?.unwrap_or(1024);
            Ok(CliCommand::Duplicates {
                dir: PathBuf::from(dir),
                min_bytes,
                json,
            })
        }
        "--large" => {
            let dir = args
                .get(1)
                .filter(|s| !s.starts_with("--"))
                .ok_or_else(|| "missing <dir> argument for --large".to_string())?;
            let min_mb = parse_flag_u64(args, "--min-mb")?.unwrap_or(10);
            let limit = parse_flag_u64(args, "--limit")?.unwrap_or(10) as usize;
            Ok(CliCommand::Large {
                dir: PathBuf::from(dir),
                min_mb,
                limit,
                json,
            })
        }
        other => Err(format!("unknown argument '{other}' (use --help for usage)")),
    }
}

fn parse_flag_u64(args: &[String], flag: &str) -> Result<Option<u64>, String> {
    let Some(pos) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    let value = args
        .get(pos + 1)
        .ok_or_else(|| format!("missing value for {flag}"))?;
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("invalid numeric value '{value}' for {flag}"))?;
    Ok(Some(parsed))
}

pub fn help_text() -> &'static str {
    i18n::help_text(Language::En)
}

pub fn help_text_for(lang: Language) -> &'static str {
    i18n::help_text(lang)
}

pub fn version_text() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}
