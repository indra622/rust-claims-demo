# 06장. 빌림: &와 &mut

- 앱에서 보기: 대시보드에서 `t`를 누르고 `6` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/process.rs` `Tally::merge`, `Tally::record_payment`, `rust/src/parallel.rs`의 `tally.merge(&part)`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **2주차에 일부 배움 + 미리보기**
- &는 값을 빌려(borrow) 읽기만 하고, &mut는 빌려서 고칩니다. 빌려준 값은 함수가 끝나면 그대로 돌려받습니다.
- 규칙: 고치는 빌림(&mut)이 있는 동안에는 다른 빌림이 없어야 합니다. 한 값은 한 번에 한 곳에서만 고칩니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 집계표를 자기 자신과 합치는 코드는 빌드되지 않습니다(E0502). |
| Python | 모른 채 지나감 | 사람, 테스트 | merge(total, total)도 실행됩니다. 지급 1건이 2건, 185,300원이 370,600원이 됩니다. |
<!-- /자동 -->

`Tally::merge`는 `&mut self`(고칠 집계표)와 `&Tally`(읽기만 할 집계표)를 받습니다. 둘 다 빌림이라, `merge`가 끝나면 두 집계표 모두 원래 주인에게 그대로 있습니다. 2주차 빌림 맛보기에서 본 `&`에, 고치는 빌림 `&mut`가 더해진 것입니다.

규칙은 하나입니다. 어떤 값을 `&mut`로 빌려준 동안에는 그 값을 다른 곳에서 빌릴 수 없습니다. "고치는 사람은 한 번에 한 명"입니다. 그래서 `merge` 안에서 `self`와 `other`는 같은 집계표일 수 없고, 함수를 짠 사람은 그 경우를 걱정하지 않아도 됩니다. 이 규칙은 12장에서 스레드 안전으로 이어집니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
tally.record_payment(&payment)  ->  paid 1, paid_total 185,300
payment는 빌려줬다가 돌려받음: Payment { claim_id: "CLM00000009", amount: 185300 }
total.merge(&tally)  ->  total.paid_total 185,300, tally.paid_total 185,300
```

Python 앱에서 실제로 나온 값:

```text
tally.record_payment(payment) -> paid 1, paid_total 185,300
payment는 그대로: Payment(claim_id='CLM00000009', amount=185300)
merge(total, tally) -> total.paid_total 185,300, tally.paid_total 185,300
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 06 시작]` ~ `[튜토리얼 06 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 45: `pub fn merge(&mut self, other: &Tally) {` | 61: `def merge(total: Tally, other: Tally):` | 차이 |
| 46: `self.lines += other.lines;` | 62: `total.lines += other.lines` | 짝 |
| 47: `self.paid += other.paid;` | 63: `total.paid += other.paid` | 짝 |
| 48: `self.paid_total += other.paid_total;` | 64: `total.paid_total += other.paid_total` | 짝 |
| 49: `self.rejected += other.rejected;` | 65: `total.rejected += other.rejected` | 짝 |
| 50: `self.review += other.review;` | 66: `total.review += other.review` | 짝 |
| 51: `for (mine, theirs) in self.errors.iter_mut().zip(other.errors.iter()) {` | 67: `for i, n in enumerate(other.errors):` | 짝 |

Rust `rust/src/process.rs:45-54`

```rust
pub fn merge(&mut self, other: &Tally) {
    self.lines += other.lines;
    self.paid += other.paid;
    self.paid_total += other.paid_total;
    self.rejected += other.rejected;
    self.review += other.review;
    for (mine, theirs) in self.errors.iter_mut().zip(other.errors.iter()) {
        *mine += theirs;
    }
}
```

Python `python/claims/parallel.py:61-68`

```python
def merge(total: Tally, other: Tally):
    total.lines += other.lines
    total.paid += other.paid
    total.paid_total += other.paid_total
    total.rejected += other.rejected
    total.review += other.review
    for i, n in enumerate(other.errors):
        total.errors[i] += n
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`tally.merge(&tally)`처럼 자기 자신을 넘기면 E0502(고치려고 빌린 값을 읽으려고 또 빌림)입니다.

Python의 `merge(total, total)`은 오류 없이 돌아서 지급 1건, 185,300원이 2건, 370,600원이 됩니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/06-rust.txt`):

```text
바꾼 곳: rust/src/parallel.rs:112
- tally.merge(&part);
+ tally.merge(&tally);
$ cargo check (에러 1개)
error[E0502]: cannot borrow `tally` as mutable because it is also borrowed as immutable
   --> src/parallel.rs:112:21
    |
112 |                     tally.merge(&tally);
    |                     ^^^^^^-----^------^
    |                     |     |     |
    |                     |     |     immutable borrow occurs here
    |                     |     immutable borrow later used by call
    |                     mutable borrow occurs here
```

Python 실수한 줄 (`concepts/tryit/06.py`):

```python
merge(tally, tally)  # ← 실수: 같은 객체를 "고칠 쪽"과 "읽을 쪽"에 함께 넘김
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/06.py
합치기 전: 지급 1건, 185,300원
합친 뒤:   지급 2건, 370,600원
오류 없음
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/parallel.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/parallel.rs`).

```text
원래: tally.merge(&part);
바꿈: tally.merge(&tally);
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/06.py`.

`python3 -I tools/check_tryit.py 06`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
