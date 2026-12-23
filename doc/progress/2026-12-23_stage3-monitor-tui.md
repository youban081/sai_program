# 3단계 완료: `crossterm` TUI & `sysinfo` 실시간 리소스 모니터링 (MVP)

- **날짜**: 2026-12-23
- **계획서**: `doc/plan/sai_program_plan.md`

## 수행 내역 및 이유
- **시스템 리소스 모니터 (`src/monitor.rs`)**
  - `sysinfo = "=0.40.5"` (`system`, `disk`, `network` features) 기반 `SystemMonitor` 및 `SystemSnapshot` 구현
  - `sysinfo 0.40.5` API 변경사항 반영: `System::new()`, `Disks::new_with_refreshed_list()`, `Networks::new_with_refreshed_list()`가 `Result<_, sysinfo::Error>`를 반환하며, `Disks`/`Networks`는 `.iter()`로 직접 순회함
  - CPU, RAM, 디스크 사용량, 네트워크 RX/TX(증분), 메모리 상위 프로세스 목록 수집
  - `diagnose_memory`: 단순 캐시 비우기 대신 메모리 압박 단계(`Normal` / `Elevated` / `Critical`)와 최다 점유 프로세스를 식별
- **`crossterm` 기반 순수 Rust TUI (`src/tui.rs`)**
  - `TerminalGuard`의 `Drop` 구현으로 종료·패닉 시에도 raw mode와 alternate screen이 항상 복구되도록 보장
  - 3개 탭 구성: `1:Monitor`(실시간 리소스/진단/프로세스), `2:Cleanup`(Dry-run 스캔·미리보기·`y`/`n` 확인 후 삭제), `3:Whitelist`(현재 제외 규칙 표시)
  - `render_frame`을 순수 함수로 분리해 비대화형 환경에서도 레이아웃과 상태 전이를 테스트 가능하게 설계
- **진입점 및 테스트 (`src/lib.rs`, `src/main.rs`, `tests/stage3_monitor_tui.rs`)**
  - 기본 실행 시 대화형 TUI 진입, `--summary` 인자 전달 시 기존 Dry-run 요약 출력 지원
  - 통합 테스트 3건 추가 (`SystemMonitor` 실제 스냅샷, 메모리 진단, TUI 탭 전환 및 삭제 확인 가드)

## 검증 결과
- `cargo test`: **성공** (총 17개 통과, 0개 실패 — `lib.rs` 4건 + `stage1_core.rs` 6건 + `stage2_disk_engine.rs` 4건 + `stage3_monitor_tui.rs` 3건)
- `cargo run -- --summary`: **성공**
- 컴파일/매니페스트 경고: **0건** (모든 의존성 활성화 완료)

## 남은 이슈 및 다음 단계
- **4단계 (시스템 제어 & 백업/복구)**:
  - 백그라운드 프로세스 종료 및 우선순위 조정 (Windows: `windows-sys` / Linux: `std` 우선)
  - 시작 프로그램 On/Off 토글 (Windows: 레지스트리 백업 포함 / Linux: `~/.config/autostart/*.desktop`, `systemctl`)
  - 변경 전 JSON 스냅샷 백업 및 롤백(Rollback)
