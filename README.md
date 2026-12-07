# Rust와 Python으로 만든 보험 청구 처리기 (Rust 스터디 자료)

**English summary.** This repository is a study kit for people who know some Python and are learning Rust. It has the same insurance-claim processor written twice, in Rust and in Python. The two apps give the same result, and an in-app tutorial (14 steps) shows which mistakes Rust stops at compile time while Python runs them without an error. The claim data is fake: a script makes it from a fixed seed. The text in the apps and the documents is in Korean.

같은 보험 청구 처리기를 Rust와 Python으로 한 벌씩 만들었습니다. Rust의 소유권, 빌림, `match` 같은 규칙이 실제 프로그램에서 어떤 실수를 **실행 전에(컴파일 때)** 막아 주는지, 같은 실수를 Python에서 하면 어떻게 되는지 나란히 봅니다. Python을 조금 알고 Rust를 배우는 중인 스터디원을 위해 만들었습니다. 청구 데이터는 시드(난수 시작값)로 만든 **가짜 데이터**입니다.

- 처음이면: 아래 [3분 시작](#3분-시작)을 따라 앱을 띄우고 `t`(튜토리얼)와 `v`(데이터 보기)를 눌러 보세요. Rust와 Python을 설치하지 않았다면 [Docker로 돌려 보기](#docker로-돌려-보기-설치-없이)가 가장 빠릅니다.
- 그다음: 혼자 공부하려면 [혼자 공부하기](#혼자-공부하기-긴-길), 스터디에서 발표하려면 [발표하기](#발표하기-짧은-길-2030분)로 가세요.

## 화면 미리보기

아래는 모두 실제 앱(Rust 판, 터미널 95x45)을 돌려 글자 그대로 캡처한 것입니다. 길어서 일부만 실었습니다. 한글 글꼴에 따라 상자 테두리가 조금 어긋나 보일 수 있습니다.

**대시보드** (`run`): 100만 건을 처리한 결과입니다. 맨 위에 "이 앱이 하는 일" 칸이 있습니다.

```text
 Rust 청구 처리기 [대시보드] | data/claims.csv | 스레드 4
┌ 진행 ───────────────────────────────────────────────────────────────────────────────────────┐
│██████████████████완료 1,000,000/1,000,000줄  초당 6,149,114건  경과 0.16초 █████████████████│
└─────────────────────────────────────────────────────────────────────────────────────────────┘
┌ 이 앱이 하는 일 ────────────────────────────────────────────────────────────────────────────┐
│하는 일   보험 청구 목록(CSV)을 한 줄씩 읽어 지급, 반려, 정밀 심사, 오류로 나누고, 건수와    │
│          지급 총액을 셉니다.                                                                │
│CSV 한 줄 청구번호,상품,금액(원),접수일,서류 상태. 예:                                       │
│          CLM00000001,자동차,974940,2026-04-25,완료                                          │
│규칙      위에서부터 차례로 봅니다. 줄이 깨졌으면 오류. 서류가 누락이면 반려. 금액이 상품별  │
│          기준(실손 300만, 자동차 2,000만, 상해 1,000만, 화재 5,000만 원)을 넘으면 정밀 심사.│
│          나머지는 지급.                                                                     │
│두 구현   Rust 판과 Python 판이 같은 일을 하고, 결과도 똑같습니다(bench의 RESULT 줄로 확인). │
│          v를 누르면 줄마다 판정을 봅니다.                                                   │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
┌ 상태별 건수 ─────────────────────────┐┌ 스레드별 처리량 ────────────────────────────────────┐
│지급                 905,190건        ││#1  █████████████████████████████████████   250,000  │
│반려                  79,754건        ││#2  █████████████████████████████████████   250,000  │
│정밀 심사             14,092건        ││#3  █████████████████████████████████████   250,000  │
│오류                     964건        ││#4  █████████████████████████████████████   250,000  │
│지급 총액  2,019,151,726,820원        ││                                                     │
(아래 칸 생략: 상태별 건수, 스레드별 처리량, 최근 오류, 컴파일러 상태, 안내)
```

**튜토리얼 4단계 "소유권과 이동"에서 `x`**: 같은 실수(같은 승인서로 두 번 지급)를 했을 때 왼쪽은 Rust 컴파일 에러, 오른쪽은 Python 실행 결과입니다. Python은 오류 없이 돈을 두 번 지급합니다.

```text
 Rust 청구 처리기 [튜토리얼 4/14 소유권과 이동] | data/claims.csv | 스레드 4
┌ 04/14 소유권과 이동 (스터디 2주차까지 배운 것) ─────────────────────────────────────────────┐
│• 값마다 주인(소유자)이 하나입니다. pay(self)처럼 self를 받는 함수에 값을 넘기면 주인이      │
│  바뀝니다. 이것이 이동(move)입니다.                                                         │
│• 승인서는 pay 안으로 이동해 사라집니다. 같은 승인서로 또 지급하면 컴파일 오류(E0382)입니다. │
│같은 실수를 하면 (언제 알게 되나, 누가 막아 주나)                                            │
│Rust    (컴파일 때, 컴파일러) 같은 승인서로 두 번 지급하는 코드는 빌드되지 않습니다.         │
│Python  (모른 채 지나감, 사람, 테스트) 실행은 되고, 185,300원 청구에 370,600원을 지급합니다. │
│        오류도 없습니다.                                                                     │
│참고    pay 안에 "이미 지급함" 표시를 두고 검사하면 막을 수 있습니다. 그 검사는 사람이 넣고, │
│        걸리면 실행 중에 오류가 납니다.                                                      │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
┌ Rust: 컴파일 에러 ───────────────────────────┐┌ Python: 실행 결과 ──────────────────────────┐
│바꾼 곳: cargo check --features               ││실수한 줄 (concepts/tryit/04.py):            │
│  demo-double-pay                             ││tally.record_payment(approved.pay())  # ←    │
│(소스의 [장면] 코드가 켜짐. 장면 대본 demo/   ││  실수: 같은 승인서로 또 지급                │
│  참고)                                       ││$ python3 -I concepts/tryit/04.py            │
│$ cargo check (에러 1개)                      ││지급 2건, 지급 총액 370,600원 (1건,          │
│error[E0382]: use of moved value: `approved`  ││  185,300원이어야 함)                        │
│   --> src/process.rs:84:29                   ││오류 없음                                    │
│    |                                         ││                                             │
│ 74 |         Verdict::Approve(approved) => { ││                                             │
│    |                          -------- move  ││                                             │
│      occurs because `approved` has type      ││                                             │
│      `ApprovedClaim`, which does not         ││                                             │
│      implement the `Copy` trait              ││                                             │
(아래 생략)
```

**데이터 보기** (`v`): `g` `9804` `Enter`로 깨진 줄(금액이 "약216220")로 간 화면입니다. 줄마다 판정과 이유가 나옵니다.

```text
 Rust 청구 처리기 [데이터 보기] | data/claims.csv | 스레드 4
┌ 데이터 보기 ────────────────────────────────────────────────────────────────────────────────┐
│걸러 보기: 전체  9,803번째 / 1,000,000건  (전체 데이터 1,000,000줄)                          │
│f를 처음 누르면 전체 줄을 한 번 판정합니다. 그 전에는 화면에 보이는 줄만 판정합니다.         │
│9,804번 줄로 감                                                                              │
│* 표시 = 튜토리얼에서 따라가는 청구 CLM00000009 (c로 바로 가기)                              │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
┌ 줄마다 판정 (parse_line + process_claim 결과) ──────────────────────────────────────────────┐
│       줄 청구번호    상품       금액(원) 접수일     서류   판정      이유                   │
│     9802 CLM00009801 자동차    1,291,730 2026-02-01 완료   지급      자동차 기준 2,000만 원…│
│     9803 CLM00009802 실손         38,440 2026-02-19 완료   지급      실손 기준 300만 원 이… │
│     9804 원문: CLM00009803,상해,약216220,2026-01-18,완료   오류      금액이 0 이상 정수가 … │
│     9805 CLM00009804 실손        284,600 2026-11-16 완료   지급      실손 기준 300만 원 이… │
│     9806 CLM00009805 자동차   29,415,980 2026-08-06 보완중 정밀 심사 자동차 기준 2,000만 원…│
(아래 줄 생략)
┌ 고른 줄 ────────────────────────────────────────────────────────────────────────────────────┐
│9804번 줄 원문: CLM00009803,상해,약216220,2026-01-18,완료                                    │
│판정: 오류. 이유: 금액이 0 이상 정수가 아님 "약216220"                                       │
│                                                                                             │
└─────────────────────────────────────────────────────────────────────────────────────────────┘
 ↑/↓ PgUp/PgDn 이동 | g 줄 번호로 | f 걸러 보기 | c 튜토리얼 청구 | Esc 대시보드 | q 끝내기
```

## 이 앱이 하는 일

- 보험 청구 목록(CSV)을 받아 한 건씩 **지급, 반려, 정밀 심사, 오류**로 나누고, 건수와 지급 총액을 셉니다.
- CSV 한 줄은 청구번호, 상품, 금액(원), 접수일, 서류 상태입니다. 예: `CLM00000001,자동차,974940,2026-04-25,완료`
- 규칙 네 개를 위에서부터 차례로 봅니다:
  1. 줄이 깨졌으면 오류
  2. 서류가 누락이면 반려
  3. 금액이 상품별 기준(실손 300만, 자동차 2,000만, 상해 1,000만, 화재 5,000만 원)을 넘으면 정밀 심사
  4. 나머지는 지급
- 같은 일을 Rust와 Python이 똑같이 하고, 결과도 똑같습니다. `bench` 명령 마지막의 `RESULT` 줄이 두 구현에서 같으면 집계 결과(상태별 건수, 지급 총액, 오류 종류별 건수)가 같다는 뜻입니다. 금액은 원 단위 정수로만 다룹니다.

시드 42, 100만 건의 결과(두 구현 같음):

```text
RESULT lines=1000000 paid=905190 paid_total=2019151726820 rejected=79754 review=14092 errors=408/0/137/280/139/0
```

## 준비물과 설치

macOS(Apple 실리콘 Mac)에서만 확인했습니다. Linux와 Windows에서는 확인하지 않았습니다.

| 도구 | 꼭 필요? | 확인한 버전 | 설치 |
|---|---|---|---|
| Rust (rustc, cargo) | 예 | 1.96.1 | [rustup](https://rustup.rs/) 안내를 따르면 됩니다. 의존 crate(Rust 라이브러리 묶음)는 `ratatui` 하나이고, 첫 빌드 때 cargo가 받아 옵니다. |
| Python 3 | 예 | 3.14.6 | 표준 라이브러리만 씁니다(화면은 `curses`). pip로 설치할 것이 없습니다. |
| tmux | 발표 화면에만 | 3.6a | `brew install tmux` (터미널 한 창을 여러 칸으로 나누는 도구) |
| bacon | 발표 화면에만 | 3.26.0 | `brew install bacon` 또는 `cargo install bacon` (저장할 때마다 컴파일러 검사를 돌리는 도구) |
| hyperfine | 속도 측정에만 | 2.0.0 | `brew install hyperfine` (명령의 실행 시간을 재는 도구). 없으면 앱이 자체 측정으로 대신합니다. |
| Docker | 설치 없이 돌려 볼 때만 | 29.8.2 (OrbStack) | 아래 [Docker로 돌려 보기](#docker로-돌려-보기-설치-없이). 이때는 Rust와 Python을 설치하지 않아도 됩니다. |

Python 버전에 대해 확인한 것:

- **3.10보다 낮으면 실행되지 않습니다.** 코드가 `match` 문(3.10에 생김)을 씁니다. macOS에 기본으로 들어 있는 Python 3.9.6에서 `SyntaxError`가 나는 것을 확인했습니다.
- 3.13.12와 3.14.6에서 모든 테스트가 통과합니다. 3.11.15와 3.12.13에서는 `bench`의 `RESULT`가 같게 나오지만, 튜토리얼의 저장한 출력과 비교하는 테스트 1개가 실패합니다. Python이 오류 위치를 가리키는 표시(`~~~^^^`)의 모양이 버전마다 달라서입니다. 앱의 동작과는 관계없습니다.
- 3.10은 확인하지 않았습니다.

터미널 크기: 앱만 띄울 때는 가로 100칸, 세로 30줄 이상이 필요합니다. 대시보드의 "이 앱이 하는 일" 칸은 세로 40줄 이상일 때만 나옵니다. 발표 화면(`demo/start.sh`)은 가로 160칸, 세로 45줄 이상이 필요합니다.

## 3분 시작

저장소 맨 위 폴더에서 차례로 실행합니다.

```sh
# 1. 가짜 데이터 만들기: 시드 42, 100만 건 (깨진 줄 약 0.1% 포함) -> data/claims.csv (약 45MB)
python3 -I data/gen.py

# 2. Rust 빌드 (실행 파일: rust/target/release/claims)
(cd rust && cargo build --release)

# 3. 두 구현의 결과가 같은지 확인 (두 줄이 같으면 됨)
rust/target/release/claims bench data/claims.csv | grep RESULT
python3 -I python/app.py bench data/claims.csv | grep RESULT

# 4. 대시보드 띄우기 (Rust 판)
rust/target/release/claims run data/claims.csv
```

대시보드가 뜨면:

1. `t`를 누릅니다. 튜토리얼 목차가 나옵니다. `→`나 `Enter`로 넘기고, `4`를 누르면 4단계 "소유권과 이동"으로 갑니다. `x`를 누르면 위 미리보기처럼 Rust 에러와 Python 결과가 나옵니다. `t`를 다시 누르면 대시보드로 돌아옵니다.
2. `v`를 누릅니다. 데이터 보기가 나옵니다. `g` `9804` `Enter`로 깨진 줄로 가고, `f`를 몇 번 눌러 판정별로 걸러 봅니다. `Esc`로 대시보드로 돌아옵니다.
3. `q`를 누르면 끝납니다.

Python 판도 명령 구조가 같습니다: `python3 -I python/app.py run data/claims.csv`. Python 판에는 속도 측정 화면(`b`)이 없습니다.

`-I`는 Python을 격리 모드로 실행하는 옵션입니다. 현재 폴더의 파일이나 환경 변수가 Python에 섞이지 않게 합니다.

## Docker로 돌려 보기 (설치 없이)

Rust와 Python을 설치하지 않았다면 Docker만으로 돌려 볼 수 있습니다. 저장소 맨 위 폴더에서 실행합니다.

```sh
# 이미지 만들기: Rust 빌드와 테스트, 가짜 데이터(100만 건) 만들기까지 (처음에는 1~2분)
docker build -t rust-claims-demo .

# 대시보드 (Rust 판). t 튜토리얼, v 데이터 보기, q 끝내기
docker run -it --rm rust-claims-demo

# 대시보드 (Python 판)
docker run -it --rm rust-claims-demo python

# 튜토리얼부터 (Rust 판)
docker run -it --rm rust-claims-demo tutorial

# 화면 없이 두 구현의 결과와 측정값만 (RESULT 두 줄이 같으면 결과가 같음)
docker run --rm rust-claims-demo bench
```

- 화면을 띄울 때는 `-it`가 꼭 필요합니다. 빼면 안내 문장만 나오고 끝납니다.
- 뒤에 옵션을 붙이면 앱에 그대로 넘어갑니다. 예: `docker run -it --rm rust-claims-demo rust --threads 8`
- 이미지에는 Rust 실행 파일, Python 3.14.6(표준 라이브러리만), 저장소 파일, 미리 만든 데이터가 들어 있습니다. 크기는 약 195MB(arm64)이고, 그중 데이터가 45MB입니다. 데이터를 이미지를 만들 때 넣어 두어서, `docker run`마다 데이터를 다시 만들지 않습니다(만들면 매번 약 3초).
- 발표 화면(tmux, bacon, hyperfine)은 이미지에 넣지 않았습니다. bacon은 소스를 고치며 쓰는 도구라 로컬 설치가 맞습니다. 발표하려면 아래 [준비물과 설치](#준비물과-설치)대로 설치하세요.
- 속도 비교는 로컬 설치에서 하세요. 컨테이너 안에서는 Rust의 스레드 효과가 거의 보이지 않았습니다(이 Mac의 OrbStack에서 처리 시간이 스레드 1개 0.12초, 4개 0.10초, 8개 0.12초. 로컬에서는 8개일 때 0.03초). 원인은 조사하지 않았습니다.
- 확인한 환경: Apple 실리콘 Mac의 OrbStack(docker 29.8.2)에서 arm64 이미지를 만들어 대시보드, 튜토리얼, 데이터 보기, `bench`를 확인했습니다. amd64 이미지는 같은 Mac에서 `--platform linux/amd64`로 만들어(에뮬레이션) `bench`와 Python 판 화면만 확인했습니다. 실제 amd64 기계와 Linux, Windows의 Docker에서는 확인하지 않았습니다.

## 혼자 공부하기 (긴 길)

1. **튜토리얼 14단계.** 앱에서 `t`를 누르거나 `tutorial/`의 장별 문서를 봅니다. 앱 화면과 문서는 같은 순서, 같은 내용입니다. 단계마다 다음이 있습니다:
   - 이 개념이 걸리는 앱 코드
   - 같은 실수를 Rust와 Python에서 하면 **언제 알게 되나**(컴파일 때, 실행 중, 모른 채 지나감), **누가 막아 주나**(컴파일러, 사람, 테스트). Python에도 일부 막는 도구(타입 힌트와 mypy, `dataclass(frozen=True)`, `with` 문 등)가 있는 단계는 "기본은 아니다"까지 적었습니다.
   - 청구 `CLM00000009` 한 건이 처리되며 갖는 실제 값
   - Rust 코드(왼쪽)와 Python 코드(오른쪽). 대응하는 줄은 같은 높이에 두고, 차이 나는 줄은 ▶ 표시와 노란 글자로 강조합니다.
2. **`x`로 같은 실수를 두 언어에서 비교.** 튜토리얼 단계에서 `x`를 누르면 이 개념을 어긴 코드의 결과가 나옵니다. 왼쪽은 Rust 컴파일 에러, 오른쪽은 Python 실행 결과이고, 둘 다 실제로 실행해 저장한 출력입니다. 직접 해 보고 싶으면 문서의 "직접 해 보기" 절대로 코드를 고쳐 `cargo check`를 돌려 보세요.
3. **데이터 보기로 깨진 줄 직접 보기.** 대시보드에서 `v`를 누르고 `f`를 네 번 누르면 오류 줄만 남습니다. 9단계(Option, Result와 ?)에서 본 오류 처리가 실제 데이터에서 어떤 줄을 걸러 내는지 봅니다.

스터디 범위는 스터디 몇 주차에 배운 것인지 표시합니다(1주차: 변수와 타입, 2주차: 소유권과 이동, Copy/Clone, 함수와 소유권, 빌림 맛보기, 3주차: match, 4주차: 구조체와 enum). 나머지는 "미리보기"입니다.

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

## 발표하기 (짧은 길, 20~30분)

스터디에서 화면을 띄워 놓고 보여 주는 순서입니다. 세부 설정과 전체 진행표(약 32분)는 [docs/presenting.md](docs/presenting.md)에 있습니다.

```sh
sh demo/start.sh      # 발표 화면 띄우기 (데이터가 없으면 만들고, Rust를 빌드함)
sh demo/start.sh -r   # 코드를 고친 뒤 다시 띄우기
sh demo/stop.sh       # 닫기
```

발표 화면은 tmux 창 하나를 세 칸으로 나눕니다. 왼쪽은 앱, 오른쪽 위는 bacon(저장할 때마다 `cargo check`), 오른쪽 아래는 조작용 셸입니다.

| 순서 | 보여 줄 것 | 시간 | 대본 |
|---|---|---|---|
| 1 | 대시보드의 "이 앱이 하는 일" 칸으로 규칙 4개와 두 구현이 같은 결과를 낸다는 것 | 3분 | |
| 2 | 장면 1, 이중 지급 (소유권과 이동): 같은 승인서로 두 번 지급하면 Rust는 E0382, Python은 오류 없이 두 번 지급 | 5분 | [scene-1](demo/scene-1-double-pay.md) |
| 3 | 장면 2, "보류" 상태 추가 (`match`): 새 상태를 하나 더하면 Rust는 처리하지 않은 곳 두 곳을 E0004로 알려 줌, Python은 조용히 세지 않음 | 5분 | [scene-2](demo/scene-2-hold-state.md) |
| 4 | 장면 4, 데이터 경쟁 (빌림 규칙): 스레드 여럿이 잠금 없이 같은 총액을 고치면 Rust는 E0499, Python은 총액이 틀림 | 6분 | [scene-4](demo/scene-4-data-race.md) |
| 5 | 속도 화면: 앱에서 `b`를 한 번 눌러 스레드 1/4/8 비교 (hyperfine, 약 30초) | 4분 | [scene-3](demo/scene-3-parallel.md) |
| 6 | 튜토리얼 한두 단계만 `t`로 열어 `x`로 좌우 비교 (예: 4단계, 3단계) | 4분 | |
| 7 | 질문 | 3분 | |

장면은 오른쪽 아래 칸에서 `python3 -I demo/toggle.py 1 on`처럼 켜고 `... 1 off`로 끕니다(2, 4도 같음). 켜면 bacon 칸과 앱의 "컴파일러 상태" 칸에 에러가 바로 나옵니다.

질문이 나오면 볼 곳:

- Python에서 같은 장면을 실행하는 `--demo` 스위치, cargo feature로 장면을 켜는 방법, 장면별 태그: [docs/presenting.md](docs/presenting.md)의 "장면별 태그와 켜는 방법"
- bacon이 저장을 감지하는 원리와 설정: [docs/presenting.md](docs/presenting.md)의 "bacon" 절
- 속도를 잰 조건과 표: [docs/measure.md](docs/measure.md)

## 키

화면 맨 아래 줄에 지금 쓸 수 있는 키가 나옵니다.

| 키 | 대시보드 | 튜토리얼 | 데이터 보기 | 속도 측정 화면 (Rust 판) |
|---|---|---|---|---|
| `t` | 튜토리얼 열기(목차부터) | 대시보드로 | | 튜토리얼 열기 |
| `v` | 데이터 보기 열기 | | 대시보드로 | 데이터 보기 열기 |
| `b` | 속도 측정 화면을 열고 측정 시작 (Rust 판) | | | 다시 측정 |
| `Tab` | 속도 측정 화면으로 (측정은 시작하지 않음, Rust 판) | | | 대시보드로 |
| `r` | 처리가 끝난 뒤 다시 실행 | | | |
| `Esc` | 끝내기 | 대시보드로 | 대시보드로 (줄 번호를 치는 중이면 입력만 그만) | 끝내기 |
| `q` | 끝내기 | 끝내기 | 끝내기 | 끝내기 |
| `→`, `Enter`, `Space` | | 다음 단계 | | |
| `←` | | 이전 단계 | | |
| `1`~`9` | | 그 단계로. 10~14단계는 두 숫자를 1초 안에 (`1` `2` → 12단계) | | |
| `x` | | 직접 해 보기(Rust 에러와 Python 결과) / 다시 누르면 코드로 | | |
| `↑`/`↓`, `PgUp`/`PgDn`, `Home`/`End` | | | 한 줄, 한 화면, 맨 앞/맨 끝 | |
| `g` 숫자 `Enter` | | | 그 파일 줄 번호로 (머리줄이 1번 줄) | |
| `f` | | | 걸러 보기: 전체 → 지급 → 반려 → 정밀 심사 → 오류 → 전체 | |
| `c` | | | 튜토리얼에서 따라가는 청구 `CLM00000009`로 | |

명령(`run`, `tutorial`, `bench`)과 옵션, 키의 자세한 설명은 [docs/reference.md](docs/reference.md)에 있습니다.

## 알아 둘 것

- **속도 비교는 순수 Python 반복문 기준입니다.** 이 앱의 Python 판은 표준 라이브러리만 쓰고 줄마다 Python 코드로 처리합니다. pandas처럼 안쪽이 C나 Rust로 된 라이브러리를 쓰면 차이가 줄어듭니다.
- **측정값은 한 기계에서 잰 것입니다.** Mac mini(Apple M4, 메모리 24GB), macOS 26.6.2, Python 3.14.6(GIL 있는 일반 빌드), 2026-12-07. 예: 100만 건 처리 시간(파일 읽기 제외) Rust 1스레드 0.134초, 8스레드 0.029초, Python 1스레드 1.170초, 8스레드 1.149초. 다른 기계에서는 숫자가 다르니 발표 전에 그 기계에서 다시 재세요. GIL이 없는 Python free-threaded 빌드(`python3.14t`)는 스레드 결과가 다를 수 있고, 재지 않았습니다. 자세한 조건과 표: [docs/measure.md](docs/measure.md)
- **데이터 경쟁(장면 4)의 Python 결과는 환경에 따라 다릅니다.** 만든 기계에서는 `--demo race`가 10번 중 10번 총액이 틀렸지만, 다른 기계나 Python 버전에서는 덜 틀어지거나 맞게 나올 수도 있습니다. 발표 전에 두세 번 돌려 보세요.
- **bacon이 저장을 놓칠 때가 있습니다.** 만든 기계(bacon 3.26.0)에서는 편집기로 파일을 고쳐 저장해도 bacon이 다시 검사하지 않는 일이 자주 있었습니다. `demo/toggle.py`는 이를 피하도록 만들었습니다. 편집기로 직접 고쳤는데 bacon 칸이 그대로라면 `(cd rust && bacon --send rerun)`을 실행하세요.
- **mypy는 실행해 보지 않았습니다.** 튜토리얼에서 mypy(따로 설치하는 Python 타입 검사 도구)에 관한 문장은 mypy 문서를 기준으로 썼습니다.
- **Python 판의 데이터 보기에서 첫 `f`는 약 1.5초 걸립니다.** 100만 줄을 한 번 모두 판정하기 때문입니다(Rust 판은 약 0.14초). 그 뒤의 `f`는 빠릅니다.
- 튜토리얼과 문서에 붙인 컴파일 에러는 모두 rustc 1.96.1에서 실제로 나온 출력입니다. 다른 버전에서는 문구나 줄 표시가 조금 다를 수 있습니다.

## 더 보기

### 테스트

```sh
(cd rust && cargo test)
python3 -I -m unittest discover -s python/tests -t python
python3 -I tools/tutorial_docs.py --check   # 튜토리얼 문서가 소스와 맞는지
python3 -I tools/check_tryit.py             # 직접 해 보기 출력이 지금 코드에서도 나오는지 (1~2분)
```

두 앱의 데이터 보기 판정이 같은지는 두 테스트(Rust `viewer::tests::same_verdicts_as_fixture`, Python `test_viewer.py`)가 같은 기대 결과 `concepts/viewer/expected.tsv`와 비교해 확인합니다.

### 폴더

| 경로 | 내용 |
|---|---|
| `data/gen.py` | 데이터 생성기(시드 고정, `--count`로 건수 지정, 깨진 줄 섞기). 만든 CSV는 저장소에 넣지 않음 |
| `rust/src/` | `model.rs`(타입, 상태 전이), `parse.rs`, `process.rs`, `parallel.rs`, `tui.rs`, `guide.rs`(대시보드 안내 문구, 이 앱이 하는 일), `viewer.rs`(데이터 보기), `tutorial.rs`(튜토리얼 내용, 따라가기 값), `tutorial_view.rs`(튜토리얼 화면), `measure.rs`, `race_demo.rs`(장면 4), `bench_runner.rs`(앱 안 hyperfine 측정), `bacon.rs`(bacon 내보내기 읽기) |
| `python/` | `app.py`(진입점), `claims/` 아래 같은 이름의 모듈(`viewer.py`가 데이터 보기), `claims/demo.py`(장면 스위치), `claims/race.py`(장면 4), `tests/` |
| `tutorial/` | 튜토리얼 장별 문서 01~14 (Rust 개념) |
| `concepts/` | 튜토리얼 원본: `steps.txt`(단계 내용), `sample.csv`(데이터 앞 12줄), `tryit/`(직접 해 보기 Python 파일과 저장한 출력), `track-rust.txt`, `viewer/`(데이터 보기 판정 비교용 샘플과 기대 결과) |
| `docs/` | 자세한 문서: `reference.md`(명령, 키, 규칙), `presenting.md`(발표), `measure.md`(측정), `dashboard.md`(화면 구조) |
| `demo/` | 장면 1~4 대본, `run-scene-3.sh`, `start.sh`(발표 화면), `stop.sh`(발표 화면 닫기), `panel-help.sh`(조작 칸 안내), `toggle.py`(장면 줄 토글) |
| `Dockerfile`, `docker/entrypoint.sh`, `.dockerignore` | Docker 이미지(Rust 빌드 단계 + Python 실행 단계)와 진입점(`rust`, `python`, `tutorial`, `bench` 고르기) |
| `rust/bacon.toml` | bacon 설정(`check` 작업, 위치 내보내기, `listen`) |
| `tools/measure.py` | 반복 측정과 결과 일치 확인 |
| `tools/check_tryit.py` | 튜토리얼 직접 해 보기 출력이 지금 코드에서도 나오는지 확인(`--update`로 다시 저장) |
| `tools/viewer_fixture.py` | `concepts/viewer/`를 다시 만듦(시드 42 데이터 앞 1,000줄 + 깨진 줄 전부 + 손으로 쓴 줄 3개, 기대 판정은 Python 판 결과) |
| `tools/tutorial_docs.py` | 튜토리얼 문서의 자동 칸(코드, 값, 출력)을 다시 채움(`--check`로 확인만) |

### 자세한 문서

| 문서 | 내용 |
|---|---|
| [docs/reference.md](docs/reference.md) | 명령과 옵션, 키 자세히, 처리 규칙, 튜토리얼 문서와 직접 해 보기 출력을 만드는 방법, 테스트 |
| [docs/presenting.md](docs/presenting.md) | 발표 화면(`start.sh`), bacon 설정과 주의, 장면 켜는 방법, 장면별 태그, 전체 진행표(약 32분) |
| [docs/measure.md](docs/measure.md) | 측정 요약, 자체 bench와 hyperfine으로 잰 표, 데이터 보기 걸러 보기 시간 |
| [docs/dashboard.md](docs/dashboard.md) | 대시보드, 튜토리얼 화면, 데이터 보기가 어떻게 만들어졌는지 |
| [demo/](demo/) | 장면 1~4 대본 |

### 이전 판과 태그

- `step-01`~`step-07`: 처음 판 튜토리얼(실행 순서 기준 7장: 데이터 모델, CSV, 상태 전이, match, 스레드, TUI, 측정). 그중 TUI와 측정 장은 [docs/dashboard.md](docs/dashboard.md), [docs/measure.md](docs/measure.md)로 옮겼습니다.
- `scene-1`~`scene-4`: 장면 코드를 더한 커밋
- `followup-01`~`followup-07`: 그 뒤 고친 판. `followup-03`에서 튜토리얼이 Rust 개념 14단계로 바뀌었고, `followup-04`에서 Python 대비를 강화했고, `followup-05`에서 "이 앱이 하는 일" 칸과 데이터 보기가 생겼고, `followup-06`에서 README를 공개용으로 다시 썼고, `followup-07`에서 MIT 라이선스와 Docker가 생겼습니다.

## 라이선스

MIT 라이선스입니다. 전문은 [LICENSE](LICENSE) 파일에 있습니다.
