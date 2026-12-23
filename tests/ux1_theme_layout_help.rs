use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use sai_program::config::AppConfig;
use sai_program::monitor::SystemSnapshot;
use sai_program::tui::{
    render_frame, render_styled_frame, should_disable_color, AppState, Theme, TuiPrompt, WidthClass,
};

fn k(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

#[test]
fn no_color_standard_disables_color_for_any_non_empty_value() {
    assert!(should_disable_color(Some("1")));
    assert!(should_disable_color(Some("0")));
    assert!(should_disable_color(Some("false")));
    assert!(!should_disable_color(Some("")));
    assert!(!should_disable_color(None));

    let state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    let plain = render_styled_frame(&state, 80, 24, Theme::plain());
    assert!(!plain.iter().any(|l| l.contains("\x1b[32m") || l.contains("\x1b[1;36m")));

    let colored = render_styled_frame(&state, 80, 24, Theme::colored());
    assert!(colored.iter().any(|l| l.contains("\x1b[1;36m")));
}

#[test]
fn responsive_width_classes_and_health_strip() {
    assert_eq!(WidthClass::from_cols(60), WidthClass::Compact);
    assert_eq!(WidthClass::from_cols(80), WidthClass::Narrow);
    assert_eq!(WidthClass::from_cols(119), WidthClass::Narrow);
    assert_eq!(WidthClass::from_cols(120), WidthClass::Wide);

    let state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    let compact = render_frame(&state, 60, 20);
    assert!(compact[0].contains("1:Mon"));
    assert!(compact[1].contains("Health: RAM [OK]"));

    let wide = render_frame(&state, 130, 24);
    assert!(wide[0].contains("1:Monitor"));
}

#[test]
fn help_overlay_and_progressive_ctrl_c() {
    let mut state = AppState::new(AppConfig::default(), SystemSnapshot::default());
    state.handle_key(k(KeyCode::Char('?')), None);
    assert!(state.show_help);

    let help_frame = render_frame(&state, 90, 24);
    assert!(help_frame.iter().any(|l| l.contains("Keyboard Shortcuts & Safety Guide")));

    // First Ctrl+C closes help overlay instead of quitting.
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    state.handle_key(ctrl_c, None);
    assert!(!state.show_help);
    assert!(!state.should_quit);

    // Next Ctrl+C cancels an open prompt.
    state.prompt = TuiPrompt::LeftoverQuery;
    state.leftover_query = "demo".to_string();
    state.handle_key(ctrl_c, None);
    assert_eq!(state.prompt, TuiPrompt::None);
    assert!(!state.should_quit);

    // Final Ctrl+C in clean state exits.
    state.handle_key(ctrl_c, None);
    assert!(state.should_quit);
}
