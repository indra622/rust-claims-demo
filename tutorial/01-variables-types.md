# 01장. 변수와 타입

- 앱에서 보기: 대시보드에서 `t`를 누르고 `1` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parallel.rs` `run_parallel` 끝(스레드 결과 합치기), `rust/src/process.rs` `Tally`의 칸 타입
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **스터디 2주차까지 배운 것**
- let으로 만든 변수는 바꿀 수 없습니다(불변). 값을 고칠 변수에만 let mut를 씁니다.
- 모든 값에는 타입(값의 종류)이 있습니다. 금액은 u64(0 이상 정수)입니다. 컴파일러가 실행 전에 타입을 맞춰 봅니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | mut 없는 변수를 고치는 코드는 빌드되지 않습니다(E0596). |
| Python | 실행 중 오류 | 사람, 테스트 | 상수를 다시 넣어도, 금액 칸에 글자를 넣어도 그 줄은 지나갑니다. 나중에 더할 때 TypeError가 납니다. |

참고: 타입 힌트(int)를 검사하는 mypy를 따로 돌리면 금액에 글자를 넣는 줄은 실행 전에 잡을 수 있습니다. 기본 실행(python3)은 검사하지 않습니다.
<!-- /자동 -->

`run_parallel`은 스레드들이 돌려준 집계표를 하나로 합칩니다. 합칠 그릇 `total`, 스레드별 줄 수 `per_thread`, 최근 오류 `recent`는 반복문 안에서 계속 고치므로 `let mut`입니다. 스레드 결과 `results`는 한 번 받은 뒤 바꾸지 않으므로 `mut`가 없습니다. 무엇이 바뀌는 값인지가 코드에 드러납니다.

타입을 적지 않은 변수도 타입이 있습니다. 컴파일러가 알아냅니다(타입 추론). `Tally::default()`는 `Tally`이고, `Vec::new()`는 나중에 넣는 값을 보고 `Vec<u64>`, `Vec<String>`으로 정해집니다. 금액 칸은 `u64`(0 이상 정수)입니다. 소수(`f64`)를 쓰면 합계에 오차가 생길 수 있어서 원 단위 정수로 둡니다.

Python 판은 같은 일을 `out = ParallelResult(Tally())`로 합니다. 이름에 `mut` 같은 표시가 없어서, 바꾸면 안 되는 값도 다시 대입할 수 있습니다. 타입 표시(`amount: int`)는 읽는 사람을 위한 메모이고, 실행할 때 확인하지 않습니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
let line: &str = "CLM00000009,실손,185300,2026-03-25,완료"
let claim = parse_line(line)  ->  claim.amount: u64 = 185300
let mut tally = Tally::default()  ->  tally.paid_total = 0
tally.record_payment(..) 뒤 tally.paid_total = 185300 (mut라서 고칠 수 있음)
```

Python 앱에서 실제로 나온 값:

```text
line = 'CLM00000009,실손,185300,2026-03-25,완료'  (str)
claim = parse_line(line) -> claim.amount = 185300 (int)
tally = Tally() -> tally.paid_total = 0
tally.record_payment(...) 뒤 tally.paid_total = 185300 (같은 이름, 안의 값이 바뀜)
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 01 시작]` ~ `[튜토리얼 01 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 130: `let mut total = Tally::default();` | 105: `out = ParallelResult(Tally())` | 차이 |
| 133: `for (tally, r) in results {` | 106: `for tally, recent in results:` | 짝 |
| 134: `per_thread.push(tally.lines);` | 107: `out.per_thread.append(tally.lines)` | 짝 |
| 135: `total.merge(&tally);` | 108: `merge(out.tally, tally)` | 차이 |
| 136: `recent.extend(r);` | 109: `out.recent.extend(recent)` | 짝 |

Rust `rust/src/parallel.rs:130-137`

```rust
let mut total = Tally::default();
let mut per_thread = Vec::new();
let mut recent = Vec::new();
for (tally, r) in results {
    per_thread.push(tally.lines);
    total.merge(&tally);
    recent.extend(r);
}
```

Python `python/claims/parallel.py:105-110`

```python
out = ParallelResult(Tally())
for tally, recent in results:
    out.per_thread.append(tally.lines)
    merge(out.tally, tally)
    out.recent.extend(recent)
out.recent = out.recent[-KEEP_RECENT:]
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`let mut total`에서 `mut`를 빼면 `total.merge(&tally)`에서 E0596(고칠 수 없는 변수를 고치려 함)이 납니다. 컴파일러가 고치려는 줄과 "`mut`를 붙이라"는 도움말을 같이 보여 줍니다.

Python은 `KEEP_RECENT`를 0으로 바꿔도, 금액 칸에 글자 `"185300"`을 넣어도 그 자리에서는 아무 일이 없습니다. 나중에 더하기를 할 때에야 `TypeError`가 납니다. 잘못 넣은 곳과 오류가 난 곳이 다릅니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/01-rust.txt`):

```text
바꾼 곳: rust/src/parallel.rs:130
- let mut total = Tally::default();
+ let total = Tally::default();
$ cargo check (에러 1개)
error[E0596]: cannot borrow `total` as mutable, as it is not declared as mutable
   --> src/parallel.rs:135:9
    |
135 |         total.merge(&tally);
    |         ^^^^^ cannot borrow as mutable
    |
help: consider changing this to be mutable
    |
130 |     let mut total = Tally::default();
    |         +++
```

Python 실수한 줄 (`concepts/tryit/01.py`):

```python
parallel.KEEP_RECENT = 0  # ← 실수: "바꾸지 않을 값"도 다시 대입된다
claim.amount = "185300"  # ← 실수: 타입 표시는 int인데 str을 넣어도 막지 않는다
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/01.py
KEEP_RECENT = 0 대입: 오류 없음
claim.amount = '185300' 대입: 오류 없음
Traceback (most recent call last):
  File "concepts/tryit/01.py", line 20, in <module>
    tally.record_payment(Payment(claim.claim_id, claim.amount))  # 여기서야 실행 중 오류
    ~~~~~~~~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "python/claims/process.py", line 36, in record_payment
    self.paid_total += payment.amount
TypeError: unsupported operand type(s) for +=: 'int' and 'str'
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/parallel.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/parallel.rs`).

```text
원래: let mut total = Tally::default();
바꿈: let total = Tally::default();
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/01.py`.

`python3 -I tools/check_tryit.py 01`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
