use crate::analyzer::{analyze_large_and_old, AnalysisFilter, AnalysisReport};
use crate::backup::{BackupSnapshot, BackupStore};
use crate::cleaner::{
    collect_temp_and_cache_candidates, execute_cleanup_plan_with_strategy, CleanupReport,
};
use crate::config::AppConfig;
use crate::duplicates::{find_duplicates, keep_one_duplicate_candidates, DuplicateReport};
use crate::history::{append_log, default_history_path, ActionLogEntry};
use crate::i18n::Language;
use crate::leftovers::{default_leftover_roots, find_leftover_dirs, to_cleanup_candidates};
use crate::monitor::{SystemMonitor, SystemSnapshot};
use crate::platform;
use crate::presets::{collect_preset_candidates, discover_cache_presets, CachePreset};
use crate::process::{set_process_priority, terminate_process, ProcessPriority};
use crate::safety::{format_bytes, CleanupCandidate, CleanupCategory, CleanupPlan, ExecutionMode};
use crate::scanner::{scan_directory_with_progress, ScanEntry, ScanOptions, ScanProgress};
use crate::services::{list_services, stop_service, ServiceEntry};
use crate::startup::{
    disable_startup_entry, list_startup_entries, restore_backup, StartupEntry,
};
use crate::trash::DeleteStrategy;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

/// Completion payload delivered from a background scan worker thread.
pub struct BgScanDone {
    pub plan: CleanupPlan,
    pub skipped_symlinks: usize,
    pub scan_errors: usize,
    pub canceled: bool,
}

/// Active background scan handle polled by the TUI loop.
pub struct BackgroundScan {
    pub progress: ScanProgress,
    rx: Receiver<BgScanDone>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Monitor,
    Cleanup,
    Whitelist,
    Startup,
    Services,
}

impl ActiveTab {
    pub fn next(self) -> Self {
        match self {
            ActiveTab::Monitor => ActiveTab::Cleanup,
            ActiveTab::Cleanup => ActiveTab::Whitelist,
            ActiveTab::Whitelist => ActiveTab::Startup,
            ActiveTab::Startup => ActiveTab::Services,
            ActiveTab::Services => ActiveTab::Monitor,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            ActiveTab::Monitor => ActiveTab::Services,
            ActiveTab::Cleanup => ActiveTab::Monitor,
            ActiveTab::Whitelist => ActiveTab::Cleanup,
            ActiveTab::Startup => ActiveTab::Whitelist,
            ActiveTab::Services => ActiveTab::Startup,
        }
    }
}

/// Target folder preset for large-file analysis in `2:Cleanup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LargeTarget {
    Temp,
    Downloads,
    Home,
}

impl LargeTarget {
    pub fn next(self) -> Self {
        match self {
            LargeTarget::Temp => LargeTarget::Downloads,
            LargeTarget::Downloads => LargeTarget::Home,
            LargeTarget::Home => LargeTarget::Temp,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LargeTarget::Temp => "Temp",
            LargeTarget::Downloads => "Downloads",
            LargeTarget::Home => "Home",
        }
    }

    pub fn localized_label(self, lang: Language) -> &'static str {
        match self {
            LargeTarget::Temp => lang.pick("Temp", "임시폴더", "一時フォルダ"),
            LargeTarget::Downloads => lang.pick("Downloads", "다운로드", "ダウンロード"),
            LargeTarget::Home => lang.pick("Home", "홈 폴더", "ホーム"),
        }
    }

    pub fn default_min_bytes(self) -> u64 {
        match self {
            LargeTarget::Temp => 10 * 1024 * 1024,
            LargeTarget::Downloads | LargeTarget::Home => 50 * 1024 * 1024,
        }
    }

    pub fn resolve_roots(self) -> Vec<PathBuf> {
        match self {
            LargeTarget::Temp => platform::temp_dirs(),
            LargeTarget::Downloads => home_dir()
                .map(|h| h.join("Downloads"))
                .filter(|p| p.exists())
                .into_iter()
                .collect(),
            LargeTarget::Home => home_dir().filter(|p| p.exists()).into_iter().collect(),
        }
    }
}

fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE").map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

/// Active whitelist category when editing in `3:Whitelist`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhitelistSection {
    Paths,
    FileNames,
    Processes,
    StartupItems,
}

impl WhitelistSection {
    pub fn next(self) -> Self {
        match self {
            WhitelistSection::Paths => WhitelistSection::FileNames,
            WhitelistSection::FileNames => WhitelistSection::Processes,
            WhitelistSection::Processes => WhitelistSection::StartupItems,
            WhitelistSection::StartupItems => WhitelistSection::Paths,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WhitelistSection::Paths => "Paths",
            WhitelistSection::FileNames => "File names",
            WhitelistSection::Processes => "Processes",
            WhitelistSection::StartupItems => "Startup items",
        }
    }

    pub fn localized_label(self, lang: Language) -> &'static str {
        match self {
            WhitelistSection::Paths => lang.pick("Paths", "경로", "パス"),
            WhitelistSection::FileNames => lang.pick("File names", "파일명", "ファイル名"),
            WhitelistSection::Processes => lang.pick("Processes", "프로세스", "プロセス"),
            WhitelistSection::StartupItems => lang.pick("Startup items", "시작프로그램", "スタートアップ"),
        }
    }
}

/// Sub-mode for pending confirmations or inline text entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TuiPrompt {
    None,
    ConfirmCleanup,
    LeftoverQuery,
    ConfirmStartupDisable,
    ConfirmBackupRestore,
    SelectBackupRestore,
    ConfirmProcessTerminate,
    SelectProcessPriority,
    ConfirmServiceStop,
    WhitelistAdd,
}

/// UI state shared between the event loop and pure frame renderer.
pub struct AppState {
    pub active_tab: ActiveTab,
    pub language: Language,
    pub elevated: bool,
    pub config: AppConfig,
    pub config_path: Option<PathBuf>,
    pub snapshot: SystemSnapshot,
    pub selected_process: usize,
    pub monitor_note: String,
    pub include_cache: bool,
    pub delete_strategy: DeleteStrategy,
    pub selected_cleanup: usize,
    pub unchecked_cleanup: HashSet<usize>,
    pub pending_plan: Option<CleanupPlan>,
    pub awaiting_delete_confirm: bool,
    pub prompt: TuiPrompt,
    pub show_help: bool,
    pub leftover_query: String,
    pub duplicate_report: Option<DuplicateReport>,
    pub large_target: LargeTarget,
    pub large_report: Option<AnalysisReport>,
    pub discovered_presets: Vec<CachePreset>,
    pub last_scan_note: String,
    pub last_cleanup_report: Option<CleanupReport>,
    pub bg_scan: Option<BackgroundScan>,
    pub whitelist_section: WhitelistSection,
    pub whitelist_index: usize,
    pub whitelist_input: String,
    pub whitelist_note: String,
    pub startup_entries: Vec<StartupEntry>,
    pub selected_startup: usize,
    pub backups: Vec<(PathBuf, BackupSnapshot)>,
    pub selected_backup: usize,
    pub latest_backup: Option<BackupSnapshot>,
    pub backup_count: usize,
    pub startup_note: String,
    pub services: Vec<ServiceEntry>,
    pub selected_service: usize,
    pub service_note: String,
    pub should_quit: bool,
}

impl AppState {
    pub fn new(config: AppConfig, snapshot: SystemSnapshot) -> Self {
        let language = config.language.unwrap_or(Language::En);
        Self {
            active_tab: ActiveTab::Monitor,
            language,
            elevated: platform::is_elevated(),
            config,
            config_path: None,
            snapshot,
            selected_process: 0,
            monitor_note: default_monitor_note(language).to_string(),
            include_cache: false,
            delete_strategy: DeleteStrategy::Trash,
            selected_cleanup: 0,
            unchecked_cleanup: HashSet::new(),
            pending_plan: None,
            awaiting_delete_confirm: false,
            prompt: TuiPrompt::None,
            show_help: false,
            leftover_query: String::new(),
            duplicate_report: None,
            large_target: LargeTarget::Temp,
            large_report: None,
            discovered_presets: Vec::new(),
            last_scan_note: default_cleanup_note(language).to_string(),
            last_cleanup_report: None,
            bg_scan: None,
            whitelist_section: WhitelistSection::Paths,
            whitelist_index: 0,
            whitelist_input: String::new(),
            whitelist_note: default_whitelist_note(language).to_string(),
            startup_entries: Vec::new(),
            selected_startup: 0,
            backups: Vec::new(),
            selected_backup: 0,
            latest_backup: None,
            backup_count: 0,
            startup_note: default_startup_note(language).to_string(),
            services: Vec::new(),
            selected_service: 0,
            service_note: default_service_note(language).to_string(),
            should_quit: false,
        }
    }

    /// Cycles the active display language (`En -> Ko -> Ja -> En`) and persists it if `config_path` is set.
    pub fn cycle_language(&mut self) {
        self.language = self.language.next();
        self.config.language = Some(self.language);
        if let Some(path) = &self.config_path {
            let _ = self.config.save_to_file(path);
        }
        self.monitor_note = default_monitor_note(self.language).to_string();
        self.last_scan_note = default_cleanup_note(self.language).to_string();
        self.whitelist_note = default_whitelist_note(self.language).to_string();
        self.startup_note = default_startup_note(self.language).to_string();
        self.service_note = default_service_note(self.language).to_string();
    }

    fn active_whitelist_len(&self) -> usize {
        match self.whitelist_section {
            WhitelistSection::Paths => self.config.whitelist.paths.len(),
            WhitelistSection::FileNames => self.config.whitelist.file_names.len(),
            WhitelistSection::Processes => self.config.whitelist.processes.len(),
            WhitelistSection::StartupItems => self.config.whitelist.startup_items.len(),
        }
    }

    fn clamp_whitelist_index(&mut self) {
        let len = self.active_whitelist_len();
        if self.whitelist_index >= len {
            self.whitelist_index = len.saturating_sub(1);
        }
    }

    fn clamp_selected_process(&mut self) {
        let len = self.snapshot.top_processes.len();
        if self.selected_process >= len {
            self.selected_process = len.saturating_sub(1);
        }
    }

    fn save_config(&mut self) {
        let Some(path) = &self.config_path else {
            self.whitelist_note = "Updated in memory (no config file path set).".to_string();
            return;
        };
        match self.config.save_to_file(path) {
            Ok(()) => {
                self.whitelist_note = format!("Saved whitelist to {}", path.display());
            }
            Err(err) => {
                self.whitelist_note = format!("Failed to save config: {err}");
            }
        }
    }

    fn add_whitelist_item(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            self.whitelist_note = "Ignored empty whitelist entry.".to_string();
            return;
        }
        let added = match self.whitelist_section {
            WhitelistSection::Paths => {
                let p = PathBuf::from(trimmed);
                if self.config.whitelist.paths.contains(&p) {
                    false
                } else {
                    self.config.whitelist.paths.push(p);
                    true
                }
            }
            WhitelistSection::FileNames => {
                let s = trimmed.to_string();
                if self.config.whitelist.file_names.contains(&s) {
                    false
                } else {
                    self.config.whitelist.file_names.push(s);
                    true
                }
            }
            WhitelistSection::Processes => {
                let s = trimmed.to_string();
                if self.config.whitelist.processes.contains(&s) {
                    false
                } else {
                    self.config.whitelist.processes.push(s);
                    true
                }
            }
            WhitelistSection::StartupItems => {
                let s = trimmed.to_string();
                if self.config.whitelist.startup_items.contains(&s) {
                    false
                } else {
                    self.config.whitelist.startup_items.push(s);
                    true
                }
            }
        };
        if added {
            self.whitelist_index = self.active_whitelist_len().saturating_sub(1);
            self.save_config();
        } else {
            self.whitelist_note = format!("Entry '{trimmed}' already exists.");
        }
    }

    fn remove_selected_whitelist_item(&mut self) {
        let len = self.active_whitelist_len();
        if len == 0 {
            self.whitelist_note = "No entry selected to remove.".to_string();
            return;
        }
        let idx = self.whitelist_index.min(len - 1);
        match self.whitelist_section {
            WhitelistSection::Paths => {
                self.config.whitelist.paths.remove(idx);
            }
            WhitelistSection::FileNames => {
                self.config.whitelist.file_names.remove(idx);
            }
            WhitelistSection::Processes => {
                self.config.whitelist.processes.remove(idx);
            }
            WhitelistSection::StartupItems => {
                self.config.whitelist.startup_items.remove(idx);
            }
        }
        self.clamp_whitelist_index();
        self.save_config();
    }

    fn execute_process_terminate(&mut self) {
        let Some(proc_info) = self.snapshot.top_processes.get(self.selected_process).cloned()
        else {
            self.monitor_note = "No process selected.".to_string();
            return;
        };
        match terminate_process(proc_info.pid, &proc_info.name, &self.config.whitelist, true) {
            Ok(()) => {
                self.monitor_note =
                    format!("Terminated '{}' (PID {}).", proc_info.name, proc_info.pid);
            }
            Err(err) => {
                self.monitor_note = format!("Terminate failed: {err}");
            }
        }
    }

    fn execute_process_priority(&mut self, priority: ProcessPriority) {
        let Some(proc_info) = self.snapshot.top_processes.get(self.selected_process).cloned()
        else {
            self.monitor_note = "No process selected.".to_string();
            return;
        };
        match set_process_priority(
            proc_info.pid,
            &proc_info.name,
            priority,
            &self.config.whitelist,
            true,
        ) {
            Ok(()) => {
                self.monitor_note = format!(
                    "Set priority {:?} for '{}' (PID {}).",
                    priority, proc_info.name, proc_info.pid
                );
            }
            Err(err) => {
                self.monitor_note = format!("Priority change failed: {err}");
            }
        }
    }

    pub fn refresh_startup_info(&mut self) {
        self.startup_entries = list_startup_entries().unwrap_or_default();
        if self.selected_startup >= self.startup_entries.len() {
            self.selected_startup = self.startup_entries.len().saturating_sub(1);
        }
        if let Some(store) = BackupStore::default_store() {
            match store.list() {
                Ok(items) => {
                    self.backup_count = items.len();
                    self.latest_backup = items.first().map(|(_, s)| s.clone());
                    self.backups = items;
                    if self.selected_backup >= self.backups.len() {
                        self.selected_backup = self.backups.len().saturating_sub(1);
                    }
                }
                Err(_) => {
                    self.backup_count = 0;
                    self.backups.clear();
                    self.selected_backup = 0;
                    self.latest_backup = None;
                }
            }
        } else {
            self.backup_count = 0;
            self.backups.clear();
            self.selected_backup = 0;
            self.latest_backup = None;
        }
    }

    pub fn refresh_services(&mut self) {
        match list_services() {
            Ok(list) => {
                self.services = list;
                if self.selected_service >= self.services.len() {
                    self.selected_service = self.services.len().saturating_sub(1);
                }
                self.service_note = format!("Loaded {} service(s).", self.services.len());
            }
            Err(err) => {
                self.service_note = format!("Failed to list services: {err}");
            }
        }
    }

    fn execute_service_stop(&mut self) {
        let Some(svc) = self.services.get(self.selected_service).cloned() else {
            self.service_note = "No service selected.".to_string();
            return;
        };
        match stop_service(&svc.name, &self.config.whitelist, true) {
            Ok(()) => {
                self.service_note = format!("Stopped service '{}'.", svc.name);
                self.refresh_services();
            }
            Err(err) => {
                self.service_note = format!("Stop failed: {err}");
            }
        }
    }

    pub fn apply_duplicate_plan(&mut self) {
        let Some(report) = &self.duplicate_report else {
            return;
        };
        let candidates = keep_one_duplicate_candidates(report);
        let plan =
            CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &self.config.whitelist);
        self.last_scan_note = format!(
            "Queued duplicates only (1 original kept per group): {}",
            plan.preview_summary()
        );
        self.duplicate_report = None;
        self.large_report = None;
        self.unchecked_cleanup.clear();
        self.selected_cleanup = 0;
        self.pending_plan = Some(plan);
    }

    pub fn run_large_file_analysis(&mut self, min_size_bytes: u64) {
        let roots = self.large_target.resolve_roots();
        let options = ScanOptions {
            follow_symlinks: false,
            max_depth: self.config.max_scan_depth,
        };
        let report = analyze_large_and_old(
            &roots,
            &options,
            &AnalysisFilter {
                min_size_bytes,
                min_age: None,
                max_results: Some(10),
            },
            None,
        );
        self.last_scan_note = format!(
            "Large files [{}] (>= {}): {} match(es) / {} (scanned {} files)",
            self.large_target.label(),
            format_bytes(min_size_bytes),
            report.matches.len(),
            format_bytes(report.matched_bytes),
            report.total_scanned_files
        );
        self.duplicate_report = None;
        self.large_report = Some(report);
    }

    pub fn run_preset_cache_scan(&mut self) {
        let presets = discover_cache_presets();
        let options = ScanOptions {
            follow_symlinks: false,
            max_depth: self.config.max_scan_depth,
        };
        let (candidates, skipped_symlinks, scan_errors) =
            collect_preset_candidates(&presets, &options);
        let plan =
            CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &self.config.whitelist);
        self.last_scan_note = format!(
            "Presets ({}): {} | symlinks: {skipped_symlinks}, errors: {scan_errors}",
            presets.len(),
            plan.preview_summary()
        );
        self.discovered_presets = presets;
        self.duplicate_report = None;
        self.large_report = None;
        self.pending_plan = Some(plan);
        self.awaiting_delete_confirm = false;
        self.prompt = TuiPrompt::None;
    }

    pub fn run_duplicate_scan(&mut self) {
        let entries: Vec<ScanEntry> = if let Some(plan) = &self.pending_plan {
            plan.included
                .iter()
                .map(|c| ScanEntry {
                    path: c.path.clone(),
                    size_bytes: c.size_bytes,
                    modified: c.modified,
                    is_dir: c.is_dir,
                })
                .collect()
        } else {
            self.run_dry_scan();
            self.pending_plan
                .as_ref()
                .map(|plan| {
                    plan.included
                        .iter()
                        .map(|c| ScanEntry {
                            path: c.path.clone(),
                            size_bytes: c.size_bytes,
                            modified: c.modified,
                            is_dir: c.is_dir,
                        })
                        .collect()
                })
                .unwrap_or_default()
        };

        let report = find_duplicates(&entries, 1024);
        self.last_scan_note = format!(
            "Duplicates: {} group(s), reclaimable {} (hashed {} files, {} errors)",
            report.groups.len(),
            format_bytes(report.reclaimable_bytes),
            report.hashed_files,
            report.errors.len()
        );
        self.duplicate_report = Some(report);
    }

    pub fn run_leftover_search(&mut self) {
        let roots = default_leftover_roots();
        let options = ScanOptions {
            follow_symlinks: false,
            max_depth: self.config.max_scan_depth,
        };
        match find_leftover_dirs(&roots, &self.leftover_query, &options) {
            Ok(found) => {
                let candidates = to_cleanup_candidates(found);
                let plan = CleanupPlan::from_candidates(
                    ExecutionMode::DryRun,
                    candidates,
                    &self.config.whitelist,
                );
                self.last_scan_note = format!(
                    "Leftovers for '{}': {}",
                    self.leftover_query.trim(),
                    plan.preview_summary()
                );
                self.duplicate_report = None;
                self.pending_plan = Some(plan);
            }
            Err(err) => {
                self.last_scan_note = format!("Leftover search error: {err}");
            }
        }
    }

    fn execute_startup_disable(&mut self) {
        let Some(entry) = self.startup_entries.get(self.selected_startup).cloned() else {
            self.startup_note = "No startup entry selected.".to_string();
            return;
        };
        let Some(store) = BackupStore::default_store() else {
            self.startup_note = "Backup directory unavailable.".to_string();
            return;
        };
        match disable_startup_entry(&entry, &self.config.whitelist, &store) {
            Ok(backup_path) => {
                self.startup_note = format!(
                    "Disabled '{}' (backup saved: {})",
                    entry.name,
                    backup_path.display()
                );
                self.refresh_startup_info();
            }
            Err(err) => {
                self.startup_note = format!("Disable failed: {err}");
            }
        }
    }

    fn execute_backup_restore(&mut self) {
        let snapshot = self
            .backups
            .get(self.selected_backup)
            .map(|(_, s)| s.clone())
            .or_else(|| self.latest_backup.clone());
        let Some(snapshot) = snapshot else {
            self.startup_note = "No backup snapshot available to restore.".to_string();
            return;
        };
        match restore_backup(&snapshot) {
            Ok(()) => {
                if self.config_path.is_some() {
                    if let Some(hist) = default_history_path() {
                        let _ = append_log(
                            &hist,
                            &ActionLogEntry::new("restore_backup", snapshot.description.clone()),
                        );
                    }
                }
                self.startup_note =
                    format!("Restored backup '{}': {}", snapshot.id, snapshot.description);
                self.refresh_startup_info();
            }
            Err(err) => {
                self.startup_note = format!("Restore failed: {err}");
            }
        }
    }

    pub fn start_background_scan(&mut self) {
        if self.bg_scan.is_some() {
            return;
        }
        let progress = ScanProgress::new();
        let worker_progress = progress.clone();
        let include_cache = self.include_cache;
        let max_depth = self.config.max_scan_depth;
        let whitelist = self.config.whitelist.clone();
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let options = ScanOptions {
                follow_symlinks: false,
                max_depth,
            };
            let mut candidates = Vec::new();
            let mut skipped_symlinks = 0usize;
            let mut scan_errors = 0usize;
            let mut canceled = false;

            for dir in platform::temp_dirs() {
                let (res, was_canceled) =
                    scan_directory_with_progress(&dir, &options, Some(&worker_progress));
                skipped_symlinks += res.skipped_symlinks;
                scan_errors += res.errors.len();
                candidates.extend(res.entries.into_iter().map(|entry| CleanupCandidate {
                    path: entry.path,
                    size_bytes: entry.size_bytes,
                    modified: entry.modified,
                    category: CleanupCategory::Temp,
                    is_dir: entry.is_dir,
                }));
                if was_canceled {
                    canceled = true;
                    break;
                }
            }

            if include_cache && !canceled {
                for dir in platform::default_cache_dirs() {
                    let (res, was_canceled) =
                        scan_directory_with_progress(&dir, &options, Some(&worker_progress));
                    skipped_symlinks += res.skipped_symlinks;
                    scan_errors += res.errors.len();
                    candidates.extend(res.entries.into_iter().map(|entry| CleanupCandidate {
                        path: entry.path,
                        size_bytes: entry.size_bytes,
                        modified: entry.modified,
                        category: CleanupCategory::Cache,
                        is_dir: entry.is_dir,
                    }));
                    if was_canceled {
                        canceled = true;
                        break;
                    }
                }
            }

            let plan = CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &whitelist);
            let _ = tx.send(BgScanDone {
                plan,
                skipped_symlinks,
                scan_errors,
                canceled,
            });
        });

        self.bg_scan = Some(BackgroundScan { progress, rx });
        self.last_scan_note = "Background scan started... (Esc to cancel)".to_string();
    }

    pub fn poll_background_scan(&mut self) {
        let Some(bg) = &self.bg_scan else {
            return;
        };
        match bg.rx.try_recv() {
            Ok(done) => {
                let prefix = if done.canceled { "CANCELED" } else { "DONE" };
                self.last_scan_note = format!(
                    "[{prefix}] {} | symlinks: {}, errors: {}",
                    done.plan.preview_summary(),
                    done.skipped_symlinks,
                    done.scan_errors
                );
                self.pending_plan = Some(done.plan);
                self.duplicate_report = None;
                self.large_report = None;
                self.bg_scan = None;
            }
            Err(TryRecvError::Empty) => {
                self.last_scan_note = format!(
                    "Scanning in background... {} files ({}) [Esc cancel]",
                    bg.progress.files(),
                    format_bytes(bg.progress.bytes())
                );
            }
            Err(TryRecvError::Disconnected) => {
                self.last_scan_note = "Background scan stopped unexpectedly.".to_string();
                self.bg_scan = None;
            }
        }
    }

    pub fn run_dry_scan(&mut self) {
        let options = ScanOptions {
            follow_symlinks: false,
            max_depth: self.config.max_scan_depth,
        };
        let (candidates, skipped_symlinks, scan_errors) =
            collect_temp_and_cache_candidates(self.include_cache, &options);
        let plan =
            CleanupPlan::from_candidates(ExecutionMode::DryRun, candidates, &self.config.whitelist);
        self.last_scan_note = format!(
            "{} | skipped symlinks: {skipped_symlinks}, errors: {scan_errors}",
            plan.preview_summary()
        );
        self.pending_plan = Some(plan);
        self.duplicate_report = None;
        self.large_report = None;
        self.awaiting_delete_confirm = false;
        self.prompt = TuiPrompt::None;
    }

    pub fn selected_cleanup_stats(&self) -> (usize, u64) {
        let Some(plan) = &self.pending_plan else {
            return (0, 0);
        };
        let mut count = 0usize;
        let mut bytes = 0u64;
        for (idx, item) in plan.included.iter().enumerate() {
            if !self.unchecked_cleanup.contains(&idx) {
                count += 1;
                bytes = bytes.saturating_add(item.size_bytes);
            }
        }
        (count, bytes)
    }

    pub fn confirm_and_execute_cleanup(&mut self) {
        let Some(plan) = self.pending_plan.take() else {
            self.awaiting_delete_confirm = false;
            self.prompt = TuiPrompt::None;
            return;
        };
        let selected_included: Vec<CleanupCandidate> = plan
            .included
            .into_iter()
            .enumerate()
            .filter(|(idx, _)| !self.unchecked_cleanup.contains(idx))
            .map(|(_, item)| item)
            .collect();
        self.unchecked_cleanup.clear();
        self.selected_cleanup = 0;

        let exec_plan = CleanupPlan {
            mode: ExecutionMode::Execute,
            included: selected_included,
            skipped_whitelist: plan.skipped_whitelist,
        };
        match execute_cleanup_plan_with_strategy(
            &exec_plan,
            &self.config.whitelist,
            true,
            self.delete_strategy,
        ) {
            Ok(report) => {
                if self.config_path.is_some() {
                    if let Some(hist) = default_history_path() {
                        let _ = append_log(
                            &hist,
                            &ActionLogEntry::new(
                                "cleanup",
                                format!(
                                    "deleted={} freed={} failed={}",
                                    report.deleted_count,
                                    report.freed_bytes,
                                    report.failures.len()
                                ),
                            ),
                        );
                    }
                }
                self.last_scan_note = format!(
                    "Deleted {} item(s), freed {}, failed: {}",
                    report.deleted_count,
                    format_bytes(report.freed_bytes),
                    report.failures.len()
                );
                self.last_cleanup_report = Some(report);
            }
            Err(err) => {
                self.last_scan_note = format!("Cleanup aborted: {err}");
            }
        }
        self.awaiting_delete_confirm = false;
        self.prompt = TuiPrompt::None;
    }

    pub fn handle_key(&mut self, key: KeyEvent, monitor: Option<&mut SystemMonitor>) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        // Progressive Ctrl+C (GitHub TUIKit): cancel inner task/overlay before quitting.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            if let Some(bg) = &self.bg_scan {
                bg.progress.cancel();
                self.last_scan_note = "Canceling background scan...".to_string();
                return;
            }
            if self.show_help {
                self.show_help = false;
                return;
            }
            if self.prompt != TuiPrompt::None || self.awaiting_delete_confirm {
                self.prompt = TuiPrompt::None;
                self.awaiting_delete_confirm = false;
                self.leftover_query.clear();
                self.whitelist_input.clear();
                return;
            }
            self.should_quit = true;
            return;
        }

        if let Some(bg) = &self.bg_scan {
            if key.code == KeyCode::Esc {
                bg.progress.cancel();
                self.last_scan_note = "Canceling background scan...".to_string();
                return;
            }
        }

        if self.show_help {
            if matches!(key.code, KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') | KeyCode::Char('Q')) {
                self.show_help = false;
            }
            return;
        }

        if self.prompt == TuiPrompt::LeftoverQuery {
            match key.code {
                KeyCode::Enter => {
                    self.prompt = TuiPrompt::None;
                    self.run_leftover_search();
                }
                KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.last_scan_note = "Leftover search canceled.".to_string();
                }
                KeyCode::Backspace => {
                    self.leftover_query.pop();
                }
                KeyCode::Char(ch) => {
                    if !ch.is_control() {
                        self.leftover_query.push(ch);
                    }
                }
                _ => {}
            }
            return;
        }

        if self.awaiting_delete_confirm || self.prompt == TuiPrompt::ConfirmCleanup {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => self.confirm_and_execute_cleanup(),
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.awaiting_delete_confirm = false;
                    self.prompt = TuiPrompt::None;
                    self.last_scan_note = "Cleanup canceled by user.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::ConfirmStartupDisable {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_startup_disable();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.startup_note = "Disable startup canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::WhitelistAdd {
            match key.code {
                KeyCode::Enter => {
                    let input = std::mem::take(&mut self.whitelist_input);
                    self.prompt = TuiPrompt::None;
                    self.add_whitelist_item(&input);
                }
                KeyCode::Esc => {
                    self.whitelist_input.clear();
                    self.prompt = TuiPrompt::None;
                    self.whitelist_note = "Add whitelist canceled.".to_string();
                }
                KeyCode::Backspace => {
                    self.whitelist_input.pop();
                }
                KeyCode::Char(ch) => {
                    if !ch.is_control() {
                        self.whitelist_input.push(ch);
                    }
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::ConfirmProcessTerminate {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_process_terminate();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.monitor_note = "Terminate canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::SelectProcessPriority {
            match key.code {
                KeyCode::Char('1') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_process_priority(ProcessPriority::Low);
                }
                KeyCode::Char('2') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_process_priority(ProcessPriority::Normal);
                }
                KeyCode::Char('3') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_process_priority(ProcessPriority::High);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.monitor_note = "Priority change canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::ConfirmServiceStop {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_service_stop();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.service_note = "Stop service canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::ConfirmBackupRestore {
            match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_backup_restore();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.startup_note = "Restore backup canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        if self.prompt == TuiPrompt::SelectBackupRestore {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    self.selected_backup = self.selected_backup.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if !self.backups.is_empty() {
                        self.selected_backup =
                            (self.selected_backup + 1).min(self.backups.len() - 1);
                    }
                }
                KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.prompt = TuiPrompt::None;
                    self.execute_backup_restore();
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.prompt = TuiPrompt::None;
                    self.startup_note = "Restore backup canceled.".to_string();
                }
                _ => {}
            }
            return;
        }

        match key.code {
            KeyCode::Char('?') => self.show_help = true,
            KeyCode::F(2) | KeyCode::Char('i') | KeyCode::Char('I') => self.cycle_language(),
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Char('1') => self.active_tab = ActiveTab::Monitor,
            KeyCode::Char('2') => self.active_tab = ActiveTab::Cleanup,
            KeyCode::Char('3') => self.active_tab = ActiveTab::Whitelist,
            KeyCode::Char('4') => {
                self.active_tab = ActiveTab::Startup;
                if self.startup_entries.is_empty() {
                    self.refresh_startup_info();
                }
            }
            KeyCode::Char('5') => {
                self.active_tab = ActiveTab::Services;
                if self.services.is_empty() {
                    self.refresh_services();
                }
            }
            KeyCode::Tab | KeyCode::Right => self.active_tab = self.active_tab.next(),
            KeyCode::BackTab | KeyCode::Left => self.active_tab = self.active_tab.prev(),
            KeyCode::Char('r') | KeyCode::Char('R') => {
                if self.active_tab == ActiveTab::Startup {
                    self.refresh_startup_info();
                } else if self.active_tab == ActiveTab::Services {
                    self.refresh_services();
                } else if let Some(m) = monitor {
                    self.snapshot = m.refresh(8);
                    self.clamp_selected_process();
                }
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Monitor => {
                self.selected_process = self.selected_process.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Monitor => {
                if !self.snapshot.top_processes.is_empty() {
                    self.selected_process =
                        (self.selected_process + 1).min(self.snapshot.top_processes.len() - 1);
                }
            }
            KeyCode::Char('x') | KeyCode::Char('X') if self.active_tab == ActiveTab::Monitor => {
                if !self.snapshot.top_processes.is_empty() {
                    self.prompt = TuiPrompt::ConfirmProcessTerminate;
                }
            }
            KeyCode::Char('p') | KeyCode::Char('P') if self.active_tab == ActiveTab::Monitor => {
                if !self.snapshot.top_processes.is_empty() {
                    self.prompt = TuiPrompt::SelectProcessPriority;
                }
            }
            KeyCode::Char('w') | KeyCode::Char('W') if self.active_tab == ActiveTab::Whitelist => {
                self.whitelist_section = self.whitelist_section.next();
                self.whitelist_index = 0;
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Whitelist => {
                self.whitelist_index = self.whitelist_index.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Whitelist => {
                let len = self.active_whitelist_len();
                if len > 0 {
                    self.whitelist_index = (self.whitelist_index + 1).min(len - 1);
                }
            }
            KeyCode::Char('a') | KeyCode::Char('A') if self.active_tab == ActiveTab::Whitelist => {
                self.whitelist_input.clear();
                self.prompt = TuiPrompt::WhitelistAdd;
            }
            KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Delete
                if self.active_tab == ActiveTab::Whitelist =>
            {
                self.remove_selected_whitelist_item();
            }
            KeyCode::Char('c') | KeyCode::Char('C') if self.active_tab == ActiveTab::Cleanup => {
                self.include_cache = !self.include_cache;
            }
            KeyCode::Char('t') | KeyCode::Char('T') if self.active_tab == ActiveTab::Cleanup => {
                self.delete_strategy = self.delete_strategy.toggle();
                self.last_scan_note = format!("Delete mode: {}", self.delete_strategy.label());
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Cleanup => {
                self.selected_cleanup = self.selected_cleanup.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Cleanup => {
                if let Some(plan) = &self.pending_plan {
                    if !plan.included.is_empty() {
                        self.selected_cleanup =
                            (self.selected_cleanup + 1).min(plan.included.len() - 1);
                    }
                }
            }
            KeyCode::Char(' ') if self.active_tab == ActiveTab::Cleanup => {
                if let Some(plan) = &self.pending_plan {
                    if self.selected_cleanup < plan.included.len() {
                        if !self.unchecked_cleanup.remove(&self.selected_cleanup) {
                            self.unchecked_cleanup.insert(self.selected_cleanup);
                        }
                    }
                }
            }
            KeyCode::Char('s') | KeyCode::Char('S') if self.active_tab == ActiveTab::Cleanup => {
                self.unchecked_cleanup.clear();
                self.selected_cleanup = 0;
                self.run_dry_scan();
            }
            KeyCode::Char('u') | KeyCode::Char('U') if self.active_tab == ActiveTab::Cleanup => {
                self.run_duplicate_scan();
            }
            KeyCode::Char('a') | KeyCode::Char('A')
                if self.active_tab == ActiveTab::Cleanup && self.duplicate_report.is_some() =>
            {
                self.apply_duplicate_plan();
            }
            KeyCode::Char('f') | KeyCode::Char('F') if self.active_tab == ActiveTab::Cleanup => {
                self.large_target = self.large_target.next();
                self.last_scan_note = format!(
                    "Large-file target: {} (press 'g' to analyze >= {})",
                    self.large_target.label(),
                    format_bytes(self.large_target.default_min_bytes())
                );
            }
            KeyCode::Char('g') | KeyCode::Char('G') if self.active_tab == ActiveTab::Cleanup => {
                let min_bytes = self.large_target.default_min_bytes();
                self.run_large_file_analysis(min_bytes);
            }
            KeyCode::Char('b') | KeyCode::Char('B') if self.active_tab == ActiveTab::Cleanup => {
                self.run_preset_cache_scan();
            }
            KeyCode::Char('l') | KeyCode::Char('L') if self.active_tab == ActiveTab::Cleanup => {
                self.leftover_query.clear();
                self.prompt = TuiPrompt::LeftoverQuery;
            }
            KeyCode::Char('d') | KeyCode::Char('D') if self.active_tab == ActiveTab::Cleanup => {
                if let Some(plan) = &self.pending_plan {
                    if !plan.included.is_empty() {
                        self.awaiting_delete_confirm = true;
                        self.prompt = TuiPrompt::ConfirmCleanup;
                    }
                }
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Startup => {
                self.selected_startup = self.selected_startup.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Startup => {
                if !self.startup_entries.is_empty() {
                    self.selected_startup =
                        (self.selected_startup + 1).min(self.startup_entries.len() - 1);
                }
            }
            KeyCode::Char('x') | KeyCode::Char('X') if self.active_tab == ActiveTab::Startup => {
                if !self.startup_entries.is_empty() {
                    self.prompt = TuiPrompt::ConfirmStartupDisable;
                }
            }
            KeyCode::Char('b') | KeyCode::Char('B') if self.active_tab == ActiveTab::Startup => {
                if !self.backups.is_empty() {
                    self.prompt = TuiPrompt::SelectBackupRestore;
                } else if self.latest_backup.is_some() {
                    self.prompt = TuiPrompt::ConfirmBackupRestore;
                } else {
                    self.startup_note = "No backup snapshot available to restore.".to_string();
                }
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_tab == ActiveTab::Services => {
                self.selected_service = self.selected_service.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_tab == ActiveTab::Services => {
                if !self.services.is_empty() {
                    self.selected_service =
                        (self.selected_service + 1).min(self.services.len() - 1);
                }
            }
            KeyCode::Char('x') | KeyCode::Char('X') if self.active_tab == ActiveTab::Services => {
                if !self.services.is_empty() {
                    self.prompt = TuiPrompt::ConfirmServiceStop;
                }
            }
            _ => {}
        }
    }
}

fn default_monitor_note(lang: Language) -> &'static str {
    lang.pick(
        "Keys: j/k select | x terminate | p priority | ? help",
        "단축키: j/k 선택 | x 종료 | p 우선순위 | ? 도움말",
        "キー: j/k 選択 | x 終了 | p 優先度 | ? ヘルプ",
    )
}

fn default_cleanup_note(lang: Language) -> &'static str {
    lang.pick(
        "Keys: s scan | u dups | l leftover | g large | b presets | d delete",
        "단축키: s 스캔 | u 중복 | l 잔여물 | g 대용량 | b 프리셋 | d 삭제",
        "キー: s スキャン | u 重複 | l 残存物 | g 大容量 | b プリセット | d 削除",
    )
}

fn default_whitelist_note(lang: Language) -> &'static str {
    lang.pick(
        "Keys: w section | j/k select | a add | d delete.",
        "단축키: w 항목전환 | j/k 선택 | a 추가 | d 삭제",
        "キー: w 区分切替 | j/k 選択 | a 追加 | d 削除",
    )
}

fn default_startup_note(lang: Language) -> &'static str {
    lang.pick(
        "Keys: r refresh | j/k select | x disable | b restore history.",
        "단축키: r 새로고침 | j/k 선택 | x 비활성화 | b 백업복구",
        "キー: r 更新 | j/k 選択 | x 無効化 | b バックアップ復元",
    )
}

fn default_service_note(lang: Language) -> &'static str {
    lang.pick(
        "Keys: r refresh | j/k select | x stop (whitelist guarded).",
        "단축키: r 새로고침 | j/k 선택 | x 중지 (제외목록 보호)",
        "キー: r 更新 | j/k 選択 | x 停止 (除外リスト保護)",
    )
}
