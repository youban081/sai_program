---
title: "UI/UX · GUI · TUI 실증 연구 및 글로벌 디자인 시스템 통합 지식베이스 (AI 학습·평가용)"
purpose: "AI 모델이 Web/Mobile UI/UX, Desktop GUI, Terminal TUI/CLI 전반의 객관적 기준, 정량적 임계값, 권장 패턴(DO), 안티패턴(DON'T)을 학습하고 설계·감사에 즉시 활용할 수 있도록 구성된 단일 마크다운 지식베이스"
verified_sources_count: 34
last_verified: "2026-12-23"
language: "ko"
---

# UI/UX · GUI · TUI 실증 연구 및 글로벌 디자인 시스템 통합 지식베이스

이 문서는 **34개의 검증된 글로벌 UI/UX 연구 기관, 국제 표준 기구, 공식 플랫폼 디자인 시스템, 데스크톱 HIG, 터미널/TUI 표준**에서 수집한 실증 데이터와 설계 가이드라인을 AI(LLM)가 파싱·참조하기 최적화된 구조로 통합한 레퍼런스입니다.

## 1. AI 평가용 핵심 정량 기준 마스터 테이블 (Master Quantitative Thresholds)

AI가 웹·모바일 UI, 데스크톱 GUI, 터미널 TUI/CLI 설계안을 평가할 때 우선적으로 적용해야 하는 검증된 수치 기준입니다.

| 평가 영역 | 핵심 지표 / 항목 | 권장 기준 (Good UI/UX/GUI/TUI) | 출처 |
| :--- | :--- | :--- | :--- |
| **반응 속도 / 성능** | 즉각적 조작감 한계 (직접 조작·TUI 초기 출력) | `≤ 0.1s` (`100ms`) | NN/g, Shneiderman, GitHub TUIKit |
| **반응 속도 / 성능** | 인터랙션 응답성 (INP) | `≤ 200ms` (75th 백분위수 기준) | Google web.dev |
| **반응 속도 / 성능** | 생산성 몰입 임계값 (Doherty Threshold) | `< 400ms` | Laws of UX |
| **반응 속도 / 성능** | 사고 흐름 유지 한계 / 진행 표시기 기준 | `≤ 1.0s` (초과 시 진행 표시기 필수) | NN/g, KDE HIG |
| **반응 속도 / 성능** | 주요 콘텐츠 로딩 (LCP) | `≤ 2.5s` (75th 백분위수 기준) | Google web.dev |
| **반응 속도 / 성능** | 대화 집중 유지 한계 | `≤ 10s` (초과 시 진행률 표시 + 취소 버튼) | Nielsen Norman Group |
| **시각적 안정성** | 누적 레이아웃 이동 (CLS) | `≤ 0.1` (불량 기준 `> 0.25`) | Google web.dev |
| **첫인상 / 시각 복잡도** | 시각적 호감도 형성 시간 | `17ms ~ 50ms` (시선 안착 `2.6s`) | CXL Institute, NN/g |
| **터치 / 클릭 타겟** | 모바일·웹 최소 터치/클릭 영역 | iOS/Web `44×44 pt(px)`, Android `48×48 dp` (`~9mm`), visionOS `60×60 pt`, WCAG 2.2 AA `≥ 24×24 CSS px` | Apple HIG, Material 3, Fluent 2, W3C WAI |
| **색상 대비** | 웹 텍스트·UI 대비 (WCAG AA / AAA) | 일반 텍스트 AA `≥ 4.5:1` (AAA `≥ 7:1`), 큰 텍스트·UI·포커스 `≥ 3:1` | W3C WAI, Deque, Fluent 2 |
| **색상 대비 (TUI)** | 터미널 APCA 대비 기준 (60+ 테마 검증) | 본문 `Lc ≥ 30`, 장식 요소 `Lc ≥ 15` | GitHub TUIKit |
| **타이포그래피** | 가독성 최적 한 줄 길이 (Measure) / 줄 간격 | 한 줄 `45~90자` (장문 목표 `66자`), 본문 줄 간격 `≥ 1.5` | USWDS |
| **타이포그래피** | 텍스트 확대 / 리플로우 지원 | 텍스트 확대 `≥ 200%`, 줌 리플로우 `400%` (`320px`까지 가로 스크롤 없음) | W3C WAI, Apple HIG, Fluent 2 |
| **그리드 / 데스크톱 GUI** | 공간 단위 및 최소 창 크기 | 웹 `4px`/`8px` 단위, KDE `gridUnit=18px`, GNOME 최소 `1024×600px` (모바일 `360×294px`) | Fluent 2, IBM Carbon, KDE HIG, GNOME HIG |
| **데스크톱 GUI 제어** | 내비게이션·커맨드바 상한 | KDE 탭 `≤ 5개`·햄버거 메뉴 `≤ 15개`, Windows 320epx 주 명령 `≤ 4개` (타이틀바 `48px`, 아이콘 `20px`/`16px`) | KDE HIG, Microsoft Windows UX |
| **폼 / 체크아웃** | 최적 체크아웃 입력 요소 수 / 검증 디바운스 | 전체 `12~14개` 요소 (`7~8개` 필드), 인라인 검증 디바운스 `500~1,000ms` 또는 `blur` | Baymard Institute, Smashing Magazine |
| **정보 구조 / 버튼** | 점진적 공개 깊이 / 화면당 Primary 버튼 | 점진적 공개 최대 `2단계`, 강조(Primary) 버튼 `1개` (최대 `1~2개`) | NN/g, Apple HIG, Fluent 2 |
| **TUI 프레임·레이아웃** | 터미널 반응형 너비 분기 및 프레임 예산 | Compact `< 80 cols`, Narrow `80~119 cols`, Wide `≥ 120 cols`; 활성 `30~60 FPS (~16ms)` / 유휴 `0 FPS` | GitHub TUIKit |
| **TUI / CLI 규격** | POSIX 유틸리티 명명 및 표준 종료 코드 | 이름 `2~9자`, 성공 `0` / 실행 불가 `126` / 실패 `non-zero`, `NO_COLOR` 비어있지 않을 시 색 비활성화 | POSIX, GNU, clig.dev, NO_COLOR |
| **GUI vs. 레거시 TUI** | 비개선 텍스트 UI 대비 GUI 실증 격차 (`N=98`) | 응답 시간 `32.51s` vs `59.51s`, 연습 후 오류율 `0.29` vs `1.77` (`6.1배` 격차), 만족도 `7.59` vs `3.81` (8점 척도) | Staggers & Kobus (JAMIA 2000) |
| **GUI vs. CLI 효율** | 자동화·반복 과업 단계 수 비교 | CLI `10.7 steps` vs GUI `18.6 steps` (반복·배치 작업은 CLI/단축키 우위) | arXiv 2606.19388 (2026) |
| **사용성 벤치마크** | SUS 점수 / 평균 과업 완수율 / SEQ | SUS 평균 `68점` (목표 `80~90점+`), 과업 완수율 `78%`, SEQ 평균 `5.5/7점` | MeasuringU |

## 2. 시각적 예시 자료 및 UX 구조 다이어그램 (Visual Examples & Diagrams)

> **AI 활용 참고**: 아래 이미지는 공개 검증된 Wikimedia Commons 시각 자료이며, 멀티모달 AI와 텍스트 전용 AI 모두가 시각적 원리를 이해할 수 있도록 상세한 대체 텍스트(Alt Text)와 구조 설명을 함께 제공합니다.

### 2.1 피츠의 법칙 (Fitts's Law): 타겟 크기(W)와 거리(D)의 관계



- **시각적 의미**: 시작점에서 목표물까지의 거리(`D`)가 짧고 목표물의 너비(`W`)가 클수록 포인터 이동 및 클릭 시간이 단축됩니다. 모바일 CTA 버튼은 엄지 도달 영역(하단)에 크게(`≥ 44~48px`) 배치하고, 삭제 같은 파괴적 버튼은 주 액션과 충분한 거리를 두어야 합니다.
- **출처**: [Wikimedia Commons — File:Fitts Law.svg](https://commons.wikimedia.org/wiki/File:Fitts_Law.svg) (CC BY-SA 4.0)

### 2.2 힉의 법칙 (Hick's Law): 선택지 수 증가에 따른 의사결정 시간 곡선



- **시각적 의미**: 선택지 개수(X축)가 늘어날수록 사용자의 반응 시간(Y축)이 로그 함수 형태로 증가합니다. 네비게이션 메뉴, 요금제 선택, 온보딩 단계에서는 선택지를 줄이거나 추천 옵션을 시각적으로 강조해 인지 부하를 낮춰야 합니다.
- **출처**: [Wikimedia Commons — File:Hick's law plotted data.svg](https://commons.wikimedia.org/wiki/File:Hick%27s_law_plotted_data.svg) (CC BY-SA 4.0)

### 2.3 게슈탈트 근접성·유사성 원리 (Gestalt Principles: Proximity & Similarity)





- **시각적 의미**: 테두리나 구분선을 과도하게 그리지 않아도, 관련된 요소끼리 가깝게 배치하고(근접성) 동일한 형태·색상·타이포그래피를 공유하면(유사성) 사용자는 즉각적으로 정보 그룹과 기능적 일관성을 파악합니다.
- **출처**: [Wikimedia Commons — Gestalt proximity.svg](https://commons.wikimedia.org/wiki/File:Gestalt_proximity.svg) / [Gestalt similarity.svg](https://commons.wikimedia.org/wiki/File:Gestalt_similarity.svg) (Public Domain)

### 2.4 웹페이지 아이트래킹 히트맵 예시 (Eye-Tracking Attention Distribution)



- **시각적 의미**: 실제 사용자의 시선은 좌측 상단, 검색창, 핵심 제목에 강하게 집중되며 하단과 우측으로 갈수록 급격히 감소합니다(F-패턴 및 레이어케이크 패턴의 근거). 핵심 정보와 정보성 키워드는 제목의 앞부분과 화면 상단에 배치해야 합니다.
- **출처**: [Wikimedia Commons — File:Eyetracking heat map Wikipedia.jpg](https://commons.wikimedia.org/wiki/File:Eyetracking_heat_map_Wikipedia.jpg) (CC BY-SA 4.0)

### 2.5 데스크톱 GUI 표준 구조 예시 (KDE Plasma 6 WIMP 인터페이스)



- **시각적 의미**: 현대 데스크톱 GUI는 창(Window), 패널/작업 표시줄, 아이콘+텍스트 레이블 조합, 명확한 활성/비활성 창 구분, 직접 조작(Direct Manipulation)을 통해 사용자가 명령어를 외우지 않고도 인식(Recognition) 기반으로 과업을 수행하게 합니다.
- **출처**: [Wikimedia Commons — File:KDE Plasma 6.3.6 screenshot.png](https://commons.wikimedia.org/wiki/File:KDE_Plasma_6.3.6_screenshot.png) (GPL)

### 2.6 터미널 TUI 표준 구조 예시 (Midnight Commander & htop)





- **시각적 의미**: 잘 설계된 TUI(`Midnight Commander`, `htop`)는 문자 격자 제약 안에서도 ① 명확한 영역 분할(듀얼 패널·정렬된 열), ② 색상과 문자/기호의 병행(ASCII 미터 바), ③ **하단 고정 단축키 힌트 바(`F1~F10`)**를 통해 초보자의 발견 가능성(Discoverability)과 숙련자의 키보드 효율성을 동시에 해결합니다.
- **출처**: [Wikimedia Commons — Midnight Commander screenshot.png](https://commons.wikimedia.org/wiki/File:Midnight_Commander_screenshot.png) (GPL) / [Screenshot-htop.png](https://commons.wikimedia.org/wiki/File:Screenshot-htop.png) (CC BY-SA 3.0)

### 2.7 응답 시간별 UX 피드백 전략 다이어그램 (Mermaid)

```mermaid
flowchart LR
    A["0 ~ 0.1s (즉각 반응)"] -->|"별도 로딩 불필요"| A1["직접 조작감 유지 (NN/g · TUIKit)"]
    B["0.1s ~ 0.2s (INP Good)"] -->|"인터랙션 응답 완료"| B1["쾌적한 입력 반응 (web.dev)"]
    C["0.2s ~ 0.4s (Doherty 한계)"] -->|"몰입 유지 구간"| C1["마이크로 피드백 / 상태 레이어"]
    D["0.4s ~ 1.0s (사고 흐름 한계)"] -->|"지연 인지 시작"| D1["스켈레톤 UI 권장 (LukeW)"]
    E["1.0s ~ 2.5s (LCP Good)"] -->|"초기 화면 로드 목표"| E1["진행 표시기 필수 (KDE · web.dev)"]
    F["10s 초과 (집중 한계)"] -->|"이탈 위험 급증"| F1["퍼센트 진행바 + 취소/백그라운드 전환"]
    A --> B --> C --> D --> E --> F
```

### 2.8 인터럽션 강도별 메시지 컴포넌트 선택 흐름 (Atlassian · GOV.UK · Smashing 종합)

```mermaid
flowchart TD
    Start["사용자에게 피드백/알림 전달 필요"] --> Q1{"사용자 작업 흐름을\n즉시 중단해야 하는가?"}
    Q1 -->|"예 (파괴적 액션 확인 등)"| Modal["Modal Dialog (초점 이동 + 복귀 필수)"]
    Q1 -->|"아니오"| Q2{"시스템 전체 수준의\n치명적 장애/공지인가?"}
    Q2 -->|"예"| Banner["Top Banner (화면 최상단 고정)"]
    Q2 -->|"아니오"| Q3{"특정 폼 입력/섹션에\n국한된 오류나 안내인가?"}
    Q3 -->|"예 (폼 검증 오류)"| FormErr["상단 Error Summary + 입력창 위 Inline Error"]
    Q3 -->|"예 (영역 안내)"| Section["Section Message / Inline Message"]
    Q3 -->|"아니오 (비동기 완료 알림)"| Flag["Flag / Non-error Confirmation (오류에는 Toast 금지)"]
```

### 2.9 GUI vs. TUI vs. CLI 인터페이스 패러다임 선택 가이드 (Mermaid)

```mermaid
flowchart TD
    Need["인터페이스 패러다임 결정"] --> Q1{"파이프라인 조합·스크립트 자동화·\n대량 배치 실행이 핵심인가?"}
    Q1 -->|"예"| CLI["CLI 우선 (clig.dev · POSIX · --json · 비차단 플래그)"]
    Q1 -->|"아니오"| Q2{"원격 SSH·저사양 터미널·\n키보드 중심 실시간 탐색/모니터링인가?"}
    Q2 -->|"예"| TUI["TUI 권장 (HintBar · 반응형 너비 · NO_COLOR · Alt-Buffer)"]
    Q2 -->|"아니오"| GUI["GUI 권장 (직접 조작 · 인식 기반 · 숙련자용 단축키 가속기 병행)"]
```

## 3. 34개 검증 출처별 상세 연구 결과

### Part A. 사용성·인지심리·전환율 실증 연구 (8개 기관)

#### 1. Nielsen Norman Group (`nngroup.com`)
- **검증 URL**:
  - [10 Usability Heuristics for User Interface Design](https://www.nngroup.com/articles/ten-usability-heuristics/)
  - [Response Times: The 3 Important Limits](https://www.nngroup.com/articles/response-times-3-important-limits/)
  - [Progressive Disclosure](https://www.nngroup.com/articles/progressive-disclosure/)
  - [Preventing User Errors: Avoiding Unconscious Slips](https://www.nngroup.com/articles/slips/)
  - [F-Shaped Pattern of Reading on the Web](https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/)
  - [The Layer-Cake Pattern of Scanning Content on the Web](https://www.nngroup.com/articles/layer-cake-pattern-scanning/)
- **권위 / 유형**: 세계 최고 권위의 실증 UX 연구·컨설팅 기관 (아이트래킹·사용성 테스트·요인 분석 기반).
- **핵심 연구 결과**:
  - **10대 사용성 휴리스틱** (249개 사용성 문제 요인 분석 도출): ① 시스템 상태 가시성, ② 시스템과 현실 세계의 일치, ③ 사용자 제어 및 자유(실행 취소/복구), ④ 일관성과 표준, ⑤ 오류 예방(무의식적 실수 Slips + 의식적 착오 Mistakes 방지), ⑥ 회상(Recall)보다 인식(Recognition), ⑦ 사용 유연성과 효율성, ⑧ 미적이고 미니멀한 디자인, ⑨ 오류 인식·진단·복구 지원, ⑩ 도움말과 문서화.
  - **웹 읽기 패턴**: 서식 없는 텍스트 덩어리는 사용자를 비효율적인 **F-패턴** 스캐닝으로 유도하여 우측·하단 정보를 놓치게 만듦. 명확한 시각적 계층과 정보성 소제목을 사용하면 효율적인 **레이어케이크(Layer-cake) 패턴**으로 전환됨.
  - **점진적 공개(Progressive Disclosure)**: 고급·저빈도 기능을 보조 화면으로 분리하면 학습성·효율성·오류율의 3가지 사용성 지표가 동시 개선됨.
- **정량적 기준 / 수치**:
  - 응답 시간 3대 한계: `0.1초`(즉각 반응), `1.0초`(사고 흐름 유지), `10초`(집중 유지 한계; 초과 시 퍼센트 진행률 + 중단 기능 필수).
  - 점진적 공개 권장 깊이: **최대 2단계** (`3단계 이상`은 사용성 급격 저하).
  - F-패턴 근거: 13년간 3개 연구, `500명+` 참가자, `750시간+` 아이트래킹 데이터.
- **DO**: 핵심 내용을 첫 2문단과 제목 앞 2단어에 배치 / 실행 취소(Undo)·자동 포맷팅·스마트 기본값으로 Slips 예방 / 오류 메시지에 기술 코드 대신 평이한 언어와 해결책 제시.
- **DON'T**: 서식 없는 장문 텍스트 배치 / 핵심 과업을 3단계 이상 깊은 메뉴에 숨김 / 화면 간 정보 기억(Recall) 강요.

#### 2. Laws of UX (`lawsofux.com`)
- **검증 URL**:
  - [Hick's Law](https://lawsofux.com/hicks-law/), [Fitts's Law](https://lawsofux.com/fittss-law/), [Jakob's Law](https://lawsofux.com/jakobs-law/), [Doherty Threshold](https://lawsofux.com/doherty-threshold/), [Aesthetic-Usability Effect](https://lawsofux.com/aesthetic-usability-effect/), [Law of Proximity](https://lawsofux.com/law-of-proximity/), [Laws of UX Home](https://lawsofux.com/)
- **권위 / 유형**: 동료 심사(Peer-reviewed) 인지심리학·HCI 법칙을 UX 설계 원칙으로 체계화한 대표 레퍼런스.
- **핵심 연구 결과**:
  - **힉의 법칙 (Hick & Hyman, 1952)**: 선택지 개수와 복잡도가 증가할수록 의사결정 시간이 증가함.
  - **피츠의 법칙 (Fitts, 1954)**: 타겟 도달 시간은 타겟까지의 거리와 크기의 함수임.
  - **제이콥의 법칙 (Jakob Nielsen)**: 사용자는 대부분의 시간을 다른 사이트에서 보내므로 익숙한 멘탈 모델대로 작동하길 기대함.
  - **도허티 임계값 (Doherty & Thadani, 1982)**: 시스템과 사용자가 서로 기다리지 않는 속도에서 생산성이 비약적으로 상승함.
  - **심미적 사용성 효과 (Kurosu & Kashimura, 1995)**: 시각적으로 아름다운 디자인은 실제보다 사용하기 쉽다고 인식됨(단, 사용성 테스트 시 실제 결함을 가릴 수 있음).
  - **밀러의 법칙 / 피크-엔드 법칙**: 작업 기억 용량은 제한적(`7±2` 청크)이며, 사용자는 경험 전체의 평균이 아니라 가장 강렬한 순간(Peak)과 마지막 순간(End)으로 전체를 평가함.
- **정량적 기준 / 수치**:
  - 도허티 임계값: **`< 400ms`** 시스템 응답.
  - 심미적 사용성 효과 실험: `252명` 참가자 대상 ATM UI `26종` 변형 테스트.
  - 밀러의 법칙: 작업 기억 `7 ± 2` 항목.
- **DO**: 복잡한 과업은 단계별로 분해 / 추천 옵션 강조 / 대규모 리디자인 시 기존 UI로 일시 복귀 옵션 제공 / 관련 요소 근접 배치.
- **DON'T**: 단순화 과정에서 의미까지 추상화 / 불필요하게 생소한 인터랙션 발명 / 심미성만으로 기능적 결함 은폐.

#### 3. Interaction Design Foundation (`interaction-design.org`)
- **검증 URL**:
  - [Visual Hierarchy](https://www.interaction-design.org/literature/article/visual-hierarchy-organizing-content-to-follow-natural-eye-movement-patterns)
  - [Mental Models](https://www.interaction-design.org/literature/topics/mental-models)
  - [Visual Cues](https://www.interaction-design.org/literature/topics/visual-cues)
  - [Affordances (Encyclopedia of HCI)](https://www.interaction-design.org/literature/book/the-encyclopedia-of-human-computer-interaction-2nd-ed/affordances)
- **권위 / 유형**: 학술·실무 HCI 백과사전 및 문헌 허브 (Gibson, Norman, Gaver, Hartson 이론 종합).
- **핵심 연구 결과**:
  - **시각적 계층 8요소**: 크기, 색상(밝은 색 > 어두운 색 > 무채색), 대비, 정렬, 반복, 근접성, 여백, 질감/스타일. 텍스트가 적은 페이지는 **Z-패턴**, 텍스트 중심 페이지는 **F-패턴**을 따름.
  - **어포던스와 기표(Signifiers)**: Don Norman(2008~2013)에 따르면 디자이너가 실제로 제어해야 하는 것은 '지각 가능한 행동 단서(Signifier)'와 행동 전 결과를 예고하는 **피드포워드(Feedforward)**임.
  - **멘탈 모델 일치**: 카드 소팅, 트리 테스팅, 맥락 조사로 사용자의 멘탈 모델 관성을 파악해야 함(예: 장바구니 메타포 유지).
- **정량적 기준 / 수치**: 정성적 / 이론·가이드라인 기반 (Qualitative / Guideline-based).
- **DO**: 명시적·암묵적 시각 단서(화살표, 대비, 호버, 여백 등)를 조합해 행동 가능성 전달 / 카드 소팅·트리 테스팅으로 정보 구조 검증.
- **DON'T**: 디자이너의 내부 멘탈 모델을 사용자에게 강요 / 거짓 어포던스(클릭 안 되는 버튼 모양) 또는 숨겨진 어포던스 방치 / 색상에만 의존한 상태 표현.

#### 4. MeasuringU (`measuringu.com`)
- **검증 URL**:
  - [10 Benchmarks for User Experience Metrics](https://measuringu.com/ux-benchmarks/)
  - [Validating the Basic SUPR-Q Measurement Model](https://measuringu.com/validating-the-basic-suprq-measurement-model/)
  - [Why You Only Need to Test with Five Users (Explained)](https://measuringu.com/sample-size-problems/)
  - [Does the SUPR-Q Correlate with the SUS?](https://measuringu.com/suprq-sus/)
- **권위 / 유형**: 정량적 UX 벤치마킹 및 심리측정(Psychometrics) 전문 연구 기관 (Jeff Sauro & Jim Lewis).
- **핵심 연구 결과**:
  - 주관적 인상이 아닌 표준화 지표(SUS, SUPR-Q, SEQ, 과업 완수율)로 UX 품질을 업계 백분위와 비교해야 함.
  - **SUPR-Q 4요인 모델 (2024 검증)**: 웹사이트 충성도(Loyalty) 변량의 `46%`를 설명하며, 회귀 가중치는 **신뢰(Trust .32) > 외관(Appearance .26) > 사용성(Usability .22)** 순으로 나타남.
  - **사용성 테스트 표본 크기**: 무조건 "5명이면 충분하다"는 통념은 발생 빈도 `33%` 이상의 치명적 문제에만 해당하며, 빈도 `10%` 문제를 `85%` 확률로 잡으려면 `18명`이 필요함.
- **정량적 기준 / 수치**:
  - 평균 **SUS**: `68점` (500개 데이터셋, C등급=50백분위). `80~90점+`이 100% 과업 완수와 연관됨.
  - 평균 **과업 완수율**: `78%` (`1,100+` 과업) / 평균 **SEQ**: `5.5/7점` (`200+` 과업) / 과업당 평균 오류: `0.7회` (무오류 과업은 `10%`뿐).
  - **표본 크기 공식**: `log(1 - 탐지확률) / log(1 - 문제발생확률)` (85% 탐지 기준: 33%→5명, 10%→18명, 1%→189명).
- **DO**: SUS `80+`를 목표로 삼고 백분위 기준 비교 / 사용성뿐 아니라 신뢰·심미성 지표를 함께 측정 / 탐지 목표 빈도에 맞춰 테스트 인원 산정.
- **DON'T**: SUS 68점을 '우수'로 오해 / 5명 테스트만으로 1~10% 빈도의 중요 결함을 모두 잡았다고 가정.

#### 5. Baymard Institute (`baymard.com`)
- **검증 URL**:
  - [50 Cart Abandonment Rate Statistics 2026](https://baymard.com/blog/cart-abandonment-rate)
  - [Usability Testing of Inline Form Validation](https://baymard.com/research-articles/inline-form-validation)
  - [E-Commerce On-Site Search UX Research & Benchmarks](https://baymard.com/research/ecommerce-search)
- **권위 / 유형**: 대규모 이커머스·체크아웃·검색 UX 실증 벤치마킹 연구소 (`170+` 사이트/앱, `10,000+` 수동 평가).
- **핵심 연구 결과**:
  - **장바구니 이탈 핵심 원인** (단순 둘러보기 제외): 예상치 못한 추가 비용(`40%`), 느린 배송(`20%`), 카드 정보 신뢰 부족(`19%`), 회원가입 강제(`18%`), 복잡·긴 체크아웃(`17%`), 웹사이트 오류(`17%`).
  - **인라인 폼 검증 3원칙**: ① 입력 중 성급한 오류 표시 금지(blur 또는 기대 자릿수 도달 후 검증), ② 오류 수정 즉시 키 입력에 맞춰 실시간 오류 제거, ③ 긍정적 검증 피드백(체크마크 등) 제공.
  - **사이트 내 검색 UX**: 단순 상품명 외에 비상품 검색(반품 정책 등), 약어/기호, 사용 맥락, 속성 필터, 증상 기반 검색 지원이 필수적임.
- **정량적 기준 / 수치**:
  - 평균 장바구니 이탈률: **`70.22%`** (50개 연구 평균).
  - 체크아웃 UX 개선만으로 평균 대형 이커머스 전환율 **`+35.26%`** 상승 가능.
  - 최적 체크아웃 요소 수: **`12~14개` 요소 (`7~8개` 입력 필드)** (미국 평균 `23.48개` 요소 / `14.88개` 필드).
  - 인라인 검증 미제공 비율: `31~32%` / 검색 UX 미흡 비율: `56%` (비상품 검색 실패율 `66%`, 약어/기호 `54%`, 사용 맥락 `43%`).
- **DO**: 비회원(게스트) 결제 제공 / 배송비·세금 포함 총액 사전 투명 공개 / 체크아웃 필드 `7~8개` 수준으로 축소 / 수정 즉시 오류 해제.
- **DON'T**: 결제 전 강제 회원가입 / 입력 도중 빨간 오류 경고 남발 / 정확한 SKU·상품명만 인식하는 검색.

#### 6. LukeW (`lukew.com`)
- **검증 URL**:
  - [Top, Right or Left Aligned Form Labels](https://www.lukew.com/ff/504/top-right-or-left-aligned-form-labels)
  - [Eyetracking Web Forms](https://www.lukew.com/ff/374/eyetracking-web-forms)
  - [Primary & Secondary Actions in Web Forms](https://www.lukew.com/ff/571/primary-secondary-actions-in-web-forms)
  - [Mobile Design Details: Avoid The Spinner](https://www.lukew.com/ff/1797/mobile-design-details-avoid-the-spinner)
  - [Mobile First](https://www.lukew.com/resources/mobile_first.asp)
- **권위 / 유형**: 폼 UX 아이트래킹 및 모바일 퍼스트(Mobile First)·스켈레톤 스크린 개념을 정립한 실무 UX 연구가.
- **핵심 연구 결과**:
  - **폼 레이블 정렬 (Penzo 아이트래킹 연구)**: **상단 정렬(Top-aligned)**은 단일 시선 고정으로 레이블과 입력창을 함께 포착해 완료 속도가 가장 빠르고 다국어 번역에 유리함. **좌측 정렬(Left-aligned)**은 가장 느리지만 선택 필드가 많은 긴 설정 화면에서 레이블 스캔에 적합함.
  - **주/보조 액션 버튼 계층 (Etre 아이트래킹 연구)**: 입력창 좌측 축에 맞춰 주 액션(Submit)과 시각적으로 약화된 보조 액션(Cancel)을 배치할 때 오류 방지와 완료 속도의 균형이 가장 우수함.
  - **스켈레톤 스크린**: 로딩 스피너는 '기다림' 자체에 시선을 집중시키지만, 스켈레톤 UI는 콘텐츠가 채워지는 진행감과 즉각성을 제공함.
- **정량적 기준 / 수치**:
  - Etre 액션 버튼 실험(`n=23`, 6개 시안): 주/보조 버튼 구분이 모호한 시안 E에서 `6명`이 Cancel 오클릭(`~6초` 지연); 명확히 구분된 시안들은 `100%` 성공 / `0` 오류.
- **DO**: 익숙한 짧은 폼에는 상단 정렬 레이블 사용 / 주 버튼은 강조하고 취소 버튼은 시각적 무게감 축소 / 스피너 대신 스켈레톤 스크린 적용 / 모바일 제약 조건부터 우선 설계.
- **DON'T**: 짧은 폼에서 과도한 볼드 레이블로 입력값과 시각적 경쟁 유발 / 제출 버튼과 취소 버튼을 동일한 강조 스타일로 나란히 배치.

#### 7. CXL Institute (`cxl.com`)
- **검증 URL**:
  - [First Impressions Matter: The Importance of Great Visual Design](https://cxl.com/blog/first-impressions-matter-the-importance-of-great-visual-design/)
  - [Why Simple Websites Are Scientifically Better](https://cxl.com/blog/why-simple-websites-are-scientifically-better/)
- **권위 / 유형**: 전환율 최적화(CRO) 및 시각 인지·HCI 실증 연구 종합 기관.
- **핵심 연구 결과**:
  - **낮은 시각적 복잡도 + 높은 전형성(Prototypicality)**: Google 및 하버드/메릴랜드 연구 결과, 시각적으로 단순하고 해당 업종의 익숙한 레이아웃 기대치(전형성)를 충족하는 웹사이트가 가장 높은 심미성·신뢰도를 얻음.
  - **인지 유창성(Cognitive Fluency)**: 레이아웃 해독에 작업 기억을 소모시키지 않아야 사용자가 핵심 가치 제안(Value Proposition)에 집중할 수 있음.
  - **스크롤과 첫 화면(Above-the-Fold)**: 사용자는 스크롤을 기꺼이 하지만, 첫인상이 `50ms` 내에 결정되므로 첫 화면에서 즉각적 신뢰와 명확한 탐색 단서를 제공해야 함. 자동 회전 캐러셀/슬라이더는 전환율을 저해함.
- **정량적 기준 / 수치**:
  - 첫인상 시각적 평가 형성: **`17ms ~ 50ms`** (Lindgaard et al., Google Research).
  - 핵심 영역 시선 안착 시간: **`2.6초`**.
- **DO**: 업종 표준 레이아웃 기대치(전형성) 준수 / 시각적 요소 최소화 및 명확한 첫 화면 가치 제안 / 정적 히어로 영역 사용.
- **DON'T**: 자동 회전 배너 슬라이더 사용 / 독창성을 명목으로 익숙한 내비게이션 위치를 파괴하는 고복잡도 레이아웃.

#### 8. Stanford Web Credibility Research (`credibility.stanford.edu`)
- **검증 URL**:
  - [Stanford Guidelines for Web Credibility](https://credibility.stanford.edu/guidelines/)
- **권위 / 유형**: 스탠포드 설득 기술 연구소(B.J. Fogg) — 3년간 **`4,500명+`** 참여자 기반 ACM CHI 실증 연구.
- **핵심 연구 결과 (웹 신뢰도 10대 가이드라인)**:
  1. 정보 정확성 검증을 쉽게 제공(제3자 출처·인용 링크).
  2. 실존 조직임을 명시(물리적 주소·조직 정보).
  3. 조직 및 콘텐츠의 전문성 강조(신뢰할 수 없는 외부 사이트 링크 금지).
  4. 뒤에 정직하고 신뢰할 수 있는 실제 사람이 있음을 보여줌.
  5. 연락 수단(전화·주소·이메일)을 찾기 쉽게 배치.
  6. **목적에 맞는 전문적인 시각 디자인** (사용자는 레이아웃·타이포그래피·일관성 등 시각 디자인만으로 신속하게 신뢰도를 평가함).
  7. **사용하기 쉽고 유용하게 설계** (회사 자기과시용 화려한 기술 과시 금지).
  8. 콘텐츠를 자주 업데이트하고 최근 검토일을 명시.
  9. 홍보·광고 콘텐츠 자제 (광고와 본문 명확히 구분, 팝업 광고 지양).
  10. **사소한 오류(오탈자·깨진 링크·다운타임)도 철저히 제거**.
- **정량적 기준 / 수치**: 3년간 `4,500명+` 대상 정량·정성 실험 (ACM CHI 1999~2001, Stanford-Makovsky 2002).
- **DO**: 시각적 완성도·일관성 유지 / 본문과 광고 명확 분리 / 출처·연락처·최종 수정일 투명 표시 / 깨진 링크·오탈자 제로 유지.
- **DON'T**: 팝업 광고 남발 / 사용자 과업보다 기술 과시용 인터랙션 우선 / 사소한 오탈자나 링크 오류 방치.

### Part B. 글로벌 공식 디자인 시스템 가이드라인 (8개 기관)

#### 9. Apple Human Interface Guidelines (`developer.apple.com`)
- **검증 URL**:
  - [HIG Overview](https://developer.apple.com/design/human-interface-guidelines), [Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons), [Accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility), [Typography](https://developer.apple.com/design/human-interface-guidelines/typography), [Layout](https://developer.apple.com/design/human-interface-guidelines/layout), [Tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars), [Sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars), [Toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars)
- **권위 / 유형**: Apple 공식 플랫폼 디자인 명세 (iOS, iPadOS, macOS, visionOS, watchOS).
- **핵심 연구 결과**:
  - **시각적 계층과 탐색 분리**: 핵심 콘텐츠는 상단·선두(Leading)에 배치하고, 정렬로 연관성을, 들여쓰기로 종속성을 표현. **탭 바(Tab bar)**는 최상위 섹션 이동 전용, **툴바(Toolbar)**는 현재 화면 액션 전용으로 역할을 엄격 분리.
  - **동적 타이포그래피와 피드백**: Dynamic Type을 지원해 큰 글씨 설정 시 가로 배치를 세로 스택으로 유연하게 전환. 커스텀 버튼에도 반드시 눌림(Press) 상태 피드백 제공.
- **정량적 기준 / 수치**:
  - 최소 히트 영역: iOS/iPadOS **`44×44 pt`**, visionOS **`60×60 pt`**, watchOS 기본 `44×44 pt` (최소 `28×28 pt`).
  - 화면당 강조 버튼: **최대 `1~2개`** / 사이드바 계층 깊이: **최대 `2단계`**.
  - 텍스트 확대 지원: **`≥ 200%`** (watchOS `140%`).
- **DO**: 버튼 레이블은 동사로 시작 / 크기 대신 스타일로 주 버튼 구분 / 빈 탭을 숨기지 말고 비어있는 이유 안내 / 색상·오디오 신호에 아이콘·햅틱 병행.
- **DON'T**: 파괴적(삭제 등) 액션에 Primary 스타일 부여 / 작은 본문에 Ultralight·Thin·Light 서체 사용 / 콘텐츠가 없다고 탭 바 항목 비활성화 또는 숨김.

#### 10. Google Material Design 3 (`m3.material.io`)
- **검증 URL**:
  - [Touch Targets & Structure](https://m3.material.io/foundations/designing/structure), [Canonical Layouts](https://m3.material.io/foundations/adaptive-design/canonical-layouts), [State Layers](https://m3.material.io/foundations/interaction/states/state-layers), [Elevation](https://m3.material.io/styles/elevation), [Color Roles](https://m3.material.io/styles/color/roles), [Motion Tokens & Specs](https://m3.material.io/styles/motion/easing-and-duration/tokens-specs)
- **권위 / 유형**: Google 공식 크로스플랫폼 디자인 시스템 (Android, Web, Flutter).
- **핵심 연구 결과**:
  - **인체공학적 터치 타겟**: 화면 밀도와 무관하게 사람 손가락 패드 크기(`~9mm`)에 맞춰 최소 터치 영역을 보장.
  - **시맨틱 컬러 역할과 톤 고도(Tonal Elevation)**: `primary`/`surface`와 짝을 이루는 `on-*` 토큰으로 다크모드·동적 테마에서도 대비를 자동 보장. 그림자 대신 표면 톤 변화로 계층을 표현.
  - **표준 반응형 레이아웃 3종**: `Feed`, `List-Detail`, `Supporting Pane`(주 콘텐츠 2/3, 보조 1/3)으로 화면 크기별 일관된 적응성 확보.
- **정량적 기준 / 수치**:
  - 최소 터치 타겟: **`48×48 dp`** (물리 크기 `7~10mm`, 권장 `~9mm`; 시각적 상태 레이어 `40dp`).
  - 상태 레이어 불투명도: Hover **`+8%`**, Focus **`+10%`**, Press **`+10%`**, Drag **`+16%`**.
  - 모션 지속 시간: Short `50~200ms`, Medium `250~400ms`, Long `450~600ms`, Extra-long `700~1000ms`(앰비언트 전용).
  - 인터랙티브 경계선(`outline`) 대비: **`≥ 3:1`**.
- **DO**: 커스텀 컴포넌트도 시맨틱 `on-*` 컬러 토큰에 매핑 / 한 번에 하나의 상태 레이어만 적용 / 호버 시 고도 1단계 상승 등 일관된 피드백 유지.
- **DON'T**: 장식용 `outline variant`만 사용해 인터랙티브 입력창 경계 정의 / 컨테이너 배경 역할을 텍스트/아이콘 색상에 사용.

#### 11. Microsoft Fluent 2 Design System (`fluent2.microsoft.design`)
- **검증 URL**:
  - [Layout](https://fluent2.microsoft.design/layout), [Accessibility](https://fluent2.microsoft.design/accessibility), [Elevation](https://fluent2.microsoft.design/elevation), [React Button Usage](https://fluent2.microsoft.design/components/web/react/core/button/usage), [React Text Usage](https://fluent2.microsoft.design/components/web/react/core/text/usage)
- **권위 / 유형**: Microsoft 공식 엔터프라이즈·크로스플랫폼 디자인 시스템 (Web/React, Windows, iOS, Android).
- **핵심 연구 결과**:
  - **구분선 대신 여백 활용**: 근접성 원리에 따라 구분선(Divider)보다 4px 기반 여백으로 그룹을 구분.
  - **Z-패턴 키보드 포커스 관리**: 키보드 포커스는 좌→우, 상→하 논리 순서로 이동해야 하며, 다이얼로그 종료 후 포커스가 절대 유실되어서는 안 됨.
  - **명확한 다이얼로그 마이크로카피**: 버튼 레이블은 다이얼로그 질문과 직접 호응해야 함(예: "이 파일을 삭제할까요?" → `삭제` / `취소`).
- **정량적 기준 / 수치**:
  - 글로벌 공간 단위: **`4px`** 기반 (`2, 6, 10px` 반단계 예외).
  - 최소 모바일 터치 타겟: iOS/Web **`44×44`**, Android **`48×48`**.
  - 리플로우/확대: **`400%` 줌**(`320px` 너비)까지 가로 스크롤 없음, 텍스트 **`200%`** 확대 시 잘림 없음.
  - 대비: 일반 텍스트 **`4.5:1`**, 큰 텍스트·비텍스트 UI **`3:1`**.
- **DO**: 레이아웃당 Primary 버튼 `1개`로 제한 / 마법사 단계에서 `다음`/`이전` 사용 후 마지막 단계에서 `완료`로 전환 / 확정 액션 후 확인 토스트·메시지 바 제공.
- **DON'T**: 유색 배경에 일반 회색 그림자 램프 적용 / 보조 액션에 주 액션과 동일한 시각적 무게 부여 / 헤딩 계층 건너뛰기.

#### 12. IBM Carbon Design System (`carbondesignsystem.com`)
- **검증 URL**:
  - [2x Grid Overview](https://www.carbondesignsystem.com/building-blocks/foundations/2x-grid), [2x Grid Guidelines](https://www.carbondesignsystem.com/building-blocks/foundations/2x-grid/guidelines), [Typography Type Sets](https://www.carbondesignsystem.com/building-blocks/foundations/typography/type-sets), [Color Overview](https://www.carbondesignsystem.com/building-blocks/foundations/color), [Data Table Specs](https://www.carbondesignsystem.com/building-blocks/core/components/data-table/specifications)
- **권위 / 유형**: 데이터 집약적 엔터프라이즈·클라우드 콘솔 특화 오픈소스 디자인 시스템.
- **핵심 연구 결과**:
  - **2x Grid & 키 라인(Key Lines)**: `8px` 미니 유닛의 배수/분할 구조와 수직·수평 키 라인 정렬로 고밀도 화면의 인지 부하를 대폭 절감.
  - **Productive vs. Expressive 타이포그래피**: 데이터·업무용 앱은 고정 크기·고밀도 **Productive(`-01`)** 세트를, 마케팅·에디토리얼 페이지는 반응형 유동 크기 **Expressive(`-02`)** 세트를 구분 적용.
  - **4계층 시맨틱 컬러 토큰**: 하드코딩된 Hex 대신 4단계 레이어(`base`, `layer 01~03`)와 전역 포커스 토큰(`$focus`)을 사용해 라이트/다크 전환과 접근성을 자동 보장.
- **정량적 기준 / 수치**:
  - 기본 미니 유닛: **`8px`** / 고정 크기 스케일 `8, 16, 24, 32, 48, 64, 80px` / 기본 패딩 `16px`.
  - 브레이크포인트: Small `320px`(4열), Medium `672px`(8열), Large `1056px`(16열), X-Large `1312px`(16열), Max `1584px`(16열).
  - 기본 본문 크기: Productive **`14px`** (행간 `20px`), Expressive **`16px`** (행간 `24px`).
  - 컬러 대비 경험 법칙: 팔레트 등급(10~100) 간 **`≥ 50단계 차이`** 시 대체로 WCAG AA 충족 / 데이터 시각화 요소 대비 **`≥ 3:1`**.
- **DO**: 컨텍스트 기반 컬러 토큰 사용 / 4줄 초과 본문은 좌측 정렬 + 넉넉한 행간 적용 / 텍스트 중심은 넓은 거터(`32px`), 데이터 테이블은 좁은 거터(`16px`/`1px`) 적용.
- **DON'T**: 컬러 Hex 코드 직접 하드코딩 / 고밀도 업무 앱 내부에 유동형 Expressive 제목 혼용.

#### 13. Atlassian Design System (`atlassian.design`)
- **검증 URL**:
  - [Designing Messages](https://atlassian.design/foundations/content/designing-messages), [Empty State Writing](https://atlassian.design/content/writing-guidelines/empty-state/), [Inclusive Writing](https://atlassian.design/content/inclusive-writing), [Radio Usage](https://atlassian.design/components/radio/usage), [Text Area](https://atlassian.design/components/textarea)
- **권위 / 유형**: Jira·Confluence·Trello 등 협업 SaaS UX 및 콘텐츠 디자인 전문 시스템.
- **핵심 연구 결과**:
  - **인터럽션 강도별 메시지 계층**: `Banner`(치명적 시스템 장애) > `Modal`(즉시 응답 필수) > `Section Message`(특정 영역 상단) > `Inline Message`(국소 안내) > `Flag`(하단 좌측 이벤트 확인)으로 역할을 명확히 분리.
  - **빈 상태(Empty State) vs. 초기 상태(Blank Slate)**: 사용자가 할 일을 다 마친 빈 상태와 기능을 처음 접하는 초기 상태를 구분하고, 반복적으로 비워지는 화면에서는 과도한 축하 문구를 자제.
  - **안전한 기본값과 포용적 글쓰기**: 결제·보안·개인정보 등 고위험 라디오 옵션은 절대 미리 선택해 두지 않고, 전문 용어·관용구 대신 명확하고 포용적인 평어체 사용.
- **정량적 기준 / 수치**:
  - 빈 상태(Empty State) 본문: **최대 `1~2문장`**, CTA 버튼 레이블: **`1~2단어`**.
- **DO**: 메시지 색상과 아이콘을 항상 병행 / 고위험 선택지는 미선택 또는 최저 위험 옵션 기본값 적용 / 조건 충족 시 실시간 오류 메시지 자동 해제.
- **DON'T**: 중요하지 않은 공지에 최상단 Banner 남용 / 빈 상태 제목을 본문에 그대로 반복 / 관용구·은유·특정 신체 능력을 전제한 표현 사용.

#### 14. Shopify Polaris (`shopify.dev` / Polaris)
- **검증 URL**:
  - [Migrate ActionMenu (Polaris Web Components)](https://shopify.dev/docs/apps/build/app-home/migrate-from-polaris-react/action-menu)
  - [Migrate Navigation](https://shopify.dev/docs/apps/build/app-home/migrate-from-polaris-react/navigation)
  - [Icon Component](https://shopify.dev/docs/api/checkout-ui-extensions/2027-01-rc/web-components/media-and-visuals/icon)
- **권위 / 유형**: 대규모 커머스·관리자(Admin) SaaS 환경에 최적화된 공식 디자인 시스템.
- **핵심 연구 결과**:
  - **명시적 액션 계층**: 페이지의 핵심 목적에 해당하는 주 액션(Primary)과 빈번한 보조 액션(Secondary)은 화면에 직접 노출하고, 저빈도 부가 액션만 명확한 레이블(`More actions`)이 붙은 오버플로우 메뉴로 그룹화. 파괴적 액션은 `tone="critical"`로 분리.
  - **시맨틱 상태 톤(Tone) 전달**: `success`, `warning`, `info`, `critical`, `neutral` 톤과 아이콘·텍스트 레이블을 결합해 관리자 화면의 스캔 효율을 극대화.
  - **포커스 복귀와 반응형 축소**: 메뉴 종료 시 키보드·스크린 리더 포커스가 반드시 트리거 버튼으로 복귀해야 하며, 좁은 화면에서도 핵심 액션을 기계적으로 숨기지 말고 의도적으로 재구성.
- **정량적 기준 / 수치**: 정성적 / 가이드라인 기반 (Qualitative / Guideline-based).
- **DO**: 자주 쓰는 중요 액션은 항상 노출 / 오버플로우 메뉴에 범위를 설명하는 `accessibilityLabel` 지정 / 중요 상태 배지는 메뉴 밖 화면에 직접 표시.
- **DON'T**: 모든 액션을 오버플로우 메뉴 안에 몰아넣음 / 필수 상태 정보를 메뉴 트리거 내부에 은폐.

#### 15. GOV.UK Design System (`design-system.service.gov.uk`)
- **검증 URL**:
  - [Question Pages Pattern](https://design-system.service.gov.uk/patterns/question-pages/)
  - [Validation Errors Pattern](https://design-system.service.gov.uk/patterns/validation/)
  - [Error Summary Component](https://design-system.service.gov.uk/components/error-summary/)
  - [Error Message Component](https://design-system.service.gov.uk/components/error-message/)
  - [Text Input Component](https://design-system.service.gov.uk/components/text-input/)
- **권위 / 유형**: 디지털 리터러시가 다양한 전 국민 대상 반복 사용성 테스트와 WCAG 2.2 검증을 거친 영국 정부 공식 디자인 시스템.
- **핵심 연구 결과**:
  - **"한 페이지에 하나의 질문(One Thing Per Page)"**: 복잡한 절차는 질문 단위로 분리하여 인지 부하와 오류율을 최소화. 브라우저 뒤로가기 버튼을 불신하는 사용자를 위해 명시적 `Back` 링크 제공.
  - **이중 오류 복구 패턴 (Error Summary + Inline Error)**: 검증 오류가 1개라도 발생하면 페이지 최상단(`<h1>` 위)에 `There is a problem` 오류 요약을 표시하고 **키보드 포커스를 자동 이동**시킴. 요약의 각 항목은 해당 입력창으로 점프하는 링크를 제공하며, 요약 문구와 입력창 옆 오류 문구를 **100% 동일하게 일치**시켜 인지 혼란을 방지.
  - **입력값 보존 및 구체적 안내**: 오류가 발생해도 사용자가 입력한 잘못된 값을 지우지 않고 유지하여 수정할 수 있게 함.
- **정량적 기준 / 수치**: 정성적 / 실증 패턴 기반 (WCAG 2.2 준수).
- **DO**: 레이블·힌트 텍스트를 입력창 밖에 명확히 배치 / 오류 메시지에 질문 문구를 직접 포함해 구체적 해결 방법 안내 (예: "이름을 입력하세요") / 오류 발생 시 입력값 유지.
- **DON'T**: 플레이스홀더(Placeholder)를 레이블 대신 사용 / "오류가 발생했습니다", "필수 항목입니다" 같은 모호한 일반 문구 사용.

#### 16. U.S. Web Design System / USWDS (`designsystem.digital.gov`)
- **검증 URL**:
  - [Typography](https://designsystem.digital.gov/components/typography/)
  - [Measure (Line Length)](https://designsystem.digital.gov/design-tokens/typesetting/measure/)
- **권위 / 유형**: 미국 연방정부 공식 오픈소스 디자인 시스템 (가독성·접근성·모바일 퍼스트 표준).
- **핵심 연구 결과**:
  - **가독성 중심 타이포그래피 공학**: 줄 길이(Measure)와 줄 간격(Line-height)의 균형이 장문 독해 속도와 눈의 피로도를 결정함. 줄이 길어질수록 다음 줄 시작점을 찾기 어렵기 때문에 줄 간격을 적절히 늘려야 함.
  - **서체 선택 원칙**: 인터페이스(UI 도구)에는 중립적이고 명료한 산세리프 서체가 적합하며, 장시간 연속 읽기가 필요한 장문 콘텐츠에는 가독성 중심으로 설계된 세리프 서체가 유리할 수 있음.
- **정량적 기준 / 수치**:
  - 최적 줄 길이(Measure): **`45~90자`** (장문 이상적 목표 **`66자`**; USWDS 토큰 `measure 1` = `44ex` ~ `measure 5` = `72ex`).
  - 줄 간격(Line-height): 장문 본문 **`≥ 1.5`**, 제목·짧은 UI 요소 **`1.0~1.35`**.
- **DO**: 본문은 좌측 정렬(Flush left)하고 `45~90자` 폭 제한 적용 / 텍스트 밀도가 너무 빽빽하거나 헐겁지 않은 중간 밀도 유지.
- **DON'T**: 와이드 모니터 전체 너비로 100자 이상 길게 흐르는 본문 방치 / 장문 본문에 `1.2` 이하의 좁은 줄 간격 적용.

### Part C. 접근성·웹 성능·웹 표준·윤리적 UX (8개 기관)

#### 17. W3C WAI / WCAG 2.2 (`w3.org/WAI`)
- **검증 URL**:
  - [What's New in WCAG 2.2](https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/)
  - [Understanding SC 2.5.8: Target Size (Minimum)](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
  - [Accessibility Principles](https://www.w3.org/WAI/fundamentals/accessibility-principles/)
  - [Technique G145](https://www.w3.org/WAI/WCAG22/Techniques/general/G145), [Technique G183](https://www.w3.org/WAI/WCAG22/Techniques/general/G183)
- **권위 / 유형**: 국제 웹 접근성 표준 권고안 (W3C Recommendation).
- **핵심 연구 결과**:
  - **POUR 4대 원칙**: 인지 가능(Perceivable), 운용 가능(Operable), 이해 가능(Understandable), 견고함(Robust).
  - **WCAG 2.2 핵심 신규 UX 기준**:
    - `2.4.11 Focus Not Obscured (AA)`: 키보드 포커스가 고정 헤더·쿠키 배너 등에 완전히 가려지면 안 됨.
    - `2.5.7 Dragging Movements (AA)`: 드래그 인터랙션은 반드시 단일 클릭/탭 대안 제공.
    - `2.5.8 Target Size Minimum (AA)`: 포인터 타겟 최소 `24×24 CSS px` 확보.
    - `3.2.6 Consistent Help (A)`: 도움말·채팅·연락처 위치는 모든 페이지에서 동일한 상대 순서 유지.
    - `3.3.7 Redundant Entry (A)`: 동일 프로세스 내 이미 입력한 정보는 자동 채움 또는 선택 가능해야 함.
    - `3.3.8 Accessible Authentication (AA)`: 비밀번호 암기나 퍼즐 풀기 등 인지 테스트 없이 비밀번호 관리자·복사/붙여넣기 지원.
- **정량적 기준 / 수치**:
  - 대비: 일반 텍스트 **`≥ 4.5:1`**(AAA `7:1`), 큰 텍스트·UI 그래픽·밑줄 없는 인라인 링크 구분 **`≥ 3:1`**.
  - 타겟 크기: AA **`≥ 24×24 CSS px`**, AAA **`≥ 44×44 CSS px`**.
  - 포커스 표시기(AAA): 둘레 **`≥ 2 CSS px`**, 상태 변화 대비 **`≥ 3:1`**.
  - 자동 재생 오디오 정지/제어 기준: **`> 3초`**.
- **DO**: 고정 헤더에 `scroll-padding` 적용 / 로그인 시 붙여넣기 및 패스키·비밀번호 관리자 허용 / 드래그 정렬에 위·아래 이동 버튼 병행 제공.
- **DON'T**: 비밀번호 입력창 붙여넣기 차단 / 동일 세션 내 주소·개인정보 재입력 강요 / `16×16px` 버튼을 간격 없이 밀집 배치.

#### 18. WebAIM (`webaim.org`)
- **검증 URL**:
  - [The WebAIM Million — 2026 Report](https://webaim.org/projects/million/)
  - [Screen Reader User Survey #11 Results (2026)](https://webaim.org/projects/screenreadersurvey11/)
- **권위 / 유형**: 상위 100만 개 웹사이트 자동 접근성 실측 조사 및 장기 스크린 리더 사용자 설문(`n=1,780`).
- **핵심 연구 결과**:
  - **실제 웹의 96% 오류는 단 6가지**: 2026년 기준 상위 100만 개 홈 페이지의 **`95.9%`**에서 WCAG 2 오류가 검출되었으며(페이지당 평균 `56.1개`), 전체 오류의 **`96%`**가 6개 유형(저대비, 대체 텍스트 누락, 폼 레이블 누락, 빈 링크, 빈 버튼, 문서 언어 미선언)에 집중됨.
  - **ARIA 오남용의 역설**: ARIA를 사용한 페이지가 미사용 페이지보다 평균 오류가 더 많음(`59.1개` vs. `42.0개`).
  - **스크린 리더 탐색 습관**: 사용자의 **`67.8%`**가 긴 페이지를 **헤딩(제목) 구조**로 먼저 탐색하며, **`85.6%`**가 PDF 문서에서 심각한 접근성 문제를 겪음(HTML 우선 권장).
- **정량적 기준 / 수치 (2026 WebAIM Million, `n=1,000,000`)**:
  - 저대비 텍스트: **`83.9%`** (페이지당 평균 34건)
  - 이미지 대체 텍스트 누락: **`53.1%`** (링크 이미지의 45%가 누락)
  - 폼 입력 레이블 누락: **`51.0%`** (전체 입력창의 33.1% 미표기)
  - 빈 링크: **`46.3%`** / 빈 버튼: **`30.6%`** / 문서 언어(`lang`) 누락: **`13.5%`**.
  - 헤딩 계층 건너뜀: **`41.8%`** / 모호한 링크 텍스트("여기를 클릭"): **`15.2%`**.
- **DO**: 상위 6대 접근성 오류를 최우선 차단 / 논리적 헤딩 계층(`h1→h2→h3`) 준수 / `<html lang="...">` 선언 / 아이콘 버튼에 접근 가능한 이름 부여 / PDF보다 시맨틱 HTML 제공.
- **DON'T**: 검증 없는 ARIA 속성 남발 / 접근성 오버레이 위젯에만 의존 / 저대비 회색 본문 남용.

#### 19. Deque University (`dequeuniversity.com` / `deque.com`)
- **검증 URL**:
  - [Keyboard Accessible](https://dequeuniversity.com/tips/keyboard-accessible), [Don't Use Color Alone](https://dequeuniversity.com/tips/color-to-convey-meaning), [Form Input Labels Checklist](https://dequeuniversity.com/checklists/web/form-input-labels-instructions), [Color Contrast Checklist](https://dequeuniversity.com/checklists/web/color-contrast), [Top 5 Rules of ARIA](https://www.deque.com/blog/top-5-rules-of-aria/)
- **권위 / 유형**: 접근성 자동 검증 엔진(`axe-core`) 개발사 및 엔지니어링 표준 체크리스트 제공 기관.
- **핵심 연구 결과**:
  - **ARIA 5대 철칙 ("잘못된 ARIA보다 ARIA를 안 쓰는 게 낫다")**: ① 네이티브 HTML 요소가 있으면 ARIA 사용 금지, ② 네이티브 시맨틱을 임의로 덮어쓰지 말 것(`<h2 role="tab">` 금지), ③ 모든 인터랙티브 ARIA 컨트롤은 키보드(`Enter`/`Space`)로 조작 가능해야 함, ④ 보이는 포커스 가능 요소에 `aria-hidden="true"` 또는 `role="presentation"` 금지, ⑤ 모든 인터랙티브 요소·다이얼로그는 프로그램적으로 판별 가능한 이름(Accessible Name)을 가져야 함.
  - **음성 제어 호환(Label in Name)**: 시각적 레이블 텍스트가 프로그램적 이름에 그대로 포함되어야 음성 명령 사용자가 조작 가능.
- **정량적 기준 / 수치**:
  - 텍스트 대비 `≥ 4.5:1` / 큰 텍스트·UI 경계·포커스 표시기·밑줄 없는 링크 구분 `≥ 3:1`.
  - 개인정보 입력 목적(WCAG 1.3.5) 표준: `53개` `autocomplete` 속성 정의 / 폼 시간 제한 해제·연장 또는 `≥ 20시간`.
- **DO**: `<button>`, `<input>`, `<a href>` 등 네이티브 HTML 우선 사용 / 마우스 없이 키보드만으로 전체 플로우 테스트 / 색상 신호에 텍스트·아이콘·패턴 병행.
- **DON'T**: `<div>`로 버튼/체크박스 구현 후 키보드 핸들러 누락 / `placeholder`를 유일한 레이블로 사용 / 포커스 가능한 요소에 `aria-hidden="true"` 적용.

#### 20. Google web.dev (`web.dev`)
- **검증 URL**:
  - [Web Vitals](https://web.dev/articles/vitals), [Cumulative Layout Shift (CLS)](https://web.dev/articles/cls), [Interaction to Next Paint (INP)](https://web.dev/articles/inp), [SPA & Core Web Vitals FAQ](https://web.dev/articles/vitals-spa-faq)
- **권위 / 유형**: Chrome 브라우저 팀의 실제 사용자 텔레메트리(CrUX) 기반 웹 성능·체감 UX 표준.
- **핵심 연구 결과**:
  - **3대 Core Web Vitals**: 로딩 체감(**LCP**), 상호작용 응답성(**INP** — 2024년 FID 대체), 시각적 안정성(**CLS**).
  - **시각적 안정성 보호**: 이미지 크기 미지정, 웹폰트 스왑, 상단 비동기 광고·배너 삽입으로 화면이 밀리면 사용자가 '취소' 대신 '주문 확정'을 누르는 치명적 오클릭 발생.
  - **실측 데이터(RUM) 기준**: 랩 테스트(Lighthouse) 평균값이 아니라 실제 사용자(모바일·데스크톱 분리)의 **75th 백분위수** 통과 여부가 UX 품질의 기준.
- **정량적 기준 / 수치**:
  - **LCP** Good: **`≤ 2.5초`** / **INP** Good: **`≤ 200ms`** / **CLS** Good: **`≤ 0.1`** (Poor `> 0.25`).
  - 통과 기준: 모바일·데스크톱 각각 **75th 백분위수**에서 3개 지표 모두 Good 달성.
  - 사용자 입력 후 **`500ms` 이내** 발생하는 의도된 레이아웃 이동은 CLS에서 제외.
- **DO**: 이미지·광고·비동기 영역의 가로/세로 공간 사전 예약 / 애니메이션은 `width`/`top` 대신 CSS `transform` 사용 / `prefers-reduced-motion` 존중.
- **DON'T**: 사용자 액션 없이 기존 뷰포트 상단에 동적 배너 삽입 / 렌더링을 차단하는 클라이언트 A/B 테스트 스크립트 남용.

#### 21. Smashing Magazine (`smashingmagazine.com`)
- **검증 URL**:
  - [Designing Better Error Messages UX](https://www.smashingmagazine.com/2022/08/error-messages-ux-design/)
  - [A Complete Guide To Live Validation UX](https://www.smashingmagazine.com/2022/09/inline-validation-web-forms-ux/)
  - [Best Practices For Mobile Form Design](https://www.smashingmagazine.com/2018/08/best-practices-for-mobile-form-design/)
  - [Designing For The Reading Experience](https://www.smashingmagazine.com/2013/02/designing-reading-experience/)
- **권위 / 유형**: 글로벌 실무 UX 리서치 및 복합 UI 패턴 심층 분석 전문 매체.
- **핵심 연구 결과**:
  - **오류 메시지 최적 배치**: 모바일 가상 키보드·브라우저 자동완성·화면 확대기에 가려지지 않도록 폼 오류 메시지는 입력창 아래나 우측이 아닌 **입력창 위**에 배치하는 것이 안전함. 클라이언트 검증 요약은 제출 버튼 **바로 위**에 배치(제출 버튼 아래 금지).
  - **검증 타이밍 전략**: 기본적으로 **지연 검증(Blur/Submit 시점)**을 사용하여 타이핑 중 방해를 줄이고, 비밀번호 강도·아이디 중복·글자 수 제한 등 즉각적 도움이 되는 경우에만 실시간 검증 적용.
  - **유연한 예외 허용**: 주소·전화번호처럼 국가별 예외가 많은 필드는 과도한 정규식으로 결제를 막지 말고 사용자 확인 후 통과(Override) 허용.
- **정량적 기준 / 수치**:
  - 모바일 인라인 검증 디바운스: 입력 중단 후 **`500~1,000ms`** 또는 `blur`.
  - 성인 평균 읽기 속도(예상 읽기 시간 산출): **`200~250 WPM`**.
- **DO**: 빨간 오류 색상에 아이콘 + 굵은 좌측 테두리 병행 / 확대 시 잘 보이도록 아이콘을 입력창 **좌측**에 배치 / 검증 실패 시 브라우저 `<title>`·파비콘 업데이트 / 긴 도움말은 호버 툴팁 대신 인라인 아코디언(`<details>`) 사용.
- **DON'T**: 오류 알림에 자동 사라짐 **토스트(Toast)** 사용 / 비난·사과·전문 용어("Error 0x00...", "잘못 입력하셨습니다", "유효하지 않음", "Oops", "죄송합니다") 남용 / 빈 입력창에 포커스만 주어도 즉시 오류 표시.

#### 22. A List Apart (`alistapart.com`)
- **검증 URL**:
  - [Understanding Progressive Enhancement](https://alistapart.com/article/understandingprogressiveenhancement/)
  - [Responsive Web Design](https://alistapart.com/article/responsive-web-design/)
  - [Responsive Design Won't Fix Your Content Problem](https://alistapart.com/column/responsive-design-wont-fix-your-content-problem/)
- **권위 / 유형**: 반응형 웹 디자인(RWD)과 점진적 향상(Progressive Enhancement) 패러다임을 창시한 웹 표준 저널.
- **핵심 연구 결과**:
  - **점진적 향상 (Content-Out 3계층 모델)**: ① 시맨틱 HTML 핵심 콘텐츠(모든 기기·보조기술에서 작동) → ② CSS 표현 계층 → ③ 기능 탐지(Feature Detection) 기반 비침투적 JS 인터랙션 계층 순으로 설계.
  - **반응형 웹 디자인 3대 요소**: 유동 그리드(Fluid Grids) + 유연한 이미지(Flexible Images) + CSS 미디어 쿼리(Media Queries)로 기기별 파편화 없이 단일 웹 경험을 제공.
  - **콘텐츠 구조 우선**: 반응형 CSS만으로는 비대하고 산만한 정보 구조와 콘텐츠 문제를 해결할 수 없으며, 콘텐츠 다이어트와 거버넌스가 선행되어야 함.
- **정량적 기준 / 수치**: 정성적 / 아키텍처 패러다임 기반 (Qualitative / Guideline-based).
- **DO**: CSS·JS 없이도 핵심 과업과 콘텐츠가 읽히는 시맨틱 HTML 우선 구현 / 뷰포트별 레이아웃·타이포·터치 타겟 적응형 조정 / 리디자인 시 불필요한 콘텐츠 정리 병행.
- **DON'T**: 고정 인쇄물처럼 단일 데스크톱 해상도만 가정 / 단순 본문 렌더링조차 무거운 JS에 전면 의존 / 콘텐츠 정리 없이 데스크톱 페이지를 모바일에 그대로 구겨 넣음.

#### 23. UXPA (`uxpaboston.org` / UXPA Code of Professional Conduct)
- **검증 URL**:
  - [UXPA Code of Professional Conduct](https://uxpaboston.org/about-us/code-of-conduct/)
  - [UXPA ISO Liaison (ISO 9241-11 / 9241-110)](https://smiling.club/uxpa-iso-liaison/)
- **권위 / 유형**: 국제 UX 전문가 협회(UXPA) 공식 윤리 강령 및 ISO 9241 사용성 표준 연계.
- **핵심 연구 결과**:
  - **ISO 9241-11 사용성 3대 축**: 특정 사용 맥락에서의 **효과성(Effectiveness)**, **효율성(Efficiency)**, **만족도(Satisfaction)**.
  - **UXPA 7대 전문 윤리 원칙**: ① 모두의 최선의 이익 추구, ② 정직성(적합성 과장 금지), ③ 해악 금지 및 취약계층(고령자·장애인·아동) 안전·접근성 검토, ④ 성실성과 차별 금지, ⑤ 이해충돌 회피, ⑥ 참여자 프라이버시·익명성·사전 동의 보호, ⑦ **긍정적·부정적 연구 결과와 한계를 모두 투명하게 보고**.
- **정량적 기준 / 수치**: 정성적 / 윤리·방법론 표준 (Qualitative / Guideline-based).
- **DO**: 대표성 있는 사용자·과업 선정 / 취약계층 접근성 사전 점검 / 부정적 테스트 결과와 표본 한계까지 투명 공유.
- **DON'T**: 유리한 사용성 지표만 선택적(Cherry-pick) 보고 / 과도한 보상으로 사용자 피드백 왜곡.

#### 24. Deceptive Design (`deceptive.design`)
- **검증 URL**:
  - [Deceptive Patterns Taxonomy](https://deceptive.design/)
  - [Confirmshaming](https://deceptive.design/types/confirmshaming/)
  - [Hard to Cancel (Roach Motel)](https://deceptive.design/types/hard-to-cancel/)
- **권위 / 유형**: 기만적 UI(다크 패턴) 18대 분류 체계 및 글로벌 규제·집행 사례 아카이브 (구 darkpatterns.org).
- **핵심 연구 결과**:
  - **좋은 UX의 윤리적 경계**: 단기 전환율을 높이기 위해 사용자의 인지 편향을 악용하는 기만적 UI는 장기 신뢰를 파괴하며 글로벌 법적 제재 대상이 됨.
  - **대표적 기만 패턴(안티패턴)**:
    - *감정·인지 조작*: **Confirmshaming**(거절 버튼에 죄책감 유발 문구), **가짜 희소성(Fake Scarcity)**, **가짜 긴박감(Fake Urgency)**, **가짜 사회적 증거**, **중독 설계**.
    - *비용·구독 은폐*: **숨겨진 비용(Hidden Costs)**, **숨겨진 구독(강제 자동 갱신)**, **해지 방해(Hard to Cancel / Roach Motel — 가입은 1클릭, 해지는 전화·다단계)**.
    - *인터페이스 왜곡*: **속임수 문구(Trick Wording — 이중 부정 체크박스)**, **시각적 방해(Visual Interference — 동의 버튼만 강조하고 거절 버튼 은폐)**, **반복 귀찮게 하기(Nagging)**, **사전 선택(Preselection)**.
- **정량적 기준 / 수치**: 18개 기만 패턴 분류 체계 (Qualitative / Regulatory Taxonomy).
- **DO**: 가입과 동일한 수준으로 간편한 해지 경로 제공 / 중립적이고 명확한 선택지 문구 사용 / 모든 비용·구독 조건을 결제 전 투명하게 고지.
- **DON'T**: 거절 버튼에 비꼬는 문구 삽입 / 이중 부정 체크박스로 마케팅 수신 유도 / 가입은 온라인 1클릭이면서 해지는 고객센터 전화만 허용.

### Part D. 데스크톱 GUI (Graphical User Interface) 실증 연구 및 공식 HIG (4개 기관)

#### 25. GNOME Human Interface Guidelines (`developer.gnome.org/hig`)
- **검증 URL**:
  - [Header Bars](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.gnome.org%2Fhig%2Fpatterns%2Fcontainers%2Fheader-bars.html), [Keyboard Guidelines](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.gnome.org%2Fhig%2Fguidelines%2Fkeyboard.html), [Scaling \& Adaptiveness](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.gnome.org%2Fhig%2Fguidelines%2Fadaptive.html), [Standard Keyboard Shortcuts](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.gnome.org%2Fhig%2Freference%2Fkeyboard.html), [UI Styling](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.gnome.org%2Fhig%2Fguidelines%2Fui-styling.html)
- **권위 / 유형**: Linux 데스크톱 표준(GTK 4 / Libadwaita) 공식 휴먼 인터페이스 가이드라인.
- **핵심 연구 결과**:
  - **헤더 바(Header Bar) 3축 구조**: 창 드래그·창 제어·주요 액션을 상단 바에 통합하고 `Start(신규·열기·뒤로)` / `Center(제목·뷰 전환기)` / `End(메뉴)` 3점 정렬을 유지. 컨트롤 수를 최소화해 창을 좁혀도 레이아웃이 깨지지 않게 설계.
  - **키보드 완전 대칭성**: 모든 포인터 액션은 키보드로도 수행 가능해야 하며, 표준 단축키(`Ctrl+W/Q/Z/F`, `Shift+Ctrl+<키>`로 역방향/확장)와 `Alt` 기반 접근 키(Access Keys)를 일관 적용.
  - **적응형 데스크톱 레이아웃**: 좁은 화면 우선으로 설계하고 와이드 창에서는 콘텐츠 최대 너비를 제한해 시선 이동과 줄 길이를 보호.
- **정량적 기준 / 수치**:
  - 데스크톱 최소 지원 해상도: **`1024 × 600 px`** / 모바일 컨버전트 최소 크기: **`360 × 294 px`**.
- **DO**: 헤더 바에 창 드래그 가능한 여백 확보 / 모든 주요 헤더 바 버튼에 툴팁 제공 / 한 손으로 누르기 쉬운 `Ctrl` 단축키 설계 / 와이드 화면에서 최대 너비(max-width) 컨테이너 사용.
- **DON'T**: 앱 단축키에 `Alt`(접근 키 충돌)나 `Super`(OS 예약) 바인딩 / 창을 너무 많은 작은 패널로 쪼개 적응성 파괴 / 헤더 바에 배경색이 강한 Suggested·Destructive 버튼 남발.

#### 26. KDE Human Interface Guidelines (`develop.kde.org/hig`)
- **검증 URL**:
  - [Simple by Default](https://www.google.com/search?q=https%3A%2F%2Fdevelop.kde.org%2Fhig%2Fsimple_by_default%2F), [Powerful When Needed](https://www.google.com/search?q=https%3A%2F%2Fdevelop.kde.org%2Fhig%2Fpowerful_when_needed%2F), [Layout and Navigation](https://www.google.com/search?q=https%3A%2F%2Fdevelop.kde.org%2Fhig%2Flayout_and_nav%2F), [Displaying Content](https://www.google.com/search?q=https%3A%2F%2Fdevelop.kde.org%2Fhig%2Fdisplaying_content%2F), [Getting Input](https://www.google.com/search?q=https%3A%2F%2Fdevelop.kde.org%2Fhig%2Fgetting_input%2F)
- **권위 / 유형**: KDE Plasma / Kirigami 데스크톱·모바일 공식 휴먼 인터페이스 가이드라인.
- **핵심 연구 결과**:
  - **"기본은 단순하게, 필요할 때 강력하게 (Simple by default, powerful when needed)"**: 초보자를 위해 합리적 기본값·행동 유도형 빈 상태(`PlaceholderMessage`)·인라인 편집을 기본 제공하되, 숙련자를 위한 단축키·플러그인·점진적 공개를 통해 확장성 확보.
  - **비모달 실행 취소 & 방해 최소화**: 이름 변경 같은 일상 작업에 모달 다이얼로그를 띄우지 말고 인라인 입력 사용. 파일 삭제는 영구 삭제 대신 휴지통 이동 및 비모달 Undo 알림(`PassiveNotification` / `InlineMessage`) 제공.
  - **컨텍스트 비활성화 원칙**: 현재 맥락에서 쓸 수 없는 메뉴 항목을 숨기지 말고 비활성화(Disable)하여 사용자의 공간 기억을 보호.
- **정량적 기준 / 수치**:
  - 기본 그리드 단위(`Kirigami gridUnit`): **`18 px`**.
  - 진행 표시기 임계값: **`> 1초`** 소요 작업 시 표시.
  - 내비게이션·입력 상한: 하단/상단 탭 **`≤ 5개`** (모바일 `≤ 2개`), 햄버거 메뉴 **`≤ ~15개`** (초과 시 전체 메뉴바 사용), 라디오 버튼 `≤ 3개`, 콤보박스 `≤ 10개`, 초과 시 스크롤 목록.
  - 앱 터치패드 제스처: **2손가락**까지만 허용 (3~4손가락은 OS 예약).
- **DO**: 프로젝트/파일 앱은 창 크기·위치와 세션 상태 기억 / 설정 변경 시 재시작 없이 즉시 반영 / 다크 테마 팝업에 고대비 외곽선 적용.
- **DON'T**: "고급(Advanced)"이라는 별도 페이지에 설정 몰아넣기 / 핵심 액션을 호버·우클릭 컨텍스트 메뉴·단축키에만 숨김 / 일반 사용자 대상 2단계 이상 깊은 트리 뷰(Tree View) 사용.

#### 27. Microsoft Windows App Design / WinUI 3 (`learn.microsoft.com`)
- **검증 URL**:
  - [Mica Material](https://www.google.com/search?q=https%3A%2F%2Flearn.microsoft.com%2Fen-us%2Fwindows%2Fapps%2Fdesign%2Fstyle%2Fmica), [Command Bar](https://www.google.com/search?q=https%3A%2F%2Flearn.microsoft.com%2Fen-us%2Fwindows%2Fapps%2Fdevelop%2Fui%2Fcontrols%2Fcommand-bar), [Customize the Title Bar](https://www.google.com/search?q=https%3A%2F%2Flearn.microsoft.com%2Fko-kr%2Fwindows%2Fapps%2Fdevelop%2Ftitle-bar)
- **권위 / 유형**: Windows 11 / Windows App SDK / WinUI 3 공식 데스크톱 GUI 가이드라인.
- **핵심 연구 결과**:
  - **Mica 배경과 활성 창 계층**: 배경화면을 1회 샘플링하는 고성능 재질(Mica)로 2~3단계 레이어(베이스 → 커맨딩 → 콘텐츠)를 구분하며, 비활성 창에서는 중립 단색으로 전환되어 사용자가 현재 작업 중인 활성 창을 즉각 인지하게 함. 고대비·배터리 절약 모드에서는 단색으로 자동 폴백.
  - **동적 오버플로우 커맨드 바**: 창 너비가 좁아지면 중요도가 낮은 명령부터 자동으로 `"..."` 오버플로우 메뉴로 이동. 데스크톱은 상단 배치(발견성 우선) + 아이콘 우측 레이블, 소형 터치 기기는 하단 배치(도달성 우선) 권장.
  - **일관된 수락/거절 순서**: 앱 간 전이 학습을 위해 모든 화면에서 수락(확인/예)을 좌측, 거절(취소/아니오)을 우측에 일관 배치.
- **정량적 기준 / 수치**:
  - 최소 너비(`320 epx`) 기준 커맨드바 주 명령 상한: **최대 `4개`**.
  - 커맨드바 아이콘 크기: 주 영역 **`20 × 20 px`**, 오버플로우 메뉴 **`16 × 16 px`**.
  - 인터랙티브 커스텀 타이틀바 높이: **`48 px`**.
- **DO**: 커스텀 타이틀바까지 Mica 확장 / 커맨드바 명령을 중요도 순으로 배치하고 1단어 중심 짧은 레이블 사용 / Light-dismiss(바깥 클릭 시 닫힘) 유지.
- **DON'T**: 개별 UI 요소에 Mica 직접 중복 적용 / 커맨드바에 `IsSticky="true"` 설정해 키보드 포커스·닫힘 기대 위반 / 모든 액션을 숨기는 `Hidden` 모드 남용.

#### 28. Ben Shneiderman 직접 조작 원칙 & GUI vs. CLI 실증 비교 (`ixdf.org` · `nngroup.com` · `ece.uvic.ca` · `arxiv.org` · `eecs.tufts.edu`)
- **검증 URL**:
  - [Direct Manipulation — NN/g](https://www.google.com/search?q=https%3A%2F%2Fwww.nngroup.com%2Farticles%2Fdirect-manipulation%2F)
  - [Shneiderman's Eight Golden Rules — IxDF](https://www.google.com/search?q=https%3A%2F%2Fixdf.org%2Fliterature%2Farticle%2Fshneiderman-s-eight-golden-rules-will-help-you-design-better-interfaces)
  - [Memory Recognition and Recall — NN/g](https://www.google.com/search?q=https%3A%2F%2Fwww.nngroup.com%2Farticles%2Frecognition-and-recall%2F)
  - [Powers of 10: Time Scales in UX — NN/g](https://www.google.com/search?q=https%3A%2F%2Fwww.nngroup.com%2Farticles%2Fpowers-of-10-time-scales-in-ux%2F)
  - [Effectiveness of GUI-based Symbolic Execution — ACM CHI '26](https://www.google.com/search?q=https%3A%2F%2Fwww.eecs.tufts.edu%2F%7Edvotipka%2Ffiles%2Fpapers%2FLiSESight2026.pdf)
  - [Beyond the GUI Paradigm — arXiv (2026)](https://www.google.com/search?q=https%3A%2F%2Farxiv.org%2Fhtml%2F2606.19388v1)
- **권위 / 유형**: 현대 GUI의 이론적 토대(Shneiderman 1983) 및 ACM CHI '26·arXiv 2026 실증 비교 연구.
- **핵심 연구 결과**:
  - **직접 조작(Direct Manipulation) 3대 조건**: ① 관심 대상 객체와 상태의 지속적 시각 표현, ② 복잡한 명령 구문 대신 물리적 행동(클릭·드래그·버튼), ③ 결과가 즉시 눈에 보이는 빠르고 점진적이며 **되돌릴 수 있는(Reversible)** 조작.
  - **8대 황금률**: 일관성 유지 / 숙련자용 단축키 제공 / 정보성 피드백 / 과업 완결감(Closure) 제공 / 단순한 오류 처리 / 쉬운 실행 취소(Undo) / 사용자의 내부 통제감 지원 / 단기 기억 부담 최소화(`~5개` 항목).
  - **GUI vs. CLI 실증 트레이드오프**:
    - *GUI 우위*: 메뉴·가시적 상태·검색 제안을 통해 **회상(Recall)을 인식(Recognition)으로 전환**하므로 초보자 학습 속도와 오류 진단 효율이 압도적임. 복잡한 전문가 과업(취약점 분석, CHI '26)에서도 GUI가 API 전용 대비 더 짧은 시간에 높은 정확도를 달성.
    - *CLI/단축키 우위*: GUI는 화면에 보이지 않는 객체 조작과 대량 반복 작업(예: 50개 일괄 수정)에 비효율적이며, 자동화 벤치마크(arXiv 2026)에서 CLI가 평균 **`10.7 steps`**로 GUI(`18.6 steps`)보다 훨씬 적은 단계로 과업을 완수함.
- **정량적 기준 / 수치**:
  - 직접 조작 즉각감 기준: **`≤ 100ms` (`0.1초`)** / 단기 기억 부하 한계: **`~5개` 항목**.
  - GUI vs. CLI 과업 단계 수 (2026 벤치마크): **CLI `10.7 steps` vs. GUI `18.6 steps`**.
  - 복잡 CLI/Unix 숙달 기간(NN/g): 단순 웹 과업 `~1분`, 일반 숙련 `~1년`, 복잡 CLI 심층 숙달 `~10년`.
- **DO**: 직접 조작 GUI에 숙련자용 키보드 단축키·매크로·정확한 수치 직접 입력(슬라이더 대안)을 반드시 병행 / 비활성화 컨트롤에 '왜 안 되는지' 맥락 설명 제공.
- **DON'T**: 레이블 없는 아이콘이나 단서 없는 제스처에 의존 / 대량 반복 과업을 드래그 앤 드롭으로만 강요 / 정밀 숫자 입력을 슬라이더에만 의존.

### Part E. TUI (Text-based / Terminal User Interface) & CLI UX 연구 및 표준 (6개 기관)

#### 29. Command Line Interface Guidelines (`clig.dev`)
- **검증 URL**:
  - [Command Line Interface Guidelines](https://www.google.com/search?q=https%3A%2F%2Fclig.dev%2F)
- **권위 / 유형**: 현대 UNIX·개발자 도구의 사실상 표준이 된 오픈소스 CLI/터미널 UX 가이드라인.
- **핵심 연구 결과**:
  - **인간 우선, 스크립트 친화적(Human-first, script-friendly)**: 대화형 터미널에서는 사람이 읽기 쉬운 출력을 기본 제공하되, UNIX 파이프·리다이렉션·종료 코드와 완벽히 조합 가능해야 함.
  - **위치 인자보다 명시적 플래그**: 다수의 위치 인자(Positional Args)는 순서를 외워야 하므로 플래그(`--output`, `--dry-run`, `--force`, `--quiet`, `--json`, `--no-input`)를 우선 제공.
  - **스트림별 독립 TTY 감지**: `stdout`과 `stderr`의 `isTTY`를 각각 검사하여, `stdout`을 파이프로 넘길 때도 `stderr`의 진단 메시지는 색상을 유지하고 파이프 출력은 오염시키지 않음.
  - **즉각적인 `Ctrl-C` (`SIGINT`) 반응**: 종료 신호 수신 시 정리 작업을 시작하기 전에 즉시 피드백을 출력하고 종료.
- **정량적 기준 / 수치**:
  - 종료 코드: 성공 **`0`**, 실패 **`non-zero`**.
- **DO**: 모든 옵션에 `--long-flag` 제공 / `--json`, `--no-input`, `--dry-run` 지원 / 표준 인자 파싱 라이브러리로 일관된 도움말·오타 교정 제안 제공.
- **DON'T**: 플래그 대안 없이 대화형 프롬프트 입력 강제(자동화 스크립트 멈춤 유발) / 파이프·리다이렉션 시 ANSI 색상 코드 무조건 출력 / `-h`/`--help`를 도움말 외 용도로 사용.

#### 30. NO_COLOR Standard (`no-color.org` & `reviews.llvm.org`)
- **검증 URL**:
  - [NO\_COLOR Informal Standard](https://www.google.com/search?q=https%3A%2F%2Fno-color.org%2F)
  - [LLVM Clang NO\_COLOR Implementation (D152285)](https://www.google.com/search?q=https%3A%2F%2Freviews.llvm.org%2FD152285)
- **권위 / 유형**: 크로스-에코시스템 터미널 색상 비활성화 사실상 표준 및 LLVM 프로덕션 구현 명세.
- **핵심 연구 결과**:
  - **정확한 환경변수 판별 규칙**: `NO_COLOR` 환경변수가 존재하고 **비어있지 않은 문자열**이면 값의 내용(`NO_COLOR=0` 포함)과 무관하게 기본 ANSI 색상을 비활성화. 빈 문자열(`NO_COLOR=""`)은 무시.
  - **우선순위 및 적용 범위**: 사용자 설정 파일과 명시적 CLI 플래그(`--color=always`)가 `NO_COLOR`보다 우선함. 또한 `NO_COLOR`는 **색상만** 끄며 굵게(Bold)·밑줄(Underline)·반전(Reverse video) 같은 비색상 텍스트 서식은 유지 가능.
- **정량적 기준 / 수치**:
  - 판별 조건: `no_color != NULL && no_color[0] != '\0'` (길이 `≥ 1 byte`).
- **DO**: `NO_COLOR` → 명시적 CLI 플래그/`CLICOLOR_FORCE` → `isatty()` 순으로 색상 출력 결정 / 색상 없이도 굵기·밑줄·기호로 정보 계층 유지.
- **DON'T**: `NO_COLOR=0`이나 `NO_COLOR=false`를 "색상 켜기"로 오파싱 / `NO_COLOR` 설정 시 볼드·밑줄 같은 구조적 강조까지 모두 제거.

#### 31. GitHub TUIKit Foundations (`github.com/github/TUIKit`)
- **검증 URL**:
  - [GitHub TUIKit Foundations](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fgithub%2FTUIKit%2Fblob%2Fmain%2Fdocs%2Ffoundations.md)
- **권위 / 유형**: GitHub 공식 프로덕션 TUI 설계·엔지니어링 파운데이션 가이드.
- **핵심 연구 결과**:
  - **4단계 색상 우아한 저하(Graceful Degradation)**: Truecolor(24-bit) → 256색 → 16색 ANSI → 무색(`NO_COLOR`/파이프)으로 자동 저하되며, 고정 RGB 대신 사용자의 Base16 터미널 테마를 존중.
  - **터미널 접근성과 유니코드 안전성**: 스크린 리더(VoiceOver·NVDA·JAWS) 감지 시 장식용 ASCII 아트·박스 괘선·스피너 애니메이션을 숨기고 텍스트 대체문 제공. 터미널 간 폭 불일치가 잦은 Nerd Fonts·복합 이모지(ZWJ)에 핵심 UI를 의존하지 말고 ASCII 폴백(`✓→*`, `✗→x`, `→→>`) 제공.
  - **버퍼·모드 위생 및 점진적 `Ctrl+C`**: 풀스크린 TUI는 Alternate Screen Buffer를 사용하되, 종료·크래시·`Ctrl+Z` 시 반드시 Raw 모드와 버퍼를 원복. `Ctrl+C`는 안쪽 작업(실행 중인 명령 → 열린 다이얼로그 → 입력 초기화 → 앱 종료)부터 단계적으로 취소.
  - **터미널 레이아웃 안정성(Terminal CLS 방지)**: 고정 너비 접두 열(`4자`)과 고정 푸터·배치 상태 갱신으로 화면 깜빡임과 밀림을 방지. `SSH_TTY`/`SSH_CONNECTION` 감지 시 애니메이션 스로틀링.
- **정량적 기준 / 수치**:
  - 초기 피드백 출력: **`≤ 100ms`** / 프레임 예산: **`60 FPS (~16ms)`** (저사양 `30 FPS`, 유휴 시 **`0 FPS`**).
  - APCA 대비 (60+ 테마 검증): 본문 **`Lc ≥ 30`**, 장식 요소 **`Lc ≥ 15`**.
  - 반응형 터미널 너비 분기: Compact **`< 80 cols`**, Narrow **`80~119 cols`**, Wide **`≥ 120 cols`**.
  - 레이아웃 간격: 상태 아이콘용 고정 **`4자`** 접두 열, 중첩 들여쓰기 **`1~2자`**.
- **DO**: 하단 `HintBar`에 현재 사용 가능한 단축키 상시 노출 / 방향키·`j`/`k`·`Ctrl+N`/`P` 탐색 지원 / 라이트·다크 터미널 테마 모두 검증 / 동일 프레임 중복 출력 생략.
- **DON'T**: 터미널 지원이 불안정한 `SGR 2`(dim)·`SGR 9`(취소선) 의존 / `80` 또는 `120`컬럼 고정 가정 / 크래시 시 Raw 모드나 Alt-Screen 방치 / CLI 플래그에 비밀 키(Secret) 전달.

#### 32. Ratatui & Textual Modern TUI Frameworks (`ratatui.rs` & `textual.textualize.io`)
- **검증 URL**:
  - [Ratatui Rendering Concepts](https://www.google.com/search?q=https%3A%2F%2Fratatui.rs%2Fconcepts%2Frendering%2F), [Ratatui Elm Architecture](https://www.google.com/search?q=https%3A%2F%2Fratatui.rs%2Fconcepts%2Fapplication-patterns%2Fthe-elm-architecture%2F), [Ratatui Inline Viewport](https://www.google.com/search?q=https%3A%2F%2Fratatui.rs%2Fexamples%2Fapps%2Finline%2F), [Textual Events Guide](https://www.google.com/search?q=https%3A%2F%2Ftextual.textualize.io%2Fguide%2Fevents%2F)
- **권위 / 유형**: 현대 TUI 생태계 양대 프레임워크(Rust `Ratatui`, Python `Textual`) 공식 아키텍처·UX 문서.
- **핵심 연구 결과**:
  - **즉시 모드 셀 디핑(Immediate Mode — Ratatui)**: 매 프레임 상태로부터 가상 버퍼를 그린 뒤 이전 버퍼와 비교해 **변경된 셀(Cell)만** 터미널로 전송하여 깜빡임을 제거하고 위젯 상태 불일치를 원천 차단.
  - **보유 모드 비동기 메시지 큐(Retained Mode — Textual)**: DOM 유사 위젯 트리가 `asyncio.Task` 메시지 큐로 이벤트를 처리해 입력 유실을 방지. 텍스트 입력창에 포커스된 상태에서는 이벤트 버블링(Bubbling)을 차단해 타이핑 문자가 전역 단축키를 오발동하지 않도록 보호.
  - **비차단(Non-blocking) 이벤트 루프와 리사이즈**: 동기 I/O가 렌더 스레드를 막으면 TUI 전체가 멈추므로 비동기 채널로 `Key`, `Mouse`, `Resize(u16, u16)` 이벤트를 분리 처리하고 선언적 제약(`Length`/`Percentage`)으로 리사이즈에 즉각 대응.
- **정량적 기준 / 수치**: 정성적 / 아키텍처 기준 (셀 단위 차분 렌더링, 비동기 이벤트 분리).
- **DO**: 변경된 셀만 차분 렌더링 / 무거운 I/O는 렌더 루프에서 비동기 분리 / `Resize` 이벤트 명시 처리 / 텍스트 입력 중 전역 단축키 버블링 차단 / 키보드 우선 + 선택적 마우스 지원.
- **DON'T**: 매 업데이트마다 터미널 전체 재출력 / 렌더 스레드에서 동기 네트워크·파일 I/O 실행 / 입력창 타이핑 중 `q` 같은 전역 종료 단축키 오발동 허용.

#### 33. GNU Coding Standards & POSIX Utility Conventions (`gnu.org` & `pubs.opengroup.org`)
- **검증 URL**:
  - [GNU Command-Line Interfaces (Sec 4.8)](https://www.google.com/search?q=https%3A%2F%2Fwww.gnu.org%2Fprep%2Fstandards%2Fhtml_node%2FCommand_002dLine-Interfaces.html)
  - [POSIX.1-2017 Utility Conventions (Chap 12)](https://www.google.com/search?q=https%3A%2F%2Fpubs.opengroup.org%2Fonlinepubs%2F9699919799%2Fbasedefs%2FV1_chap12.html)
  - [POSIX.1-2024 Shell Command Language (Exit Status)](https://www.google.com/search?q=https%3A%2F%2Fpubs.opengroup.org%2Fonlinepubs%2F9699919799.2024edition%2Futilities%2FV3_chap02.html)
- **권위 / 유형**: IEEE / The Open Group 국제 컴퓨팅 표준(POSIX) 및 GNU 공식 코딩 표준.
- **핵심 연구 결과**:
  - **예측 가능한 표준 옵션 규칙**: 모든 프로그램은 `--help`, `--version` 및 옵션 종료 구분자 `--`(이후 `-`로 시작하는 파일명 안전 처리)를 지원. 일반 위치 인자는 입력 파일로 취급하고 출력 파일은 `-o`/`--output`으로 명시.
  - **POSIX 14대 구문 가이드라인**: 단일 문자 옵션 묶음(`-la`) 지원, 옵션 인자 생략 불가(모호성 방지), `-` 피연산자는 표준 입력(`stdin`)/출력(`stdout`) 의미로 예약, 대화형 프롬프트와 오류 진단은 `stderr`로 분리 출력.
- **정량적 기준 / 수치**:
  - 유틸리티 이름 권장 길이: **`2~9자`** (소문자·숫자).
  - 표준 종료 코드: **`0`**(성공), **`126`**(명령 존재하나 실행 불가), **`non-zero`**(오류).
  - 숫자 인자 범위: 32비트 부호 정수(`0 ~ 2,147,483,647`); 범위 초과 시 "syntax error" 대신 "out of supported range" 명시.
- **DO**: `--help`, `--version`, `--`, `-`(stdin/stdout) 표준 준수 / 오류와 프롬프트는 `stderr` 출력 / 일관된 종료 코드 반환.
- **DON'T**: 다중 숫자 옵션 정의 / `-W`를 벤더 확장 외 용도로 사용 / 숫자 범위 초과 오류를 구문 오류로 오표기.

#### 34. TUI/CLI vs. GUI 실증 사용성 및 가속기(Accelerators) 연구 (`pmc.ncbi.nlm.nih.gov` & `nngroup.com`)
- **검증 URL**:
  - [Comparing Response Time, Errors, and Satisfaction Between Text-based and Graphical User Interfaces (Staggers \& Kobus, JAMIA 2000)](https://www.google.com/search?q=https%3A%2F%2Fpmc.ncbi.nlm.nih.gov%2Farticles%2FPMC61470%2F)
  - [UI Accelerators: Heuristic #7 — NN/g (Oct 2024)](https://www.google.com/search?q=https%3A%2F%2Fwww.nngroup.com%2Farticles%2Fui-accelerators%2F)
- **권위 / 유형**: 동료 심사 무작위 교차 반복측정 임상 실험(`N=98`, 각 40개 과업, *JAMIA*) 및 NN/g 사용성 휴리스틱 #7 연구.
- **핵심 연구 결과**:
  - **비개선 텍스트 UI의 한계 (Staggers & Kobus, 2000)**: 발견 가능성이 낮고 명령어 회상과 긴 스크롤에 의존하는 구형 텍스트 인터페이스는 재설계된 GUI 대비 속도가 약 2배 느리고, 연습 후에도 **오류율이 6.1배** 높으며, 특히 복잡한 생성 과업에서 오류가 집중됨.
  - **숙련자의 키보드 선호와 가속기 해법**: 반면 숙련된 텍스트 시스템 사용자는 **키보드에서 손을 떼어 마우스로 옮기는 것을 강하게 싫어함**. NN/g(2024)는 명시적 UI만으로는 효율성 정체기(Plateau)에 도달하므로, 초보자를 압도하지 않는 **점진적 단축키 공개(메뉴 우측 인라인 표기, 맥락형 힌트, 치트시트)**와 실행 취소 안전망을 결합해야 초보자·숙련자 모두를 만족시킨다고 결론지음.
- **정량적 기준 / 수치 (Staggers & Kobus 2000, `N=98`)**:
  - 평균 응답 시간: 텍스트 **`59.51s`** vs. GUI **`32.51s`** (연습 후 4블록: `49.71s` vs. `29.49s`, `P < 0.0001`).
  - 과업당 평균 오류율: 텍스트 **`2.34회`** vs. GUI **`0.36회`** (연습 후 4블록: `1.77회` vs. `0.29회` — **`6.1배` 격차**, `P < 0.001`).
  - QUIS 만족도(1~8점): 전체 반응 텍스트 **`3.81`** vs. GUI **`7.59`** (`P < 0.0001`); 학습성 `4.59` vs. `7.58`.
  - 참고 인용 벤치마크(Temple, Barker & Sloane 1990, `N=120`): GUI 정확도 `91%` vs. 텍스트 `74%`.
- **DO**: TUI 설계 시 상시 `HintBar`·퍼지 검색·인라인 단축키 표기로 회상 부담 제거 / GUI에서도 숙련자가 마우스 없이 핵심 과업을 처리할 수 있는 키보드 가속기 제공 / 파괴적 단축키에 실행 취소·확인 안전망 결합.
- **DON'T**: 안내 없는 단일 문자 명령어 암기 강요 / 첫 실행 시 모든 단축키를 한꺼번에 쏟아냄 / OS·터미널 기본 단축키(복사·붙여넣기·`Ctrl+C`) 덮어쓰기.

## 4. AI UI/UX · GUI · TUI 자동 감사 체크리스트 (Machine-Readable Evaluation Rubric)

AI가 웹·모바일 UI, 데스크톱 GUI, 터미널 TUI/CLI의 스크린샷, 와이어프레임, 코드, 또는 기획서를 검토할 때 아래 항목을 `PASS / WARN / FAIL`로 판정하는 실행 기준입니다.

- **[사용성 & 인지 부하]**
  - [ ] 현재 화면에서 핵심 Primary CTA 버튼이 `1개`(최대 2개)로 명확히 구분되는가? (Apple HIG, Fluent 2, LukeW)
  - [ ] 선택지·메뉴 구조가 불필요하게 분산되지 않고, 점진적 공개 깊이가 `2단계` 이내인가? (NN/g, Hick's Law)
  - [ ] 사용자가 이전 화면의 정보를 외워야(Recall) 하지 않고 현재 화면에서 인식(Recognition)할 수 있는가? (NN/g, Shneiderman)
  - [ ] `0.4s` 이상 소요되는 작업에 스켈레톤 UI·진행 피드백이 있으며, `1.0s` 초과 시 진행 표시기, `10s` 초과 시 진행률과 취소 버튼이 있는가? (NN/g, Laws of UX, LukeW, KDE HIG)
- **[시각적 계층 & 타이포그래피]**
  - [ ] 첫 화면(Above-the-Fold)이 `50ms` 내에 목적과 신뢰감을 전달하며 자동 회전 슬라이더를 피했는가? (CXL, Stanford)
  - [ ] 본문 한 줄 길이가 `45~90자`(권장 66자), 줄 간격이 `≥ 1.5`이며 좌측 정렬되어 있는가? (USWDS, IBM Carbon)
  - [ ] 구분선 남발 대신 `4px` 또는 `8px` 기반 여백(근접성)과 일관된 정렬 축으로 그룹을 구분했는가? (Fluent 2, IBM Carbon, Gestalt)
- **[폼 & 오류 복구]**
  - [ ] 모든 입력창에 `placeholder`가 아닌 영구적인 외부 `<label>`이 연결되어 있는가? (GOV.UK, Deque, WebAIM)
  - [ ] 체크아웃·핵심 폼의 입력 필드가 최소화(`7~8개` 필드 권장)되어 있으며 게스트 진행과 총액 사전 공개를 지원하는가? (Baymard)
  - [ ] 유효성 검사가 타이핑 중 방해하지 않고(`blur` 또는 `500~1000ms`), 수정 즉시 오류를 지우며, 오류 메시지가 입력창 위/상단 요약에 구체적 해결책과 함께 표시되는가? (Baymard, GOV.UK, Smashing)
  - [ ] 오류 알림을 사라지는 토스트(Toast)에만 의존하지 않고 사용자 입력값을 보존하는가? (Smashing, GOV.UK)
- **[접근성 & 성능]**
  - [ ] 일반 텍스트 대비 `≥ 4.5:1`, 큰 텍스트·아이콘·경계선·포커스 링 대비 `≥ 3:1`을 충족하는가? (W3C WAI, WebAIM, Deque)
  - [ ] 터치/클릭 타겟이 웹 최소 `24×24px`(모바일 `44×44pt` / `48×48dp`) 이상인가? (W3C WAI, Apple HIG, Material 3)
  - [ ] 색상만으로 상태(오류/성공/필수)를 전달하지 않고 아이콘·텍스트를 병행하는가? (W3C WAI, Deque, Atlassian)
  - [ ] 키보드만으로 모든 기능을 조작할 수 있고, 포커스가 고정 헤더 등에 가려지지 않으며, 네이티브 HTML과 논리적 헤딩(`h1→h2→h3`)을 지켰는가? (W3C WAI, Deque, WebAIM)
  - [ ] 성능 목표가 `LCP ≤ 2.5s`, `INP ≤ 200ms`, `CLS ≤ 0.1` 기준에 부합하도록 이미지 크기 예약 및 `transform` 애니메이션을 적용했는가? (Google web.dev)
- **[데스크톱 GUI]**
  - [ ] 직접 조작(클릭·드래그) 피드백이 `≤ 100ms`이며, 일상 작업에 모달 남용 대신 인라인 편집과 실행 취소(Undo) 안전망이 있는가? (Shneiderman, KDE HIG)
  - [ ] 모든 포인터 액션에 대응하는 키보드 단축키(가속기)가 제공되며, OS 예약 키(`Super`/`Meta`)와 충돌하지 않는가? (GNOME HIG, KDE HIG, NN/g)
  - [ ] 창 리사이즈(`1024×600px` 등) 시 커맨드바 동적 오버플로우 및 최대 콘텐츠 너비가 유지되며, 비활성 창 상태가 시각적으로 구분되는가? (GNOME HIG, Windows WinUI)
- **[TUI / CLI 터미널 UX]**
  - [ ] 초기 피드백이 `≤ 100ms` 내에 출력되며, `stdout`/`stderr` 각각의 `isTTY` 감지와 `NO_COLOR`(비어있지 않을 시 색 비활성화)를 준수하는가? (clig.dev, NO_COLOR, GitHub TUIKit)
  - [ ] 색상 외 기호·텍스트 레이블·ASCII 폴백(`✓→*`, `✗→x`)과 하단 `HintBar`(주요 단축키 상시 안내)를 제공하여 회상 부담을 줄였는가? (GitHub TUIKit, Staggers & Kobus)
  - [ ] 터미널 너비 분기(`<80` / `80~119` / `≥120 cols`)와 `Resize` 이벤트에 대응하고, 비동기 렌더 루프·셀 차분 렌더링을 적용했는가? (GitHub TUIKit, Ratatui, Textual)
  - [ ] `--help`, `--version`, `--`, 표준 종료 코드(`0`/`non-zero`), 점진적 `Ctrl+C` 종료, 크래시 시 Raw 모드·Alt-Screen 원복을 보장하는가? (GNU, POSIX, clig.dev, GitHub TUIKit)
- **[윤리 & 신뢰]**
  - [ ] Confirmshaming, 숨겨진 비용, 사전 선택, 해지 방해(Roach Motel) 등 기만적 UI(다크 패턴)가 전혀 없는가? (Deceptive Design, UXPA, Stanford)