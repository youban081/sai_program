use serde::{Deserialize, Serialize};

/// Supported UI / CLI display languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ko,
    Ja,
}

impl Language {
    /// Parses language codes such as `en`, `en-US`, `ko`, `ko_KR`, `ja`, `ja-JP`.
    pub fn from_code(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase();
        let primary = normalized
            .split(['-', '_', '.'])
            .next()
            .unwrap_or("");
        match primary {
            "en" | "english" => Some(Language::En),
            "ko" | "kr" | "kor" | "korean" => Some(Language::Ko),
            "ja" | "jp" | "jpn" | "japanese" => Some(Language::Ja),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Ko => "ko",
            Language::Ja => "ja",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Ko => "한국어",
            Language::Ja => "日本語",
        }
    }

    pub fn short_badge(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Ko => "KO",
            Language::Ja => "JA",
        }
    }

    /// Cycles through supported languages: English -> Korean -> Japanese -> English.
    pub fn next(self) -> Self {
        match self {
            Language::En => Language::Ko,
            Language::Ko => Language::Ja,
            Language::Ja => Language::En,
        }
    }

    /// Selects the localized string for this language.
    #[inline]
    pub const fn pick(self, en: &'static str, ko: &'static str, ja: &'static str) -> &'static str {
        match self {
            Language::En => en,
            Language::Ko => ko,
            Language::Ja => ja,
        }
    }
}

/// Detects the preferred language from environment variables (`SAI_LANG`, `LC_ALL`,
/// `LC_MESSAGES`, `LANG`) and, on Windows, the user's OS UI language.
pub fn detect_system_language() -> Language {
    for var in ["SAI_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if let Some(lang) = Language::from_code(&val) {
                return lang;
            }
        }
    }

    #[cfg(windows)]
    {
        if let Some(lang) = detect_windows_ui_language() {
            return lang;
        }
    }

    Language::En
}

#[cfg(windows)]
fn detect_windows_ui_language() -> Option<Language> {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x03FF;
    match primary {
        0x12 => Some(Language::Ko), // LANG_KOREAN
        0x11 => Some(Language::Ja), // LANG_JAPANESE
        0x09 => Some(Language::En), // LANG_ENGLISH
        _ => None,
    }
}

/// Estimates monospace terminal display width for a Unicode scalar value.
/// Returns 2 for East Asian Wide/Fullwidth characters (Hangul, Kana, CJK Ideographs),
/// and 1 for narrow characters.
pub fn char_display_width(ch: char) -> usize {
    let cp = ch as u32;
    let is_wide = matches!(
        cp,
        0x1100..=0x115F
            | 0x2329..=0x232A
            | 0x2E80..=0x303E
            | 0x3040..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0xA4CF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE6F
            | 0xFF01..=0xFF60
            | 0xFFE0..=0xFFE6
    );
    if is_wide { 2 } else { 1 }
}

/// Truncates `text` so its estimated terminal column width does not exceed `max_cols`.
pub fn truncate_display_width(text: &str, max_cols: usize) -> String {
    let mut cols = 0usize;
    let mut end_byte = text.len();
    for (byte_idx, ch) in text.char_indices() {
        let w = char_display_width(ch);
        if cols + w > max_cols {
            end_byte = byte_idx;
            break;
        }
        cols += w;
    }
    text[..end_byte].to_string()
}

/// Localized CLI help message.
pub fn help_text(lang: Language) -> &'static str {
    match lang {
        Language::En => "\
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
  sai_program --lang <en|ko|ja> [...]         Set display language (English / Korean / Japanese)
  sai_program --help                          Show this help message
  sai_program --version                       Show version information
",
        Language::Ko => "\
sai_program - 초경량 크로스 플랫폼 컴퓨터 최적화 도구 (TUI & CLI)

사용법:
  sai_program                                 대화형 TUI 실행
  sai_program --summary [--json]              임시 폴더 Dry-run 요약 + 상위 대용량 파일 5개
  sai_program --scan [--include-cache] [--json]
                                              임시(및 선택적 캐시) 폴더 Dry-run 스캔
  sai_program --presets [--json]              브라우저·개발 도구 캐시 프리셋 조회 및 Dry-run 스캔
  sai_program --duplicates <dir> [--min-bytes N] [--json]
                                              크기 + BLAKE3 해시로 중복 파일 탐지
  sai_program --large <dir> [--min-mb N] [--limit N] [--json]
                                              대용량 파일 병렬 분석
  sai_program --lang <en|ko|ja> [...]         표시 언어 지정 (영어 / 한국어 / 일본어)
  sai_program --help                          도움말 표시
  sai_program --version                       버전 정보 표시
",
        Language::Ja => "\
sai_program - 軽量クロスプラットフォーム PC 最適化ツール (TUI & CLI)

使い方:
  sai_program                                 対話型 TUI を起動
  sai_program --summary [--json]              一時フォルダの Dry-run 要約 + 大容量ファイル上位 5 件
  sai_program --scan [--include-cache] [--json]
                                              一時フォルダ（任意でキャッシュ含む）を Dry-run スキャン
  sai_program --presets [--json]              ブラウザ・開発ツールキャッシュのプリセット一覧とスキャン
  sai_program --duplicates <dir> [--min-bytes N] [--json]
                                              サイズ + BLAKE3 で重複ファイルを検出
  sai_program --large <dir> [--min-mb N] [--limit N] [--json]
                                              大容量ファイルを並列解析
  sai_program --lang <en|ko|ja> [...]         表示言語を指定 (英語 / 韓国語 / 日本語)
  sai_program --help                          このヘルプを表示
  sai_program --version                       バージョン情報を表示
",
    }
}
