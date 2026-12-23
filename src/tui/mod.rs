pub mod render;
pub mod state;
pub mod theme;

pub use render::{render_frame, render_styled_frame, WidthClass};
pub use state::{
    ActiveTab, AppState, BackgroundScan, BgScanDone, LargeTarget, TuiPrompt, WhitelistSection,
};
pub use theme::{detect_color_enabled, should_disable_color, Theme};

use crate::config::default_config_path;
use crate::monitor::SystemMonitor;
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, size, Clear, ClearType, EnterAlternateScreen,
    LeaveAlternateScreen,
};
use crossterm::{execute, queue};
use std::io::{self, BufWriter, Write};
use std::time::{Duration, Instant};

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        let prev_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let mut stdout = io::stdout();
            let _ = execute!(stdout, Show, LeaveAlternateScreen);
            let _ = disable_raw_mode();
            prev_hook(info);
        }));
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        let _ = execute!(stdout, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// Runs the interactive `crossterm` TUI loop with line-diff rendering,
/// `NO_COLOR` support, responsive resize handling, and panic-safe terminal cleanup.
pub fn run_tui(config: crate::config::AppConfig) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;
    let theme = Theme::default();
    let mut out = BufWriter::with_capacity(16 * 1024, io::stdout());
    let mut monitor = SystemMonitor::new().map_err(|err| io::Error::other(err.to_string()))?;
    let initial_snapshot = monitor.refresh(8);
    let mut state = AppState::new(config, initial_snapshot);
    state.config_path = default_config_path();

    let tick_rate = Duration::from_secs(1);
    let mut last_tick = Instant::now();
    let mut prev_tab = state.active_tab;
    let mut prev_lines: Vec<String> = Vec::new();
    let mut last_size = size().unwrap_or((80, 24));
    let mut needs_render = true;

    loop {
        if needs_render {
            let (width, height) = last_size;
            let lines = render_styled_frame(&state, width, height, theme);

            // Line-diff rendering: only rewrite rows that changed since the previous frame.
            let mut dirty = false;
            for (idx, line) in lines.iter().enumerate() {
                if prev_lines.get(idx) != Some(line) {
                    queue!(out, MoveTo(0, idx as u16), Clear(ClearType::UntilNewLine))?;
                    write!(out, "{line}")?;
                    dirty = true;
                }
            }
            if prev_lines.len() > lines.len() {
                queue!(out, MoveTo(0, lines.len() as u16), Clear(ClearType::FromCursorDown))?;
                dirty = true;
            }
            if dirty {
                out.flush()?;
                prev_lines = lines;
            }
            needs_render = false;
        }

        let poll_rate = if state.bg_scan.is_some() {
            Duration::from_millis(120)
        } else {
            tick_rate
        };
        let timeout = poll_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_millis(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => {
                    // Windows emits both Press and Release for each key; ignore Release to avoid double-actions.
                    if key.kind == KeyEventKind::Release {
                        continue;
                    }
                    if state.active_tab == ActiveTab::Cleanup
                        && matches!(key.code, KeyCode::Char('s') | KeyCode::Char('S'))
                        && state.prompt == TuiPrompt::None
                        && !state.show_help
                    {
                        state.start_background_scan();
                    } else {
                        state.handle_key(key, Some(&mut monitor));
                    }
                    if state.should_quit {
                        break;
                    }
                    if state.active_tab == ActiveTab::Monitor && prev_tab != ActiveTab::Monitor {
                        state.snapshot = monitor.refresh(8);
                        last_tick = Instant::now();
                    }
                    prev_tab = state.active_tab;
                    needs_render = true;
                }
                Event::Resize(w, h) => {
                    last_size = (w, h);
                    prev_lines.clear();
                    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
                    needs_render = true;
                }
                _ => {}
            }
        }

        let had_bg = state.bg_scan.is_some();
        state.poll_background_scan();
        if had_bg || state.bg_scan.is_some() {
            needs_render = true;
        }

        if last_tick.elapsed() >= tick_rate {
            if state.active_tab == ActiveTab::Monitor && !state.show_help {
                state.snapshot = monitor.refresh(8);
                needs_render = true;
            }
            last_tick = Instant::now();
        }
    }

    Ok(())
}
