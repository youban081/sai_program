# sai_program 더미 데이터 테스트 보고서

- **일시**: 2026-12-23
- **대상 바이너리**: `D:\sai_program\target\release\sai_program.exe` (`sai_program 0.1.0`, `661,504 B`)
- **테스트 경로**: `D:\test` (테스트 완료 후 내부 더미 데이터 완전 삭제)
- **결과 요약**: 주요 CLI 테스트 **전체 통과**, 오류 `0건`

## 1. 더미 데이터 구성 (`D:\test`)

총 **18개 파일**, 전체 용량 **63.71 MB** (`66,800,004 B`).

| 분류 | 경로 | 크기 | 개수 | 목적 |
| --- | --- | ---: | ---: | --- |
| 중복 그룹 A | `duplicates\archive\old_report.bin`, `duplicates\folder_a\report_2026.bin`, `duplicates\folder_b\report_2026_copy.bin` | 2,097,152 B (2.00 MB) | 3 | 다중 중복 탐지 및 확보 용량(`2x`) 계산 검증 |
| 중복 그룹 B | `duplicates\folder_a\photo.dat`, `nested\deep\sub\photo_backup.dat` | 65,536 B (64.00 KB) | 2 | 깊은 중첩 경로 간 중복 탐지 검증 |
| 중복 그룹 C | `small_and_misc\notes_1.txt`, `small_and_misc\notes_2.txt` | 5,183 B (5.06 KB) | 2 | 기본 임계값(`1024 B`) 이상 텍스트 중복 검증 |
| 임계값 미만 중복 | `small_and_misc\tiny_1.txt`, `small_and_misc\tiny_2.txt` | 131 B | 2 | 기본 임계값 제외 및 `--min-bytes 100` 포함 검증 |
| 동일 크기·다른 내용 | `same_size_diff\file_x.bin`, `same_size_diff\file_y.bin` | 102,400 B (100.00 KB) | 2 | 크기 일치 시 오탐 방지(BLAKE3 해시 필터링) 검증 |
| 대용량 파일 | `large_files\videos\sample_25mb.mp4` | 26,214,400 B (25.00 MB) | 1 | 기본 `--min-mb 10` 탐지 및 정렬 검증 |
| 대용량 파일 | `large_files\backups\db_dump_15mb.bak` | 15,728,640 B (15.00 MB) | 1 | 기본 `--min-mb 10` 탐지 및 정렬 검증 |
| 대용량 파일 | `large_files\backups\logs_12mb.tar` | 12,582,912 B (12.00 MB) | 1 | 기본 `--min-mb 10` 탐지 및 정렬 검증 |
| 중용량 파일 | `large_files\medium_5mb.bin` | 5,242,880 B (5.00 MB) | 1 | `--min-mb 1` 확장 탐지 검증 |
| 임시 파일 형태 | `temp_like\cache_01.tmp`, `cache_02.log`, `empty_file.tmp` | 262,144 B / 131,072 B / 0 B | 3 | `TEMP`/`TMP` 지정 시 Dry-run 스캔/요약 검증 |

## 2. 테스트 실행 결과

| # | 명령 | 기대 동작 | 실제 결과 | 판정 |
| --- | --- | --- | --- | --- |
| 1 | `sai_program.exe --version` | 버전 문자열 출력 | `sai_program 0.1.0` | 통과 |
| 2 | `sai_program.exe --help --lang ko` | 한국어 도움말 출력 | 한국어 사용법 및 옵션 정상 출력 | 통과 |
| 3 | `sai_program.exe --duplicates D:\test --lang ko` | `1024 B` 이상 3개 그룹 탐지, `file_x/y` 제외 | 3개 그룹, 확보 가능 `4.07 MB` (`7개 해시 계산, 오류 0건`) | 통과 |
| 4 | `sai_program.exe --duplicates D:\test --json` | JSON 스키마 및 정확한 바이트 집계 | `reclaimable_bytes: 4265023`, `hashed_files: 7`, `errors: 0` | 통과 |
| 5 | `sai_program.exe --duplicates D:\test --min-bytes 100 --json` | `tiny_1/2.txt` 포함 4개 그룹 탐지 | `reclaimable_bytes: 4265154`, `hashed_files: 9`, `errors: 0` | 통과 |
| 6 | `sai_program.exe --large D:\test --lang ko` | `10 MB` 이상 3개 파일 출력 | `25.00 MB`, `15.00 MB`, `12.00 MB` (총 18개 / 63.71 MB 스캔) | 통과 |
| 7 | `sai_program.exe --large D:\test --min-mb 1 --limit 5 --json` | `1 MB` 이상 상위 5개 내림차순 | `25 MB → 15 MB → 12 MB → 5 MB → 2 MB` (`scanned_bytes: 66800004`) | 통과 |
| 8 | `sai_program.exe --scan --json` (`TEMP`/`TMP=D:\test\temp_like`) | 임시 폴더 3개 파일 Dry-run 스캔 | `targets: 3`, `total_bytes: 393216`, `scan_errors: 0` | 통과 |
| 9 | `sai_program.exe --summary --json` (`TEMP`/`TMP=D:\test\temp_like`) | Dry-run 기본 플래그 및 요약 | `dry_run_default: true`, `targets: 3`, `total_bytes: 393216`, `largest: []` | 통과 |

## 3. 주요 확인 사항

- **오탐 방지 정상**: 크기가 동일한 `file_x.bin`과 `file_y.bin`(각 100 KB)은 중복 그룹에서 제외됨.
- **임계값 필터링 정상**: `tiny_1.txt` / `tiny_2.txt`(131 B)는 기본 `--min-bytes 1024`에서는 제외되고 `--min-bytes 100`에서만 포함됨(`hashed_files`: `7 → 9`).
- **안전 기본값 확인**: `--summary --json`에서 `dry_run_default: true`가 유지되며 실제 파일 삭제 없이 스캔만 수행됨.
- **정확한 바이트 계산**:
  - `4,194,304 + 65,536 + 5,183 = 4,265,023 B` (기본 중복 확보 가능 용량 일치)
  - `4,265,023 + 131 = 4,265,154 B` (`--min-bytes 100` 포함 시 일치)
  - `262,144 + 131,072 + 0 = 393,216 B` (`temp_like` 집계 일치)

## 4. 미수행 / 후속 확인 권장 항목

- 본 테스트는 비대화형 CLI 범위만 검증했으며, 대화형 TUI(`1:Monitor`, `2:Cleanup` 휴지통 이동·영구 삭제 전환, `3:Whitelist`, `4:Startup`, `5:Services`) 및 브라우저/개발 도구 캐시 프리셋(`--presets`)은 별도 수행하지 않음.

## 5. 정리 결과

- `D:\test` 내부에 생성했던 6개 디렉터리(`duplicates`, `large_files`, `nested`, `same_size_diff`, `small_and_misc`, `temp_like`)와 18개 더미 파일을 완전 삭제(`Remove-Item -Recurse -Force`) 처리함.
- `D:\sai_program` 소스 코드는 수정하지 않음.
