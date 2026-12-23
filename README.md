# sai_program

최소 의존성 순수 Rust 기반 **Windows 10/11 & Linux** 경량 컴퓨터 최적화 TUI / CLI 도구입니다.

- **초경량 단일 바이너리**: `opt-level = "z"` + fat LTO + `strip = true` (`blake3`만 `opt-level = 3` 유지)
  - Windows (`x86_64-pc-windows-msvc`): 약 **646 KB** (`661,504 B`, 3개 국어 i18n 포함)
  - Linux (`x86_64-unknown-linux-gnu`): 약 **930 KB** 이하 (`952,600 B` 기준)
- **안전 우선 설계**: Dry-run 기본값, 복구 가능한 휴지통 이동(`TRASH` 기본), 내장 핵심 OS 프로세스 보호, 화이트리스트, 변경 전 JSON 백업 및 롤백
- **표준 준수 TUI / CLI**: `NO_COLOR`, 반응형 너비(`Compact` / `Narrow` / `Wide`), 다국어 지원(영어·한국어·일본어 자동 감지 및 실시간 전환 `F2`/`i`), 점진적 `Ctrl+C`, `?` 도움말 오버레이, `--json`, `--help`, `--version`

## 주요 기능

| 탭 / 영역 | 설명 |
| --- | --- |
| **`1:Monitor`** | CPU/RAM 게이지, 메모리 압박 진단, 디스크 사용량, 네트워크 RX/TX 증분, 상위 프로세스 종료(`x`) 및 우선순위 변경(`p`) |
| **`2:Cleanup`** | 임시/캐시 백그라운드 스캔(`s`, `Esc` 취소), 브라우저·개발 도구 캐시 프리셋(`b`), 중복 파일 탐지(`u` → `a` 원본 1개 보존 적재), 대용량 분석(`f`/`g`: `Temp`/`Downloads`/`Home`), 언인스톨러 잔여물 검색(`l`), 체크박스 선택(`Space`), 휴지통/영구 삭제 전환(`t`) |
| **`3:Whitelist`** | `Paths` / `File names` / `Processes` / `Startup items` 섹션 전환(`w`), 인라인 추가(`a`)·삭제(`d`) 즉시 JSON 저장 |
| **`4:Startup`** | 시작 프로그램 조회(Windows `HKCU\...\Run`, Linux `~/.config/autostart/*.desktop`), 백업 후 비활성화(`x`), 백업 이력 선택 복구(`b`) |
| **`5:Services`** | OS 서비스 조회(Windows `sc`, Linux `systemctl`) 및 화이트리스트 보호 중지(`x`) |

## 빠른 시작

### 빌드 및 실행
```bash
cargo build --release
cargo run
```

### CLI 서브커맨드 (비대화형 / 스크립트 연동)
```bash
sai_program                                     # 대화형 TUI 실행
sai_program --summary [--json]                  # 임시 폴더 Dry-run 요약 + 상위 대용량 파일
sai_program --scan [--include-cache] [--json]   # 임시/캐시 Dry-run 스캔
sai_program --presets [--json]                  # 브라우저·개발 도구 캐시 프리셋 스캔
sai_program --duplicates <dir> [--min-bytes N] [--json]
sai_program --large <dir> [--min-mb N] [--limit N] [--json]
sai_program --lang <en|ko|ja> [...]             # 표시 언어 지정 (TUI/CLI 공통, TUI 내 F2 또는 i로 실시간 전환)
sai_program --version                           # 버전 출력 (-V)
sai_program --help                              # 도움말 출력 (-h)
```

### 환경변수 및 데이터 경로
- `SAI_LANG`: 표시 언어 지정 (`en` / `ko` / `ja`, 미지정 시 설정 파일 → `LANG`/`LC_ALL` → Windows OS UI 언어 순으로 자동 감지)
- `NO_COLOR`: 비어있지 않은 값 설정 시 ANSI 색상 비활성화 (볼드·기호는 유지)
- 설정 / 백업 / 이력 저장 위치:
  - Windows: `%APPDATA%\sai_program\{config.json, backups\, history.jsonl}`
  - Linux: `$XDG_CONFIG_HOME/sai_program/` (또는 `~/.config/sai_program/`)
- 휴지통 이동 위치 (`TRASH` 기본 모드):
  - Windows: `%LOCALAPPDATA%\sai_program\trash\{files,info}`
  - Linux: `$XDG_DATA_HOME/Trash/{files,info}` (또는 `~/.local/share/Trash/`)

## 의존성 전략
- `crossterm`: 크로스 플랫폼 터미널 제어
- `sysinfo`: `default-features = false`, `["system", "disk", "network"]`
- `blake3`: 순수 Rust SIMD 해싱 (`opt-level = 3`)
- `serde` / `serde_json`: 설정·백업·로그·`--json` 출력 직렬화
- `windows-sys`: `[target.'cfg(windows)'.dependencies]`로 격리 (Linux 빌드 미포함)

## 테스트
```bash
cargo test
```
- Windows (`x86_64-pc-windows-msvc`): 단위·통합 테스트 **53/53 통과** (경고 0건)
- Linux WSL2 (`x86_64-unknown-linux-gnu`): 단위·통합 테스트 검증 완료 (경고 0건)

## 릴리스 자동화
`.github/workflows/release.yml`을 통해 `v*` 태그 푸시 시 Windows / Linux 릴리스 바이너리 빌드, 테스트(`cargo test --locked`), SHA256 체크섬 생성 및 GitHub Releases 자산 업로드가 자동으로 수행됩니다.

## 프로젝트 구조
- `src/`: 핵심 엔진(`scanner`, `cleaner`, `duplicates`, `analyzer`, `presets`, `leftovers`, `monitor`, `process`, `startup`, `services`, `safety`, `trash`, `backup`, `config`, `history`, `cli`), 플랫폼 계층(`src/platform/`), TUI(`src/tui/`)
- `tests/`: 단계별·기능별 통합 테스트
- `.github/workflows/release.yml`: 크로스 플랫폼 빌드·릴리스 워크플로

## 라이선스
[MIT License](LICENSE) © 2026 youban081
