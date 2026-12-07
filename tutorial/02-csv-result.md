# 02장. CSV 읽기와 Result

- 태그: `step-02`
- 이번 장에서 늘어나는 기능: 파일 읽기, 한 줄을 `Claim`으로 바꾸기, 깨진 줄 세기, `bench <csv>` 명령

## 지금 만드는 것

CSV 파일을 통째로 읽고 줄마다 `parse_line`을 부릅니다. 줄이 정상이면 `Claim`이 나오고, 깨졌으면 "왜 깨졌는지"가 나옵니다. 깨진 줄은 여섯 종류로 나눠 셉니다.

| 종류 이름 | 뜻 |
|---|---|
| `field_count` | 필드가 5개가 아님 (빈 줄, 천 단위 쉼표가 든 금액도 여기에 걸림) |
| `empty_id` | 청구번호가 비었음 |
| `product` | 모르는 상품 |
| `amount` | 금액이 1~12자리 숫자가 아님 (`-5`, `+5`, `약5`) |
| `date` | `YYYY-MM-DD` 형식이 아니거나 월, 일 범위 밖 |
| `docs` | 모르는 서류 상태 |

두 구현은 **같은 순서로** 검사합니다. 순서가 다르면 "필드 수도 틀리고 금액도 틀린 줄"을 서로 다른 종류로 셀 수 있기 때문입니다.

## Rust: 실패할 수 있는 일은 Result로 돌려준다

`rust/src/parse.rs`

```rust
pub enum ParseError {
    FieldCount(usize),
    EmptyId,
    UnknownProduct(String),
    BadAmount(String),
    BadDate(String),
    UnknownDocs(String),
}

pub fn parse_line(line: &str) -> Result<Claim, ParseError> {
    let fields: Vec<&str> = line.split(',').collect();
    if fields.len() != 5 {
        return Err(ParseError::FieldCount(fields.len()));
    }
    // ...
    let amount = parse_amount(fields[2])?;
    // ...
    Ok(Claim { id: fields[0].to_string(), product, amount, received: fields[3].to_string(), docs })
}
```

- `Result<Claim, ParseError>`는 "`Ok(Claim)` 아니면 `Err(ParseError)`" 둘 중 하나라는 뜻의 enum입니다. 01장의 `Product`처럼 정해진 경우 중 하나입니다.
- 받는 쪽은 `Result`에서 `Claim`을 **바로 꺼낼 수 없습니다**. `match`로 두 경우를 나누거나, `?`로 "Err면 위로 넘기기"를 해야 합니다.
- `ParseError::BadAmount(String)`처럼 enum의 각 경우가 자기 데이터를 들고 다닙니다. 메시지를 만들 때 그 값을 씁니다.
- `parse_line(line: &str)`의 `&`는 "빌려 보기"입니다. 2주차 마지막에 맛본 빌림(borrow)입니다. 줄 문자열의 주인은 여전히 파일 내용(`text`)이고, `parse_line`은 읽기만 합니다. `data_lines`도 `Vec<&str>`, 즉 원래 문자열을 빌린 조각 목록을 돌려주므로 100만 줄을 복사하지 않습니다.

`rust/src/main.rs`에서 쓰는 쪽:

```rust
match parse_line(line) {
    Ok(_claim) => ok += 1,
    Err(e) => errors[e.kind()] += 1,
}
```

## Python 대응 코드: 예외를 던진다

`python/claims/parse.py`

```python
class ParseError(Exception):
    def __init__(self, kind: int, message: str): ...

def parse_line(line: str) -> Claim:
    fields = line.split(",")
    if len(fields) != 5:
        raise ParseError(0, f"필드가 {len(fields)}개 (5개여야 함)")
    ...
    return Claim(claim_id, product, amount, date_text, docs)
```

쓰는 쪽:

```python
try:
    parse_line(line)
    ok += 1
except ParseError as e:
    errors[e.kind] += 1
```

## 무엇이 다른가

| 질문 | Rust | Python |
|---|---|---|
| 실패를 어떻게 알리나? | 반환값 `Result`에 담는다 | 예외를 던진다 |
| 실패 처리를 잊으면? | `Result`에서 값을 꺼낼 수 없어 **컴파일 오류** | 실행은 된다. 첫 깨진 줄에서 프로그램이 멈춘다 |
| 함수 모양만 보고 실패 가능성을 아나? | 반환 타입에 `Result`가 보인다 | 문서나 코드를 읽어야 안다 |

## 함정 두 개 (두 구현의 결과를 맞추면서 실제로 고친 것)

1. Python `str.isdigit()`은 `"²"`, `"١"` 같은 유니코드 숫자도 참으로 봅니다. Rust는 `is_ascii_digit()`으로 0~9만 봅니다. 그래서 Python 쪽에 `isascii()`를 같이 씁니다.
2. Python `str.splitlines()`와 파일을 기본값으로 연 `open()`은 `\n` 말고도 여러 문자에서 줄을 나누거나 줄바꿈을 바꿉니다. 결과를 맞추려고 `open(..., newline="")`와 `split("\n")`을 씁니다.

## 실행해 보기

```sh
python3 -I data/gen.py --count 100000 --out data/small.csv
(cd rust && cargo run -q --release -- bench ../data/small.csv)
python3 -I python/app.py bench data/small.csv
```

두 출력이 같아야 합니다. 이 컴퓨터에서 시드 42, 10만 건으로 실행한 결과입니다.

```text
  3544번 줄: 필드가 7개 (5개여야 함)
  3680번 줄: 금액이 0 이상 정수가 아님 "-1810330"
  9804번 줄: 금액이 0 이상 정수가 아님 "약216220"
전체 줄: 100,000
읽은 청구: 99,925
오류: 75
  field_count: 29
  empty_id: 0
  product: 8
  amount: 30
  date: 8
  docs: 0
```

## 직접 해 볼 것

1. `rust/src/main.rs`의 반복문 안에 다음 두 줄을 넣고 빌드해 보세요.

   ```rust
   let claim = parse_line(line);
   println!("{}", claim.amount);
   ```

   실제로 나오는 오류입니다(rustc 1.96.1, `step-02` 코드 기준. 줄 번호는 넣은 위치에 따라 다름).

   ```text
   error[E0609]: no field `amount` on type `Result<Claim, ParseError>`
   help: one of the expressions' fields has a field of the same name
      |
   38 |         println!("{}", claim.unwrap().amount);
   ```

   `unwrap()`은 "Err면 프로그램을 멈춘다"는 뜻입니다. 깨진 줄이 있는 이 데이터에서는 좋은 해결이 아닙니다.
2. `python/app.py`에서 `try`/`except`를 지우고 실행해 보세요. 3544번 줄에서 `ParseError` 예외로 멈춥니다. 실행 전에는 아무도 알려 주지 않습니다.
