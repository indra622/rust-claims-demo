# 01장. 데이터 모델과 enum

- 태그: `step-01`
- 이번 장에서 늘어나는 기능: 청구 한 건을 타입으로 표현하기, 데이터 생성기

## 지금 만드는 것

보험 청구 한 건에는 다섯 가지 정보가 있습니다.

| CSV 열 | 뜻 | 예 |
|---|---|---|
| `claim_id` | 청구번호 | `CLM00000001` |
| `product` | 상품 종류 | 실손, 자동차, 상해, 화재 |
| `amount` | 청구 금액(원) | `120000` |
| `received_date` | 접수일 | `2026-03-02` |
| `docs` | 서류 상태 | 완료, 누락, 보완중 |

이 장에서는 파일을 아직 읽지 않습니다. 청구 한 건을 코드 안에서 손으로 만들고 출력합니다.

## Rust: enum과 struct

`rust/src/model.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Medical,  // 실손
    Auto,     // 자동차
    Accident, // 상해
    Fire,     // 화재
}

#[derive(Debug, PartialEq, Eq)]
pub struct Claim {
    pub id: String,
    pub product: Product,
    pub amount: u64,
    pub received: String,
    pub docs: Docs,
}
```

- **enum(열거형)**: "이 값은 정해진 몇 가지 중 하나"라는 뜻의 타입입니다. `Product`는 넷 중 하나만 될 수 있습니다. `Product::Medcal`처럼 오타를 내면 **컴파일할 때** 오류가 납니다.
- **struct(구조체)**: 여러 값을 묶은 타입입니다. 필드마다 타입이 정해져 있습니다.
- `amount: u64`: 금액을 원 단위 **정수**로 둡니다. `f64` 같은 부동소수를 쓰면 0.1 + 0.2가 정확히 0.3이 아닌 것처럼 합계에 작은 오차가 생길 수 있습니다. 두 구현의 합계를 1원까지 맞추려면 정수가 필요합니다.
- `Product`에는 `Copy`를 붙였고 `Claim`에는 붙이지 않았습니다. 2주차에 본 것처럼 `Copy` 타입은 대입할 때 복사되고, 아닌 타입은 **이동(move)** 합니다. 상품 종류는 작은 값이라 복사해도 되지만, 청구서는 "넘겨주는 물건"으로 다루려고 일부러 `Clone`도 붙이지 않았습니다. 이 결정이 03장에서 이중 지급을 막는 데 쓰입니다.

## Python 대응 코드

`python/claims/model.py`

```python
class Product(Enum):
    MEDICAL = "실손"
    AUTO = "자동차"
    ACCIDENT = "상해"
    FIRE = "화재"

@dataclass
class Claim:
    claim_id: str
    product: Product
    amount: int
    received: str
    docs: Docs
```

## 무엇이 다른가

| 질문 | Rust | Python |
|---|---|---|
| 상품 이름에 오타를 내면? | 컴파일 오류 | 실행하다 그 줄에 닿을 때 `AttributeError` |
| `amount`에 문자열을 넣으면? | 컴파일 오류 | 그대로 만들어짐. 타입 표시(`int`)는 실행 중에 검사하지 않음 |
| 대입하면? | `Claim`은 이동, `Product`는 복사 | 둘 다 같은 객체를 가리키는 이름이 하나 늘어남 |

## 데이터 생성기

`data/gen.py`는 Python 표준 라이브러리만 씁니다. 시드가 같으면 언제나 같은 파일이 나옵니다. 깨진 줄을 0.1% 정도 일부러 섞습니다(필드 빠짐, 금액에 글자, 음수 금액, 천 단위 쉼표, 없는 날짜, 모르는 상품, 빈 줄).

```sh
python3 -I data/gen.py --count 1000 --out data/small.csv   # 1,000건
python3 -I data/gen.py                                     # 1,000,000건 -> data/claims.csv
```

## 실행해 보기

```sh
(cd rust && cargo run -q)
python3 -I python/app.py
```

두 줄 모두 `CLM00000001 | 실손 | 120,000원 | 2026-03-02 | 서류 완료`를 출력합니다.

## 직접 해 볼 것

1. `rust/src/main.rs`에서 `Product::Medical`을 `Product::Medcal`로 바꾸고 `cargo build`를 실행해 보세요. `error[E0599]: no variant, associated function, or constant named `Medcal``과 함께 `help: there is a variant with a similar name`(비슷한 이름 제안)이 나옵니다(rustc 1.96.1). Python에서 `Product.MEDCAL`로 바꾸면 그 줄이 실행될 때 `AttributeError`가 납니다.
2. `amount: 120_000`을 `amount: "120000"`으로 바꿔 보세요. Rust는 `error[E0308]: mismatched types ... expected `u64`, found `&str``를 냅니다. Python은 `Claim("C1", Product.MEDICAL, "12만원", ...)`도 오류 없이 만들어집니다.
