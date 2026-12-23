# 최적화 작업 완료

- **날짜**: 2026-12-23
- **목표**: 외부 의존성 추가 및 공개 API 변경 없이 디스크 스캔·중복 해싱·TUI 렌더링·릴리스 빌드 효율 개선

## 수행 내역 및 이유
- **중복 파일 탐지 파이프라인 고도화 (`src/duplicates.rs`)**
  - **3단계 필터링**: (1) 크기 그룹핑 → (2) `4 KiB` 초과 파일 대상 `4 KiB` 프리픽스 BLAKE3 사전 해시(동일 크기 비중복 파일의 전체 읽기 생략) → (3) 전체 스트리밍 BLAKE3 해시
  - **병렬 해싱**: 동일 버킷 내 후보가 4개 이상일 때 `std::thread::scope` + `AtomicUsize` 작업 분배로 병렬 해싱 (외부 크레이트 없음)
  - **할당 최소화**: 해시 맵 키를 `String`(hex) 대신 고정 크기 `[u8; 32]`로 변경하고, 최종 확정된 중복 그룹에만 hex 문자열 변환 수행
- **재귀 탐색 시스템 콜 절감 (`src/scanner.rs`)**
  - `fs::symlink_metadata` 선호출 대신 `DirEntry::file_type()`을 먼저 확인해 디렉터리 및 미추적 심볼릭 링크에서 불필요한 추가 `stat`/메타데이터 호출 제거
- **TUI 깜빡임 제거 및 유휴 CPU 절감 (`src/tui.rs`)**
  - 프레임마다 `Clear(ClearType::All)` + 라인별 `execute!` 호출 대신 `BufWriter` + `crossterm::queue!` + `ClearType::UntilNewLine` / `ClearType::FromCursorDown` + 단일 `flush()`로 변경
  - `ActiveTab::Monitor`가 아닌 탭에서는 1초 주기 `monitor.refresh()`를 생략하고, Monitor 탭 복귀 시 즉시 갱신
- **릴리스 프로파일 최적화 (`Cargo.toml`)**
  - `[profile.release]`에 `lto = "thin"`, `codegen-units = 1`, `strip = true` 적용 (실행 속도 `opt-level = 3` 유지)
- **회귀 테스트 추가 (`tests/stage2_disk_engine.rs`)**
  - `duplicates_large_files_skip_full_hash_when_prefix_differs_and_hash_parallel`: 16 KiB 파일 6개 중 프리픽스가 다른 2개는 전체 해싱을 건너뛰고, 같은 프리픽스 4개만 병렬 전체 해싱 후 정확히 3개 중복 그룹만 탐지하는지 검증

## 검증 결과
- **Windows**:
  - `cargo test`: **성공** (총 **26개 통과, 0개 실패**, 경고 **0건**)
  - `cargo build --release`: **성공** (`target\release\sai_program.exe` = `848,384` bytes ≈ **828 KB**)
- **Linux (WSL2 Ubuntu)**:
  - `cargo test`: **성공** (총 **26개 통과, 0개 실패**, 경고 **0건**)
  - `cargo build --release`: **성공** (`/tmp/sai_program_linux_target/release/sai_program` = `1,102,640` bytes ≈ **1.05 MB**, 기존 `1.5M` 대비 약 30% 감소)
