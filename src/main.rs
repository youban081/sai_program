use sai_program::analyzer::{analyze_large_and_old, AnalysisFilter};
use sai_program::cleaner::collect_temp_and_cache_candidates;
use sai_program::cli::{help_text, parse_cli_args, version_text, CliCommand};
use sai_program::config::{default_config_path, AppConfig};
use sai_program::duplicates::find_duplicates;
use sai_program::platform;
use sai_program::presets::{collect_preset_candidates, discover_cache_presets};
use sai_program::safety::{format_bytes, CleanupPlan, ExecutionMode};
use sai_program::scanner::{scan_directory, ScanOptions};
use sai_program::tui;
use serde::Serialize;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_cli_args(&args) {
        Ok(cmd) => cmd,
        Err(err) => {
            eprintln!("Argument error: {err}");
            std::process::exit(2);
        }
    };

    let config = default_config_path()
        .and_then(|path| AppConfig::load_from_file(&path).ok())
        .unwrap_or_default();

    match command {
        CliCommand::Help => print!("{}", help_text()),
        CliCommand::Version => println!("{}", version_text()),
        CliCommand::Tui => {
            if let Err(err) = tui::run_tui(config) {
                eprintln!("TUI error: {err}");
                std::process::exit(1);
            }
        }
        CliCommand::Summary { json } => run_summary(&config, json),
        CliCommand::Scan {
            include_cache,
            json,
        } => run_scan(&config, include_cache, json),
        CliCommand::Presets { json } => run_presets(&config, json),
        CliCommand::Duplicates {
            dir,
            min_bytes,
            json,
        } => run_duplicates(&dir, min_bytes, json),
        CliCommand::Large {
            dir,
            min_mb,
            limit,
            json,
        } => run_large(&dir, min_mb, limit, json),
    }
}

#[derive(Serialize)]
struct SummaryJson {
    elevated: bool,
    dry_run_default: bool,
    targets: usize,
    total_bytes: u64,
    skipped_whitelist: usize,
    skipped_symlinks: usize,
    scan_errors: usize,
    largest: Vec<FileEntryJson>,
}

#[derive(Serialize)]
struct FileEntryJson {
    path: String,
    size_bytes: u64,
}

fn run_summary(config: &AppConfig, json: bool) {
    let options = ScanOptions {
        follow_symlinks: false,
        max_depth: config.max_scan_depth,
    };
    let (candidates, skipped_symlinks, scan_errors) =
        collect_temp_and_cache_candidates(false, &options);
    let plan = CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &config.whitelist);

    let temp_roots = platform::temp_dirs();
    let report = analyze_large_and_old(
        &temp_roots,
        &options,
        &AnalysisFilter {
            min_size_bytes: 1024 * 1024,
            min_age: None,
            max_results: Some(5),
        },
        None,
    );

    if json {
        let payload = SummaryJson {
            elevated: platform::is_elevated(),
            dry_run_default: config.dry_run_default,
            targets: plan.included.len(),
            total_bytes: plan.total_bytes(),
            skipped_whitelist: plan.skipped_whitelist.len(),
            skipped_symlinks,
            scan_errors,
            largest: report
                .matches
                .iter()
                .map(|e| FileEntryJson {
                    path: e.path.display().to_string(),
                    size_bytes: e.size_bytes,
                })
                .collect(),
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
        return;
    }

    println!("sai_program (Summary)");
    println!("elevated: {}", platform::is_elevated());
    println!("dry_run_default: {}", config.dry_run_default);
    println!("{}", plan.preview_summary());
    println!("skipped symlinks: {skipped_symlinks}, scan errors: {scan_errors}");
    println!(
        "largest temp files (>= 1 MB, scanned {} files / {}):",
        report.total_scanned_files,
        format_bytes(report.total_scanned_bytes)
    );
    for entry in &report.matches {
        println!(
            "  {}  {}",
            format_bytes(entry.size_bytes),
            entry.path.display()
        );
    }
}

#[derive(Serialize)]
struct ScanJson {
    include_cache: bool,
    targets: usize,
    total_bytes: u64,
    skipped_whitelist: usize,
    skipped_symlinks: usize,
    scan_errors: usize,
}

fn run_scan(config: &AppConfig, include_cache: bool, json: bool) {
    let options = ScanOptions {
        follow_symlinks: false,
        max_depth: config.max_scan_depth,
    };
    let (candidates, skipped_symlinks, scan_errors) =
        collect_temp_and_cache_candidates(include_cache, &options);
    let plan = CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &config.whitelist);

    if json {
        let payload = ScanJson {
            include_cache,
            targets: plan.included.len(),
            total_bytes: plan.total_bytes(),
            skipped_whitelist: plan.skipped_whitelist.len(),
            skipped_symlinks,
            scan_errors,
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
    } else {
        println!("{}", plan.preview_summary());
        println!("include_cache: {include_cache}, skipped symlinks: {skipped_symlinks}, scan errors: {scan_errors}");
    }
}

#[derive(Serialize)]
struct PresetItemJson {
    id: &'static str,
    label: &'static str,
    group: &'static str,
    path: String,
}

#[derive(Serialize)]
struct PresetsJson {
    presets: Vec<PresetItemJson>,
    targets: usize,
    total_bytes: u64,
    skipped_whitelist: usize,
}

fn run_presets(config: &AppConfig, json: bool) {
    let presets = discover_cache_presets();
    let options = ScanOptions {
        follow_symlinks: false,
        max_depth: config.max_scan_depth,
    };
    let (candidates, _symlinks, _errors) = collect_preset_candidates(&presets, &options);
    let plan = CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &config.whitelist);

    if json {
        let payload = PresetsJson {
            presets: presets
                .iter()
                .map(|p| PresetItemJson {
                    id: p.id,
                    label: p.label,
                    group: p.group.label(),
                    path: p.path.display().to_string(),
                })
                .collect(),
            targets: plan.included.len(),
            total_bytes: plan.total_bytes(),
            skipped_whitelist: plan.skipped_whitelist.len(),
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
    } else {
        println!("Discovered presets ({}):", presets.len());
        for p in &presets {
            println!("  [{}] {} -> {}", p.group.label(), p.label, p.path.display());
        }
        println!("{}", plan.preview_summary());
    }
}

#[derive(Serialize)]
struct DupGroupJson {
    size_bytes: u64,
    reclaimable_bytes: u64,
    hash_hex: String,
    paths: Vec<String>,
}

#[derive(Serialize)]
struct DuplicatesJson {
    groups: Vec<DupGroupJson>,
    reclaimable_bytes: u64,
    hashed_files: usize,
    errors: usize,
}

fn run_duplicates(dir: &Path, min_bytes: u64, json: bool) {
    let scan = scan_directory(dir, &ScanOptions::default());
    let report = find_duplicates(&scan.entries, min_bytes);

    if json {
        let payload = DuplicatesJson {
            groups: report
                .groups
                .iter()
                .map(|g| DupGroupJson {
                    size_bytes: g.size_bytes,
                    reclaimable_bytes: g.reclaimable_bytes(),
                    hash_hex: g.hash_hex.clone(),
                    paths: g.paths.iter().map(|p| p.display().to_string()).collect(),
                })
                .collect(),
            reclaimable_bytes: report.reclaimable_bytes,
            hashed_files: report.hashed_files,
            errors: report.errors.len(),
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
    } else {
        println!(
            "Duplicates: {} group(s), reclaimable {} (hashed {} files, {} errors)",
            report.groups.len(),
            format_bytes(report.reclaimable_bytes),
            report.hashed_files,
            report.errors.len()
        );
        for g in report.groups.iter().take(10) {
            println!(
                "  {} x{} (save {}) {}",
                format_bytes(g.size_bytes),
                g.paths.len(),
                format_bytes(g.reclaimable_bytes()),
                &g.hash_hex[..g.hash_hex.len().min(12)]
            );
        }
    }
}

#[derive(Serialize)]
struct LargeJson {
    scanned_files: usize,
    scanned_bytes: u64,
    matches: Vec<FileEntryJson>,
}

fn run_large(dir: &Path, min_mb: u64, limit: usize, json: bool) {
    let report = analyze_large_and_old(
        &[dir.to_path_buf()],
        &ScanOptions::default(),
        &AnalysisFilter {
            min_size_bytes: min_mb.saturating_mul(1024 * 1024),
            min_age: None,
            max_results: Some(limit),
        },
        None,
    );

    if json {
        let payload = LargeJson {
            scanned_files: report.total_scanned_files,
            scanned_bytes: report.total_scanned_bytes,
            matches: report
                .matches
                .iter()
                .map(|e| FileEntryJson {
                    path: e.path.display().to_string(),
                    size_bytes: e.size_bytes,
                })
                .collect(),
        };
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
    } else {
        println!(
            "Large files (>= {} MB, scanned {} files / {}):",
            min_mb,
            report.total_scanned_files,
            format_bytes(report.total_scanned_bytes)
        );
        for entry in &report.matches {
            println!(
                "  {}  {}",
                format_bytes(entry.size_bytes),
                entry.path.display()
            );
        }
    }
}
