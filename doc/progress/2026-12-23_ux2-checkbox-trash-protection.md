# UX 고도화 2단계 완료: 체크박스 선택(`Space`) + 기본 시스템 보호 + 휴지통 이동

- **날짜**: 2026-12-23
- **목표**: 외부 의존성 추가 없이 일반 사용자의 삭제 불안감을 줄이는 복구 가능성·선택 제어·심층 방어 강화

## 수행 내역 및 이유
- **기본 시스템 보호 화이트리스트 (`src/safety.rs`)**
  - `default_protected_processes()` 및 `is_system_protected_process()` 추가
  - Windows 핵심 프로세스(`System`, `Registry`, `smss.exe`, `csrss.exe`, `wininit.exe`, `services.exe`, `lsass.exe`, `winlogon.exe`, `dwm.exe`, `explorer.exe`) 및 Linux 핵심 프로세스(`systemd`, `init`, `kthreadd`, `dbus-daemon`, `sshd`)는 사용자 화이트리스트에서 빠져도 항상 보호
- **복구 가능한 휴지통 이동 (`src/trash.rs`, `src/cleaner.rs`)**
  - `DeleteStrategy`(`Trash` 기본값 / `Permanent`) 및 `move_to_trash` / `move_to_trash_in` 구현
  - Linux: XDG Trash 규격(`$XDG_DATA_HOME/Trash/{files,info}` 또는 `~/.local/share/Trash/{files,info}`) + `.trashinfo` 메타데이터 생성
  - Windows: 셸 호출이나 추가 크레이트 없이 `%LOCALAPPDATA%\sai_program\trash\{files,info}` 격리 폴더 + `.trashinfo` 메타데이터 생성
  - 기존 `execute_cleanup_plan`은 하위 호환성을 유지하고, `execute_cleanup_plan_with_strategy`로 TUI의 전략 선택을 지원
- **항목별 체크박스 선택 및 전략 토글 (`src/tui/state.rs`, `src/tui/render.rs`)**
  - `2:Cleanup` 탭에서 `j`/`k` 커서 이동, `Space` 개별 `[x]`/`[ ]` 토글, 선택된 개수·용량 실시간 합계 표시
  - `t`: `TRASH (recoverable)` ↔ `PERMANENT` 전환 (기본값: `TRASH`)
  - `confirm_and_execute_cleanup()`은 체크된 항목만 삭제하도록 필터링
- **테스트 (`tests/ux2_checkbox_trash_protection.rs`)**
  - 내장 핵심 프로세스 보호, `.trashinfo` 메타데이터 생성·복구 이동, 체크박스 선택/해제 및 전략 토글 검증

## 검증 결과
- **Windows**: `cargo test` **성공** (총 **44개 통과, 0개 실패**, 경고 **0건**)
- **Linux (WSL2 Ubuntu)**: `cargo test` **성공** (총 **44개 통과, 0개 실패**, 경고 **0건**)

## 다음 단계
- **UX 고도화 3단계**: 중복 파일 "원본 1개 남기고 중복본만 정리" + 대용량 분석 폴더 지정(`Downloads` 등) + `5:Services` 탭 연결
