# 4단계 완료: 시스템 제어 & 백업/복구

- **날짜**: 2026-12-23
- **계획서**: `doc/plan/sai_program_plan.md`

## 수행 내역 및 이유
- **백업/복구 스냅샷 (`src/backup.rs`)**
  - `BackupSnapshot` / `BackupKind`(`WindowsRunEntry`, `LinuxDesktopEntry`) / `BackupStore` 구현
  - 설정·레지스트리 변경 전 JSON 스냅샷을 타임스탬프 기반 파일로 저장하고 최신순 목록 조회/복구 지원
- **프로세스 제어 (`src/process.rs`)**
  - 화이트리스트 보호(`ProcessError::Whitelisted`) 및 명시적 확인(`ProcessError::NotConfirmed`) 선검사 후 실행
  - Windows: `windows-sys` (`OpenProcess`, `TerminateProcess`, `SetPriorityClass`)로 셸 호출 없이 직접 제어
  - Linux: `std::process::Command` 기반(`kill -TERM`, `renice`) 최소 구현
- **시작 프로그램 관리 (`src/startup.rs`)**
  - Windows: `windows-sys`로 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 읽기 전용 목록 조회(관리자 권한 불필요), 비활성화 전 `BackupStore` 스냅샷 저장 및 복구(`restore_backup`) 지원
  - Linux: `~/.config/autostart/*.desktop` 파싱·`Hidden=` 토글을 순수 모듈(`linux_desktop_parse`, `#[cfg(any(target_os = "linux", test))]`)로 분리해 Windows에서 단위 테스트 가능하게 구성
- **테스트 (`tests/stage4_system_control.rs`, `src/startup.rs`)**
  - 실제 레지스트리 수정·프로세스 종료는 수행하지 않고 임시 디렉터리 백업, 화이트리스트/확인 가드, 읽기 전용 조회, Linux `.desktop` 파싱/토글 테스트 작성

## 검증 결과
- `cargo test`: **성공** (총 21개 통과, 0개 실패 — `lib.rs` 5건 + `stage1_core.rs` 6건 + `stage2_disk_engine.rs` 4건 + `stage3_monitor_tui.rs` 3건 + `stage4_system_control.rs` 3건)
- 컴파일/매니페스트 경고: **0건**

## 남은 이슈 및 다음 단계
- **5단계 (고급 기능 & 마감)**:
  - 언인스톨러 잔여 폴더/레지스트리 추적 및 정리(읽기 전용 스캔 + Dry-run + 백업)
  - 대용량 파일 터미널 트리맵/막대 시각화 고도화
  - 4단계 기능(시작 프로그램/프로세스/백업) TUI 탭 통합 및 릴리스 빌드 점검
