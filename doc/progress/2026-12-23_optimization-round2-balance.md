# 2차 최적화 완료: 속도·용량 최적 균형점 달성

- **날짜**: 2026-12-23
- **목표**: 기존 기능 및 테스트(38건) 무손상 상태에서 실행 속도와 바이너리 크기의 최적 균형점 달성

## 수행 내역 및 이유
- **릴리스 프로파일 속도·용량 하이브리드 튜닝 (`Cargo.toml`)**
  - 전역 `[profile.release]`: `opt-level = "s"`, `lto = true`(fat LTO), `codegen-units = 1`, `panic = "abort"`, `strip = true`
  - CPU 집약 SIMD 해싱 구간만 예외적으로 `[profile.release.package.blake3] opt-level = 3` 유지 → 바이너리는 대폭 축소하면서 중복 파일 해싱 속도는 최대치 유지
- **`panic = "abort"` 안전 보완 (`src/tui.rs`)**
  - `TerminalGuard::enter`에 `std::panic::set_hook`을 등록해 예기치 않은 패닉 발생 시에도 abort 전 터미널 raw mode / alternate screen을 안전 복구
- **핫패스 알고리즘 및 힙 할당 제거**
  - `src/duplicates.rs`: `4 KiB` 사전 해시 버퍼를 `vec!` 힙 할당에서 `[u8; 4096]` 스택 배열로 전환하고, `hash_files_with` 공통 병렬 워커로 사전 해시 단계까지 `std::thread::scope` 병렬화
  - `src/safety.rs`: 화이트리스트가 비어 있을 때 `CleanupPlan::from_candidates`에서 `O(1)` 즉시 패스스루 및 `Vec::with_capacity` 사전 할당
  - `src/analyzer.rs` & `src/monitor.rs`: 상위 `k`개 추출 시 전체 `O(N log N)` 정렬 대신 `select_nth_unstable_by` 기반 `O(N + k log k)` 부분 선택 정렬 적용
  - `src/tui.rs`: `truncate_line`을 소유권 기반 `String`으로 변경해 `text.len() <= max_chars`일 때 0할당 `O(1)` 반환

## 검증 및 전/후 비교
| 항목 | 1차 최적화 후 | 2차 최적화 후 | 변화 |
| --- | --- | --- | --- |
| Windows `cargo test` | 26/26 통과 | **38/38 통과** (경고 0건) | A~H 포함 전 테스트 통과 |
| Linux(WSL2) `cargo test` | 26/26 통과 | **38/38 통과** (경고 0건) | A~H 포함 전 테스트 통과 |
| Windows release 크기 | `848,384 B` (828 KB) | **`598,016 B` (584 KB)** | **-29.5%** |
| Linux release 크기 | `1,102,640 B` (1.05 MB) | **`921,280 B` (900 KB)** | **-16.4%** (최초 `1.5M` 대비 ~40% 감소) |
