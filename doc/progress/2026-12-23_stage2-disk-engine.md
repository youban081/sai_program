# 2단계 완료: 디스크 정리 엔진

- **날짜**: 2026-12-23
- **계획서**: `doc/plan/sai_program_plan.md`

## 수행 내역 및 이유
- **안전 삭제 실행기 (`src/cleaner.rs`)**
  - `collect_temp_and_cache_candidates`: OS 임시/캐시 경로에서 정리 후보 수집
  - `execute_cleanup_plan`: `ExecutionMode::DryRun` 시 절대 삭제하지 않으며, `Execute` 모드에서도 `confirmed == false`면 `CleanupGuardError::NotConfirmed` 반환
  - 삭제 직전 `is_path_whitelisted` 재검사(심층 방어) 및 실패 파일(사용 중/권한 거부 등) 개별 기록
- **`std::thread::scope` 병렬 대용량·오래된 파일 분석 (`src/analyzer.rs`)**
  - 외부 병렬 크레이트(`rayon`) 없이 표준 라이브러리 `std::thread::scope` 워커 풀로 디렉터리 병렬 스캔 (`scan_parallel`)
  - `analyze_large_and_old`: 최소 용량(`min_size_bytes`), 경과 시간(`min_age`), 최대 반환 개수(`max_results`) 필터 및 용량 내림차순 정렬
- **`blake3` 중복 파일 탐지 (`src/duplicates.rs`)**
  - 1차 파일 크기 그룹핑(0바이트 및 고유 크기 파일 제외) → 동일 크기 파일만 64 KiB 스트리밍 `blake3` 해시 비교
  - 회수 가능 용량(`reclaimable_bytes`) 내림차순 정렬 및 읽기 오류 개별 기록
- **검증 중 발견한 버그 수정 (`src/platform/mod.rs`)**
  - `cargo run` 실행 결과 `wsl.3.0.5.0.x64.msi` 등 임시 폴더 파일이 2회 중복 표시됨
  - 원인: `TEMP`/`TMP`와 `std::env::temp_dir()`의 끝 구분자(`\`) 차이로 `push_unique_existing`이 동일 경로를 중복 허용함
  - 수정: `fs::canonicalize` 기준으로 비교하도록 수정하고 회귀 방지 단위 테스트 추가
- **모듈 노출 및 메인 갱신 (`src/lib.rs`, `src/main.rs`)**
  - 2단계 모듈 공개 및 실행 시 Dry-run 정리 요약 + 1MB 이상 상위 5개 임시 파일 출력

## 검증 결과
- `cargo test`: **성공** (총 14개 통과, 0개 실패 — `lib.rs` 4건 + `stage1_core.rs` 6건 + `stage2_disk_engine.rs` 4건)
- `cargo run`: **성공** (중복 경로 제거 후 결과 정상 확인)
- 참고 경고: `crossterm`, `sysinfo`는 3단계에서 사용할 예정이므로 `cargo::unused_dependencies` 경고 2건 유지 (`blake3` 경고 해소됨)

## 남은 이슈 및 다음 단계
- **3단계 (`crossterm` TUI & 실시간 모니터링)**:
  - raw mode / alternate screen 기반 이벤트 루프 및 탭 레이아웃(모니터링 · 디스크 정리 · 화이트리스트)
  - `sysinfo` (`system`, `disk`, `network`) 기반 CPU/RAM/디스크/네트워크/프로세스 실시간 표시 및 과점유 프로세스 진단
