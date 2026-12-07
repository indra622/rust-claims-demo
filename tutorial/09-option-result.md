# 09장. Option, Result와 ?

- 앱에서 보기: 대시보드에서 `t`를 누르고 `9` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parse.rs` `parse_line`, `parse_amount`, `from_label`, `rust/src/process.rs` `process_lines`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- Option은 "있음(Some) 또는 없음(None)", Result는 "성공(Ok) 또는 실패(Err)"입니다. 확인해야 안의 값을 꺼낼 수 있습니다.
- ? 연산자는 Err면 그 Err를 바로 돌려주고, Ok면 안의 값을 꺼냅니다. 깨진 줄은 Err(ParseError)로 돌아옵니다. 대시보드에서 v를 누르고 g 9804로 그 줄을 직접 볼 수 있습니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | Result를 확인하지 않고 Claim처럼 쓰면 빌드되지 않습니다(E0308). |
| Python | 실행 중 오류 | 사람, 테스트 | 실패는 예외로 알립니다. try를 빠뜨려도 실행은 되다가, 9804번 줄에서 프로그램이 멈춥니다. |

참고: 타입 힌트에는 "어떤 예외가 날 수 있나"를 적는 자리가 없습니다. 예외 처리는 문서를 보고 사람이 챙깁니다.
<!-- /자동 -->

`Product::from_label`은 `Option<Product>`를 돌려줍니다. 모르는 이름이면 `None`입니다. `parse_line`은 `Result<Claim, ParseError>`를 돌려줍니다. 깨진 줄이면 `Err`에 이유(`ParseError`, 6종류)를 담습니다. 부르는 쪽은 `Ok`인지 `Err`인지 확인하지 않고는 `Claim`을 꺼낼 수 없습니다.

`?` 연산자는 "`Err`면 지금 함수에서 그 `Err`를 바로 돌려주고, `Ok`면 안의 값을 꺼내라"입니다. `parse_amount(fields[2])?`가 그 예입니다. `ok_or_else`는 `Option`을 `Result`로 바꿉니다(`None`이면 이 오류로).

`process_lines`는 `match parse_line(line)`으로 `Ok`와 `Err`를 모두 다룹니다. 깨진 줄은 오류 종류별로 세고, 멈추지 않고 다음 줄로 갑니다. 100만 건 데이터(시드 42)에는 깨진 줄이 964개 있습니다(RESULT 줄의 `errors=408/0/137/280/139/0`).

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
parse_line(10번 줄) -> Ok(Claim { id: "CLM00000009", .. })
parse_line(9804번 줄) -> Err(BadAmount("약216220"))
Product::from_label("실손") -> Some(Medical), Product::from_label("생명") -> None
```

Python 앱에서 실제로 나온 값:

```text
parse_line(10번 줄) -> Claim(CLM00000009, ...)
parse_line(9804번 줄) -> ParseError 예외: 금액이 0 이상 정수가 아님 "약216220"
_PRODUCTS.get('실손') -> Product.MEDICAL, _PRODUCTS.get('생명') -> None
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 09 시작]` ~ `[튜토리얼 09 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 77: `let product = match Product::from_label(fields[1]) {` | 37: `product = _PRODUCTS.get(product_text)` | 짝 |
| 79: `None => return Err(ParseError::UnknownProduct(fields[1].to_string())),` | 39: `raise ParseError(2, f'모르는 상품 "{product_text}"')` | 짝 |
| 81: `let amount = parse_amount(fields[2])?; // ?: Err면 바로 돌려줌` | 40: `amount = parse_amount(amount_text)` | 차이 |
| 82: `if !is_date(fields[3]) {` | 41: `if not is_date(date_text):` | 짝 |
| 85: `let docs = Docs::from_label(fields[4])` | 43: `docs = _DOCS.get(docs_text)` | 짝 |

Rust `rust/src/parse.rs:77-86`

```rust
let product = match Product::from_label(fields[1]) {
    Some(p) => p,
    None => return Err(ParseError::UnknownProduct(fields[1].to_string())),
};
let amount = parse_amount(fields[2])?; // ?: Err면 바로 돌려줌
if !is_date(fields[3]) {
    return Err(ParseError::BadDate(fields[3].to_string()));
}
let docs = Docs::from_label(fields[4])
    .ok_or_else(|| ParseError::UnknownDocs(fields[4].to_string()))?;
```

Python `python/claims/parse.py:37-45`

```python
product = _PRODUCTS.get(product_text)
if product is None:
    raise ParseError(2, f'모르는 상품 "{product_text}"')
amount = parse_amount(amount_text)
if not is_date(date_text):
    raise ParseError(4, f'날짜 형식이 아님 "{date_text}"')
docs = _DOCS.get(docs_text)
if docs is None:
    raise ParseError(5, f'모르는 서류 상태 "{docs_text}"')
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`let claim: Claim = parse_line(line);`처럼 `Result`를 확인하지 않고 `Claim` 칸에 넣으면 E0308(`Result<Claim, ParseError>`는 `Claim`이 아님)입니다.

Python은 실패를 예외로 알립니다. `try` 없이 부르면 실행은 되다가 9804번 줄에서 `ParseError`로 프로그램이 멈춥니다. 앞의 줄은 처리됐고 뒤의 줄은 처리되지 않은 채로 끝납니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/09-rust.txt`):

```text
바꾼 곳: rust/src/process.rs:105
- tally.lines += 1;
+ tally.lines += 1;
+ let claim: Claim = parse_line(line); // Result를 확인하지 않고 꺼내기
$ cargo check (에러 1개)
error[E0308]: mismatched types
   --> src/process.rs:106:28
    |
106 |         let claim: Claim = parse_line(line); // Result를 확인하지 않고 꺼내기
    |                    -----   ^^^^^^^^^^^^^^^^ expected `Claim`, found `Result<Claim, ParseError>`
    |                    |
    |                    expected due to this
    |
    = note: expected struct `Claim`
                 found enum `Result<Claim, ParseError>`
help: consider using `Result::expect` to unwrap the `Result<Claim, ParseError>` value, panicking if the value is a `Result::Err`
    |
106 |         let claim: Claim = parse_line(line).expect("REASON"); // Result를 확인하지 않고 꺼내기
    |                                            +++++++++++++++++
```

Python 실수한 줄 (`concepts/tryit/09.py`):

```python
claim = parse_line(line)  # ← 실수: 실패할 수 있는데 try 없이 부름
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/09.py
읽음: CLM00000009
Traceback (most recent call last):
  File "concepts/tryit/09.py", line 13, in <module>
    claim = parse_line(line)  # ← 실수: 실패할 수 있는데 try 없이 부름
  File "python/claims/parse.py", line 40, in parse_line
    amount = parse_amount(amount_text)
  File "python/claims/parse.py", line 55, in parse_amount
    raise ParseError(3, f'금액이 0 이상 정수가 아님 "{text}"')
claims.parse.ParseError: 금액이 0 이상 정수가 아님 "약216220"
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/process.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/process.rs`).

```text
원래: tally.lines += 1;
바꿈: tally.lines += 1; ⏎ let claim: Claim = parse_line(line); // Result를 확인하지 않고 꺼내기
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/09.py`.

`python3 -I tools/check_tryit.py 09`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
