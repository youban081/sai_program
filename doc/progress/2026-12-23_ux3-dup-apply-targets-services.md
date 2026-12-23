# UX 고도화 3단계 완료: 중복본 정리 + 대용량 대상 폴더 지정 + `5:Services` 탭

- **날짜**: 2026-12-23
- **목표**: 조회만 되던 핵심 기능(중복 탐지, 대용량 분석, 서비스 관리)을 TUI 정리·제어 흐름으로 완결

## 수행 내역 및 이유
- **중복 파일 "원본 1개 남기고 중복본만 정리" (`src/duplicates.rs`, `src/tui/state.rs`, `src/tui/render.rs`)**
  - `keep_one_duplicate_candidates(&DuplicateReport)`: 각 그룹의 첫 번째(정렬된 원본) 경로를 보존하고 나머지 중복 복사본만 `CleanupCandidate`로 변환
  - `2:Cleanup` 탭에서 중복 탐지 결과(`u`) 표시 중 `a` 입력 시 중복본만 Dry-run `pending_plan`으로 적재해 체크박스(`Space`) + 휴지통(`t`)/확인(`d` → `y`/`n`) 흐름으로 안전 정리
- **대용량 파일 분석 대상 폴더 지정 (`src/tui/state.rs`, `src/tui/render.rs`)**
  - `LargeTarget` (`Temp` → `Downloads` → `Home`) 추가 및 기본 임계값 자동 설정(`Temp`: 10 MB, `Downloads`/`Home`: 50 MB)
  - `2:Cleanup` 탭에서 `f`로 대상 폴더 순환, `g`로 분석 실행
- **`5:Services` 탭 연결 (`src/tui/state.rs`, `src/tui/render.rs`)**
  - `ActiveTab::Services` (키 `5`) 추가 — `list_services()` 조회, `r` 새로고침, `j`/`k` 커서 이동, `x` 확인 가드(`ConfirmServiceStop`, `y`/`n`) 후 `stop_service` 실행
  - `Compact (<80)` 헤더에서도 `1:Mon 2:Cln 3:WL 4:Stp 5:Svc`로 축약해 오버플로우 방지
- **테스트 (`tests/ux3_dup_apply_targets_services.rs`)**
  - 원본 1개 보존 검증, 중복본 `a` 적재 및 `f` 대상 순환, `5:Services` 렌더링/이동/중지 취소 검증

## 검증 결과
- **Windows**: `cargo test` **성공** (총 **47개 통과, 0개 실패**, 경고 **0건**)
- **Linux (WSL2 Ubuntu)**: `cargo test` **성공** (총 **47개 통과, 0개 실패**, 경고 **0건**)

## 다음 단계
- **UX 고도화 4단계 (배포·신뢰도 마무리)**: `README.md`, `--version` 플래그, GitHub Actions 릴리스 워크플로(`.github/workflows/release.yml`)
