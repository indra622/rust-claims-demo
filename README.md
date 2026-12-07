# Rust vs Python 보험 청구 처리기 (스터디 라이브 데모)

Python을 조금 아는 Rust 입문자를 위한 데모입니다. 같은 보험 청구 처리기를 Rust와 Python으로 한 벌씩 만들었습니다. 2주차까지 배운 **소유권과 이동**이 실제 프로그램에서 어떤 실수를 막아 주는지, 그리고 스레드를 늘렸을 때 두 언어가 어떻게 다른지 눈으로 봅니다.

- 기능 하나를 쓸 때마다 안내가 나옵니다: 앱 안의 `tutorial` 모드(안내 패널)와 장별 문서(`tutorial/`).
- 라이브 데모 장면 4개는 플래그 하나로 켭니다: 대본은 `demo/`.
- 두 구현은 같은 입력에서 집계 결과(상태별 건수, 지급 총액, 오류 종류별 건수)가 **정확히 같습니다**. 금액은 원 단위 정수로만 다룹니다.

## 준비물

- Rust: rustc, cargo 1.96.1에서 확인. 의존 crate는 `ratatui` 하나(crossterm 백엔드만 켬).
- Python: 3.14.6에서 확인. **표준 라이브러리만** 씁니다(화면은 `curses`). pip 설치가 필요 없습니다.
- 터미널: 가로 100칸, 세로 30줄 이상을 권장합니다.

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
| `run <csv> --threads N` | 대시보드. 진행 막대, 초당 처리 건수, 상태별 건수, 지급 총액, 스레드별 처리량, 최근 오류, 안내 패널 |
| `tutorial <csv> --threads N` | 기능 하나씩 실행하며 안내 패널에 "지금 일어나는 일 / Rust 개념 / Python과의 차이"를 보여 줌. `run --guide`도 같음 |
| `bench <csv> --threads N` | 화면 없이 결과와 측정값(읽기 시간, 처리 시간, 초당 처리 건수, 최대 메모리)만 출력 |

- Rust: `rust/target/release/claims <명령> ...`
- Python: `python3 -I python/app.py <명령> ...`
- `--threads`를 빼면 4입니다.
- 키: `q` 또는 `Esc` 끝내기, `tutorial`에서 `Enter`(또는 `Space`, `→`) 다음 단계, `run`에서 `r` 다시 실행.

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

## 데모 진행 순서 (약 30분)

| 순서 | 내용 | 시간 | 준비 |
|---|---|---|---|
| 1 | 소개: 규칙 4줄, 두 구현이 같은 결과를 낸다는 것(`RESULT` 줄 비교) | 3분 | `data/claims.csv`, Rust 빌드 |
| 2 | Rust `tutorial` 모드로 5단계를 넘기며 설명. 같은 단계를 Python `tutorial`로 한 번 보여 줌 | 8분 | 터미널 두 개 |
| 3 | 장면 1: 이중 지급 | 4분 | [대본](demo/scene-1-double-pay.md) |
| 4 | 장면 2: "보류" 상태 추가 | 4분 | [대본](demo/scene-2-hold-state.md) |
| 5 | 장면 3: 스레드 1/4/8 비교 | 4분 | [대본](demo/scene-3-parallel.md) |
| 6 | 장면 4: 데이터 경쟁 | 5분 | [대본](demo/scene-4-data-race.md) |
| 7 | 정리와 질문 | 2분 | |

## 장면별 태그와 켜는 방법

장면 코드는 기본으로 꺼져 있습니다. 최신 `main`에서 플래그로 켜면 됩니다. 태그는 그 장면을 더한 커밋입니다.

| 장면 | 태그 | Rust (컴파일 오류가 나야 정상) | Python (조용히 실행됨) | 관련 장 |
|---|---|---|---|---|
| 1 이중 지급 | `scene-1` | `cargo build --release --features demo-double-pay` → E0382 | `bench ... --demo double-pay` | 03 |
| 2 보류 상태 | `scene-2` | `cargo build --release --features demo-hold` → E0004 두 곳 | `bench ... --demo hold` | 04 |
| 3 병렬 처리 | `scene-3` | `sh demo/run-scene-3.sh data/claims.csv rust/target/release/claims` | (같은 스크립트) | 05, 07 |
| 4 데이터 경쟁 | `scene-4` | `cargo build --release --features demo-race` → E0499 | `bench ... --demo race` (비교: `--demo race-plain`) | 05, 06 |

장면을 본 뒤에는 플래그 없이 `cargo build --release`를 다시 실행해 두세요.

## 튜토리얼 목차

장마다 기능 하나를 더합니다. 그 장이 끝난 상태에 태그를 달았습니다. `git checkout step-03`처럼 이동해 그 시점의 코드를 볼 수 있습니다. 문서는 최신 `main`의 것이 가장 정확합니다.

| 장 | 태그 | 문서 | 더하는 기능 | Rust 개념 |
|---|---|---|---|---|
| 01 | `step-01` | [데이터 모델과 enum](tutorial/01-data-model-enum.md) | 청구 타입, 데이터 생성기 | enum, struct, Copy와 이동 |
| 02 | `step-02` | [CSV 읽기와 Result](tutorial/02-csv-result.md) | 파일 읽기, 깨진 줄 분류 | `Result`, `?`, `&str` 빌림 |
| 03 | `step-03` | [소유권으로 상태 전이](tutorial/03-ownership-state.md) | 심사와 지급 | `review(self)`, `pay(self)`, 비공개 필드 |
| 04 | `step-04` | [match와 상태 추가](tutorial/04-match-new-state.md) | 정밀 심사, 합계 확인 | 빠짐없는 `match`(E0004) |
| 05 | `step-05` | [스레드와 Send/Sync](tutorial/05-threads-send-sync.md) | `--threads N` | `thread::scope`, `move`, `Send`, `Sync` |
| 06 | `step-06` | [TUI 대시보드와 안내 패널](tutorial/06-tui-dashboard.md) | `run`, `tutorial` | `Arc`, `Mutex`, `AtomicU64` |
| 07 | `step-07` | [측정](tutorial/07-measure.md) | `bench` 측정값, 반복 측정 | `Instant`, `unsafe` 한 곳(`getrusage`) |

각 장에는 Python 대응 코드와 비교, "직접 해 볼 것"이 있습니다. 문서에 붙인 컴파일 오류는 모두 이 컴퓨터(rustc 1.96.1)에서 실제로 나온 출력입니다.

## 측정 요약

이 컴퓨터에서 잰 값입니다. 자세한 표와 조건은 [07장](tutorial/07-measure.md)에 있습니다.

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

hyperfine이 설치되어 있다면 프로세스 시작까지 포함한 시간을 이렇게 잴 수도 있습니다(선택, 이 컴퓨터에서는 실행하지 않음).

```sh
hyperfine --warmup 1 'rust/target/release/claims bench data/claims.csv --threads 8' \
                     'python3 -I python/app.py bench data/claims.csv --threads 8'
```

## 테스트

```sh
(cd rust && cargo test)
python3 -I -m unittest discover -s python/tests -t python
```

## 폴더

| 경로 | 내용 |
|---|---|
| `data/gen.py` | 데이터 생성기(시드 고정, `--count`로 건수 지정, 깨진 줄 섞기). 만든 CSV는 저장소에 넣지 않음 |
| `rust/src/` | `model.rs`(타입, 상태 전이), `parse.rs`, `process.rs`, `parallel.rs`, `tui.rs`, `guide.rs`(안내 문구), `measure.rs`, `race_demo.rs`(장면 4) |
| `python/` | `app.py`(진입점), `claims/` 아래 같은 이름의 모듈, `claims/demo.py`(장면 스위치), `claims/race.py`(장면 4), `tests/` |
| `tutorial/` | 장별 문서 01~07 |
| `demo/` | 장면 1~4 대본, `run-scene-3.sh` |
| `tools/measure.py` | 반복 측정과 결과 일치 확인 |
