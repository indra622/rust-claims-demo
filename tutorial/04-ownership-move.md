# 04장. 소유권과 이동

- 앱에서 보기: 대시보드에서 `t`를 누르고 `4` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/model.rs` `review(self)`, `pay(self)`, 장면 1(`demo/scene-1-double-pay.md`)
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **스터디 2주차까지 배운 것**
- 값마다 주인(소유자)이 하나입니다. pay(self)처럼 self를 받는 함수에 값을 넘기면 주인이 바뀝니다. 이것이 이동(move)입니다.
- 승인서는 pay 안으로 이동해 사라집니다. 같은 승인서로 또 지급하면 컴파일 오류(E0382)입니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 같은 승인서로 두 번 지급하는 코드는 빌드되지 않습니다. |
| Python | 모른 채 지나감 | 사람, 테스트 | 실행은 되고, 185,300원 청구에 370,600원을 지급합니다. 오류도 없습니다. |

참고: pay 안에 "이미 지급함" 표시를 두고 검사하면 막을 수 있습니다. 그 검사는 사람이 넣고, 걸리면 실행 중에 오류가 납니다.
<!-- /자동 -->

2주차에서 본 소유권 규칙 세 가지: 값마다 주인이 하나 있다, 주인은 한 번에 하나다, 주인이 범위를 벗어나면 값이 정리된다. 이 앱은 이 규칙으로 업무 규칙 하나를 지킵니다. "승인서 한 장으로는 한 번만 지급한다."

`review(self)`는 청구서를 가져가서(이동) `Verdict` 안에 넣어 돌려줍니다. `pay(self)`는 승인서를 가져가서 지급 영수증 `Payment`를 만들어 돌려줍니다. "함수에 넘기면 이동하고, 돌려받으면 소유권이 돌아온다"는 2주차 내용 그대로입니다. `pay`가 끝나면 승인서는 없어집니다. 그래서 같은 승인서로 두 번 지급하는 코드는 실행 전에 막힙니다.

이동은 힙의 바이트를 복사한다는 뜻이 아닙니다. 주인이 바뀌었다는 표시입니다. 이동한 이름은 null이 되는 것이 아니라, 컴파일러가 그 이름을 쓰지 못하게 막습니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
let verdict = claim.review();   // claim은 이동함. 이 뒤로 claim을 쓰면 E0382
Verdict::Approve(approved)      // 승인서 approved가 새 주인
let payment = approved.pay();   // -> Payment { claim_id: "CLM00000009", amount: 185300 }
approved는 pay 안으로 이동해 사라짐. 또 pay()를 부르면 E0382
```

Python 앱에서 실제로 나온 값:

```text
verdict = review(claim) -> Approve(ApprovedClaim)
payment = approved.pay() -> Payment(claim_id='CLM00000009', amount=185300)
approved는 그대로 남아 또 부를 수 있음: approved.pay() -> Payment(claim_id='CLM00000009', amount=185300)
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 04 시작]` ~ `[튜토리얼 04 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 148: `pub fn pay(self) -> Payment {` | 76: `def pay(self) -> Payment:` | 차이 |
| 150: `claim_id: self.claim.id,` | 78: `return Payment(self._claim.claim_id, self._claim.amount)` | 짝 |

Rust `rust/src/model.rs:146-153`

```rust
/// 지급. `self`를 받으므로 승인서가 이동해 사라진다.
/// 같은 승인서로 또 지급하면 컴파일 오류(E0382).
pub fn pay(self) -> Payment {
    Payment {
        claim_id: self.claim.id,
        amount: self.claim.amount,
    }
}
```

Python `python/claims/model.py:72-78`

```python
@property
def claim(self) -> Claim:
    return self._claim

def pay(self) -> Payment:
    # 두 번 불러도 막지 않는다. 막으려면 검사를 직접 넣는다.
    return Payment(self._claim.claim_id, self._claim.amount)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

장면 1과 같은 실수입니다. 지급 알림 발송이 실패하면 지급을 "다시 시도"하는 코드(cargo feature `demo-double-pay`)입니다. E0382(이동한 값을 다시 씀)가 두 번째 `approved.pay()` 줄을 짚고, 첫 번째 `pay`가 값을 가져간 곳도 같이 보여 줍니다.

Python은 같은 코드가 그대로 실행되어 185,300원 청구에 370,600원을 지급합니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/04-rust.txt`):

```text
바꾼 곳: cargo check --features demo-double-pay
(소스의 [장면] 코드가 켜짐. 장면 대본 demo/ 참고)
$ cargo check (에러 1개)
error[E0382]: use of moved value: `approved`
   --> src/process.rs:84:29
    |
 74 |         Verdict::Approve(approved) => {
    |                          -------- move occurs because `approved` has type `ApprovedClaim`, which does not implement the `Copy` trait
 75 |             // [튜토리얼 03 끝]
 76 |             let payment = approved.pay(); // approved는 여기서 소비된다
    |                                    ----- `approved` moved due to this method call
...
 84 |                 let again = approved.pay(); // 같은 승인서로 또 지급
    |                             ^^^^^^^^ value used here after move
    |
note: `ApprovedClaim::pay` takes ownership of the receiver `self`, which moves `approved`
   --> src/model.rs:148:16
    |
148 |     pub fn pay(self) -> Payment {
    |                ^^^^
```

Python 실수한 줄 (`concepts/tryit/04.py`):

```python
tally.record_payment(approved.pay())  # ← 실수: 같은 승인서로 또 지급
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/04.py
지급 2건, 지급 총액 370,600원 (1건, 185,300원이어야 함)
오류 없음
```
<!-- /자동 -->

손으로 다시 확인하려면:

```sh
cd rust && cargo check --features demo-double-pay    # 소스를 고치지 않고 장면 코드를 켬
python3 -I concepts/tryit/04.py              # 저장소 맨 위 폴더에서
```

`python3 -I tools/check_tryit.py 04`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
