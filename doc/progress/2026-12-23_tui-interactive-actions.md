# TUI 대화형 액션 고도화

- **날짜**: 2026-12-23
- **범위**: 중복 파일 탐지, 잔여물 검색, 시작 프로그램 비활성화/롤백을 TUI 키 조작으로 직접 연결

## 수행 내역 및 이유
- **`TuiPrompt` 상태 머신 추가 (`src/tui.rs`)**
  - 기존 `awaiting_delete_confirm` 필드는 호환성을 위해 유지하면서 `None`, `ConfirmCleanup`, `LeftoverQuery`, `ConfirmStartupDisable`, `ConfirmBackupRestore` 프롬프트 모드를 추가함
- **`2:Cleanup` 탭 액션 확장**
  - `u`: 현재 `pending_plan`(없으면 임시 폴더 Dry-run 스캔 선행)을 대상으로 `find_duplicates`(최소 1 KiB) 실행 및 중복 그룹·회수 가능 용량 표시
  - `l`: 인라인 검색어 입력 모드(`Enter` 검색, `Esc` 취소)로 전환 후 `find_leftover_dirs` 결과를 Dry-run `CleanupPlan`으로 적재해 기존 `d` → `y`/`n` 안전 삭제 흐름 재사용
- **`4:Startup` 탭 액션 확장**
  - `↑`/`↓` 또는 `j`/`k`: 시작 프로그램 선택 커서 이동
  - `x`: 선택 항목 비활성화 확인 프롬프트(`y`/`n`), 확인 시 화이트리스트 검사 및 `BackupStore` 스냅샷 저장 후 실행
  - `b`: 최신 백업 스냅샷 복구 확인 프롬프트(`y`/`n`), 백업이 없을 때는 상태 메시지로 안전 안내
- **테스트 (`tests/stage5_advanced.rs`)**
  - `tui_interactive_prompts_for_leftovers_duplicates_and_startup`: 중복 스캔(`u`), 잔여물 검색 프롬프트(`l`/`Esc`), 시작 프로그램 선택(`j`)·비활성화 취소(`x`/`n`)·백업 미존재 복구 방어(`b`) 검증

## 검증 결과
- `cargo test`: **성공** (총 25개 통과, 0개 실패 — `lib.rs` 5건 + `stage1_core.rs` 6건 + `stage2_disk_engine.rs` 4건 + `stage3_monitor_tui.rs` 3건 + `stage4_system_control.rs` 3건 + `stage5_advanced.rs` 4건)
- 경고: **0건**

## 다음 단계 후보
- Linux 실환경(또는 WSL)에서의 빌드 및 `/proc`, `~/.config/autostart`, `systemctl` 통합 테스트
- 릴리스 빌드 갱신 및 사용 가이드(`README.md`) 정리
