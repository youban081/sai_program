use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::cli::{extract_lang_flag, help_text_for, parse_cli_args, CliCommand};
use sai_program::config::AppConfig;
use sai_program::i18n::{truncate_display_width, Language};
use sai_program::monitor::SystemSnapshot;
use sai_program::tui::{render_frame, AppState};
use std::time::{SystemTime, UNIX_EPOCH};

fn s(items: &[&str]) -> Vec<String> {
    items.iter().map(|v| (*v).to_string()).collect()
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn language_code_parsing_and_cycling() {
    assert_eq!(Language::from_code("en"), Some(Language::En));
    assert_eq!(Language::from_code("en_US.UTF-8"), Some(Language::En));
    assert_eq!(Language::from_code("ko"), Some(Language::Ko));
    assert_eq!(Language::from_code("ko-KR"), Some(Language::Ko));
    assert_eq!(Language::from_code("ja"), Some(Language::Ja));
    assert_eq!(Language::from_code("ja_JP.UTF-8"), Some(Language::Ja));
    assert_eq!(Language::from_code("fr"), None);

    assert_eq!(Language::En.next(), Language::Ko);
    assert_eq!(Language::Ko.next(), Language::Ja);
    assert_eq!(Language::Ja.next(), Language::En);
}

#[test]
fn cli_extracts_lang_flag_in_any_position() {
    let (lang, rest) = extract_lang_flag(&s(&["--lang", "ko", "--summary", "--json"])).unwrap();
    assert_eq!(lang, Some(Language::Ko));
    assert_eq!(
        parse_cli_args(&rest).unwrap(),
        CliCommand::Summary { json: true }
    );

    let (lang2, rest2) = extract_lang_flag(&s(&["--help", "--lang=ja"])).unwrap();
    assert_eq!(lang2, Some(Language::Ja));
    assert_eq!(parse_cli_args(&rest2).unwrap(), CliCommand::Help);

    assert!(extract_lang_flag(&s(&["--lang", "xx"])).is_err());
    assert!(extract_lang_flag(&s(&["--lang"])).is_err());
}

#[test]
fn help_text_is_localized_for_en_ko_ja() {
    assert!(help_text_for(Language::En).contains("USAGE:"));
    assert!(help_text_for(Language::Ko).contains("사용법:"));
    assert!(help_text_for(Language::Ja).contains("使い方:"));
}

#[test]
fn tui_renders_natural_ko_ja_en_and_persists_language_toggle() {
    let mut path = std::env::temp_dir();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    path.push(format!("sai_i18n_cfg_{nonce}.json"));

    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.config_path = Some(path.clone());
    assert_eq!(state.language, Language::En);

    // Press 'i' -> Korean
    state.handle_key(key(KeyCode::Char('i')), None);
    assert_eq!(state.language, Language::Ko);
    let ko_frame = render_frame(&state, 120, 24);
    assert!(ko_frame[0].contains("[1:모니터]"));
    assert!(ko_frame[1].contains("상태: RAM"));

    // Press F2 -> Japanese
    state.handle_key(key(KeyCode::F(2)), None);
    assert_eq!(state.language, Language::Ja);
    let ja_frame = render_frame(&state, 120, 24);
    assert!(ja_frame[0].contains("[1:モニター]"));
    assert!(ja_frame[1].contains("状態: RAM"));

    // Saved config should persist Language::Ja
    let reloaded = AppConfig::load_from_file(&path).unwrap();
    assert_eq!(reloaded.language, Some(Language::Ja));

    // Press 'i' -> back to English
    state.handle_key(key(KeyCode::Char('i')), None);
    assert_eq!(state.language, Language::En);

    let _ = std::fs::remove_file(&path);
}

#[test]
fn cjk_display_width_truncation_respects_double_width_columns() {
    // 4 Hangul chars = 8 columns; max 6 columns should keep 3 Hangul chars.
    assert_eq!(truncate_display_width("가나다라", 6), "가나다");
    assert_eq!(truncate_display_width("日本語テスト", 6), "日本語");
    assert_eq!(truncate_display_width("ab가나", 5), "ab가");
}
