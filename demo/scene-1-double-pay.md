# 장면 1. 이중 지급

- 태그: `scene-1`
- 걸리는 시간: 약 4분
- 관련 장: 03장(소유권으로 상태 전이)

## 이야기

지급 뒤에 고객에게 알림을 보냅니다. 알림이 실패하면 누군가 "다시 시도"를 넣습니다. 그런데 알림이 아니라 **지급**을 다시 시도하는 코드를 써 버렸습니다. 두 언어에 똑같은 실수를 넣습니다.

```rust
// rust/src/process.rs
let payment = approved.pay();
tally.record_payment(&payment);
#[cfg(feature = "demo-double-pay")]
if !notify(&payment) {
    let again = approved.pay(); // 같은 승인서로 또 지급
    tally.record_payment(&again);
}
```

```python
# python/claims/process.py
payment = approved.pay()
tally.record_payment(payment)
if demo.enabled("double-pay") and not notify(payment):
    again = approved.pay()  # 같은 승인서로 또 지급
    tally.record_payment(again)
```

`notify`는 알림 발송 흉내입니다. 청구번호가 7로 끝나면 실패로 칩니다.

## 켜는 방법

| 구현 | 켜기 | 끄기 |
|---|---|---|
| Rust | `cargo build --release --features demo-double-pay` (또는 `#[cfg(feature = "demo-double-pay")]` 줄을 지움) | 플래그 없이 빌드 |
| Python | `bench`에 `--demo double-pay`를 붙임 | 붙이지 않음 |

## 진행

1. 코드 두 조각을 화면에 나란히 띄웁니다. "두 언어에 같은 실수를 넣었습니다"라고 말합니다.
2. Rust 빌드를 실행합니다.

   ```sh
   cd rust && cargo build --release --features demo-double-pay
   ```

   보이는 것(이 컴퓨터, rustc 1.96.1 실제 출력):

   ```text
   error[E0382]: use of moved value: `approved`
      --> src/process.rs:77:29
       |
    69 |         Verdict::Approve(approved) => {
       |                          -------- move occurs because `approved` has type `ApprovedClaim`, which does not implement the `Copy` trait
    70 |             let payment = approved.pay(); // approved는 여기서 소비된다
       |                                    ----- `approved` moved due to this method call
   ...
    77 |                 let again = approved.pay(); // 같은 승인서로 또 지급
       |                             ^^^^^^^^ value used here after move
       |
   note: `ApprovedClaim::pay` takes ownership of the receiver `self`, which moves `approved`
      --> src/model.rs:132:16
       |
   132 |     pub fn pay(self) -> Payment {
       |                ^^^^

   For more information about this error, try `rustc --explain E0382`.
   error: could not compile `claims` (lib) due to 1 previous error
   ```

   말할 것: "2주차에 본 이동 오류와 같은 E0382입니다. `pay(self)`가 승인서를 가져갔기 때문에, 두 번째 `pay`는 이미 넘겨준 값을 쓰는 것입니다. 프로그램을 **실행하기도 전에** 막혔습니다."

3. Python을 실수 없이 한 번, 실수를 켜고 한 번 실행합니다.

   ```sh
   python3 -I python/app.py bench data/claims.csv --threads 4
   python3 -I python/app.py bench data/claims.csv --threads 4 --demo double-pay
   ```

   보이는 것(이 컴퓨터, 100만 건, 실제 출력에서 줄 일부):

   ```text
   지급: 905,190건, 총액 2,019,151,726,820원
   합계 확인: 지급+반려+정밀 심사+오류 = 1,000,000 / 전체 1,000,000 (맞음)

   데모 켜짐: 장면 1: 알림이 실패하면 같은 승인서로 다시 지급
   지급: 995,831건, 총액 2,222,191,511,330원
   합계 확인: 지급+반려+정밀 심사+오류 = 1,090,641 / 전체 1,000,000 (안 맞음!)
   ```

   종료 코드는 0, 오류 메시지는 없습니다.

   말할 것: "Python은 끝까지 잘 돌았고 오류도 없습니다. 그런데 지급이 90,641건 늘었고 총액이 203,039,784,510원(약 2천억 원) 많아졌습니다. 우리가 '합계 확인' 줄을 넣어 두지 않았다면 결과만 보고는 알기 어렵습니다."

4. 정리: "Rust가 똑똑해서가 아니라, 03장에서 `pay(self)`로 **타입을 그렇게 설계했기 때문**입니다. `ApprovedClaim`에 `Clone`을 붙이고 `approved.clone().pay()`라고 쓰면 Rust도 두 번 지급합니다."

## 예상 질문

- "Python에서도 막을 수 있나요?" 네. `ApprovedClaim`에 `paid` 표시를 두고 `pay()`에서 검사해 예외를 던지면 됩니다. 다만 그 검사는 실행 중에 일어나고, 그 경로를 실제로 지나가야 드러납니다.
- "실제 업무에서 이런 실수가 있나요?" 재시도 로직이 결제를 두 번 일으키는 문제는 흔히 알려진 유형입니다. 이 데모의 숫자는 흉내 낸 데이터의 값입니다.
