# 02장. 구조체와 enum

- 앱에서 보기: 대시보드에서 `t`를 누르고 `2` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/model.rs` `Claim`, `Docs`, `Product`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **스터디 4주차에 배운 것**
- 구조체(struct)는 이름 붙은 칸 여러 개를 묶은 타입입니다. 청구 한 건 Claim은 칸 5개입니다.
- enum은 "정해진 경우 중 하나"인 타입입니다. 서류 상태 Docs는 완료, 누락, 보완중 중 하나입니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 없는 경우 이름(오타)을 쓰면, 그 줄이 실행되든 말든 빌드되지 않습니다(E0599). |
| Python | 실행 중 오류 | 사람, 테스트 | 오타가 있는 함수도 정의됩니다. 그 줄이 실행될 때에야 AttributeError가 납니다. |

참고: mypy 같은 타입 검사 도구로 이런 오타를 일부 잡을 수 있지만, 기본 실행에는 없습니다.
<!-- /자동 -->

청구 한 건은 칸 다섯 개(청구번호, 상품, 금액, 접수일, 서류 상태)로 된 구조체 `Claim`입니다. 상품 `Product`와 서류 상태 `Docs`는 enum입니다. CSV에는 "실손", "누락" 같은 글자로 들어오지만, 읽을 때 `Product::from_label`, `Docs::from_label`로 바꿔 둡니다. 그 뒤로는 정해진 값만 다닙니다. 모르는 글자는 읽는 단계에서 오류(`ParseError`)가 됩니다(9장).

따라가기 칸의 크기는 `std::mem::size_of`로 실제로 잰 값입니다. `Docs`와 `Product`는 1바이트입니다. 이런 enum은 "몇 번째 경우인가"만 저장하기 때문입니다. 경우마다 값을 담는 enum(`Verdict`)은 3장에서 봅니다.

Python 판은 `dataclass`와 `Enum`으로 같은 모양을 만듭니다. 다른 점은 "언제 확인하느냐"입니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
Claim { id: "CLM00000009", product: Product::Medical ("실손"), amount: 185300,
        received: "2026-03-25", docs: Docs::Complete ("완료") }
크기: Claim 64바이트, Product 1바이트, Docs 1바이트 (enum은 경우 번호만 저장)
```

Python 앱에서 실제로 나온 값:

```text
claim_id='CLM00000009'  product=Product.MEDICAL ('실손')
amount=185300  received='2026-03-25'  docs=Docs.COMPLETE ('완료')
type(claim) = Claim, type(claim.docs) = Docs
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 02 시작]` ~ `[튜토리얼 02 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 49: `pub enum Docs {` | 34: `class Docs(Enum):` | 짝 |
| 50: `Complete, // 완료` | 35: `COMPLETE = "완료"` | 짝 |
| 51: `Missing,  // 누락` | 36: `MISSING = "누락"` | 짝 |
| 52: `Pending,  // 보완중 (서류를 더 받는 중)` | 37: `PENDING = "보완중"` | 짝 |
| 80: `pub struct Claim {` | 43: `class Claim:` | 짝 |
| 81: `pub id: String,` | 44: `claim_id: str` | 짝 |
| 82: `pub product: Product,` | 45: `product: Product` | 짝 |
| 83: `pub amount: u64,` | 46: `amount: int  # 원 단위 정수 (float은 합계에 오차가 생길 수 있음)` | 차이 |
| 84: `pub received: String, // 접수일 "YYYY-MM-DD"` | 47: `received: str  # 접수일 "YYYY-MM-DD"` | 짝 |
| 85: `pub docs: Docs,` | 48: `docs: Docs` | 짝 |

Rust `rust/src/model.rs:49-53`

```rust
pub enum Docs {
    Complete, // 완료
    Missing,  // 누락
    Pending,  // 보완중 (서류를 더 받는 중)
}
```

Rust `rust/src/model.rs:80-86`

```rust
pub struct Claim {
    pub id: String,
    pub product: Product,
    pub amount: u64,
    pub received: String, // 접수일 "YYYY-MM-DD"
    pub docs: Docs,
}
```

Python `python/claims/model.py:34-37`

```python
class Docs(Enum):
    COMPLETE = "완료"
    MISSING = "누락"
    PENDING = "보완중"
```

Python `python/claims/model.py:42-48`

```python
@dataclass
class Claim:
    claim_id: str
    product: Product
    amount: int  # 원 단위 정수 (float은 합계에 오차가 생길 수 있음)
    received: str  # 접수일 "YYYY-MM-DD"
    docs: Docs
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`Product::Medical`을 `Product::Medicl`로 잘못 쓰면 E0599(그런 경우가 없음)입니다. 그 줄이 실행되는지와 상관없이 빌드할 때 막힙니다.

Python에서는 같은 오타가 있는 함수도 정의는 됩니다. "자동차"를 넣으면 멀쩡히 동작하고, "실손"을 넣는 순간 `AttributeError`가 납니다. 테스트가 그 줄을 지나가지 않으면 배포한 뒤에야 알게 됩니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/02-rust.txt`):

```text
바꾼 곳: rust/src/model.rs:17
- "실손" => Some(Product::Medical),
+ "실손" => Some(Product::Medicl),
$ cargo check (에러 1개)
error[E0599]: no variant, associated function, or constant named `Medicl` found for enum `model::Product` in the current scope
  --> src/model.rs:17:35
   |
 6 | pub enum Product {
   | ---------------- variant, associated function, or constant `Medicl` not found for this enum
...
17 |             "실손" => Some(Product::Medicl),
   |                                     ^^^^^^ variant, associated function, or constant not found in `model::Product`
   |
help: there is a variant with a similar name
   |
17 |             "실손" => Some(Product::Medical),
   |                                          +
```

Python 실수한 줄 (`concepts/tryit/02.py`):

```python
return Product.MEDICL  # ← 실수: MEDICAL 오타
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/02.py
함수 정의: 오류 없음
자동차 -> Product.AUTO
Traceback (most recent call last):
  File "concepts/tryit/02.py", line 20, in <module>
    print("실손 ->", product_of("실손"))
                     ~~~~~~~~~~^^^^^^^^
  File "concepts/tryit/02.py", line 14, in product_of
    return Product.MEDICL  # ← 실수: MEDICAL 오타
           ^^^^^^^^^^^^^^
AttributeError: type object 'Product' has no attribute 'MEDICL'. Did you mean: 'MEDICAL'?
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/model.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/model.rs`).

```text
원래: "실손" => Some(Product::Medical),
바꿈: "실손" => Some(Product::Medicl),
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/02.py`.

`python3 -I tools/check_tryit.py 02`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
