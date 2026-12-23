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

/// Parses command-line arguments (excluding `argv[0]`).
pub fn parse_cli_args(args: &[String]) -> Result<CliCommand, String> {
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
    "\
sai_program - Lightweight Cross-Platform Computer Optimizer (TUI & CLI)

USAGE:
  sai_program                                 Launch interactive TUI
  sai_program --summary [--json]              Dry-run temp summary + top 5 large files
  sai_program --scan [--include-cache] [--json]
                                              Dry-run scan of temp (and optional cache) dirs
  sai_program --presets [--json]              List and dry-run scan browser/dev cache presets
  sai_program --duplicates <dir> [--min-bytes N] [--json]
                                              Find duplicate files using size + BLAKE3
  sai_program --large <dir> [--min-mb N] [--limit N] [--json]
                                              Analyze largest files in parallel
  sai_program --help                          Show this help message
  sai_program --version                       Show version information
"
}

pub fn version_text() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}
