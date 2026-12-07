# 07장. 측정

- 태그: `step-07`
- 이번 장에서 늘어나는 기능: `bench`가 읽기 시간, 처리 시간, 초당 처리 건수, 최대 메모리(RSS)를 출력. 반복 측정 스크립트 `tools/measure.py`.

## 지금 만드는 것

"Rust가 빠르다"를 느낌이 아니라 숫자로 보여 줍니다. 숫자를 믿으려면 **무엇을, 어떤 조건에서** 쟀는지가 같이 있어야 합니다.

`bench` 출력의 마지막 부분입니다.

```text
시간: 읽기 0.055초 + 처리 0.036초 = 0.090초
처리량: 초당 28,132,527건 (처리 시간 기준)
최대 메모리(RSS): 62.9 MiB
TIMING impl=rust threads=4 read_s=0.0549 process_s=0.0355 total_s=0.0905 rows_per_s=28132527 max_rss_mib=62.9
```

| 값 | 뜻 |
|---|---|
| 읽기 | 파일을 읽고 줄로 나누는 데 걸린 시간 |
| 처리 | 줄을 해석하고, 심사하고, 집계하고, 스레드 결과를 합치는 데 걸린 시간 |
| 처리량 | 줄 수 / 처리 시간 |
| 최대 메모리(RSS) | 프로세스가 실제로 물리 메모리에 올린 크기의 최댓값. 운영체제 함수 `getrusage`로 읽음 |
| `TIMING` 줄 | 측정 스크립트가 읽는 줄 |

프로세스 시작 시간은 들어가지 않습니다. 시간은 프로그램 안에서 `Instant`(Rust), `time.perf_counter()`(Python)로 잽니다.

## Rust: 표준 라이브러리에 없는 운영체제 함수 부르기

`rust/src/measure.rs`는 C 함수 `getrusage`를 직접 선언해 부릅니다. crate를 하나 더 넣지 않으려는 선택입니다. `unsafe` 블록은 "컴파일러가 이 약속을 검사할 수 없으니 사람이 보증한다"는 표시입니다. 이 프로젝트에서 `unsafe`는 이 한 곳뿐입니다.

Python은 표준 모듈 `resource`의 `getrusage`를 씁니다(`python/claims/measure.py`).

## 반복 측정

한 번 잰 값은 운이 섞입니다. `tools/measure.py`는 두 구현을 스레드 1, 2, 4, 8개로 번갈아 5번씩 돌리고 **중앙값**을 냅니다. 모든 실행의 `RESULT` 줄이 같은지도 확인합니다.

```sh
python3 -I data/gen.py --out data/claims.csv
(cd rust && cargo build --release)
python3 -I tools/measure.py --csv data/claims.csv --rust-bin rust/target/release/claims --out measure-out
```

## 이 컴퓨터에서 잰 값

측정 조건:

- 기계: Mac mini (Mac16,10), Apple M4, CPU 10코어(성능 코어 4개 + 효율 코어 6개), 메모리 24GB, macOS 26.6.2 (arm64)
- 도구: rustc 1.96.1 (`--release`), Python 3.14.6 (GIL이 있는 일반 빌드)
- 입력: `data/gen.py` 기본값(시드 42, 1,000,000줄, 깨진 줄 964개), 45,381,413바이트
- 방법: 같은 조건 5번 실행의 중앙값. 측정일 2026-12-07. 다른 작업을 크게 돌리지 않은 상태였지만 완전히 비운 기계는 아님.

| 구현 | 스레드 | 처리 시간(초) | 전체 시간(초) | 초당 처리 건수 | 1스레드 대비 | 최대 RSS(MiB) |
|---|---:|---:|---:|---:|---:|---:|
| rust | 1 | 0.134 | 0.178 | 7,457,121 | 1.00배 | 62.6 |
| rust | 2 | 0.071 | 0.114 | 14,144,271 | 1.90배 | 62.7 |
| rust | 4 | 0.041 | 0.085 | 24,330,900 | 3.26배 | 62.9 |
| rust | 8 | 0.029 | 0.072 | 34,129,692 | 4.58배 | 63.1 |
| python | 1 | 1.170 | 1.358 | 854,846 | 1.00배 | 357.2 |
| python | 2 | 1.185 | 1.294 | 844,095 | 0.99배 | 364.9 |
| python | 4 | 1.158 | 1.274 | 863,632 | 1.01배 | 363.1 |
| python | 8 | 1.149 | 1.269 | 870,322 | 1.02배 | 363.3 |

40번 실행 모두 `RESULT` 줄이 같았습니다.

```text
RESULT lines=1000000 paid=905190 paid_total=2019151726820 rejected=79754 review=14092 errors=408/0/137/280/139/0
```

## 숫자 읽는 법

- **같은 1스레드끼리**: 처리 시간이 Rust 0.134초, Python 1.170초로 약 8.7배 차이입니다.
- **스레드를 늘리면**: Rust는 4개에서 3.26배, 8개에서 4.58배 빨라졌습니다. 8개에서 8배가 안 되는 이유로는 M4의 코어 10개 중 6개가 느린 효율 코어인 점, 스레드를 만들고 결과를 합치는 고정 비용이 있는 점을 생각할 수 있습니다(이 부분은 따로 재지 않은 추론입니다). Python은 0.99~1.02배로 거의 그대로입니다. GIL 때문입니다.
- **메모리**: Rust는 파일 내용(약 43MiB)을 한 번 읽고 줄은 빌린 조각(`&str`)으로만 들고 있어 약 63MiB입니다. Python은 줄마다 문자열 객체를 따로 만들어 약 360MiB입니다.
- **읽기 시간**: 전체 시간과 처리 시간의 차이가 읽기입니다. Rust 약 0.04초, Python 약 0.1~0.2초입니다.

## 정직하게 밝혀 둘 것

- 이 비교는 **순수 Python 반복문** 기준입니다. pandas, polars 같은 라이브러리(안쪽이 C나 Rust로 된 것)를 쓰면 Python 쪽 시간이 크게 줄고 차이도 줄어듭니다. 이 데모는 같은 알고리즘을 두 언어로 직접 쓴 경우를 비교합니다.
- Python의 free-threaded 빌드(`python3.14t`)는 GIL 없이 스레드가 동시에 돌 수 있어서 결과가 다를 수 있습니다. 이 컴퓨터에는 없어서 재지 않았습니다.
- 숫자는 이 기계, 이 날, 이 입력의 값입니다. 다른 기계에서는 다릅니다. 발표 전에 그 자리의 기계에서 `tools/measure.py`를 다시 돌리세요.

## hyperfine이 있다면 (선택)

이 프로젝트는 hyperfine 없이 스스로 잽니다. hyperfine이 설치된 컴퓨터라면 프로세스 시작까지 포함한 전체 시간을 이렇게 비교할 수도 있습니다(이 컴퓨터에서는 실행하지 않았습니다).

```sh
hyperfine --warmup 1 \
  'rust/target/release/claims bench data/claims.csv --threads 1' \
  'rust/target/release/claims bench data/claims.csv --threads 8' \
  'python3 -I python/app.py bench data/claims.csv --threads 1' \
  'python3 -I python/app.py bench data/claims.csv --threads 8'
```

## 직접 해 볼 것

1. `--threads`를 1부터 10까지 바꿔 가며 Rust 처리 시간이 어디서 더 줄지 않는지 찾아보세요. 성능 코어 4개를 넘을 때 어떻게 되나요?
2. `python/claims/parse.py`의 `parse_line`을 조금 빠르게 만들어 보세요(예: dataclass 대신 튜플). Python 1스레드 시간이 얼마나 줄고, 스레드 수를 늘렸을 때의 모양은 바뀌는지 보세요.
