# 3차 최적화 완료: 속도·용량 극한 균형 튜닝

- **날짜**: 2026-12-23
- **목표**: 다국어(영어·한국어·일본어) 및 전체 기능 무손상 상태에서 런타임 CPU/메모리 효율과 릴리스 바이너리 크기를 동시 최적화

## 수행 내역 및 이유
- **모니터링 틱 CPU·할당 대폭 절감 (`src/monitor.rs`)**
  - `refresh_processes` 전체 속성 조회 대신 `ProcessRefreshKind::nothing().with_memory().with_cpu()`, `CpuRefreshKind::nothing().with_usage()`, `MemoryRefreshKind::nothing().with_ram()`, `DiskRefreshKind::nothing().with_storage()`로 필요한 지표만 최소 조회
  - 전체 OS 프로세스(수백 개)에 대해 `String` 이름을 먼저 할당하던 방식을 `&Process` 참조 기준 `select_nth_unstable_by(top_n)` 후 상위 `top_n`(8개)만 문자열 할당하도록 변경
- **TUI 유휴 프레임 0-할당 (`src/tui/mod.rs`)**
  - `needs_render` 더티 플래그를 도입해 비-Monitor 탭 유휴 상태에서 매 초 `render_styled_frame`을 재호출·할당하지 않도록 제거
  - 백그라운드 스캔 활성 시에만 폴링 주기를 `120ms`로 단축해 진행률 표시 반응성 개선
- **디스크 스캔·병렬 분석·중복 탐지 핫패스 개선 (`src/scanner.rs`, `src/analyzer.rs`, `src/duplicates.rs`)**
  - `scanner.rs`: 파일당 2회 발생하던 원자적 카운터(`fetch_add`) 및 취소 확인을 64개 단위로 배치 처리해 원자적 경합 절감
  - `analyzer.rs`: `expand_roots_for_parallelism`에서 `fs::symlink_metadata` 대신 `entry.file_type()` 우선 확인으로 디렉터리·미추적 심볼릭 링크의 추가 `stat` 제거
  - `duplicates.rs`: `HashMap::with_capacity` 사전 할당 및 `blake3::Hasher::update_reader` 활용으로 스택 버퍼·코드 중복 제거
- **릴리스 프로파일 하이브리드 튜닝 (`Cargo.toml`)**
  - 전역 `[profile.release]`: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`
  - 해싱 핫패스 `[profile.release.package.blake3]`: `opt-level = 3` 유지 → L1i 캐시 적중률과 용량을 동시에 확보

## 검증 및 전/후 비교 (Windows `x86_64-pc-windows-msvc`)
| 항목 | 최적화 전 (i18n 직후 `opt-level="s"`) | 3차 최적화 후 (`opt-level="z"` + `blake3=3`) | 변화 |
| --- | --- | --- | --- |
| `cargo test` | 53/53 통과 | **53/53 통과** (경고 0건) | 무손상 |
| 릴리스 바이너리 크기 | `718,336 B` (~701 KB) | **`661,504 B` (~646 KB)** | **-56,832 B (-7.9%)** |
| `--summary --json` 실행 시간 | `378 ms` | **`295 ms`** | **-22.0% 단축** |
