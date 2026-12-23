# 확장 2단계 완료: 대용량 파일 대화형 분석(C) + 브라우저·개발 도구 캐시 프리셋(D)

- **날짜**: 2026-12-23
- **범위**: 기존 `analyzer`/`treemap`을 TUI에 연결(C)하고, Windows/Linux 브라우저·개발 도구 캐시 프리셋 모듈(D) 추가

## 수행 내역 및 이유
- **D. 브라우저·개발 도구 캐시 프리셋 (`src/presets.rs`)**
  - `CachePreset`, `CachePresetGroup`(`Browser`, `DevTools`), `discover_cache_presets`, `collect_preset_candidates` 구현
  - Windows: Chrome, Edge, Brave, Firefox, Cargo registry cache, npm, pip
  - Linux: Chrome, Chromium, Brave, Firefox, Cargo registry cache, npm, pip
  - 실제 존재하는 경로만 중복 제거 후 반환하며, 읽기 전용 Dry-run 후보(`CleanupCategory::Cache`)로 수집
- **C+D TUI 연결 (`src/tui.rs`)**
  - `2:Cleanup` 탭에서:
    - `g`: `analyze_large_and_old`(10 MB 이상 상위 10개) 실행 후 `treemap::render_size_breakdown` 비례 막대 표시
    - `b`: `discover_cache_presets()` 스캔 결과를 Dry-run `pending_plan`으로 적재하고 탐지된 프리셋 이름 표시 (기존 `d` → `y`/`n` 안전 삭제 흐름 재사용)
- **테스트 (`tests/ext2_presets_and_analysis.rs`)**
  - 존재하는 프리셋 경로만 반환하는지 확인, `CleanupCategory::Cache` 매핑 검증, 대용량 분석/프리셋 라벨 TUI 렌더링 검증

## 검증 결과
- `cargo test`: **성공** (총 **31개 통과, 0개 실패**, 경고 **0건**)

## 다음 단계
- **확장 3단계**: **E** (백업 이력 선택 복구 & 로그) + **F** (CLI 서브커맨드 / `--json` 출력)
