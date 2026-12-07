# Rust vs Python 보험 청구 처리기 (스터디 라이브 데모)

## 이 앱이 하는 일

- 보험 청구 목록(CSV)을 받아 한 건씩 **지급, 반려, 정밀 심사, 오류**로 나누고, 건수와 지급 총액을 셉니다.
- CSV 한 줄은 청구번호, 상품, 금액(원), 접수일, 서류 상태입니다. 예: `CLM00000001,자동차,974940,2026-04-25,완료`
- 규칙 네 개를 위에서부터 차례로 봅니다:
  1. 줄이 깨졌으면 오류
  2. 서류가 누락이면 반려
  3. 금액이 상품별 기준(실손 300만, 자동차 2,000만, 상해 1,000만, 화재 5,000만 원)을 넘으면 정밀 심사
  4. 나머지는 지급
- 같은 일을 Rust와 Python이 똑같이 하고, 결과도 똑같습니다(아래 `RESULT` 줄).
- 대시보드 맨 위 "이 앱이 하는 일" 칸에 같은 내용이 나옵니다. 대시보드에서 `v`를 누르면 데이터 보기에서 줄마다 판정과 이유를 봅니다.

## 이 데모로 보는 것

Python을 조금 아는 Rust 입문자를 위한 데모입니다. 같은 보험 청구 처리기를 Rust와 Python으로 한 벌씩 만들었습니다. 2주차까지 배운 **소유권과 이동**(값마다 주인이 하나이고, 함수에 넘기면 주인이 바뀌는 규칙)이 실제 프로그램에서 어떤 실수를 막아 주는지 봅니다. 스레드(동시에 도는 작업 흐름)를 늘렸을 때 두 언어가 어떻게 다른지도 봅니다.

- 앱 안의 튜토리얼(대시보드에서 `t`)이 이 앱에 실제로 쓰인 **Rust 개념 14가지**를 한 단계에 하나씩 보여 줍니다. 단계마다 다음을 봅니다:
  - 같은 실수를 Rust와 Python에서 하면: 언제 알게 되나(컴파일 때, 실행 중, 모른 채 지나감), 누가 막아 주나(컴파일러, 사람, 테스트)
  - 청구 한 건의 실제 값
  - Rust 코드(왼쪽)와 Python 코드(오른쪽). 대응하는 줄은 같은 높이에 두고, 차이 나는 줄은 ▶ 표시와 노란 글자로 강조
  - `x`: 이 개념을 어기면 생기는 일. 왼쪽에 Rust 컴파일 에러, 오른쪽에 Python 실행 결과(둘 다 실제 출력)
- 장별 문서는 `tutorial/`에 있습니다.
- 라이브 데모 장면 4개는 플래그 하나로 켭니다. 대본은 `demo/`에 있습니다.
- `sh demo/start.sh` 하나로 발표 화면을 띄웁니다. 왼쪽은 앱, 오른쪽 위는 bacon(저장할 때마다 컴파일러 검사를 돌리는 도구), 오른쪽 아래는 조작용 셸입니다. 앱에서 `b`를 누르면 hyperfine(명령의 실행 시간을 재는 도구)으로 속도를 재고 막대로 그립니다.
- 두 구현은 같은 입력에서 집계 결과(상태별 건수, 지급 총액, 오류 종류별 건수)가 **정확히 같습니다**. 금액은 원 단위 정수로만 다룹니다.

## 준비물

- Rust: rustc, cargo 1.96.1에서 확인. 의존 crate(Rust 라이브러리 묶음)는 `ratatui` 하나입니다(crossterm 백엔드만 켬).
- Python: 3.14.6에서 확인. **표준 라이브러리만** 씁니다(화면은 `curses`). pip 설치가 필요 없습니다.
- 터미널: 앱만 띄울 때는 가로 100칸, 세로 30줄 이상. `demo/start.sh` 발표 화면은 가로 160칸, 세로 45줄 이상(160x45와 200x55에서 확인).
- 발표 화면용(선택): tmux(터미널 한 창을 여러 칸으로 나누는 도구, 3.6a에서 확인), bacon(3.26.0), hyperfine(2.0.0). hyperfine이 없으면 앱이 자체 측정으로 대신하고, bacon이 없으면 그 칸에 안내만 나옵니다.

## 빠르게 시작하기

```sh
# 1. 데이터 만들기: 시드 42, 1,000,000건 (깨진 줄 약 0.1% 포함) -> data/claims.csv
python3 -I data/gen.py

# 2. Rust 빌드
(cd rust && cargo build --release)
#    빌드 결과 위치: rust/target/release/claims
#    CARGO_TARGET_DIR를 바꿨다면 $CARGO_TARGET_DIR/release/claims

# 3. 실행 (두 구현의 명령 구조가 같다)
rust/target/release/claims bench data/claims.csv --threads 4
python3 -I python/app.py bench data/claims.csv --threads 4
```

## 명령

| 명령 | 하는 일 |
|---|---|
| `run <csv> --threads N` | 대시보드. 이 앱이 하는 일(세로 40줄 이상일 때), 진행 막대, 초당 처리 건수, 상태별 건수, 지급 총액, 스레드별 처리량, 최근 오류, 안내 패널. `v`로 데이터 보기 |
| `tutorial <csv> --threads N` | Rust 개념 튜토리얼(14단계)부터 엶. `run --guide`도 같음. `run` 대시보드에서 `t`를 눌러도 같은 튜토리얼이 열림. 튜토리얼은 처리를 실행하지 않는 설명 화면이고, 끝나면 대시보드로 감 |
| `bench <csv> --threads N` | 화면 없이 결과와 측정값(읽기 시간, 처리 시간, 초당 처리 건수, 최대 메모리)만 출력 |
| (Rust `run`/`tutorial` 안에서 `b`) | 속도 측정 화면. hyperfine으로 두 구현 x 스레드 1/4/8을 재고 평균, 흔들림 폭, "Rust가 몇 배"를 보여 줌. `Tab`으로 대시보드와 오감 |

- Rust: `rust/target/release/claims <명령> ...`
- Python: `python3 -I python/app.py <명령> ...`
- `--threads`를 빼면 4입니다.
- 키(화면 맨 아래 줄에 지금 쓸 수 있는 키만 나옵니다. 예: `r 다시 실행 | v 데이터 보기 | b 속도 측정 | t 튜토리얼 | q/Esc 끝내기`):

  | 키 | 대시보드 | 튜토리얼 | 데이터 보기 |
  |---|---|---|---|
  | `v` | 데이터 보기 열기 | | 대시보드로 돌아가기 |
  | `t` | 튜토리얼 열기(목차부터) | 대시보드로 돌아가기 | |
  | `Esc` | 끝내기 | 대시보드로 돌아가기 | 대시보드로 돌아가기 (줄 번호를 치는 중이면 입력만 그만) |
  | `q` | 끝내기 | 끝내기 | 끝내기 |
  | `Enter`(또는 `Space`, `→`) | | 다음 단계 (14단계 다음은 대시보드) | |
  | `←` | | 이전 단계 | |
  | `1`~`9` | | 그 단계로 바로. 10~14단계는 두 숫자를 1초 안에 (`1` `2` → 12단계) | |
  | `x` | | 직접 해 보기: 이 개념을 어기면 생기는 일. 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과(미리 실행해 저장한 실제 출력). 다시 누르면 코드로 | |
  | `↑`/`↓`, `PgUp`/`PgDn`, `Home`/`End` | | | 한 줄, 한 화면, 맨 앞/맨 끝으로 |
  | `g` 숫자 `Enter` | | | 그 파일 줄 번호로 (머리줄이 1번 줄. 예: `g` `9804` `Enter`) |
  | `f` | | | 걸러 보기: 전체 → 지급 → 반려 → 정밀 심사 → 오류 → 전체 |
  | `c` | | | 튜토리얼에서 따라가는 청구 `CLM00000009`로 (걸러 보기를 풂). 표에서 `*` 표시 |
  | `r` | 처리가 끝난 뒤 다시 실행 | | |
  | `b`, `Tab` (Rust 화면만) | 속도 측정, 화면 전환 (`Tab`은 95칸 메뉴 줄에는 안 나옴) | | |

  데이터 보기는 줄마다 줄 번호, 청구번호, 상품, 금액, 접수일, 서류, **판정**, **이유**를 판정별 색으로 보여 줍니다. 깨진 줄은 원문을 그대로 보여 줍니다. 판정과 이유는 앱의 실제 처리 함수(`parse_line`, `process_claim`)를 불러서 만듭니다. 뷰어용 규칙을 따로 짜지 않았습니다. 처음에는 화면에 보이는 줄만 판정하고, `f`를 처음 누를 때 전체 줄을 한 번 판정합니다(시간은 아래 "측정 요약"). 아래 "고른 줄" 칸에 원문과 이유 전체가 나옵니다(표의 이유 칸은 95칸에서 끝이 잘림).

  튜토리얼에서 대시보드로 돌아오면 원래 대시보드 결과가 그대로 있습니다. `tutorial` 명령으로 시작했다면 돌아올 때 대시보드 처리를 새로 시작합니다.
- Rust 화면의 추가 옵션: `--measure-out 폴더`(측정 결과 JSON, 기본은 임시 폴더 아래 `claims-measure`), `--bacon-file 파일`(기본 `rust/.bacon-locations`), `--python-app 파일`(기본 `python/app.py`). 기본값은 저장소 맨 위 폴더에서 실행한다고 보고 정했습니다.
- Rust 화면 아래쪽 "컴파일러 상태" 칸은 bacon이 내보낸 `rust/.bacon-locations`를 읽어 에러 수와 위치를 보여 줍니다(아래 "발표 화면" 절).

`bench` 마지막의 `RESULT` 줄이 두 구현에서 같으면 집계 결과가 같다는 뜻입니다.

```sh
rust/target/release/claims bench data/claims.csv | grep RESULT
python3 -I python/app.py bench data/claims.csv | grep RESULT
```

이 컴퓨터에서 시드 42, 100만 건의 결과(두 구현 같음):

```text
RESULT lines=1000000 paid=905190 paid_total=2019151726820 rejected=79754 review=14092 errors=408/0/137/280/139/0
```

## 처리 규칙

청구 한 줄: `claim_id,product,amount,received_date,docs` (청구번호, 상품, 금액(원), 접수일, 서류 상태)

1. 줄이 깨졌으면 **오류**로 셉니다(필드 수, 빈 청구번호, 모르는 상품, 금액 형식, 날짜 형식, 모르는 서류 상태).
2. 서류가 `누락`이면 **반려**.
3. 금액이 상품별 기준(실손 300만, 자동차 2,000만, 상해 1,000만, 화재 5,000만 원)을 넘으면 **정밀 심사**.
4. 나머지는 **지급**.

## 발표 화면 (tmux + bacon + hyperfine)

```sh
sh demo/start.sh                 # data/claims.csv를 쓰고, 없으면 만든다. 이미 떠 있으면 그 화면에 붙는다
sh demo/start.sh -r              # 떠 있던 화면을 닫고 새로 띄운다 (코드를 고친 뒤)
sh demo/stop.sh                  # 발표 화면 닫기
sh demo/start.sh 다른.csv         # 다른 입력
THREADS=4 sh demo/start.sh       # 앱의 스레드 수 (기본 8)
```

`start.sh`가 하는 일:

1. Rust를 `--release`로 빌드하고 `cargo check`를 한 번 돌려 둡니다. bacon의 첫 검사가 의존 crate 컴파일로 오래 걸리지 않게 하려는 것입니다(이 컴퓨터에서 의존 crate를 처음 빌드하는 동안 bacon 화면이 멈춘 적이 있음).
2. tmux 세션 `claims-demo`를 만들고 창 하나를 세 칸으로 나눕니다.

```text
+---------------------------+----------------------+
|                           | bacon (rust/ 감시)    |
|  앱 대시보드 (Rust 앱)      +----------------------+
|  b: hyperfine 측정         | 조작용 셸              |
|                           | (장면 토글, hyperfine) |
+---------------------------+----------------------+
```

- 이미 세션이 있으면 새로 만들지 않고 그 화면에 붙습니다. 새로 띄우기: `./demo/start.sh -r`, 닫기: `./demo/stop.sh`
- `CARGO_TARGET_DIR`를 정해 두었으면 그 아래 실행 파일과 빌드 결과를 씁니다. 세 칸 모두에 같은 값을 넘깁니다.
- `MEASURE_OUT=폴더`로 hyperfine 결과 위치를 정할 수 있습니다.

### bacon: 저장하면 바로 컴파일러 검사

bacon은 폴더를 감시하다가 파일이 바뀌면 `cargo check`를 다시 돌려 에러를 보여 주는 도구입니다. 설정은 `rust/bacon.toml`입니다.

- 기본 작업은 `check`(`cargo check`). bacon 칸에서 `?`를 누르면 단축키가 나옵니다.
- 검사가 끝날 때마다 에러 위치를 `rust/.bacon-locations`에 내보냅니다(bacon 3.26의 `[exports.locations]`). 에러가 없으면 빈 파일입니다. 한 줄에 "항목 번호, 종류, 경로, 줄, 칸, 메시지, 문맥"을 탭으로 나눠 씁니다. 내보내기 형식에는 에러 코드 칸이 없어서, 앱은 문맥 끝의 `rustc --explain E0382` 문장에서 코드를 찾습니다.
- 앱의 "컴파일러 상태" 칸은 이 파일을 읽어 `에러 0개, 경고 0개 (3초 전 검사). 컴파일 통과.` 또는 `error E0382 src/process.rs:78:25 use of moved value: ...`처럼 보여 줍니다. bacon이 꺼져 있으면(`rust/.bacon.socket`에 접속이 안 되면) "bacon 꺼짐, 마지막 검사 결과"라고 붙입니다.
- `listen = true`로 `bacon --send rerun`(지금 다시 검사)을 받습니다.

장면 1, 2, 4는 **주석 한 줄**로 켜고 끕니다. 각 줄 끝에 `[장면 N] 이 줄의 주석을 풀면` 표시가 있습니다.

| 장면 | 줄 (최신 `main`) | 켜면 |
|---|---|---|
| 1 이중 지급 | `rust/src/process.rs` 78번 줄 | E0382 한 곳 |
| 2 보류 상태 | `rust/src/model.rs` 119번 줄 | E0004 두 곳 (`process.rs`, `tutorial.rs`) |
| 4 데이터 경쟁 | `rust/src/lib.rs` 13번 줄 | E0499 한 곳 (`race_demo.rs`) |

```sh
python3 -I demo/toggle.py 1 on     # 켜기 (2, 4도 같음)
python3 -I demo/toggle.py 1 off    # 끄기
python3 -I demo/toggle.py status   # 세 줄의 상태
```

편집기에서 줄 맨 앞 `// `를 지우고 저장해도 됩니다. 기존 cargo feature 방식(`--features demo-double-pay` 등)도 그대로 남아 있습니다.

**주의 (이 컴퓨터에서 확인한 것):** bacon 3.26.0의 파일 감시만으로는 저장을 자주 놓쳤습니다. 기본 감시 방식에서 줄을 켜고 끄는 저장 12번 중 3번은 40초 안에 다시 검사하지 않았고, 반응한 경우도 4~16초가 걸렸습니다. 외장 디스크가 아닌 내장 디스크의 복사본에서도 비슷했고, `file_watch_strategy`를 `parent_dir`, `file`, `file_poll`로 바꿔 한두 번씩 시험해 봤지만 나아지지 않았습니다. 파일을 제자리에서 고치는 저장(`touch` 포함)은 거의 못 잡고, 새 파일 생성은 잡았습니다. 그래서 `toggle.py`는 (1) 임시 파일에 쓰고 이름을 바꾸는 방식으로 저장하고 (2) `bacon --send rerun`을 보냅니다. 이렇게 하면 18번 모두 0.8초 안에 결과가 바뀌었습니다. 편집기로 직접 고쳤는데 bacon이 그대로라면 `(cd rust && bacon --send rerun)`을 실행하세요. 원인(macOS 파일 이벤트와 bacon 감시의 궁합인지)은 밝히지 못했습니다.

## 데모 진행 순서 (약 32분)

| 순서 | 내용 | 시간 | 준비 |
|---|---|---|---|
| 0 | (시작 전) `sh demo/start.sh`로 발표 화면 띄우기 | | tmux, bacon, hyperfine |
| 1 | 소개: 대시보드 맨 위 "이 앱이 하는 일" 칸으로 규칙 4줄, 두 구현이 같은 결과를 낸다는 것(`RESULT` 줄 비교) | 3분 | `data/claims.csv`, Rust 빌드 |
| 1-2 | 데이터 보기: `v` → 넘겨 보기 → `g` `9804` `Enter`(깨진 줄: 금액 "약216220") → `f`를 눌러 오류만(964건) → `c`로 `CLM00000009` → `Esc`. 같은 일을 Python 판에서 하면 첫 `f`가 1.5초 정도 걸린다는 것도 보여 줄 수 있음 | 2분 | |
| 2 | 발표 화면 왼쪽 앱에서 `t`로 튜토리얼(Rust 개념 14단계)을 열고 `→`로 넘기며 설명. 단계마다 "Rust / Python" 대비 두 줄을 읽음. 소유권 단계(4, 5, 6)에서 `x`로 Rust 컴파일 에러와 Python 실행 결과를 좌우로 보여 줌. 시간이 모자라면 숫자 키로 건너뜀. `t`(또는 `Esc`)로 대시보드로. Python 판도 `t`로 같은 목록을 한 번 보여 줌 | 8분 | 조작용 셸에서 Python `run` |
| 3 | 장면 1: 이중 지급 | 4분 | [대본](demo/scene-1-double-pay.md) |
| 4 | 장면 2: "보류" 상태 추가 | 4분 | [대본](demo/scene-2-hold-state.md) |
| 5 | 장면 3: 스레드 1/4/8 비교 (앱에서 `b`, hyperfine 약 30초) | 4분 | [대본](demo/scene-3-parallel.md) |
| 6 | 장면 4: 데이터 경쟁 | 5분 | [대본](demo/scene-4-data-race.md) |
| 7 | 정리와 질문 | 2분 | |

## 장면별 태그와 켜는 방법

장면 코드는 기본으로 꺼져 있습니다. 최신 `main`에서 플래그로 켜면 됩니다. 태그는 그 장면을 더한 커밋입니다.

| 장면 | 태그 | Rust (컴파일 오류가 나야 정상) | Python (조용히 실행됨) | 관련 장 |
|---|---|---|---|---|
| 1 이중 지급 | `scene-1` | `cargo build --release --features demo-double-pay` → E0382 | `bench ... --demo double-pay` | 04 |
| 2 보류 상태 | `scene-2` | `cargo build --release --features demo-hold` → E0004 두 곳 | `bench ... --demo hold` | 03 |
| 3 병렬 처리 | `scene-3` | `sh demo/run-scene-3.sh data/claims.csv rust/target/release/claims` | (같은 스크립트) | 12, [측정 문서](docs/measure.md) |
| 4 데이터 경쟁 | `scene-4` | `cargo build --release --features demo-race` → E0499 | `bench ... --demo race` (비교: `--demo race-plain`) | 06, 12 |

장면을 본 뒤에는 플래그 없이 `cargo build --release`를 다시 실행해 두세요. 발표 화면에서는 플래그 대신 위 "발표 화면" 절의 주석 한 줄 토글(`demo/toggle.py`)을 쓰면 bacon 칸과 앱에 바로 보입니다.

## 튜토리얼 목차 (Rust 개념 14단계)

단계 하나가 Rust 개념 하나입니다. 앱(`t`)과 장별 문서가 같은 순서입니다. "스터디 범위"는 스터디 몇 주차에 배운 것인지 표시합니다(1주차: 변수와 타입, 2주차: 소유권과 이동, Copy/Clone, 함수와 소유권, 빌림 맛보기, 3주차: match, 4주차: 구조체와 enum). 나머지는 "미리보기"입니다. 각 장에는 다음이 있습니다:

- 그 개념이 걸리는 앱 코드
- 같은 실수를 Rust와 Python에서 하면 언제 알게 되나, 누가 막아 주나. Python에도 일부 막는 도구(타입 힌트와 mypy, `dataclass(frozen=True)`, `with` 문 등)가 있는 단계는 "기본은 아니다"까지 적었습니다.
- 청구 `CLM00000009` 한 건의 실제 값
- Rust와 Python 코드, 같은 높이에 둘 줄과 차이 나는 줄
- 직접 해 보기(실제 컴파일 에러와 Python 실행 결과)

| 장 | 문서 | 스터디 범위 | 앱에서 걸리는 곳 | 직접 해 보기 (`x`) |
|---|---|---|---|---|
| 01 | [변수와 타입](tutorial/01-variables-types.md) | 1주차에 배운 것 | `parallel.rs` 스레드 결과 합치기 | `mut` 빼기 → E0596 |
| 02 | [구조체와 enum](tutorial/02-struct-enum.md) | 4주차에 배운 것 | `model.rs` `Claim`, `Docs` | enum 이름 오타 → E0599 |
| 03 | [match와 빠짐없는 처리](tutorial/03-match.md) | 3주차에 배운 것 | `process.rs` `process_claim` | "보류" 상태 추가(장면 2) → E0004 |
| 04 | [소유권과 이동](tutorial/04-ownership-move.md) | 2주차까지 배운 것 | `model.rs` `pay(self)` | 같은 승인서로 두 번 지급(장면 1) → E0382 |
| 05 | [Copy와 Clone](tutorial/05-copy-clone.md) | 2주차까지 배운 것 | `parallel.rs` 묶음 처리의 `cloned()` | `cloned()` 빼기 → E0382 |
| 06 | [빌림: &와 &mut](tutorial/06-borrowing.md) | 2주차 일부 + 미리보기 | `process.rs` `Tally::merge` | 자기 자신과 합치기 → E0502 |
| 07 | [슬라이스 &str](tutorial/07-str-slice.md) | 미리보기 | `parse.rs` `parse_line` | 조각을 `String` 칸에 → E0308 |
| 08 | [수명(lifetime) 맛보기](tutorial/08-lifetime.md) | 미리보기 | `tui.rs` `Job::spawn`, `parse.rs` `data_lines` | 줄 목록을 쓰는 중에 원문 버리기 → E0505 |
| 09 | [Option, Result와 ?](tutorial/09-option-result.md) | 미리보기 | `parse.rs` `parse_line` | `Result`를 확인 없이 꺼내기 → E0308 |
| 10 | [트레이트와 제네릭](tutorial/10-trait-generic.md) | 미리보기 | `parse.rs` `Display`, `parallel.rs` `keep_last<T>` | `Display` 없는 값을 `{}`로 → E0277 |
| 11 | [반복자와 클로저](tutorial/11-iterator-closure.md) | 미리보기 | `process.rs` `Tally::result_line` | `collect` 타입 빼기 → E0282 |
| 12 | [스레드 안전: Send와 Sync](tutorial/12-send-sync.md) | 미리보기 | `parallel.rs` `thread::scope` | 잠금 없이 같은 총액 고치기(장면 4) → E0499 |
| 13 | [Drop: 범위를 벗어나면 정리](tutorial/13-drop.md) | 2주차 일부 + 미리보기 | `tui.rs` `TerminalGuard`, `parallel.rs` 잠금 | 잠금을 일찍 `drop` → E0382 |
| 14 | [모듈과 공개 범위, 테스트](tutorial/14-module-test.md) | 미리보기 | `model.rs` `ApprovedClaim` 비공개 칸 | 심사 없이 승인서 만들기 → E0451 |

- 단계 내용(제목, 설명, Rust와 Python 대비, 같은 높이에 둘 줄, 직접 해 보기)은 `concepts/steps.txt` 한 파일에 있고 두 앱이 같이 읽습니다.
- mypy(따로 설치하는 타입 검사 도구)에 관한 문장은 mypy 문서 기준입니다. 이 컴퓨터에는 mypy가 없어 실행해 보지 않았습니다. `dataclass(frozen=True)`에 관한 문장은 이 컴퓨터(Python 3.14.6)에서 확인했습니다.
- 화면과 문서의 코드는 소스의 `[튜토리얼 NN 시작]`~`[튜토리얼 NN 끝]` 표시 구간을 그대로 가져옵니다(Rust 앱은 빌드할 때 `include_str!`로 넣음). 소스를 고치면 화면 코드도 같이 바뀌고, 문서는 `python3 -I tools/tutorial_docs.py`로 다시 채웁니다. 테스트가 줄 번호와 문서가 어긋나지 않았는지 확인합니다.
- 직접 해 보기의 출력은 미리 실제로 실행해 `concepts/tryit/`에 저장한 것입니다. `python3 -I tools/check_tryit.py`가 저장소를 임시 폴더에 복사해 같은 실수를 다시 넣고 `cargo check`와 Python을 실제로 돌려, 에러 코드와 위치가 지금도 같은지 확인합니다.
- 장별 태그는 따로 달지 않았습니다. 14단계는 완성된 앱의 서로 다른 곳을 보는 것이라 "그 장까지의 코드" 상태가 따로 없기 때문입니다. 후속 03 전체가 태그 `followup-03`, Python 대비 강화와 문구 다듬기가 태그 `followup-04`입니다.
- **이전 판(실행 순서 기준 7장: 데이터 모델, CSV, 상태 전이, match, 스레드, TUI, 측정)은 태그 `step-01`~`step-07`과 `followup-02`에 있습니다.** 그중 TUI와 측정 장은 [docs/dashboard.md](docs/dashboard.md), [docs/measure.md](docs/measure.md)로 옮겨 두었습니다.

문서에 붙인 컴파일 오류는 모두 이 컴퓨터(rustc 1.96.1)에서 실제로 나온 출력입니다.

## 측정 요약

이 컴퓨터에서 잰 값입니다. 자세한 표와 조건은 [측정 문서](docs/measure.md)에 있습니다.

- 조건: Mac mini(Apple M4, 성능 코어 4 + 효율 코어 6), 메모리 24GB, macOS 26.6.2, rustc 1.96.1 `--release`, Python 3.14.6(GIL 있는 일반 빌드), 시드 42의 100만 줄, 같은 조건 5번 실행의 중앙값, 2026-12-07
- 처리 시간(파일 읽기 제외): Rust 1스레드 0.134초, 8스레드 0.029초(4.58배). Python 1스레드 1.170초, 8스레드 1.149초(1.02배)
- 최대 메모리(RSS): Rust 약 63MiB, Python 약 360MiB

주의할 점:

- 이 비교는 **순수 Python 반복문** 기준입니다. pandas처럼 안쪽이 C나 Rust로 된 라이브러리를 쓰면 차이가 줄어듭니다.
- Python free-threaded 빌드(`python3.14t`)는 GIL이 없어 스레드 결과가 다를 수 있습니다. 재지 않았습니다.
- 다른 기계에서는 숫자가 다릅니다. 발표 전에 그 기계에서 다시 재세요.

```sh
python3 -I tools/measure.py --csv data/claims.csv --rust-bin rust/target/release/claims --out measure-out
```

### hyperfine으로 잰 전체 시간 (후속 01)

- 조건: 위와 같은 기계와 입력, hyperfine 2.0.0 `--warmup 1 --runs 5`, 2026-12-07. 앱에서 `b`로 잼(앱과 bacon은 대기 중). 프로세스 시작부터 끝까지의 벽시계 시간입니다.
- 평균(± 표준편차): Rust 1스레드 0.178초(±0.001), 8스레드 0.082초(±0.004). Python 1스레드 1.402초(±0.010), 8스레드 1.362초(±0.016)
- 같은 스레드 수끼리 Rust가 7.9배(1), 14.8배(4), 16.5배(8) 빨랐습니다. 같은 날 한 번 더 재면 7.6 / 15.4 / 19.6배였습니다. 배수는 실행마다 꽤 흔들립니다.
- Rust 8스레드가 전체 시간으로는 2.16배만 빨라지는 것은 파일 읽기와 프로세스 시작이 스레드로 나뉘지 않기 때문입니다. 자세한 표는 [측정 문서](docs/measure.md).

### 데이터 보기 걸러 보기 시간 (후속 05)

- 조건: 위와 같은 기계와 입력(시드 42의 100만 줄), 2026-12-07. 뷰어 코드만 따로 불러 5번 잼(대시보드 처리는 돌지 않는 상태). Rust는 `--release`, 둘 다 스레드 1개로 판정. 잰 방법: `VIEWER_TIMING_CSV=파일 cargo test --release viewer_timing -- --ignored --nocapture`와 같은 순서의 Python 스크립트(`g 9804` 뒤 `f` 5번).
- 첫 `f`(전체 100만 줄을 한 번 판정하고 걸러 냄): Rust 0.133~0.140초, Python 1.497~1.610초. Python은 목표(1초 안팎)보다 조금 느립니다.
- 그 뒤 `f`(이미 판정한 결과로 걸러 냄): Rust 0.001초 아래, Python 0.012~0.021초.
- 파일을 읽어 줄로 나누기(`v`를 처음 누를 때): Rust 0.041~0.065초, Python 0.108~0.119초.
- 앱 화면에서도 첫 판정 시간이 "전체 판정 (N초)"로, 마지막 걸러 보기 시간이 아래 줄에 나옵니다. 대시보드 처리가 뒤에서 도는 중에 누르면 더 걸릴 수 있습니다.

## 테스트

```sh
(cd rust && cargo test)
python3 -I -m unittest discover -s python/tests -t python
```

두 앱의 데이터 보기 판정과 이유가 같은지: 두 테스트(Rust `viewer::tests::same_verdicts_as_fixture`, Python `test_viewer.py`)가 같은 기대 결과 `concepts/viewer/expected.tsv`(1,967줄)와 비교합니다. 둘 다 통과하면 두 앱의 판정과 이유 문장이 같습니다.

## 폴더

| 경로 | 내용 |
|---|---|
| `data/gen.py` | 데이터 생성기(시드 고정, `--count`로 건수 지정, 깨진 줄 섞기). 만든 CSV는 저장소에 넣지 않음 |
| `rust/src/` | `model.rs`(타입, 상태 전이), `parse.rs`, `process.rs`, `parallel.rs`, `tui.rs`, `guide.rs`(대시보드 안내 문구, 이 앱이 하는 일), `viewer.rs`(데이터 보기), `tutorial.rs`(튜토리얼 내용, 따라가기 값), `tutorial_view.rs`(튜토리얼 화면), `measure.rs`, `race_demo.rs`(장면 4), `bench_runner.rs`(앱 안 hyperfine 측정), `bacon.rs`(bacon 내보내기 읽기) |
| `python/` | `app.py`(진입점), `claims/` 아래 같은 이름의 모듈(`viewer.py`가 데이터 보기), `claims/demo.py`(장면 스위치), `claims/race.py`(장면 4), `tests/` |
| `tutorial/` | 튜토리얼 장별 문서 01~14 (Rust 개념) |
| `concepts/` | 튜토리얼 원본: `steps.txt`(단계 내용), `sample.csv`(데이터 앞 12줄), `tryit/`(직접 해 보기 Python 파일과 저장한 출력), `track-rust.txt`, `viewer/`(데이터 보기 판정 비교용 샘플과 기대 결과) |
| `docs/` | 대시보드(`dashboard.md`)와 측정(`measure.md`) 문서 (이전 판 06, 07장) |
| `demo/` | 장면 1~4 대본, `run-scene-3.sh`, `start.sh`(발표 화면), `stop.sh`(발표 화면 닫기), `panel-help.sh`(조작 칸 안내), `toggle.py`(장면 줄 토글) |
| `rust/bacon.toml` | bacon 설정(`check` 작업, 위치 내보내기, `listen`) |
| `tools/measure.py` | 반복 측정과 결과 일치 확인 |
| `tools/check_tryit.py` | 튜토리얼 직접 해 보기 출력이 지금 코드에서도 나오는지 확인(`--update`로 다시 저장) |
| `tools/viewer_fixture.py` | `concepts/viewer/`를 다시 만듦(시드 42 데이터 앞 1,000줄 + 깨진 줄 전부 + 손으로 쓴 줄 3개, 기대 판정은 Python 판 결과) |
| `tools/tutorial_docs.py` | 튜토리얼 문서의 자동 칸(코드, 값, 출력)을 다시 채움(`--check`로 확인만) |
