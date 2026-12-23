use super::state::{ActiveTab, AppState, TuiPrompt, WhitelistSection};
use super::theme::Theme;
use crate::i18n::{truncate_display_width, Language};
use crate::monitor::{diagnose_memory, MemoryPressure};
use crate::safety::format_bytes;
use crate::services::ServiceState;
use crate::trash::DeleteStrategy;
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
    let lang = state.language;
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

    let admin_tag = if state.elevated {
        lang.pick("ADMIN", "관리자", "管理者")
    } else {
        lang.pick("USER", "일반", "一般")
    };
    let header_raw = match width_class {
        WidthClass::Compact => format!(
            "sai {} {} {} {} {} [{admin_tag}]",
            tab_label(ActiveTab::Monitor, lang.pick("1:Mon", "1:모니", "1:監視")),
            tab_label(ActiveTab::Cleanup, lang.pick("2:Cln", "2:정리", "2:掃除")),
            tab_label(ActiveTab::Whitelist, lang.pick("3:WL", "3:제외", "3:除外")),
            tab_label(ActiveTab::Startup, lang.pick("4:Stp", "4:시작", "4:起動")),
            tab_label(ActiveTab::Services, lang.pick("5:Svc", "5:서비", "5:ｻｰﾋﾞｽ")),
        ),
        WidthClass::Narrow | WidthClass::Wide => format!(
            "sai_program | {} {} {} {} {} | {admin_tag}",
            tab_label(
                ActiveTab::Monitor,
                lang.pick("1:Monitor", "1:모니터", "1:モニター")
            ),
            tab_label(
                ActiveTab::Cleanup,
                lang.pick("2:Cleanup", "2:정리", "2:クリーン")
            ),
            tab_label(
                ActiveTab::Whitelist,
                lang.pick("3:Whitelist", "3:제외목록", "3:除外リスト")
            ),
            tab_label(
                ActiveTab::Startup,
                lang.pick("4:Startup", "4:시작프로그램", "4:スタートアップ")
            ),
            tab_label(
                ActiveTab::Services,
                lang.pick("5:Services", "5:서비스", "5:サービス")
            ),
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
            let txt = lang.pick("[OK]", "[정상]", "[正常]");
            if styled {
                theme.green(txt)
            } else {
                txt.to_string()
            }
        }
        MemoryPressure::Elevated => {
            let txt = lang.pick("[WARN]", "[주의]", "[注意]");
            if styled {
                theme.yellow(txt)
            } else {
                txt.to_string()
            }
        }
        MemoryPressure::Critical => {
            let txt = lang.pick("[CRIT]", "[위험]", "[危険]");
            if styled {
                theme.red_bold(txt)
            } else {
                txt.to_string()
            }
        }
    };
    let reclaimable = state
        .pending_plan
        .as_ref()
        .map(|p| format_bytes(p.total_bytes()))
        .unwrap_or_else(|| lang.pick("not scanned", "미스캔", "未スキャン").to_string());
    let lang_badge = lang.short_badge();
    lines.push(match lang {
        Language::En => format!(
            "Health: RAM {ram_badge} {:>4.1}% | Reclaimable: {reclaimable} | Backups: {} | ?:Help | i:{lang_badge}",
            state.snapshot.memory_usage_percent(),
            state.backup_count
        ),
        Language::Ko => format!(
            "상태: RAM {ram_badge} {:>4.1}% | 정리 가능: {reclaimable} | 백업: {} | ?:도움말 | i:{lang_badge}",
            state.snapshot.memory_usage_percent(),
            state.backup_count
        ),
        Language::Ja => format!(
            "状態: RAM {ram_badge} {:>4.1}% | 削除可能: {reclaimable} | バックアップ: {} | ?:ヘルプ | i:{lang_badge}",
            state.snapshot.memory_usage_percent(),
            state.backup_count
        ),
    });

    let divider = if styled {
        "─".repeat(max_w.min(116))
    } else {
        "-".repeat(max_w.min(116))
    };
    lines.push(divider.clone());

    if state.show_help {
        render_help_overlay(&mut lines, lang);
    } else {
        match state.active_tab {
            ActiveTab::Monitor => render_monitor_tab(&mut lines, state, width_class, theme, styled),
            ActiveTab::Cleanup => render_cleanup_tab(&mut lines, state, width_class),
            ActiveTab::Whitelist => render_whitelist_tab(&mut lines, state),
            ActiveTab::Startup => render_startup_tab(&mut lines, state),
            ActiveTab::Services => render_services_tab(&mut lines, state),
        }
    }

    let footer = render_footer(state, width_class);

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
            .map(|line| truncate_display_width(&line, max_w))
            .collect()
    }
}

fn render_footer(state: &AppState, width_class: WidthClass) -> String {
    let lang = state.language;
    if state.show_help {
        lang.pick(
            "HELP OVERLAY — Press '?', 'Esc', or 'q' to close.",
            "도움말 — '?', 'Esc' 또는 'q'를 눌러 닫으세요.",
            "ヘルプ — '?'、'Esc' または 'q' で閉じます。",
        )
        .to_string()
    } else if state.awaiting_delete_confirm || state.prompt == TuiPrompt::ConfirmCleanup {
        lang.pick(
            "CONFIRM DELETE? Press 'y' to delete listed items, 'n'/Esc to cancel.",
            "삭제를 진행할까요? 'y' 확인, 'n'/Esc 취소.",
            "選択項目を削除しますか？ 'y' で実行、'n'/Esc でキャンセル。",
        )
        .to_string()
    } else if state.prompt == TuiPrompt::LeftoverQuery {
        match lang {
            Language::En => format!(
                "App name (>=3 chars): {}_  [Enter: search | Esc: cancel]",
                state.leftover_query
            ),
            Language::Ko => format!(
                "앱 이름 (3글자 이상): {}_  [Enter: 검색 | Esc: 취소]",
                state.leftover_query
            ),
            Language::Ja => format!(
                "アプリ名 (3文字以上): {}_  [Enter: 検索 | Esc: キャンセル]",
                state.leftover_query
            ),
        }
    } else if state.prompt == TuiPrompt::WhitelistAdd {
        let sec = state.whitelist_section.localized_label(lang);
        match lang {
            Language::En => format!(
                "Add to {sec}: {}_  [Enter: save | Esc: cancel]",
                state.whitelist_input
            ),
            Language::Ko => format!(
                "{sec}에 추가: {}_  [Enter: 저장 | Esc: 취소]",
                state.whitelist_input
            ),
            Language::Ja => format!(
                "{sec}に追加: {}_  [Enter: 保存 | Esc: キャンセル]",
                state.whitelist_input
            ),
        }
    } else if state.prompt == TuiPrompt::ConfirmProcessTerminate {
        let label = state
            .snapshot
            .top_processes
            .get(state.selected_process)
            .map(|p| format!("{} (PID {})", p.name, p.pid))
            .unwrap_or_else(|| "?".to_string());
        match lang {
            Language::En => format!("TERMINATE '{label}'? Press 'y' confirm, 'n'/Esc cancel."),
            Language::Ko => format!("'{label}' 프로세스를 종료할까요? 'y' 확인, 'n'/Esc 취소."),
            Language::Ja => format!("'{label}' を終了しますか？ 'y' で実行、'n'/Esc でキャンセル。"),
        }
    } else if state.prompt == TuiPrompt::SelectProcessPriority {
        let label = state
            .snapshot
            .top_processes
            .get(state.selected_process)
            .map(|p| p.name.as_str())
            .unwrap_or("?");
        match lang {
            Language::En => format!("PRIORITY for '{label}': [1] Low  [2] Normal  [3] High  [Esc/n] Cancel"),
            Language::Ko => format!("'{label}' 우선순위 설정: [1] 낮음  [2] 보통  [3] 높음  [Esc/n] 취소"),
            Language::Ja => format!("'{label}' の優先度: [1] 低  [2] 通常  [3] 高  [Esc/n] キャンセル"),
        }
    } else if state.prompt == TuiPrompt::ConfirmServiceStop {
        let name = state
            .services
            .get(state.selected_service)
            .map(|s| s.name.as_str())
            .unwrap_or("?");
        match lang {
            Language::En => format!("STOP SERVICE '{name}'? Press 'y' confirm, 'n'/Esc cancel."),
            Language::Ko => format!("'{name}' 서비스를 중지할까요? 'y' 확인, 'n'/Esc 취소."),
            Language::Ja => format!("サービス '{name}' を停止しますか？ 'y' で実行、'n'/Esc でキャンセル。"),
        }
    } else if state.prompt == TuiPrompt::ConfirmStartupDisable {
        let name = state
            .startup_entries
            .get(state.selected_startup)
            .map(|e| e.name.as_str())
            .unwrap_or("?");
        match lang {
            Language::En => format!("DISABLE STARTUP '{name}' (with backup)? Press 'y' confirm, 'n'/Esc cancel."),
            Language::Ko => format!("시작 프로그램 '{name}'을(를) 비활성화할까요? (자동 백업) 'y' 확인, 'n'/Esc 취소."),
            Language::Ja => format!("スタートアップ '{name}' を無効化しますか？ (自動バックアップ) 'y' 実行 / 'n' 取消"),
        }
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
        match lang {
            Language::En => format!("RESTORE BACKUP {label}? [j/k select | Enter/y restore | n/Esc cancel]"),
            Language::Ko => format!("백업 복구 {label}? [j/k 선택 | Enter/y 복구 | n/Esc 취소]"),
            Language::Ja => format!("バックアップ復元 {label}? [j/k 選択 | Enter/y 復元 | n/Esc 取消]"),
        }
    } else if state.prompt == TuiPrompt::ConfirmBackupRestore {
        lang.pick(
            "RESTORE LATEST BACKUP? Press 'y' confirm, 'n'/Esc cancel.",
            "최근 백업을 복구할까요? 'y' 확인, 'n'/Esc 취소.",
            "最新のバックアップを復元しますか？ 'y' で実行、'n'/Esc でキャンセル。",
        )
        .to_string()
    } else {
        context_hint_bar(state.active_tab, width_class, lang).to_string()
    }
}

fn context_hint_bar(tab: ActiveTab, width: WidthClass, lang: Language) -> &'static str {
    if width == WidthClass::Compact {
        return lang.pick(
            "1-5 Tab | j/k Move | i Lang | ? Help | q Quit",
            "1-5 탭 | j/k 이동 | i 언어 | ? 도움말 | q 종료",
            "1-5 タブ | j/k 移動 | i 言語 | ? ヘルプ | q 終了",
        );
    }
    match tab {
        ActiveTab::Monitor => lang.pick(
            "1-5/Tab Switch | j/k Select | x Kill | p Priority | r Refresh | i Lang | ? Help | q Quit",
            "1-5/Tab 탭전환 | j/k 선택 | x 종료 | p 우선순위 | r 새로고침 | i 언어 | ? 도움말 | q 종료",
            "1-5/Tab 切替 | j/k 選択 | x 終了 | p 優先度 | r 更新 | i 言語 | ? ヘルプ | q 終了",
        ),
        ActiveTab::Cleanup => lang.pick(
            "1-5 | s Scan | u Dups(a Apply) | f/g Large | b Presets | Space Check | d Del | i Lang",
            "1-5 | s 스캔 | u 중복(a 적재) | f/g 대용량 | b 프리셋 | Space 체크 | d 삭제 | i 언어",
            "1-5 | s スキャン | u 重複(a 追加) | f/g 大容量 | b プリセット | Space 選択 | d 削除 | i 言語",
        ),
        ActiveTab::Whitelist => lang.pick(
            "1-5/Tab Switch | w Section | j/k Select | a Add | d Delete | i Lang | ? Help | q Quit",
            "1-5/Tab 탭전환 | w 항목 | j/k 선택 | a 추가 | d 삭제 | i 언어 | ? 도움말 | q 종료",
            "1-5/Tab 切替 | w 区分 | j/k 選択 | a 追加 | d 削除 | i 言語 | ? ヘルプ | q 終了",
        ),
        ActiveTab::Startup => lang.pick(
            "1-5/Tab Switch | j/k Select | x Disable | b Restore | r Refresh | i Lang | ? Help | q Quit",
            "1-5/Tab 탭전환 | j/k 선택 | x 비활성화 | b 복구 | r 새로고침 | i 언어 | ? 도움말 | q 종료",
            "1-5/Tab 切替 | j/k 選択 | x 無効化 | b 復元 | r 更新 | i 言語 | ? ヘルプ | q 終了",
        ),
        ActiveTab::Services => lang.pick(
            "1-5/Tab Switch | j/k Select | x Stop | r Refresh | i Lang | ? Help | q Quit",
            "1-5/Tab 탭전환 | j/k 선택 | x 중지 | r 새로고침 | i 언어 | ? 도움말 | q 종료",
            "1-5/Tab 切替 | j/k 選択 | x 停止 | r 更新 | i 言語 | ? ヘルプ | q 終了",
        ),
    }
}

fn render_help_overlay(lines: &mut Vec<String>, lang: Language) {
    match lang {
        Language::En => {
            lines.push("Keyboard Shortcuts & Safety Guide".to_string());
            lines.push(String::new());
            lines.push("  Global:      1-5 / Tab / Left / Right  Switch tabs".to_string());
            lines.push("               F2 / i                     Cycle language (EN / KO / JA)".to_string());
            lines.push("               ?                          Toggle this help overlay".to_string());
            lines.push("               Ctrl+C                     Cancel task/prompt, or quit".to_string());
            lines.push("               q / Esc                    Quit (or close prompt)".to_string());
            lines.push("  1:Monitor:   j/k (Up/Down) select | x terminate | p priority | r refresh".to_string());
            lines.push("  2:Cleanup:   s scan | c cache | t trash/perm | u dups(a apply) | l leftover".to_string());
            lines.push("               f/g large | b presets | Space check | d delete (y/n confirm)".to_string());
            lines.push("  3:Whitelist: w cycle section | j/k select | a add | d delete (auto-save)".to_string());
            lines.push("  4:Startup:   j/k select | x disable (auto-backup) | b restore history".to_string());
            lines.push("  5:Services:  j/k select | x stop (whitelist guarded) | r refresh".to_string());
        }
        Language::Ko => {
            lines.push("키보드 단축키 및 안전 가이드".to_string());
            lines.push(String::new());
            lines.push("  공통:        1-5 / Tab / ← / →          탭 전환".to_string());
            lines.push("               F2 / i                     표시 언어 전환 (EN / 한국어 / 日本語)".to_string());
            lines.push("               ?                          도움말 열기/닫기".to_string());
            lines.push("               Ctrl+C                     작업·프롬프트 취소 또는 종료".to_string());
            lines.push("               q / Esc                    종료 (또는 프롬프트 닫기)".to_string());
            lines.push("  1:모니터:    j/k (↑/↓) 선택 | x 프로세스 종료 | p 우선순위 | r 새로고침".to_string());
            lines.push("  2:정리:      s 스캔 | c 캐시 포함 | t 휴지통/영구 전환 | u 중복(a 적재)".to_string());
            lines.push("               l 잔여물 | f/g 대용량 | b 프리셋 | Space 체크 | d 삭제(y/n 확인)".to_string());
            lines.push("  3:제외목록:  w 항목 전환 | j/k 선택 | a 추가 | d 삭제 (즉시 저장)".to_string());
            lines.push("  4:시작:      j/k 선택 | x 비활성화 (자동 백업) | b 백업 이력 복구".to_string());
            lines.push("  5:서비스:    j/k 선택 | x 중지 (제외목록 보호) | r 새로고침".to_string());
        }
        Language::Ja => {
            lines.push("キーボードショートカット & 安全ガイド".to_string());
            lines.push(String::new());
            lines.push("  共通:        1-5 / Tab / ← / →          タブ切替".to_string());
            lines.push("               F2 / i                     表示言語を切替 (EN / 한국어 / 日本語)".to_string());
            lines.push("               ?                          ヘルプの表示/非表示".to_string());
            lines.push("               Ctrl+C                     処理・確認をキャンセル / 終了".to_string());
            lines.push("               q / Esc                    終了 (または確認を閉じる)".to_string());
            lines.push("  1:モニター:  j/k (↑/↓) 選択 | x プロセス終了 | p 優先度 | r 更新".to_string());
            lines.push("  2:クリーン:  s スキャン | c キャッシュ | t ゴミ箱/完全削除 | u 重複(a 追加)".to_string());
            lines.push("               l 残存物 | f/g 大容量 | b プリセット | Space チェック | d 削除".to_string());
            lines.push("  3:除外リスト: w 区分切替 | j/k 選択 | a 追加 | d 削除 (自動保存)".to_string());
            lines.push("  4:スタート:  j/k 選択 | x 無効化 (自動バックアップ) | b 履歴から復元".to_string());
            lines.push("  5:サービス:  j/k 選択 | x 停止 (除外リスト保護) | r 更新".to_string());
        }
    }
}

fn render_monitor_tab(
    lines: &mut Vec<String>,
    state: &AppState,
    width_class: WidthClass,
    theme: Theme,
    styled: bool,
) {
    let lang = state.language;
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
        "{}: {:>5.1}%  {cpu_bar}",
        lang.pick("CPU Usage", "CPU 사용률", "CPU 使用率"),
        snap.cpu_usage_percent
    ));
    lines.push(format!(
        "{}: {:>5.1}%  {ram_bar}  ({} / {})",
        lang.pick("RAM Usage", "RAM 사용률", "RAM 使用率"),
        snap.memory_usage_percent(),
        format_bytes(snap.used_memory_bytes),
        format_bytes(snap.total_memory_bytes)
    ));

    let diag = diagnose_memory(snap);
    let (pressure_label, diag_note) = match diag.pressure {
        MemoryPressure::Normal => (
            lang.pick("NORMAL", "정상", "正常"),
            lang.pick(
                "Memory usage is healthy. Avoid forcing OS cache drops.",
                "메모리 상태가 양호합니다. OS 캐시를 강제로 비우지 않는 것이 좋습니다.",
                "メモリ使用量は良好です。OSキャッシュの強制解放は不要です。",
            ),
        ),
        MemoryPressure::Elevated => (
            lang.pick("ELEVATED", "주의", "注意"),
            lang.pick(
                "Memory pressure is elevated. Review top consuming processes.",
                "메모리 사용량이 높습니다. 상위 점유 프로세스를 확인하세요.",
                "メモリ負荷が高めです。上位プロセスを確認してください。",
            ),
        ),
        MemoryPressure::Critical => (
            lang.pick("CRITICAL", "위험", "危険"),
            lang.pick(
                "Memory pressure is critical. Consider closing heavy unused apps.",
                "메모리 압박이 심각합니다. 사용하지 않는 무거운 앱을 종료하세요.",
                "メモリ逼迫が深刻です。不要な重いアプリの終了を検討してください。",
            ),
        ),
    };
    lines.push(format!(
        "{} [{pressure_label}]: {diag_note}",
        lang.pick("Memory Diagnosis", "메모리 진단", "メモリ診断")
    ));
    lines.push(format!(
        "{}: RX {} | TX {}",
        lang.pick("Network (delta)", "네트워크 (증분)", "ネットワーク (差分)"),
        format_bytes(snap.net_rx_bytes),
        format_bytes(snap.net_tx_bytes)
    ));

    lines.push(String::new());
    lines.push(lang.pick("Disks:", "디스크:", "ディスク:").to_string());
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
    lines.push(format!(
        "{} | {}",
        lang.pick(
            "Top Processes (by RAM)",
            "상위 프로세스 (RAM 순)",
            "上位プロセス (RAM 順)"
        ),
        state.monitor_note
    ));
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

fn delete_strategy_label(strategy: DeleteStrategy, lang: Language) -> &'static str {
    match strategy {
        DeleteStrategy::Trash => lang.pick("TRASH", "휴지통", "ゴミ箱"),
        DeleteStrategy::Permanent => lang.pick("PERMANENT", "영구삭제", "完全削除"),
    }
}

fn render_cleanup_tab(lines: &mut Vec<String>, state: &AppState, width_class: WidthClass) {
    let lang = state.language;
    let bar_w = match width_class {
        WidthClass::Compact => 12,
        WidthClass::Narrow => 18,
        WidthClass::Wide => 26,
    };
    let strat = delete_strategy_label(state.delete_strategy, lang);
    let target = state.large_target.localized_label(lang);
    let cache_val = if state.include_cache {
        lang.pick("true", "포함", "含む")
    } else {
        lang.pick("false", "제외", "除外")
    };
    lines.push(match lang {
        Language::En => format!(
            "Strategy: {strat} ('t') | Cache: {cache_val} ('c') | Large target: {target} ('f'/'g')"
        ),
        Language::Ko => format!(
            "삭제 방식: {strat} ('t') | 캐시: {cache_val} ('c') | 대용량 대상: {target} ('f'/'g')"
        ),
        Language::Ja => format!(
            "削除方式: {strat} ('t') | キャッシュ: {cache_val} ('c') | 大容量対象: {target} ('f'/'g')"
        ),
    });
    lines.push(format!(
        "{}: {}",
        lang.pick("Status", "상태", "状態"),
        state.last_scan_note
    ));
    lines.push(String::new());

    if let Some(dup) = &state.duplicate_report {
        lines.push(match lang {
            Language::En => format!(
                "Duplicate Groups ({}, reclaimable {}) — press 'a' to queue copies (keep 1):",
                dup.groups.len(),
                format_bytes(dup.reclaimable_bytes)
            ),
            Language::Ko => format!(
                "중복 파일 그룹 ({}개, 확보 가능 {}) — 'a'로 원본 1개 제외 적재:",
                dup.groups.len(),
                format_bytes(dup.reclaimable_bytes)
            ),
            Language::Ja => format!(
                "重複グループ ({} 件, 削減可能 {}) — 'a' で原本1件を残し削除候補へ:",
                dup.groups.len(),
                format_bytes(dup.reclaimable_bytes)
            ),
        });
        let save_lbl = lang.pick("save", "절약", "削減");
        for group in dup.groups.iter().take(6) {
            lines.push(format!(
                "  {} x{} ({save_lbl} {})  {}",
                format_bytes(group.size_bytes),
                group.paths.len(),
                format_bytes(group.reclaimable_bytes()),
                &group.hash_hex[..group.hash_hex.len().min(12)]
            ));
        }
        if dup.groups.is_empty() {
            lines.push(
                lang.pick(
                    "  (no duplicate files found >= 1 KB)",
                    "  (1 KB 이상의 중복 파일이 없습니다)",
                    "  (1 KB 以上の重複ファイルは見つかりませんでした)",
                )
                .to_string(),
            );
        }
    } else if let Some(large) = &state.large_report {
        lines.push(match lang {
            Language::En => format!(
                "Large File Breakdown ({} match(es), {}):",
                large.matches.len(),
                format_bytes(large.matched_bytes)
            ),
            Language::Ko => format!(
                "대용량 파일 분포 ({}개, {}):",
                large.matches.len(),
                format_bytes(large.matched_bytes)
            ),
            Language::Ja => format!(
                "大容量ファイル内訳 ({} 件, {}):",
                large.matches.len(),
                format_bytes(large.matched_bytes)
            ),
        });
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
            lines.push(format!(
                "{}: {}",
                lang.pick("Presets", "프리셋", "プリセット"),
                names.join(", ")
            ));
        }
        let (sel_count, sel_bytes) = state.selected_cleanup_stats();
        lines.push(match lang {
            Language::En => format!(
                "Selected: {sel_count}/{} ({}) | Space toggle | {} whitelisted",
                plan.included.len(),
                format_bytes(sel_bytes),
                plan.skipped_whitelist.len()
            ),
            Language::Ko => format!(
                "선택됨: {sel_count}/{} ({}) | Space 체크 전환 | 제외목록 {}건",
                plan.included.len(),
                format_bytes(sel_bytes),
                plan.skipped_whitelist.len()
            ),
            Language::Ja => format!(
                "選択中: {sel_count}/{} ({}) | Space 切替 | 除外 {} 件",
                plan.included.len(),
                format_bytes(sel_bytes),
                plan.skipped_whitelist.len()
            ),
        });
        let start = state.selected_cleanup.saturating_sub(7);
        for (idx, item) in plan.included.iter().enumerate().skip(start).take(8) {
            let marker = if idx == state.selected_cleanup {
                ">"
            } else {
                " "
            };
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
        lines.push(
            lang.pick(
                "Keys: s scan | u dups | l leftover | g large | b presets | d delete",
                "단축키: s 스캔 | u 중복 | l 잔여물 | g 대용량 | b 프리셋 | d 삭제",
                "キー: s スキャン | u 重複 | l 残存物 | g 大容量 | b プリセット | d 削除",
            )
            .to_string(),
        );
    }
}

fn render_whitelist_tab(lines: &mut Vec<String>, state: &AppState) {
    let lang = state.language;
    let sec = state.whitelist_section.localized_label(lang);
    lines.push(match lang {
        Language::En => format!(
            "Section: [{sec}] | dry_run_default: {} | {}",
            state.config.dry_run_default, state.whitelist_note
        ),
        Language::Ko => format!(
            "분류: [{sec}] | 기본 Dry-run: {} | {}",
            state.config.dry_run_default, state.whitelist_note
        ),
        Language::Ja => format!(
            "区分: [{sec}] | 既定 Dry-run: {} | {}",
            state.config.dry_run_default, state.whitelist_note
        ),
    });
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
        lines.push(
            lang.pick(
                "  (no entries in this section — press 'a' to add)",
                "  (등록된 항목이 없습니다 — 'a'를 눌러 추가하세요)",
                "  (登録された項目はありません — 'a' で追加できます)",
            )
            .to_string(),
        );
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
            let rem = items.len() - (start + 12);
            lines.push(match lang {
                Language::En => format!("  ... and {rem} more"),
                Language::Ko => format!("  ... 외 {rem}건 더 있음"),
                Language::Ja => format!("  ... 他 {rem} 件"),
            });
        }
    }
}

fn render_startup_tab(lines: &mut Vec<String>, state: &AppState) {
    let lang = state.language;
    lines.push(match lang {
        Language::En => format!(
            "Startup items ({}) | Saved backups: {} | {}",
            state.startup_entries.len(),
            state.backup_count,
            state.startup_note
        ),
        Language::Ko => format!(
            "시작 프로그램 ({}개) | 저장된 백업: {}개 | {}",
            state.startup_entries.len(),
            state.backup_count,
            state.startup_note
        ),
        Language::Ja => format!(
            "スタートアップ ({} 件) | バックアップ: {} 件 | {}",
            state.startup_entries.len(),
            state.backup_count,
            state.startup_note
        ),
    });
    lines.push(String::new());
    let start = state.selected_startup.saturating_sub(11);
    for (idx, entry) in state.startup_entries.iter().enumerate().skip(start).take(12) {
        let marker = if idx == state.selected_startup {
            ">"
        } else {
            " "
        };
        let status = if entry.enabled {
            lang.pick("ON ", "켜짐", "有効")
        } else {
            lang.pick("OFF", "꺼짐", "無効")
        };
        lines.push(format!(
            "{marker} [{status}] {}  -> {}",
            entry.name, entry.command
        ));
    }
    if state.startup_entries.is_empty() {
        lines.push(
            lang.pick(
                "  (no startup entries discovered)",
                "  (감지된 시작 프로그램이 없습니다)",
                "  (スタートアップ項目は見つかりませんでした)",
            )
            .to_string(),
        );
    }
}

fn render_services_tab(lines: &mut Vec<String>, state: &AppState) {
    let lang = state.language;
    lines.push(match lang {
        Language::En => format!("Services ({}) | {}", state.services.len(), state.service_note),
        Language::Ko => format!(
            "서비스 ({}개) | {}",
            state.services.len(),
            state.service_note
        ),
        Language::Ja => format!(
            "サービス ({} 件) | {}",
            state.services.len(),
            state.service_note
        ),
    });
    lines.push(String::new());
    let start = state.selected_service.saturating_sub(11);
    for (idx, svc) in state.services.iter().enumerate().skip(start).take(12) {
        let marker = if idx == state.selected_service {
            ">"
        } else {
            " "
        };
        let badge = match svc.state {
            ServiceState::Running => lang.pick("RUN", "실행", "実行"),
            ServiceState::Stopped => lang.pick("OFF", "중지", "停止"),
            ServiceState::Unknown => lang.pick("UNK", "미상", "不明"),
        };
        lines.push(format!(
            "{marker} [{badge}] {:<24}  {}",
            svc.name, svc.display_name
        ));
    }
    if state.services.is_empty() {
        lines.push(
            lang.pick(
                "  (no services loaded — press 'r' to refresh)",
                "  (불러온 서비스가 없습니다 — 'r'로 새로고침하세요)",
                "  (サービス未読み込み — 'r' で更新してください)",
            )
            .to_string(),
        );
    }
}

fn ascii_bar(percent: f32, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f32).round() as usize;
    let empty = width.saturating_sub(filled);
    format!("[{}{}]", "#".repeat(filled), ".".repeat(empty))
}
