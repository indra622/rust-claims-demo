# 04장. match와 상태 추가: 정밀 심사

- 태그: `step-04`
- 이번 장에서 늘어나는 기능: "금액이 기준을 넘으면 정밀 심사" 규칙, 합계 확인, 두 구현 비교용 `RESULT` 줄

## 지금 만드는 것

심사 결과에 경우가 하나 늘어납니다.

| 순서 | 조건 | 결과 |
|---|---|---|
| 1 | 서류가 누락 | 반려 |
| 2 | 금액이 상품별 기준을 **넘음** | 정밀 심사 |
| 3 | 나머지 | 지급 |

상품별 기준 금액: 실손 3,000,000원, 자동차 20,000,000원, 상해 10,000,000원, 화재 50,000,000원. 기준과 같은 금액은 지급입니다.

## Rust: enum에 경우를 하나 더하면 컴파일러가 빠진 곳을 찾아 준다

`Verdict`에 `Escalate`를 더하고 `review`에 규칙을 넣기만 하고 `process.rs`는 그대로 두면, 빌드가 실패합니다. 실제 출력(rustc 1.96.1, `step-04` 코드 기준. 이후 장에서 코드가 늘면 줄 번호는 달라질 수 있음)입니다.

```text
error[E0004]: non-exhaustive patterns: `Verdict::Escalate(_)` not covered
   --> src/process.rs:30:11
    |
 30 |     match claim.review() {
    |           ^^^^^^^^^^^^^^ pattern `Verdict::Escalate(_)` not covered
    |
note: `Verdict` defined here
   --> src/model.rs:105:10
    |
105 | pub enum Verdict {
    |          ^^^^^^^
...
108 |     Escalate(Claim),        // 04장: 정밀 심사 (금액이 기준 초과)
    |     -------- not covered
    = note: the matched value is of type `Verdict`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
    |
 35 ~         Verdict::Reject(_claim) => tally.rejected += 1,
 36 ~         Verdict::Escalate(_) => todo!(),
```

`match`는 **모든 경우를 다뤄야** 컴파일됩니다(exhaustive, 빠짐없음). 그래서 상태를 하나 더하면, 그 상태를 처리해야 하는 곳을 컴파일러가 하나하나 짚어 줍니다. 고친 코드입니다.

```rust
match claim.review() {
    Verdict::Approve(approved) => {
        let payment = approved.pay();
        tally.record_payment(&payment);
    }
    Verdict::Reject(_claim) => tally.rejected += 1,
    Verdict::Escalate(_claim) => tally.review += 1,
}
```

주의: `_ => {}`(나머지 전부) 갈래를 써 두면 이 도움을 받지 못합니다. 새 경우가 `_`로 조용히 들어가기 때문입니다. 상태 enum에는 `_`를 되도록 쓰지 않습니다.

## Python 대응 코드: match가 있어도 빠짐 검사는 없다

```python
match review(claim):
    case Approve(approved):
        payment = approved.pay()
        tally.record_payment(payment)
    case Reject():
        tally.rejected += 1
    case Escalate():
        tally.review += 1
```

Python 3.10부터 `match` 문이 있고 모양도 비슷합니다. 하지만 `case Escalate()`를 빠뜨려도 **오류도 경고도 없이** 실행됩니다. 정밀 심사 건은 어느 갈래에도 맞지 않아 그냥 지나가고, 집계에서 사라집니다. 이 컴퓨터에서 `case Escalate()`를 지운 사본으로 10만 건을 돌린 실제 결과입니다.

```text
합계 확인: 지급+반려+정밀 심사+오류 = 98,661 / 전체 100,000 (안 맞음!)
RESULT lines=100000 paid=90472 paid_total=201656952550 rejected=8114 review=0 errors=29/0/8/30/8/0
```

1,339건이 사라졌습니다. 이 장에서 "합계 확인" 줄을 더한 이유가 이것입니다. Python에서는 이런 확인을 **실행 결과로** 해야 합니다.

## 무엇이 다른가

| 질문 | Rust | Python |
|---|---|---|
| 새 상태를 처리하는 곳을 빠뜨리면? | 컴파일 오류 E0004, 빠진 곳의 파일과 줄 번호 | 실행됨. 그 건은 조용히 사라짐 |
| 언제 알게 되나? | 빌드할 때 | 결과 숫자가 이상하다고 누군가 눈치챌 때 |

라이브 데모 장면 2(`demo/scene-2-hold-state.md`)는 같은 일을 "보류" 상태로 한 번 더 보여 줍니다.

## RESULT 줄

이 장부터 `bench`가 마지막에 이런 줄을 찍습니다.

```text
RESULT lines=100000 paid=90472 paid_total=201656952550 rejected=8114 review=1339 errors=29/0/8/30/8/0
```

두 구현의 이 줄이 글자까지 같으면 집계 결과(상태별 건수, 지급 총액, 오류 종류별 건수)가 같다는 뜻입니다. `errors`는 `field_count/empty_id/product/amount/date/docs` 순서입니다.

## 실행해 보기

```sh
(cd rust && cargo run -q --release -- bench ../data/small.csv) > rust.txt
python3 -I python/app.py bench data/small.csv > python.txt
diff rust.txt python.txt && echo 같음
```

## 직접 해 볼 것

1. `rust/src/process.rs`에서 `Verdict::Escalate(_claim) => tally.review += 1,`를 지우고 `cargo build`를 실행해 위 오류를 직접 보세요. 그다음 `_ => {}` 갈래를 넣으면 빌드가 다시 통과합니다. 결과의 합계 확인 줄이 어떻게 바뀌는지 보세요.
2. `python/claims/process.py`에서 `case Escalate():` 두 줄을 지우고 `bench`를 실행해 보세요. 위와 같은 "안 맞음!"이 나옵니다.
