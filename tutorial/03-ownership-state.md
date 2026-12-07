# 03장. 소유권으로 상태 전이: `pay(self)`

- 태그: `step-03`
- 이번 장에서 늘어나는 기능: 심사(review)와 지급(pay), 지급 건수와 총액 집계

## 지금 만드는 것

청구 한 건은 이렇게 흘러갑니다.

```text
접수(Claim) --review--> 승인(ApprovedClaim) --pay--> 지급 영수증(Payment)
                  \----> 반려(Reject)  ... 서류 누락
```

이 장의 규칙은 하나입니다. **서류가 누락이면 반려, 아니면 지급.** (04장에서 "금액이 크면 정밀 심사"를 더합니다.)

보험 업무에서 가장 무서운 실수는 **같은 청구를 두 번 지급하는 것**입니다. 이 장의 목표는 "두 번 지급"을 실행 전에 막는 코드 모양을 만드는 것입니다.

## Rust: 값을 넘겨받는 메서드(`self`)

`rust/src/model.rs`

```rust
pub struct ApprovedClaim {
    claim: Claim, // pub이 없다: 이 모듈 밖에서는 직접 만들 수 없다
}

impl Claim {
    pub fn review(self) -> Verdict {
        if self.docs == Docs::Missing {
            return Verdict::Reject(self);
        }
        Verdict::Approve(ApprovedClaim { claim: self })
    }
}

impl ApprovedClaim {
    pub fn pay(self) -> Payment {
        Payment { claim_id: self.claim.id, amount: self.claim.amount }
    }
}
```

2주차에 "함수 인자로 넘기면 이동한다"를 봤습니다. 메서드의 `self`도 똑같습니다.

- `review(self)`: 청구서가 `review` 안으로 **이동**합니다. 심사가 끝나면 청구서는 결과(`Verdict`) 안에만 있습니다.
- `pay(self)`: 승인서가 `pay` 안으로 이동하고, `pay`가 끝나면 사라집니다(drop). 대신 영수증(`Payment`)이 나옵니다.
- 그래서 같은 승인서로 `pay`를 두 번 부르면, 두 번째 호출은 "이미 이동한 값을 썼다"는 **컴파일 오류**가 됩니다.
- `ApprovedClaim`의 필드가 비공개라서, 심사를 건너뛰고 승인서를 직접 만들 수도 없습니다.

쓰는 쪽(`rust/src/process.rs`):

```rust
pub fn process_claim(claim: Claim, tally: &mut Tally) {
    match claim.review() {
        Verdict::Approve(approved) => {
            let payment = approved.pay(); // approved는 여기서 소비된다
            tally.record_payment(&payment);
        }
        Verdict::Reject(_claim) => tally.rejected += 1,
    }
}
```

`tally: &mut Tally`는 "집계표를 빌려서 고친다"는 뜻입니다. 집계표의 주인은 부른 쪽에 그대로 있습니다.

## Python 대응 코드

`python/claims/model.py`, `python/claims/process.py`

```python
class ApprovedClaim:
    def __init__(self, claim):
        self._claim = claim          # 밑줄은 "건드리지 말라"는 약속일 뿐이다

    def pay(self) -> Payment:
        return Payment(self._claim.claim_id, self._claim.amount)

def process_claim(claim, tally):
    match review(claim):
        case Approve(approved):
            payment = approved.pay()
            tally.record_payment(payment)
        case Reject():
            tally.rejected += 1
```

Python의 `approved.pay()`는 몇 번이든 부를 수 있습니다. 두 번 지급을 막으려면 "이미 지급함" 표시를 직접 두고 매번 검사해야 합니다. 그 검사는 **실행 중에** 일어나고, 검사를 빠뜨려도 아무도 알려 주지 않습니다.

## 무엇이 다른가

| 질문 | Rust | Python |
|---|---|---|
| 같은 승인서로 두 번 `pay` | 컴파일 오류 E0382 | 조용히 두 번 지급 |
| 심사 없이 승인서 만들기 | 컴파일 오류 E0451 (비공개 필드) | `ApprovedClaim(claim)`으로 만들 수 있음 |
| 이 보장이 언제 확인되나? | 실행 전(컴파일할 때) | 확인하려면 직접 실행 중 검사를 넣어야 함 |

라이브 데모 장면 1(`demo/scene-1-double-pay.md`)이 이 차이를 실제 코드로 보여 줍니다.

## 실행해 보기

```sh
(cd rust && cargo run -q --release -- bench ../data/small.csv)
python3 -I python/app.py bench data/small.csv
```

이 컴퓨터에서 시드 42, 10만 건 결과(두 구현 같음):

```text
전체 줄: 100,000
지급: 91,811건, 총액 234,396,293,310원
반려: 8,114건
오류: 75건
```

## 직접 해 볼 것

1. `rust/src/model.rs` 테스트 `approved_claim_pays_once`에서 `// approved.pay();` 주석을 풀고 `cargo test`를 실행해 보세요. 실제 출력(rustc 1.96.1, `step-03` 코드 기준. 이후 장에서 코드가 늘면 줄 번호는 달라질 수 있음)입니다.

   ```text
   error[E0382]: use of moved value: `approved`
       |
   164 |             Verdict::Approve(approved) => {
       |                              -------- move occurs because `approved` has type `ApprovedClaim`, which does not implement the `Copy` trait
   165 |                 let payment = approved.pay();
       |                                        ----- `approved` moved due to this method call
   166 |                 assert_eq!(payment.amount, 1000);
   167 |                 approved.pay(); // 이 줄을 풀면 E0382: use of moved value
       |                 ^^^^^^^^ value used here after move
       |
   note: `ApprovedClaim::pay` takes ownership of the receiver `self`, which moves `approved`
   ```

2. `rust/src/main.rs`에서 `ApprovedClaim { claim: c }`로 승인서를 직접 만들어 보세요. `error[E0451]: field `claim` of struct `ApprovedClaim` is private`가 나옵니다.
3. 생각해 볼 것: `ApprovedClaim`에 `#[derive(Clone)]`을 붙이면 `approved.clone().pay()`로 다시 두 번 지급할 수 있습니다. 컴파일러가 막아 주는 범위는 "타입을 어떻게 설계했는가"까지입니다.
