# Rust 기반 컴퓨터 최적화 프로그램 (TUI)

최소 의존성과 순수 Rust 크레이트, 그리고 표준 라이브러리(`std`)를 적극 활용하여 **Windows 10/11**과 **Linux**를 지원하는 경량·안전 컴퓨터 최적화 TUI 프로그램 기획 문서입니다.

## 1. 핵심 기능

### 디스크 및 저장공간 정리

* **임시 파일 및 캐시 삭제:** OS 임시 폴더(`%TEMP%`, `/tmp`), 브라우저 캐시, 썸네일 캐시, 업데이트 잔여 파일 등을 안전하게 탐색 및 삭제합니다.

* **대용량/오래된 파일 분석:** 특정 용량 이상이거나 장기간 접근하지 않은 파일을 시각화(트리맵 등)해 사용자가 직접 정리하도록 돕습니다.

* **중복 파일 탐지:** 파일 크기 비교 후 고속 해시(`blake3`)를 계산해 중복 파일을 정확하게 찾아냅니다.

* **프로그램 완전 삭제(언인스톨러):** 앱 제거 후 남은 잔여 폴더와 설정(레지스트리 등)을 추적해 함께 정리합니다.

### 시스템 성능 및 리소스 관리

* **실시간 리소스 모니터링:** CPU, RAM, 디스크 I/O, 네트워크 사용량과 프로세스별 점유율을 실시간으로 표시합니다.

* **시작 프로그램 관리:** 부팅 시 자동 실행되는 앱과 서비스를 목록화하고, 부팅 영향도 안내 및 비활성화(On/Off) 토글을 제공합니다.

* **백그라운드 프로세스/서비스 제어:** 불필요하게 상주하는 프로세스를 종료하거나, 게임/작업 모드 시 일시적으로 우선순위를 조정합니다.

* **메모리(RAM) 상태 진단:** 단순한 '메모리 비우기'보다는 실제 메모리 누수나 과점유 프로세스를 식별합니다. *(OS의 페이지 캐시를 강제로 비우면 오히려 일시적인 성능 저하가 발생할 수 있습니다.)*

## 2. 필수 안전장치 (매우 중요)

* **삭제 전 미리보기 및 드라이 런(Dry-run):** 실제 삭제 전 어떤 파일이 몇 MB 정리되는지 명확히 보여주고 사용자 확인을 거칩니다.

* **화이트리스트(제외 목록):** 사용자가 보존하고 싶은 폴더, 파일, 프로세스, 시작 프로그램을 예외로 지정하는 기능입니다.

* **복구 지점 / 백업:** 레지스트리 수정이나 시스템 설정 변경 전 반드시 이전 상태를 백업하고 언제든 되돌릴 수 있게 합니다.

* **권한 분리:** 일반 권한으로 시스템을 조회하고, 시스템 파일 삭제 등 꼭 필요한 작업에만 관리자(Admin/root) 권한을 요청합니다.

## 3. 사용 크레이트 및 의존성 전략

의존성을 최소화하고 검증된 순수 Rust 크레이트만 선별하여 사용합니다.

| 영역 | 크레이트 / 구현 방식 | 선택 이유 및 비고 | 
| ----- | ----- | ----- | 
| **TUI (터미널 UI)** | `crossterm` | 순수 Rust 크로스 플랫폼 터미널 제어 백엔드 (Windows/Linux 지원). | 
| **시스템/프로세스 정보** | `sysinfo` | Windows·Linux의 CPU, RAM, 디스크, 프로세스 정보를 단일 API로 조회. `default-features = false`로 필요한 모듈만 활성화. | 
| **중복 파일 해시** | `blake3` | 기본 설정에서 순수 Rust(SSE4.1/AVX2 등 SIMD 포함)로 동작하며 SHA-256보다 훨씬 빠름. **(`c` feature는 끄고 사용)** | 
| **설정·화이트리스트·백업 직렬화** | `serde` + `serde_json` | 설정, 화이트리스트, 백업/복구 스냅샷을 안전하게 구조화하여 저장·파싱. `serde`는 `features = ["derive"]`로 활성화. | 
| **Windows 저수준 제어** | `windows-sys` | `[target.'cfg(windows)'.dependencies]`에 격리(Linux 빌드 미포함). 서비스, 레지스트리, 프로세스 종료, 권한 확인 시 셸(`cmd`/`powershell`) 호출 없이 안전하게 제어. | 
| **Linux 저수준 제어** | `std` 우선 (+ 선택적 `rustix` 또는 `libc`) | 기본적으로 표준 라이브러리로 구현. 프로세스 시그널 전송(`kill`), 루트 권한 확인(`geteuid`), 파일 시스템 용량 조회(`statvfs`)가 꼭 필요한 경우에만 `[target.'cfg(target_os = "linux")'.dependencies]`에 하나만 추가. | 
| **디렉터리 재귀 탐색** | `std::fs::read_dir` | 별도 크레이트(`walkdir`) 없이 표준 라이브러리로 직접 구현. | 

## 4. 표준 라이브러리(`std`)만으로 구현할 영역

외부 의존성 없이 `std::fs`, `std::thread`, `std::process::Command`로 직접 작성합니다.

* **임시 파일/캐시 탐색 및 삭제:** `std::fs::read_dir` 재귀 탐색, `metadata()`로 용량·수정 시간 확인, `remove_file` / `remove_dir_all`로 삭제합니다. *(심볼릭 링크 루프 방지 로직을 직접 추가)*

* **대량 파일 병렬 스캔:** `std::thread::scope`로 워커 스레드 풀을 만들어 디렉터리 단위로 병렬 탐색합니다. *(`rayon` 대체)*

* **Linux 시스템 모니터링:** `/proc/stat`(CPU), `/proc/meminfo`(RAM), `/proc/[pid]/stat`(프로세스)는 일반 텍스트 파일이므로 `std::fs::read_to_string`으로 직접 파싱합니다.

* **시작 프로그램 및 서비스 제어 (Linux):** `~/.config/autostart/*.desktop` 파일 관리 및 `systemctl` 호출(`std::process::Command`)로 해결합니다.

## 5. 최소 `Cargo.toml` 예시

```toml
[dependencies]
crossterm = "0.29"
sysinfo = { version = "0.40", default-features = false, features = ["system", "disk"] }
blake3 = "1" # 기본값: 순수 Rust (c, rayon feature 비활성화)
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.59", features = [
    "Win32_System_Registry",
    "Win32_System_Threading",
] }

# Linux에서 kill / geteuid / statvfs 등이 꼭 필요할 때만 주석 해제
# [target.'cfg(target_os = "linux")'.dependencies]
# rustix = { version = "1", features = ["fs", "process"] }
```