# 확장 4단계 완료: 서비스 조회·제어(G) + 백그라운드 스캔 진행률·취소(H)

- **날짜**: 2026-12-23
- **범위**: Windows/Linux 서비스 조회·안전 중지(G), 비동기 백그라운드 스캔 진행률 및 취소(H)

## 수행 내역 및 이유
- **G. Windows / Linux 서비스 조회·제어 (`src/services.rs`)**
  - `ServiceEntry`, `ServiceState`(`Running`, `Stopped`, `Unknown`), `ServiceError` 구현
  - Windows(`sc query` / `sc stop`) 및 Linux(`systemctl list-units` / `systemctl stop`) 지원 — `cmd`/`powershell` 셸 호출 없이 직접 실행
  - 순수 파서(`parsers::parse_sc_query`, `parsers::parse_systemctl_units`)를 분리해 Windows·Linux 양쪽 모두에서 단위/통합 테스트 가능
  - `stop_service`에 화이트리스트 보호(`ServiceError::Whitelisted`) 및 명시적 확인(`ServiceError::NotConfirmed`) 가드 적용
- **H. 백그라운드 스캔 진행률 & 취소 (`src/scanner.rs`, `src/tui.rs`)**
  - `ScanProgress` (`Arc<AtomicUsize>`, `Arc<AtomicU64>`, `Arc<AtomicBool>`) 및 `scan_directory_with_progress` 추가 (기존 `scan_directory` 호환성 유지)
  - `src/tui.rs`에 `BackgroundScan` (`std::sync::mpsc`) 추가 — 대화형 TUI `2:Cleanup` 탭에서 `s` 입력 시 워커 스레드에서 비차단 스캔 실행, 실시간 파일 수/용량 표시, `Esc` 즉시 취소 지원
- **테스트 (`tests/ext4_services_and_bg_scan.rs`)**
  - Windows `sc query` 파싱, Linux `systemctl` 파싱, 서비스 중지 화이트리스트·확인 가드, `ScanProgress` 카운터 및 취소 동작 검증

## 검증 결과
- **Windows**: `cargo test` **성공** (총 **38개 통과, 0개 실패**, 경고 **0건**)
- **Linux (WSL2 Ubuntu)**: `cargo test` **성공** (총 **38개 통과, 0개 실패**, 경고 **0건**)

## 전체 완료 요약
- 제안했던 확장 기능 **A, B, C, D, E, F, G, H 전부 구현 및 검증 완료** (외부 의존성 추가 0건)
