/// Terminal styling helpers adhering to `NO_COLOR` (no-color.org) and
/// GitHub TUIKit Base16 graceful-degradation guidance.

/// Returns `true` when ANSI colors should be disabled according to `NO_COLOR`.
/// Any non-empty value (including `"0"` or `"false"`) disables color.
pub fn should_disable_color(no_color_env: Option<&str>) -> bool {
    matches!(no_color_env, Some(val) if !val.is_empty())
}

/// Detects whether ANSI colors should be enabled for the current process.
pub fn detect_color_enabled() -> bool {
    let env_val = std::env::var("NO_COLOR").ok();
    !should_disable_color(env_val.as_deref())
}

/// Simple Base16 ANSI theme that keeps Bold/symbols intact even under `NO_COLOR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub color: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            color: detect_color_enabled(),
        }
    }
}

impl Theme {
    pub fn plain() -> Self {
        Self { color: false }
    }

    pub fn colored() -> Self {
        Self { color: true }
    }

    pub fn bold(&self, text: &str) -> String {
        format!("\x1b[1m{text}\x1b[0m")
    }

    pub fn cyan_bold(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[1;36m{text}\x1b[0m")
        } else {
            self.bold(text)
        }
    }

    pub fn green(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[32m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn yellow(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[33m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    pub fn red_bold(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[1;31m{text}\x1b[0m")
        } else {
            self.bold(text)
        }
    }

    pub fn reverse_bold(&self, text: &str) -> String {
        if self.color {
            format!("\x1b[1;7;36m{text}\x1b[0m")
        } else {
            format!("\x1b[1;7m{text}\x1b[0m")
        }
    }

    pub fn gauge_bar(&self, percent: f32, width: usize) -> String {
        let clamped = percent.clamp(0.0, 100.0);
        let filled = ((clamped / 100.0) * width as f32).round() as usize;
        let empty = width.saturating_sub(filled);
        let raw = format!("[{}{}]", "█".repeat(filled), "░".repeat(empty));
        if !self.color {
            return raw;
        }
        if clamped >= 90.0 {
            self.red_bold(&raw)
        } else if clamped >= 75.0 {
            self.yellow(&raw)
        } else {
            self.green(&raw)
        }
    }
}
