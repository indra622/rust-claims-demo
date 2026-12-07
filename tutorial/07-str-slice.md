# 07장. 슬라이스 &str

- 앱에서 보기: 대시보드에서 `t`를 누르고 `7` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parse.rs` `parse_line` (`split`, `to_string`)
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- &str은 문자열의 한 부분을 빌린 조각(슬라이스)입니다. split(',')은 줄을 복사하지 않고 조각 5개로 가리킵니다.
- 조각을 Claim에 오래 둘 때만 to_string()으로 자기 String을 만듭니다. 복사는 이때만 일어납니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 빌린 조각(&str)을 String 칸에 그냥 넣으면 빌드되지 않습니다(E0308). 복사하는 곳이 코드에 드러납니다. |
| Python | 해당 없음 | - | split은 늘 새 문자열 객체를 만들어서, 같은 코드가 오류 없이 됩니다. 대신 split 한 번마다 메모리를 새로 잡습니다. |
<!-- /자동 -->

`parse_line(line: &str)`은 줄을 빌려 받습니다. `line.split(',')`이 만드는 조각 다섯 개도 모두 `&str`입니다. 새 문자열을 만들지 않고 원래 줄의 일부를 가리킵니다. 따라가기 칸의 "line의 19..25바이트를 가리킴"은 조각의 주소에서 줄의 주소를 뺀 실제 값입니다.

검사하는 동안에는 조각으로 충분합니다. `Claim`에 담아 오래 보관할 청구번호와 접수일만 `to_string()`으로 자기 `String`을 만듭니다. 이 단계의 요점은 "누가 메모리를 가지고 있나"입니다.

`&str`의 길이는 글자 수가 아니라 바이트 수입니다. "실손"은 두 글자, 6바이트입니다. 2주차에서 본 문자열 리터럴(`"hi"`)도 `&str`입니다. 리터럴은 프로그램 안의 고정 데이터를 빌린 조각입니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
fields[0] = "CLM00000009": line의 0..11바이트를 가리킴 (복사 없음)
fields[2] = "185300": line의 19..25바이트를 가리킴 (복사 없음)
claim.id는 to_string()으로 만든 새 String. 같은 메모리인가: false
```

Python 앱에서 실제로 나온 값:

```text
line.split(',') -> ['CLM00000009', '실손', '185300', '2026-03-25', '완료']
fields[2] = '185300': line과 따로 있는 새 str 객체
claim.claim_id == fields[0] -> True
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 07 시작]` ~ `[튜토리얼 07 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 67: `pub fn parse_line(line: &str) -> Result<Claim, ParseError> {` | 28: `def parse_line(line: str) -> Claim:` | 짝 |
| 68: `let fields: Vec<&str> = line.split(',').collect(); // 조각 5개: 모두 line을 빌린 &str` | 29: `fields = line.split(",")  # 조각 5개: 모두 새 문자열 객체` | 차이 |
| 90: `Ok(Claim {` | 48: `return Claim(claim_id, product, amount, date_text, docs)` | 짝 |
| 91: `id: fields[0].to_string(), // 오래 둘 값만 복사` | - | 차이 |

Rust `rust/src/parse.rs:67-68`

```rust
pub fn parse_line(line: &str) -> Result<Claim, ParseError> {
    let fields: Vec<&str> = line.split(',').collect(); // 조각 5개: 모두 line을 빌린 &str
```

Rust `rust/src/parse.rs:90-96`

```rust
Ok(Claim {
    id: fields[0].to_string(), // 오래 둘 값만 복사
    product,
    amount,
    received: fields[3].to_string(),
    docs,
})
```

Python `python/claims/parse.py:28-32`

```python
def parse_line(line: str) -> Claim:
    fields = line.split(",")  # 조각 5개: 모두 새 문자열 객체
    if len(fields) != 5:
        raise ParseError(0, f"필드가 {len(fields)}개 (5개여야 함)")
    claim_id, product_text, amount_text, date_text, docs_text = fields
```

Python `python/claims/parse.py:48-48`

```python
return Claim(claim_id, product, amount, date_text, docs)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`id: fields[0]`처럼 조각을 그대로 `String` 칸에 넣으면 E0308(타입이 다름: `String`을 기대했는데 `&str`)입니다. 컴파일러가 `.to_string()`을 붙이라고 알려 줍니다.

Python의 `split`은 늘 새 `str` 객체를 만들므로 같은 코드가 그냥 됩니다. 대신 `split` 한 번에 메모리를 새로 잡습니다(실행 결과의 바이트 수는 이 컴퓨터, Python 3.14.6에서 `tracemalloc`으로 잰 값).

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/07-rust.txt`):

```text
바꾼 곳: rust/src/parse.rs:91
- id: fields[0].to_string(), // 오래 둘 값만 복사
+ id: fields[0],
$ cargo check (에러 1개)
error[E0308]: mismatched types
  --> src/parse.rs:91:13
   |
91 |         id: fields[0],
   |             ^^^^^^^^^ expected `String`, found `&str`
   |
help: try using a conversion method
   |
91 |         id: fields[0].to_string(),
   |                      ++++++++++++
```

Python 실수한 줄 (`concepts/tryit/07.py`):

```python
claim.claim_id = fields[0]  # ← 같은 코드: Rust에서는 &str을 String 칸에 넣어 E0308
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/07.py
split 한 번에 새로 잡은 메모리: 370바이트 (조각 5개를 새 문자열로 만듦)
claim.claim_id = fields[0]: 오류 없음 (원래부터 새 문자열이라 복사가 따로 필요 없음)
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/parse.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/parse.rs`).

```text
원래: id: fields[0].to_string(), // 오래 보관할 값만 to_string()으로 복사해 자기 String을 만든다
바꿈: id: fields[0],
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/07.py`.

`python3 -I tools/check_tryit.py 07`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
