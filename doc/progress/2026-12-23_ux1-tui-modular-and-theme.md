# UX 고도화 1단계 완료: `src/tui/` 모듈화 + 리서치 기반 TUI 개편

- **날짜**: 2026-12-23
- **참고 리서치**: `doc/research/ui_ux_research_knowledge_base.md` (Part E: `NO_COLOR`, GitHub TUIKit, Ratatui/Textual, Staggers & Kobus 2000, NN/g #7)

## 리서치 적용 판단
- **적합하여 직접 채택한 기준**:
  - `NO_COLOR` 표준: 비어있지 않은 모든 값(`"0"`, `"false"` 포함)에서 색상만 끄고 볼드/기호는 유지
  - GitHub TUIKit 반응형 너비 분기: `Compact (<80)` / `Narrow (80..=119)` / `Wide (>=120)` + `Event::Resize` 처리
  - 점진적 `Ctrl+C`: 실행 중 백그라운드 스캔 → 도움말 오버레이 → 활성 프롬프트 → 앱 종료 순으로 단계적 취소
  - `HintBar` & `?` 도움말 오버레이: 회상 부담 제거 및 점진적 단축키 공개
  - 색상+기호 병행(`[OK]`/`[WARN]`/`[CRIT]`, `>`, `[ON]`/`[OFF]`), 불안정한 `SGR 2 (dim)` 배제
  - 라인 단위 차분 렌더링(Ratatui 원칙): 변경된 라인만 출력, 무변화 프레임 `flush()` 생략
- **프로젝트에 맞지 않아 제외한 항목**: 웹/모바일 터치 타겟·체크아웃 폼·LCP/CLS 기준

## 수행 내역
- `src/tui.rs` 단일 파일을 4개 서브모듈로 분리 (공개 API 100% 호환):
  - `src/tui/mod.rs`: 이벤트 루프, `TerminalGuard`, `Event::Resize`, 라인 차분 렌더링
  - `src/tui/theme.rs`: `NO_COLOR` 감지, Base16 ANSI + 유니코드 블록 게이지(`█`/`░`)
  - `src/tui/state.rs`: 상태·액션·백그라운드 스캔·점진적 `Ctrl+C`·`?` 도움말 토글
  - `src/tui/render.rs`: 반응형 `WidthClass`, 상단 시스템 건강 요약 스트립, 탭별 맥락형 `HintBar`, `?` 도움말 오버레이, 목록 스크롤 윈도우
- 테스트 추가: `tests/ux1_theme_layout_help.rs` (`NO_COLOR`, 반응형 너비/건강 요약, `?` 오버레이 및 점진적 `Ctrl+C`)

## 검증 결과
- **Windows**: `cargo test` **성공** (총 **41개 통과, 0개 실패**, 경고 **0건**)
- **Linux (WSL2 Ubuntu)**: `cargo test` **성공** (총 **41개 통과, 0개 실패**, 경고 **0건**)

## 다음 단계
- **UX 고도화 2단계**: 카테고리/항목별 체크박스 선택(`Space`) + 기본 시스템 보호 화이트리스트 + 휴지통 이동 옵션
