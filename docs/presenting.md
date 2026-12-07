# 발표하기: 발표 화면, 장면, 진행 순서

README에 있던 발표 관련 내용을 그대로 옮겼습니다. 짧은 발표 순서(20~30분)는 README의 "발표하기"에 있고, 이 문서에는 발표 화면의 동작, bacon 설정, 장면을 켜는 방법, 전체 진행 순서(약 32분)가 있습니다.

"이 컴퓨터"는 이 자료를 만든 Mac mini(Apple M4, macOS 26.6.2)를 뜻합니다.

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

### bacon 주의 (저장을 놓칠 때)

**주의 (만든 사람의 Mac에서 확인한 것):** bacon 3.26.0의 파일 감시만으로는 저장을 자주 놓쳤습니다. 기본 감시 방식에서 줄을 켜고 끄는 저장 12번 중 3번은 40초 안에 다시 검사하지 않았고, 반응한 경우도 4~16초가 걸렸습니다. 외장 디스크가 아닌 내장 디스크의 복사본에서도 비슷했고, `file_watch_strategy`를 `parent_dir`, `file`, `file_poll`로 바꿔 한두 번씩 시험해 봤지만 나아지지 않았습니다. 파일을 제자리에서 고치는 저장(`touch` 포함)은 거의 못 잡고, 새 파일 생성은 잡았습니다. 그래서 `toggle.py`는 (1) 임시 파일에 쓰고 이름을 바꾸는 방식으로 저장하고 (2) `bacon --send rerun`을 보냅니다. 이렇게 하면 18번 모두 0.8초 안에 결과가 바뀌었습니다. 편집기로 직접 고쳤는데 bacon이 그대로라면 `(cd rust && bacon --send rerun)`을 실행하세요. 원인(macOS 파일 이벤트와 bacon 감시의 궁합인지)은 밝히지 못했습니다.


## 데모 진행 순서 (약 32분)

| 순서 | 내용 | 시간 | 준비 |
|---|---|---|---|
| 0 | (시작 전) `sh demo/start.sh`로 발표 화면 띄우기 | | tmux, bacon, hyperfine |
| 1 | 소개: 대시보드 맨 위 "이 앱이 하는 일" 칸으로 규칙 4줄, 두 구현이 같은 결과를 낸다는 것(`RESULT` 줄 비교) | 3분 | `data/claims.csv`, Rust 빌드 |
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

장면을 본 뒤에는 플래그 없이 `cargo build --release`를 다시 실행해 두세요. 발표 화면에서는 플래그 대신 위 "발표 화면" 절의 주석 한 줄 토글(`demo/toggle.py`)을 쓰면 bacon 칸과 앱에 바로 보입니다.
