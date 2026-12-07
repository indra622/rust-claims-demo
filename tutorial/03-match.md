# 03장. match와 빠짐없는 처리

- 앱에서 보기: 대시보드에서 `t`를 누르고 `3` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/process.rs` `process_claim`, 장면 2(`demo/scene-2-hold-state.md`)
- 아래 "자동" 칸(설명, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- match는 값이 어느 경우인지 보고 갈래를 고릅니다. 심사 결과 Verdict의 경우마다 할 일을 적습니다.
- 경우가 하나라도 빠지면 컴파일 오류(E0004)입니다. 상태를 새로 더하면 고쳐야 할 곳을 컴파일러가 모두 짚습니다.
- Python: match 문은 빠진 경우가 있어도 조용히 지나갑니다. 새 상태의 청구는 어디에도 세지 않습니다.
<!-- /자동 -->

심사 `review()`는 `Verdict`를 돌려줍니다. 지급(`Approve`), 반려(`Reject`), 정밀 심사(`Escalate`) 셋 중 하나이고, 각 경우가 청구서를 담고 있습니다. `process_claim`의 `match`는 세 갈래를 모두 적어야 컴파일됩니다. 이 검사를 "빠짐없는 처리(exhaustive match)"라고 합니다.

enum을 `match`할 때 나머지를 `_ =>`로 한꺼번에 묶으면 이 검사를 스스로 끄는 셈입니다. 이 앱은 `Verdict`를 `match`하는 곳에서 `_`를 쓰지 않습니다. (글자를 enum으로 바꾸는 `from_label`은 글자의 경우가 끝이 없어서 `_ => None`을 씁니다.)

Python 판의 `match` 문(3.10부터)은 모양이 비슷하지만, 맞는 `case`가 없으면 아무 일도 하지 않고 지나갑니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
10번 줄 CLM00000009 서류 완료: review() -> Verdict::Approve -> 지급
9번 줄 CLM00000008 서류 누락: review() -> Verdict::Reject -> 반려
```

Python 앱에서 실제로 나온 값:

```text
10번 줄 CLM00000009 서류 완료: review() -> case Approve -> 지급
9번 줄 CLM00000008 서류 누락: review() -> case Reject -> 반려
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 03 시작]` ~ `[튜토리얼 03 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
Rust `rust/src/process.rs:72-74`

```rust
pub fn process_claim(claim: Claim, tally: &mut Tally) {
    match claim.review() {
        Verdict::Approve(approved) => {
```

Rust `rust/src/process.rs:88-92`

```rust
        }
        Verdict::Reject(_claim) => tally.rejected += 1,
        Verdict::Escalate(_claim) => tally.review += 1,
    }
}
```

Python `python/claims/process.py:48-51`

```python
match review(claim):
    case Approve(approved):
        payment = approved.pay()
        tally.record_payment(payment)
```

Python `python/claims/process.py:60-63`

```python
case Reject():
    tally.rejected += 1
case Escalate():
    tally.review += 1
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

장면 2와 같은 실수입니다. 서류 보완중인 청구를 "보류"(`Hold`)로 보내려고 `Verdict`에 경우 하나를 더하고(cargo feature `demo-hold`), 처리하는 쪽은 고치지 않았습니다. 컴파일러는 `Verdict`를 `match`하는 곳을 모두 찾아 E0004로 알립니다. 이 앱에서는 두 곳입니다: 집계(`process.rs`)와 튜토리얼 화면이 쓰는 보조 함수(`tutorial.rs`의 `arm_name`). 화면과 아래 출력은 첫 번째 에러만 보여 줍니다.

Python은 보류된 청구를 어떤 칸에도 세지 않습니다. 합계 확인(지급 + 반려 + 정밀 심사 + 오류 = 전체 줄)이 깨지지만 오류는 나지 않습니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/03-rust.txt`):

```text
바꾼 곳: cargo check --features demo-hold
(소스의 [장면] 코드가 켜짐. 장면 대본 demo/ 참고)
$ cargo check (에러 2개 중 첫 번째)
error[E0004]: non-exhaustive patterns: `Verdict::Hold(_)` not covered
   --> src/process.rs:73:11
    |
 73 |     match claim.review() {
    |           ^^^^^^^^^^^^^^ pattern `Verdict::Hold(_)` not covered
    |
note: `Verdict` defined here
   --> src/model.rs:111:10
    |
111 | pub enum Verdict {
    |          ^^^^^^^
...
118 |     Hold(Claim), // 보류 (서류 보완중)
    |     ---- not covered
    = note: the matched value is of type `Verdict`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
    |
 90 ~         Verdict::Escalate(_claim) => tally.review += 1,
 91 ~         Verdict::Hold(_) => todo!(),
    |
```

Python 실수한 줄 (`concepts/tryit/03.py`):

```python
demo.ENABLED.add("hold")  # ← 실수: "보류"(Hold) 상태를 켰지만 process_claim의 match는 그대로
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/03.py
읽은 줄 2, 지급 1, 반려 0, 정밀 심사 0
합계 확인: 센 건수 1 / 읽은 줄 2
1건이 어디에도 세지지 않았지만 오류는 없음
```
<!-- /자동 -->

손으로 다시 확인하려면:

```sh
cd rust && cargo check --features demo-hold    # 소스를 고치지 않고 장면 코드를 켬
python3 -I concepts/tryit/03.py              # 저장소 맨 위 폴더에서
```

`python3 -I tools/check_tryit.py 03`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
