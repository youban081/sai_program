# 확장 3단계 완료: 백업 이력 선택 복구 & 로그(E) + CLI 서브커맨드 / `--json`(F)

- **날짜**: 2026-12-23
- **범위**: JSONL 실행 이력 로그 & 백업 이력 선택 복구(E), `std::env::args` 기반 CLI 서브커맨드 및 `--json` 출력(F)

## 수행 내역 및 이유
- **E. 실행 로그 (`src/history.rs`) & 백업 이력 선택 복구 (`src/tui.rs`)**
  - `ActionLogEntry`, `append_log`, `read_recent_logs`, `default_history_path`(`config.json` 옆 `history.jsonl`) 구현
  - 정리 실행 및 백업 복구 시 `config_path.is_some()`인 실제 세션에서만 JSONL 로그 기록(테스트 격리 보장)
  - `4:Startup` 탭에 `backups` 전체 목록 보관 및 `TuiPrompt::SelectBackupRestore` 추가 (`b` → `j`/`k` 시점 선택 → `Enter`/`y` 복구, `n`/`Esc` 취소)
- **F. CLI 서브커맨드 / `--json` 출력 (`src/cli.rs`, `src/main.rs`)**
  - 외부 인자 파서 크레이트 없이 `std::env::args`로 파싱:
    - 기본(인자 없음): TUI 실행
    - `--summary [--json]`
    - `--scan [--include-cache] [--json]`
    - `--presets [--json]`
    - `--duplicates <dir> [--min-bytes N] [--json]`
    - `--large <dir> [--min-mb N] [--limit N] [--json]`
    - `--help` / `-h`
- **테스트 (`tests/ext3_history_and_cli.rs`)**
  - JSONL 로그 추가/최신순 조회, CLI 파서 서브커맨드·오류 케이스, Startup 탭 백업 이력 선택 복구 프롬프트 테스트 3건

## 검증 결과
- `cargo test`: **성공** (총 **34개 통과, 0개 실패**, 경고 **0건**)
- `cargo run -- --help`: **성공**

## 다음 단계
- **확장 4단계**: **G** (Windows 서비스 / Linux `systemctl` 조회·제어) + **H** (백그라운드 스캔 진행률 표시 및 취소)
