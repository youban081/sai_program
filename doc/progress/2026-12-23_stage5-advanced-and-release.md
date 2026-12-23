# 5단계 완료: 고급 기능 & 릴리스 빌드 마감

- **날짜**: 2026-12-23
- **계획서**: `doc/plan/sai_program_plan.md`

## 수행 내역 및 이유
- **언인스톨러 잔여물 탐색 (`src/leftovers.rs`)**
  - OS별 기본 앱 데이터/캐시 경로(`APPDATA`/`LOCALAPPDATA` 또는 XDG 경로)에서 앱 이름 키워드 기반 잔여 폴더 읽기 전용 탐색
  - 3글자 미만 검색어 차단(`LeftoverError::QueryTooShort`)으로 과도한 매칭 방지
  - `to_cleanup_candidates`를 통해 기존 Dry-run 및 화이트리스트 `CleanupPlan` 파이프라인과 연결
- **대용량 파일 터미널 시각화 (`src/treemap.rs`)**
  - `render_size_breakdown`: 전체 용량 대비 비율 막대(ASCII), 백분율, 용량, `[Other: N file(s)]` 요약행 생성
- **TUI 확장 (`src/tui.rs`)**
  - `4:Startup` 탭 추가 (현재 사용자 시작 프로그램 읽기 전용 목록 및 저장된 백업 스냅샷 개수 표시, `r` 새로고침)
  - `2:Cleanup` 탭 미리보기에 `render_size_breakdown` 비례 막대 시각화 연결
- **테스트 (`tests/stage5_advanced.rs`)**
  - 잔여물 검색어 길이 가드/폴더 매칭/Dry-run 변환, 트리맵 비율 막대 및 Other 행, 4번째 Startup 탭 렌더링 테스트 3건 추가

## 검증 결과
- `cargo test`: **성공** (총 24개 통과, 0개 실패 — `lib.rs` 5건 + `stage1_core.rs` 6건 + `stage2_disk_engine.rs` 4건 + `stage3_monitor_tui.rs` 3건 + `stage4_system_control.rs` 3건 + `stage5_advanced.rs` 3건)
- `cargo build --release`: **성공** (`20.03s`, 경고 0건)
- 릴리스 바이너리 크기: `target/release/sai_program.exe` (`683,008` bytes ≈ **667 KB**)

## 전체 요약 및 향후 확장 후보
- 1~5단계 계획된 코어·안전장치·디스크 정리 엔진·TUI/모니터링·시스템 제어·백업/복구·잔여물 스캔·시각화 구현 완료
- 향후 확장 시 검토 가능 항목:
  - 중복 파일 탐지 / 잔여물 검색 / 시작 프로그램 비활성화(확인 가드 포함)를 TUI 내 대화형 액션으로 직접 연결
  - Linux 실환경에서의 빌드 및 `/proc`, `~/.config/autostart`, `systemctl` 통합 테스트
