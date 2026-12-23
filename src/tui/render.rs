use super::state::{ActiveTab, AppState, TuiPrompt, WhitelistSection};
use super::theme::Theme;
use crate::monitor::{diagnose_memory, MemoryPressure};
use crate::safety::format_bytes;
use crate::services::ServiceState;
use crate::treemap::render_size_breakdown;

/// Responsive terminal width breakpoints aligned with GitHub TUIKit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidthClass {
    Compact, // < 80 cols
    Narrow,  // 80..=119 cols
    Wide,    // >= 120 cols
}

impl WidthClass {
    pub fn from_cols(width: u16) -> Self {
        if width < 80 {
            WidthClass::Compact
        } else if width < 120 {
            WidthClass::Narrow
        } else {
            WidthClass::Wide
        }
    }
}

/// Plain-text frame renderer (useful for tests, screen readers, and `NO_COLOR`).
pub fn render_frame(state: &AppState, width: u16, height: u16) -> Vec<String> {
    render_with_theme(state, width, height, Theme::plain(), false)
}

/// Styled frame renderer honoring `theme` (Base16 ANSI + Unicode box/gauges).
pub fn render_styled_frame(state: &AppState, width: u16, height: u16, theme: Theme) -> Vec<String> {
    render_with_theme(state, width, height, theme, true)
}

fn render_with_theme(
    state: &AppState,
    width: u16,
    height: u16,
    theme: Theme,
    styled: bool,
) -> Vec<String> {
    let max_w = width.max(20) as usize;
    let max_h = height.max(8) as usize;
    let width_class = WidthClass::from_cols(width);
    let mut lines = Vec::new();

    let tab_label = |tab: ActiveTab, label: &str| -> String {
        let plain = if state.active_tab == tab {
            format!("[{label}]")
        } else {
            format!(" {label} ")
        };
        if styled && state.active_tab == tab {
            theme.reverse_bold(&plain)
        } else {
            plain
        }
    };

    let admin_tag = if state.elevated { "ADMIN" } else { "USER" };
    let header_raw = match width_class {
        WidthClass::Compact => format!(
            "sai {} {} {} {} {} [{admin_tag}]",
            tab_label(ActiveTab::Monitor, "1:Mon"),
            tab_label(ActiveTab::Cleanup, "2:Cln"),
            tab_label(ActiveTab::Whitelist, "3:WL"),
            tab_label(ActiveTab::Startup, "4:Stp"),
            tab_label(ActiveTab::Services, "5:Svc"),
        ),
        WidthClass::Narrow | WidthClass::Wide => format!(
            "sai_program | {} {} {} {} {} | {admin_tag}",
            tab_label(ActiveTab::Monitor, "1:Monitor"),
            tab_label(ActiveTab::Cleanup, "2:Cleanup"),
            tab_label(ActiveTab::Whitelist, "3:Whitelist"),
            tab_label(ActiveTab::Startup, "4:Startup"),
            tab_label(ActiveTab::Services, "5:Services"),
        ),
    };
    lines.push(if styled {
        theme.cyan_bold(&header_raw)
    } else {
        header_raw
    });

    // Top-level system health summary strip (glanceable status on launch).
    let diag = diagnose_memory(&state.snapshot);
    let ram_badge = match diag.pressure {
        MemoryPressure::Normal => {
            if styled {
                theme.green("[OK]")
            } else {
                "[OK]".to_string()
            }
        }
        MemoryPressure::Elevated => {
            if styled {
                theme.yellow("[WARN]")
            } else {
                "[WARN]".to_string()
            }
        }
        MemoryPressure::Critical => {
            if styled {
                theme.red_bold("[CRIT]")
            } else {
                "[CRIT]".to_string()
            }
        }
    };
    let reclaimable = state
        .pending_plan
        .as_ref()
        .map(|p| format_bytes(p.total_bytes()))
        .unwrap_or_else(|| "not scanned".to_string());
    lines.push(format!(
        "Health: RAM {ram_badge} {:>4.1}% | Reclaimable: {reclaimable} | Backups: {} | ?:Help",
        state.snapshot.memory_usage_percent(),
        state.backup_count
    ));

    let divider = if styled {
        "─".repeat(max_w.min(116))
    } else {
        "-".repeat(max_w.min(116))
    };
    lines.push(divider.clone());

    if state.show_help {
        render_help_overlay(&mut lines);
    } else {
        match state.active_tab {
            ActiveTab::Monitor => render_monitor_tab(&mut lines, state, width_class, theme, styled),
            ActiveTab::Cleanup => render_cleanup_tab(&mut lines, state, width_class),
            ActiveTab::Whitelist => render_whitelist_tab(&mut lines, state),
            ActiveTab::Startup => render_startup_tab(&mut lines, state),
            ActiveTab::Services => render_services_tab(&mut lines, state),
        }
    }

    let footer = if state.show_help {
        "HELP OVERLAY — Press '?', 'Esc', or 'q' to close.".to_string()
    } else if state.awaiting_delete_confirm || state.prompt == TuiPrompt::ConfirmCleanup {
        "CONFIRM DELETE? Press 'y' to delete listed items, 'n'/Esc to cancel.".to_string()
    } else if state.prompt == TuiPrompt::LeftoverQuery {
        format!(
            "App name (>=3 chars): {}_  [Enter: search | Esc: cancel]",
            state.leftover_query
        )
    } else if state.prompt == TuiPrompt::WhitelistAdd {
        format!(
            "Add to {}: {}_  [Enter: save | Esc: cancel]",
            state.whitelist_section.label(),
            state.whitelist_input
        )
    } else if state.prompt == TuiPrompt::ConfirmProcessTerminate {
        let label = state
            .snapshot
            .top_processes
            .get(state.selected_process)
            .map(|p| format!("{} (PID {})", p.name, p.pid))
            .unwrap_or_else(|| "?".to_string());
        format!("TERMINATE '{label}'? Press 'y' confirm, 'n'/Esc cancel.")
    } else if state.prompt == TuiPrompt::SelectProcessPriority {
        let label = state
            .snapshot
            .top_processes
            .get(state.selected_process)
            .map(|p| p.name.as_str())
            .unwrap_or("?");
        format!("PRIORITY for '{label}': [1] Low  [2] Normal  [3] High  [Esc/n] Cancel")
    } else if state.prompt == TuiPrompt::ConfirmServiceStop {
        let name = state
            .services
            .get(state.selected_service)
            .map(|s| s.name.as_str())
            .unwrap_or("?");
        format!("STOP SERVICE '{name}'? Press 'y' confirm, 'n'/Esc cancel.")
    } else if state.prompt == TuiPrompt::ConfirmStartupDisable {
        let name = state
            .startup_entries
            .get(state.selected_startup)
            .map(|e| e.name.as_str())
            .unwrap_or("?");
        format!("DISABLE STARTUP '{name}' (with backup)? Press 'y' confirm, 'n'/Esc cancel.")
    } else if state.prompt == TuiPrompt::SelectBackupRestore {
        let label = state
            .backups
            .get(state.selected_backup)
            .map(|(_, s)| {
                format!(
                    "[{}/{}] {}",
                    state.selected_backup + 1,
                    state.backups.len(),
                    s.description
                )
            })
            .unwrap_or_else(|| "?".to_string());
        format!("RESTORE BACKUP {label}? [j/k select | Enter/y restore | n/Esc cancel]")
    } else if state.prompt == TuiPrompt::ConfirmBackupRestore {
        "RESTORE LATEST BACKUP? Press 'y' confirm, 'n'/Esc cancel.".to_string()
    } else {
        context_hint_bar(state.active_tab, width_class).to_string()
    };

    while lines.len() + 2 < max_h {
        lines.push(String::new());
    }
    lines.push(divider);
    lines.push(if styled {
        theme.bold(&footer)
    } else {
        footer
    });

    if styled {
        lines.into_iter().take(max_h).collect()
    } else {
        lines
            .into_iter()
            .take(max_h)
            .map(|line| truncate_line(line, max_w))
            .collect()
    }
}

fn context_hint_bar(tab: ActiveTab, width: WidthClass) -> &'static str {
    if width == WidthClass::Compact {
        return "1-4 Tab | j/k Move | ? Help | q Quit";
    }
    match tab {
        ActiveTab::Monitor => "1-5/Tab Switch | j/k Select | x Kill | p Priority | r Refresh | ? Help | q Quit",
        ActiveTab::Cleanup => "1-5 | s Scan | u Dups(a Apply) | f/g Large | b Presets | Space Check | d Del",
        ActiveTab::Whitelist => "1-5/Tab Switch | w Section | j/k Select | a Add | d Delete | ? Help | q Quit",
        ActiveTab::Startup => "1-5/Tab Switch | j/k Select | x Disable | b Restore | r Refresh | ? Help | q Quit",
        ActiveTab::Services => "1-5/Tab Switch | j/k Select | x Stop | r Refresh | ? Help | q Quit",
    }
}

fn render_help_overlay(lines: &mut Vec<String>) {
    lines.push("Keyboard Shortcuts & Safety Guide".to_string());
    lines.push(String::new());
    lines.push("  Global:      1-4 / Tab / Left / Right  Switch tabs".to_string());
    lines.push("               ?                          Toggle this help overlay".to_string());
    lines.push("               Ctrl+C                     Cancel task/prompt, or quit".to_string());
    lines.push("               q / Esc                    Quit (or close prompt)".to_string());
    lines.push("  1:Monitor:   j/k (Up/Down) select | x terminate | p priority | r refresh".to_string());
    lines.push("  2:Cleanup:   s scan | c include cache | u dups | l leftover | g large".to_string());
    lines.push("               b browser/dev presets | d delete (Dry-run + y/n confirm)".to_string());
    lines.push("  3:Whitelist: w cycle section | j/k select | a add | d delete (auto-save)".to_string());
    lines.push("  4:Startup:   j/k select | x disable (auto-backup) | b restore history".to_string());
}

fn render_monitor_tab(
    lines: &mut Vec<String>,
    state: &AppState,
    width_class: WidthClass,
    theme: Theme,
    styled: bool,
) {
    let snap = &state.snapshot;
    let bar_w = match width_class {
        WidthClass::Compact => 14,
        WidthClass::Narrow => 24,
        WidthClass::Wide => 32,
    };
    let cpu_bar = if styled {
        theme.gauge_bar(snap.cpu_usage_percent, bar_w)
    } else {
        ascii_bar(snap.cpu_usage_percent, bar_w)
    };
    let ram_bar = if styled {
        theme.gauge_bar(snap.memory_usage_percent(), bar_w)
    } else {
        ascii_bar(snap.memory_usage_percent(), bar_w)
    };

    lines.push(format!(
        "CPU Usage: {:>5.1}%  {cpu_bar}",
        snap.cpu_usage_percent
    ));
    lines.push(format!(
        "RAM Usage: {:>5.1}%  {ram_bar}  ({} / {})",
        snap.memory_usage_percent(),
        format_bytes(snap.used_memory_bytes),
        format_bytes(snap.total_memory_bytes)
    ));

    let diag = diagnose_memory(snap);
    let pressure_label = match diag.pressure {
        MemoryPressure::Normal => "NORMAL",
        MemoryPressure::Elevated => "ELEVATED",
        MemoryPressure::Critical => "CRITICAL",
    };
    lines.push(format!("Memory Diagnosis [{pressure_label}]: {}", diag.note));
    lines.push(format!(
        "Network (delta): RX {} | TX {}",
        format_bytes(snap.net_rx_bytes),
        format_bytes(snap.net_tx_bytes)
    ));

    lines.push(String::new());
    lines.push("Disks:".to_string());
    for disk in snap.disks.iter().take(4) {
        lines.push(format!(
            "  {:<12} {:>5.1}%  {} / {}",
            disk.mount_point,
            disk.usage_percent(),
            format_bytes(disk.used_bytes()),
            format_bytes(disk.total_bytes)
        ));
    }

    lines.push(String::new());
    lines.push(format!("Top Processes (by RAM) | {}", state.monitor_note));
    for (idx, proc_info) in snap.top_processes.iter().take(8).enumerate() {
        let marker = if idx == state.selected_process {
            ">"
        } else {
            " "
        };
        lines.push(format!(
            "{marker} PID {:>6}  {:>10}  {:>5.1}% CPU  {}",
            proc_info.pid,
            format_bytes(proc_info.memory_bytes),
            proc_info.cpu_usage,
            proc_info.name
        ));
    }
}

fn render_cleanup_tab(lines: &mut Vec<String>, state: &AppState, width_class: WidthClass) {
    let bar_w = match width_class {
        WidthClass::Compact => 12,
        WidthClass::Narrow => 18,
        WidthClass::Wide => 26,
    };
    lines.push(format!(
        "Strategy: {} ('t') | Cache: {} ('c') | Large target: {} ('f'/'g')",
        state.delete_strategy.label(),
        state.include_cache,
        state.large_target.label()
    ));
    lines.push(format!("Status: {}", state.last_scan_note));
    lines.push(String::new());

    if let Some(dup) = &state.duplicate_report {
        lines.push(format!(
            "Duplicate Groups ({}, reclaimable {}) — press 'a' to queue copies (keep 1):",
            dup.groups.len(),
            format_bytes(dup.reclaimable_bytes)
        ));
        for group in dup.groups.iter().take(6) {
            lines.push(format!(
                "  {} x{} (save {})  {}",
                format_bytes(group.size_bytes),
                group.paths.len(),
                format_bytes(group.reclaimable_bytes()),
                &group.hash_hex[..group.hash_hex.len().min(12)]
            ));
        }
        if dup.groups.is_empty() {
            lines.push("  (no duplicate files found >= 1 KB)".to_string());
        }
    } else if let Some(large) = &state.large_report {
        lines.push(format!(
            "Large File Breakdown ({} match(es), {}):",
            large.matches.len(),
            format_bytes(large.matched_bytes)
        ));
        for bar_line in render_size_breakdown(&large.matches, bar_w, 8) {
            lines.push(format!("  {bar_line}"));
        }
    } else if let Some(plan) = &state.pending_plan {
        if !state.discovered_presets.is_empty() {
            let names: Vec<&str> = state
                .discovered_presets
                .iter()
                .map(|p| p.label)
                .take(4)
                .collect();
            lines.push(format!("Presets: {}", names.join(", ")));
        }
        let (sel_count, sel_bytes) = state.selected_cleanup_stats();
        lines.push(format!(
            "Selected: {sel_count}/{} ({}) | Space toggle | {} whitelisted",
            plan.included.len(),
            format_bytes(sel_bytes),
            plan.skipped_whitelist.len()
        ));
        let start = state.selected_cleanup.saturating_sub(7);
        for (idx, item) in plan.included.iter().enumerate().skip(start).take(8) {
            let marker = if idx == state.selected_cleanup { ">" } else { " " };
            let box_str = if state.unchecked_cleanup.contains(&idx) {
                "[ ]"
            } else {
                "[x]"
            };
            let label = item
                .path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?");
            lines.push(format!(
                "{marker} {box_str} {:>10}  {label}",
                format_bytes(item.size_bytes)
            ));
        }
    } else {
        lines.push("Keys: s scan | u dups | l leftover | g large | b presets | d delete".to_string());
    }
}

fn render_whitelist_tab(lines: &mut Vec<String>, state: &AppState) {
    lines.push(format!(
        "Section: [{}] | dry_run_default: {} | {}",
        state.whitelist_section.label(),
        state.config.dry_run_default,
        state.whitelist_note
    ));
    lines.push(String::new());

    let items: Vec<String> = match state.whitelist_section {
        WhitelistSection::Paths => state
            .config
            .whitelist
            .paths
            .iter()
            .map(|p| p.display().to_string())
            .collect(),
        WhitelistSection::FileNames => state.config.whitelist.file_names.clone(),
        WhitelistSection::Processes => state.config.whitelist.processes.clone(),
        WhitelistSection::StartupItems => state.config.whitelist.startup_items.clone(),
    };

    if items.is_empty() {
        lines.push("  (no entries in this section — press 'a' to add)".to_string());
    } else {
        let start = state.whitelist_index.saturating_sub(11);
        for (idx, item) in items.iter().enumerate().skip(start).take(12) {
            let marker = if idx == state.whitelist_index {
                ">"
            } else {
                " "
            };
            lines.push(format!("{marker} {item}"));
        }
        if items.len() > start + 12 {
            lines.push(format!("  ... and {} more", items.len() - (start + 12)));
        }
    }
}

fn render_startup_tab(lines: &mut Vec<String>, state: &AppState) {
    lines.push(format!(
        "Startup items ({}) | Saved backups: {} | {}",
        state.startup_entries.len(),
        state.backup_count,
        state.startup_note
    ));
    lines.push(String::new());
    let start = state.selected_startup.saturating_sub(11);
    for (idx, entry) in state.startup_entries.iter().enumerate().skip(start).take(12) {
        let marker = if idx == state.selected_startup {
            ">"
        } else {
            " "
        };
        let status = if entry.enabled { "ON " } else { "OFF" };
        lines.push(format!(
            "{marker} [{status}] {}  -> {}",
            entry.name, entry.command
        ));
    }
    if state.startup_entries.is_empty() {
        lines.push("  (no startup entries discovered)".to_string());
    }
}

fn render_services_tab(lines: &mut Vec<String>, state: &AppState) {
    lines.push(format!(
        "Services ({}) | {}",
        state.services.len(),
        state.service_note
    ));
    lines.push(String::new());
    let start = state.selected_service.saturating_sub(11);
    for (idx, svc) in state.services.iter().enumerate().skip(start).take(12) {
        let marker = if idx == state.selected_service {
            ">"
        } else {
            " "
        };
        let badge = match svc.state {
            ServiceState::Running => "RUN",
            ServiceState::Stopped => "OFF",
            ServiceState::Unknown => "UNK",
        };
        lines.push(format!(
            "{marker} [{badge}] {:<24}  {}",
            svc.name, svc.display_name
        ));
    }
    if state.services.is_empty() {
        lines.push("  (no services loaded — press 'r' to refresh)".to_string());
    }
}

fn ascii_bar(percent: f32, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f32).round() as usize;
    let empty = width.saturating_sub(filled);
    format!("[{}{}]", "#".repeat(filled), ".".repeat(empty))
}

fn truncate_line(mut text: String, max_chars: usize) -> String {
    if text.len() <= max_chars {
        return text;
    }
    if let Some((byte_idx, _)) = text.char_indices().nth(max_chars) {
        text.truncate(byte_idx);
    }
    text
}
