# 확장 1단계 완료: `1:Monitor` 프로세스 제어(A) + `3:Whitelist` 편집·저장(B)

- **날짜**: 2026-12-23
- **범위**: 기존 `src/process.rs` 및 `src/config.rs` 코어를 TUI에 직접 연결

## 수행 내역 및 이유
- **A. `1:Monitor` 프로세스 직접 제어 (`src/tui.rs`)**
  - `selected_process`, `monitor_note` 상태 및 선택 마커(`>`) 추가 (`↑`/`↓` 또는 `j`/`k` 이동)
  - `x`: 선택 프로세스 종료 확인(`TuiPrompt::ConfirmProcessTerminate`, `y`/`n` 가드) → `terminate_process` 호출 (화이트리스트 보호 프로세스는 `y`를 눌러도 차단)
  - `p`: 우선순위 선택(`TuiPrompt::SelectProcessPriority`, `1` Low / `2` Normal / `3` High / `n`/`Esc` 취소) → `set_process_priority` 호출
  - 리프레시 시 `clamp_selected_process()`로 선택 인덱스 범위 안전 유지
- **B. `3:Whitelist` TUI 편집 & JSON 즉시 저장 (`src/tui.rs`)**
  - `WhitelistSection`(`Paths`, `FileNames`, `Processes`, `StartupItems`) 전환(`w`) 및 항목 선택(`j`/`k`)
  - `a`: 인라인 추가 입력(`TuiPrompt::WhitelistAdd`, 중복·빈 문자열 방지)
  - `d` / `Delete`: 선택 항목 제거
  - 변경 즉시 `config_path`(`run_tui`에서 `default_config_path()` 설정)에 `AppConfig::save_to_file`로 영구 저장
  - 테스트가 실제 사용자 `config.json`을 건드리지 않도록 `AppState::new()`에서는 `config_path: None`으로 기본 초기화
- **테스트 (`tests/ext1_monitor_whitelist_ui.rs`)**
  - 화이트리스트 보호 프로세스 종료 차단, 프로세스 이동 및 우선순위 프롬프트 취소
  - 화이트리스트 섹션 전환, 인라인 추가·삭제 및 임시 JSON 파일 영구 저장 왕복 검증

## 검증 결과
- `cargo test`: **성공** (총 **28개 통과, 0개 실패**, 경고 **0건**)

## 다음 단계
- **확장 2단계**: **C** (대용량·오래된 파일 대화형 분석) + **D** (브라우저·개발 도구 캐시 프리셋)
