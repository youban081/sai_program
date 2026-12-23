# 1단계 완료: 기반 구조, 의존성 고정 및 안전장치 코어

- **날짜**: 2026-12-23
- **계획서**: `doc/plan/sai_program_plan.md`

## 수행 내역 및 이유
- **의존성 최신 안정 버전 확인 및 고정 (`Cargo.toml`)**
  - `cargo search`로 최신 안정 버전 확인 후 정확히 고정(`=x.y.z`):
    - `crossterm = "=0.29.0"`
    - `sysinfo = { version = "=0.40.5", default-features = false, features = ["system", "disk", "network"] }` (`network` feature 포함)
    - `blake3 = "=1.8.9"` (기본 순수 Rust)
    - `serde = { version = "=1.0.230", features = ["derive"] }`
    - `serde_json = "=1.0.157"`
    - `windows-sys = "=0.101.0"` (`cfg(windows)` 격리: `Win32_Foundation`, `Win32_Security`, `Win32_System_Registry`, `Win32_System_Threading`)
- **모듈 골격 및 안전장치 코어 구현 (`src/`)**
  - `src/lib.rs`: 라이브러리 크레이트 루트로 모듈 공개(통합 테스트 및 향후 TUI 재사용 용이)
  - `src/config.rs`: `AppConfig`, `Whitelist`, JSON 저장/로드(파일 미존재 시 기본값 반환, `dry_run_default: true`), OS별 기본 설정 경로
  - `src/safety.rs`: `ExecutionMode`(`DryRun`/`Execute`), `CleanupCandidate`, `CleanupPlan`, 경로 컴포넌트 경계 기반 화이트리스트 매칭(`/keep`이 `/keep_other`에 매칭되지 않음), Windows 대소문자 무시 비교, 바이트 포맷팅
  - `src/scanner.rs`: `std::fs::read_dir` 기반 스택형 재귀 탐색기(심볼릭 링크 기본 미추적 및 추적 시 `canonicalize` 루프 방지, `max_depth` 지원, 권한/미존재 오류 스킵 및 기록)
  - `src/platform/mod.rs`: 크로스 플랫폼 진입점(`is_elevated`, `temp_dirs`, `default_cache_dirs`)
  - `src/platform/windows.rs`: `#[cfg(windows)]` `windows-sys` 기반 관리자 권한(`TokenElevation`) 확인 및 Windows 임시/캐시 경로
  - `src/platform/linux.rs`: `#[cfg(target_os = "linux")]` `/proc/self/status` 기반 루트 확인 및 Linux 임시/캐시 경로
  - `src/platform/linux_parse.rs`: `#[cfg(any(target_os = "linux", test))]`로 분리한 순수 문자열 파서(`parse_effective_uid`, `parse_meminfo`, `parse_cpu_stat`) — Windows 환경에서도 단위 테스트로 검증 가능
  - `src/main.rs`: 설정 로드, 권한 상태 출력, 임시 디렉터리 Dry-run 스캔 및 요약 출력
- **테스트 추가**
  - `src/platform/linux_parse.rs`: Linux `/proc` 파서 단위 테스트 3건
  - `tests/stage1_core.rs`: 설정·화이트리스트·Dry-run 계획·재귀 탐색기 통합 테스트 6건

## 검증 결과
- `cargo test`: **성공** (총 9개 통과, 0개 실패)
  - `lib.rs` unit tests: 3 passed
  - `tests/stage1_core.rs`: 6 passed
- 참고 경고: `blake3`, `crossterm`, `sysinfo`는 2~3단계에서 사용할 예정이므로 현재 `cargo::unused_dependencies` 경고 3건 발생 (의도된 상태).

## 남은 이슈 및 다음 단계
- **2단계 (디스크 정리 엔진)**:
  - OS 임시 파일/캐시 정리 대상 규칙 세분화 및 Dry-run 미리보기 → 사용자 확인 후 안전 삭제 실행기 구현
  - `std::thread::scope` 기반 병렬 대용량/오래된 파일 스캔
  - 파일 크기 1차 그룹핑 → `blake3` 기반 중복 파일 탐지
