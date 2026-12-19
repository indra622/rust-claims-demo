# 발표하기

## 10분 판

시작 전에 `sh demo/start.sh`를 실행합니다. 왼쪽 앱에 "컴파일 통과"가 보이면 준비가 끝났습니다. 수치는 시드 42로 만든 100만 건 기준입니다. 아래 명령은 오른쪽 셸에서 실행합니다. tmux에서 `Ctrl+b`를 누른 뒤 오른쪽 또는 왼쪽 화살표를 누르면 칸을 옮길 수 있습니다.

| 시간 | 진행 |
|---|---|
| 0:00~1:00 | "지급은 끝났는데 알림 전송에 실패했습니다. 같은 승인서로 지급부터 다시 시도하면 어떻게 될까요?" |
| 1:00~2:30 | 대시보드에서 판정 순서와 지급 905,190건을 봅니다. `v`를 누르고 `g` 다음에 `9804`를 입력합니다. `Enter`로 금액이 "약216220"인 줄을 보고 `Esc`로 돌아옵니다. |
| 2:30~5:00 | 장면 1을 켭니다. Rust는 이미 쓴 승인서를 다시 쓰는 줄에서 E0382를 냅니다. Python의 `--demo double-pay`는 995,831건을 지급합니다. 정상보다 90,641건 많습니다. |
| 5:00~7:00 | 장면 2를 켭니다. Rust는 보류를 처리하지 않은 두 곳에 E0004를 냅니다. Python의 `--demo hold`는 합계가 930,152건입니다. 보류 69,848건이 빠졌습니다. |
| 7:00~8:00 | `b`로 측정을 시작합니다. 스레드 1개와 8개의 시간을 비교합니다. 순수 Python 반복문 기준이므로 pandas를 쓰면 차이가 줄어들 수 있습니다. |
| 8:00~9:00 | [Rattle 한 장](rattle.md)을 띄웁니다. "승인한 금액만 더했다는 것도 실행 전에 확인할 수 있을까요?" |
| 9:00~10:00 | "이동과 빠진 갈래는 Rust가 잡았습니다. 어떤 청구를 더해야 하는지는 우리가 정합니다." 두 장면이 꺼졌는지 확인하고 마칩니다. |

### 장면 1에서 비교할 금액

정상 지급액은 2,019,151,726,820원입니다. 재시도까지 지급한 Python 결과는 2,222,191,511,330원입니다. 차액은 **203,039,784,510원(약 2,030억 원)**입니다. 마지막 명령으로 장면을 끈 뒤 컴파일 통과를 확인합니다.

```sh
python3 -I demo/toggle.py 1 on
python3 -I python/app.py bench data/claims.csv --demo double-pay
python3 -I demo/toggle.py 1 off
```

### 장면 2에서 비교할 건수

서류가 보완 중인 청구에 보류 상태를 추가합니다. Python 출력의 "합계 확인" 줄을 전체 100만 건과 비교합니다. 측정 전에 장면을 끕니다.

```sh
python3 -I demo/toggle.py 2 on
python3 -I python/app.py bench data/claims.csv --demo hold
python3 -I demo/toggle.py 2 off
python3 -I demo/toggle.py status
```

### Rattle 1분 대본

이 Python 예제는 실행이 끝나도 합계를 확인해야 실수를 발견합니다. 안전한 Rust는 이동한 값의 재사용, 빠진 `match` 갈래, 데이터 경쟁을 실행 전에 막습니다. 그래도 승인 건만 더하는지는 사람이 확인해야 합니다.

Rattle에서는 함수에 호출 조건(`requires`)과 결과가 만족할 조건(`ensures`)을 쓰고 증명합니다. [공식 README](https://github.com/anthropics/rattle#overview)의 `Vec::at`은 호출하는 쪽이 인덱스가 길이보다 작다고 증명하므로 실행 중 범위 검사를 생략합니다. 연구진은 AI가 코드 대부분을 작성할 때 형식 검증이 중요하다고 봅니다. 사람이 모든 증명을 쓰기는 어렵습니다. AI가 증명 작성을 돕고 컴파일러가 그 증명을 검사하는 방식입니다.

Rattle은 연구 프리뷰입니다. 현재 유지보수하지 않으며 기여도 받지 않습니다. 보안 감사를 받지 않았으며 glibc를 쓰지 않는 x86-64 Linux 실행 파일이 대상입니다. 이 저장소에서는 Rattle을 실행하거나 속도를 재지 않았습니다.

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
2. tmux 세션 `claims-demo`를 만들고 창을 두 칸으로 나눕니다. 오른쪽 칸에서 `bacon --headless`를 백그라운드로 실행합니다. `sh demo/stop.sh`로 세션을 닫으면 이때 띄운 bacon도 끝납니다.

```text
┌────────────────────────────┬──────────────────────────┐
│ Rust 앱                    │ 조작용 셸                │
│ 판정 결과와 컴파일러 상태  │ 장면 켜기와 끄기         │
│ b 속도 측정                │ Python 결과 확인         │
└────────────────────────────┴──────────────────────────┘
```

- 이미 세션이 있으면 새로 만들지 않고 그 화면에 붙습니다. 새로 띄우기: `./demo/start.sh -r`, 닫기: `./demo/stop.sh`
- `CARGO_TARGET_DIR`를 정해 두었으면 그 아래 실행 파일과 빌드 결과를 씁니다. 앱과 조작용 셸, bacon에 같은 값을 넘깁니다.
- `MEASURE_OUT=폴더`로 hyperfine 결과 위치를 정할 수 있습니다.

### bacon: 저장하면 바로 컴파일러 검사

bacon은 폴더를 감시하다가 파일이 바뀌면 `cargo check`를 다시 돌려 에러를 보여 주는 도구입니다. 설정은 `rust/bacon.toml`입니다.

- 기본 작업은 `check`(`cargo check`)입니다. 왼쪽 앱에서 `?`를 누르면 지금 화면의 키와 설명이 나옵니다.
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

### bacon 주의 (저장을 놓칠 때)

**주의 (만든 사람의 Mac에서 확인한 것):** bacon 3.26.0의 파일 감시만으로는 저장을 자주 놓쳤습니다. 기본 감시 방식에서 줄을 켜고 끄는 저장 12번 중 3번은 40초 안에 다시 검사하지 않았고, 반응한 경우도 4~16초가 걸렸습니다. 외장 디스크가 아닌 내장 디스크의 복사본에서도 비슷했고, `file_watch_strategy`를 `parent_dir`, `file`, `file_poll`로 바꿔 한두 번씩 시험해 봤지만 나아지지 않았습니다. 파일을 제자리에서 고치는 저장(`touch` 포함)은 거의 못 잡고, 새 파일 생성은 잡았습니다. 그래서 `toggle.py`는 (1) 임시 파일에 쓰고 이름을 바꾸는 방식으로 저장하고 (2) `bacon --send rerun`을 보냅니다. 두 칸 발표 화면에서 장면 1을 열 번 켰다 껐습니다. `toggle.py` 실행 직전부터 왼쪽 앱에 E0382 또는 컴파일 통과가 나타날 때까지 20번 모두 0.190~0.291초가 걸렸습니다(중앙값 0.224초, Mac에서 bacon 3.26.0 사용). 편집기로 직접 고쳤는데 bacon이 그대로라면 `(cd rust && bacon --send rerun)`을 실행하세요. 원인(macOS 파일 이벤트와 bacon 감시의 궁합인지)은 밝히지 못했습니다.


## 장면을 모두 보여 주는 30분 판

| 순서 | 보여 줄 것 | 시간 | 대본 |
|---|---|---|---|
| 1 | 대시보드의 "이 앱이 하는 일" 칸으로 규칙 4개와 두 구현이 같은 결과를 낸다는 것 | 3분 | |
| 2 | 장면 1, 이중 지급 (소유권과 이동): 같은 승인서로 두 번 지급하면 Rust는 E0382, Python은 오류 없이 두 번 지급 | 5분 | [scene-1](../demo/scene-1-double-pay.md) |
| 3 | 장면 2, "보류" 상태 추가 (`match`): 새 상태를 하나 더하면 Rust는 처리하지 않은 곳 두 곳을 E0004로 알려 줌, Python은 조용히 세지 않음 | 5분 | [scene-2](../demo/scene-2-hold-state.md) |
| 4 | 장면 4, 데이터 경쟁 (빌림 규칙): 스레드 여럿이 잠금 없이 같은 총액을 고치면 Rust는 E0499, Python은 총액이 틀림 | 6분 | [scene-4](../demo/scene-4-data-race.md) |
| 5 | 속도 화면: 앱에서 `b`를 한 번 눌러 스레드 1/4/8 비교 (hyperfine, 약 30초) | 4분 | [scene-3](../demo/scene-3-parallel.md) |
| 6 | 튜토리얼 한두 단계만 `t`로 열어 `x`로 좌우 비교 (예: 4단계, 3단계) | 4분 | |
| 7 | 질문 | 3분 | |

## 튜토리얼을 포함한 진행 순서 (약 32분)

| 순서 | 내용 | 시간 | 준비 |
|---|---|---|---|
| 0 | (시작 전) `sh demo/start.sh`로 발표 화면 띄우기 | | tmux, bacon, hyperfine |
| 1 | 소개: 대시보드 맨 위 "이 앱이 하는 일" 칸으로 규칙 4개, 두 구현이 같은 결과를 낸다는 것(`RESULT` 줄 비교) | 3분 | `data/claims.csv`, Rust 빌드 |
| 1-2 | 데이터 보기: `v` → 넘겨 보기 → `g` `9804` `Enter`(깨진 줄: 금액 "약216220") → `f`를 눌러 오류만(964건) → `c`로 `CLM00000009` → `Esc`. 같은 일을 Python 판에서 하면 첫 `f`가 1.5초 정도 걸린다는 것도 보여 줄 수 있음 | 2분 | |
| 2 | 발표 화면 왼쪽 앱에서 `t`로 튜토리얼(Rust 개념 14단계)을 열고 `→`로 넘기며 설명. 단계마다 "Rust / Python" 대비 두 줄을 읽음. 소유권 단계(4, 5, 6)에서 `x`로 Rust 컴파일 에러와 Python 실행 결과를 좌우로 보여 줌. 시간이 모자라면 숫자 키로 건너뜀. `t`(또는 `Esc`)로 대시보드로. Python 판도 `t`로 같은 목록을 한 번 보여 줌 | 8분 | 조작용 셸에서 Python `run` |
| 3 | 장면 1: 이중 지급 | 4분 | [대본](../demo/scene-1-double-pay.md) |
| 4 | 장면 2: "보류" 상태 추가 | 4분 | [대본](../demo/scene-2-hold-state.md) |
| 5 | 장면 3: 스레드 1/4/8 비교 (앱에서 `b`, hyperfine 약 30초) | 4분 | [대본](../demo/scene-3-parallel.md) |
| 6 | 장면 4: 데이터 경쟁 | 5분 | [대본](../demo/scene-4-data-race.md) |
| 7 | 정리와 질문 | 2분 | |


## 장면별 태그와 켜는 방법

장면 코드는 기본으로 꺼져 있습니다. 최신 `main`에서 플래그로 켜면 됩니다. 태그는 그 장면을 더한 커밋입니다.

| 장면 | 태그 | Rust (컴파일 오류가 나야 정상) | Python (조용히 실행됨) | 관련 장 |
|---|---|---|---|---|
| 1 이중 지급 | `scene-1` | `cargo build --release --features demo-double-pay` → E0382 | `bench ... --demo double-pay` | 04 |
| 2 보류 상태 | `scene-2` | `cargo build --release --features demo-hold` → E0004 두 곳 | `bench ... --demo hold` | 03 |
| 3 병렬 처리 | `scene-3` | `sh demo/run-scene-3.sh data/claims.csv rust/target/release/claims` | (같은 스크립트) | 12, [측정 문서](measure.md) |
| 4 데이터 경쟁 | `scene-4` | `cargo build --release --features demo-race` → E0499 | `bench ... --demo race` (비교: `--demo race-plain`) | 06, 12 |

장면을 본 뒤에는 플래그 없이 `cargo build --release`를 다시 실행해 두세요. 발표 화면에서는 플래그 대신 위 "발표 화면" 절의 주석 한 줄 토글(`demo/toggle.py`)을 쓰면 앱의 컴파일러 상태 칸에 바로 보입니다.
