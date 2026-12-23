# New strategy → dedicated analysis session

When the user says they want to build a new strategy, the integration session:

1. Listens first. Get the signal idea, horizon, universe, weighting and neutralization before
   doing anything. Ask only what is needed to name the strategy and write the first expression.
2. Picks a short name (Korean title for the session, ASCII slug for the branch), e.g.
   title `전략 분석: <이름>`, branch `claude/analysis-<slug>`, note `research/<slug>.md`.
3. Creates an independent cloud session (`create_session`) from the integration branch with the
   prompt below, then tells the user the session title. The analysis itself happens there.
4. Later merges that branch into the integration branch when the user asks.

## Prompt template

```
이 세션은 **<전략 이름>** 전용 분석 세션입니다. 신호 아이디어: <사용자 설명 요약>.
사용자가 이 전략의 설계, 백테스트, 후속 질문을 하는 세션이므로, 아래 준비를 마친 뒤 첫 백테스트
계획을 제안하고 지시를 기다리세요.

컨텍스트:
- Rust 워크스페이스. `crates/wq-backtest`(BRAIN 스타일 횡단면 알파 백테스터, `wq-bt`)와
  `crates/lighter-engine`(Lighter perp DEX, `lighter-cli`). `CLAUDE.md`와 `README.md`를 먼저 읽으세요.
- 기존 전략 노트(`research/*.md`)와 `.claude/skills/wq-report` 스킬(차트 페이지: `--intro`,
  `--table`, `--note`, 수수료 0/1/2bps)을 참고하세요. 이 전략의 노트는 `research/<slug>.md`에 새로 만드세요.
- 연산자 목록은 `wq-bt ops`. 외부 시계열(IV, 펀딩 등)은 `--aux name=path`로 필드로 넣을 수 있다(README 참고). 새 연산자가 필요하면 직접 추가하지 말고 통합 세션에 요청하세요
  (엔진 코드와 공용 툴링은 통합 세션 소유).

데이터(새 컨테이너에는 없음; 스냅샷 복원이 먼저, Lighter 다운로드는 최신 봉 보충에만):
cargo build --release -p lighter-engine -p wq-backtest
tools/fetch-data.sh --update     # data 브랜치에서 data/crypto30_long(1h, 26개월+)과 data/crypto30_5m(5m, 180일) 복원 후 최신 봉까지 이어받기(수십 초 + 1~2분)
(`data/`는 git-ignored. 스냅샷을 처음부터 다시 받을 필요는 없다. 전체 재다운로드는
`lighter-cli candles-universe --symbols ... --resolution 1h --days 800 --fallback binance --out-dir ...`이며 수십 분 걸린다.
WebSocket은 샌드박스에서 막혀 있으니 REST만. data 브랜치에는 푸시하지 말 것: 스냅샷 갱신은 통합 세션이 한다.)

규칙: look-ahead 금지(신호 t는 t+1 수익). 비용 후 Sharpe는 pnl.csv를 UTC 일 단위로 합산하고
봉별 turnover×bps/1e4×book을 뺀 값. 기본 설정은 delay 0, decay 0, market neutral, truncation 0.1,
book 1,000,000. 노트를 갱신하면 커밋하고 이 세션의 브랜치로 푸시. 답변은 한국어, 표는 간결하게.

첫 턴: CLAUDE.md, README, 기존 노트 중 가장 가까운 것, wq-report 스킬을 읽고, 빌드와 데이터
다운로드를 시작한 뒤, 신호 표현식 초안과 첫 테스트 계획(변형 2~3개)을 5줄 이내로 제안하고 지시를 기다리세요.
```
