# 10장. 트레이트와 제네릭

- 앱에서 보기: 대시보드에서 `t`를 누르고 `10` 키(1초 안에 두 숫자)를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parse.rs`의 `impl Display for ParseError`, `rust/src/parallel.rs` `keep_last<T>`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- 트레이트(trait)는 "이 기능이 있다"는 약속입니다. Display 트레이트를 구현한 타입만 {}로 찍을 수 있습니다.
- 제네릭(generic)은 타입 자리를 비워 두고 쓰는 쪽에서 채우는 것입니다. keep_last<T>는 어떤 목록이든 끝 n개만 남깁니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | Display를 구현하지 않은 Payment를 {}로 찍으려 하면 빌드되지 않습니다(E0277). |
| Python | 모른 채 지나감 | 사람 | 모든 객체에 기본 문자열 모양이 있어서 오류가 없습니다. 원하는 모양인지는 실행해 봐야 압니다. |
<!-- /자동 -->

트레이트(trait)는 "이런 기능을 가진다"는 약속입니다. `Display` 트레이트를 구현한 타입은 `{}`로 찍을 수 있습니다. 이 앱은 `ParseError`에 `Display`를 구현해서, 최근 오류 목록의 문장을 `format!("{}번 줄: {}", 줄 번호, e)`로 만듭니다(`process.rs` `process_lines`). `#[derive(Debug)]`도 트레이트 구현을 자동으로 만드는 것입니다. `{:?}`로 찍는 개발자용 모양입니다.

제네릭(generic)은 타입 자리를 비워 두고, 쓰는 쪽에서 채우는 것입니다. `keep_last<T>(items: &mut Vec<T>, n)`는 어떤 타입의 목록이든 끝의 `n`개만 남깁니다. 이 앱은 스레드별 최근 오류(`String` 목록)를 5개로 줄일 때 두 번 씁니다. `Vec<T>`, `Option<T>`, `Result<T, E>`도 제네릭 타입입니다.

두 곳 모두 후속 03에서 새로 만들었습니다. 전에는 `ParseError::message()`를 직접 불렀고, 같은 두 줄(`drain`)이 두 번 있었습니다. 100만 건 RESULT 줄은 바뀌지 않았습니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
format!("{}번 줄: {}", 9804, e) -> 9804번 줄: 금액이 0 이상 정수가 아님 "약216220"
format!("{:?}", payment) -> Payment { claim_id: "CLM00000009", amount: 185300 }  (Debug 트레이트, derive로 만듦)
keep_last(&mut [1,2,3], 2) -> [2, 3],  keep_last(&mut ["가","나","다"], 2) -> ["나", "다"]
```

Python 앱에서 실제로 나온 값:

```text
f"{payment}" -> Payment(claim_id='CLM00000009', amount=185300)
f"9804번 줄: {e}" -> 9804번 줄: 금액이 0 이상 정수가 아님 "약216220"
recent[-2:] (어떤 원소 목록이든) -> [2, 3], ['나', '다']
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 10 시작]` ~ `[튜토리얼 10 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 57: `impl fmt::Display for ParseError {` | 17: `class ParseError(Exception):` | 차이 |
| 59: `f.write_str(&self.message())` | 23: `self.message = message  # str(e)도 이 문장 (Exception의 기본 모양)` | 짝 |

Rust `rust/src/parse.rs:56-61`

```rust
/// Display: `{}`로 찍을 때의 모양. 최근 오류 목록이 쓴다.
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}
```

Rust `rust/src/parallel.rs:23-27`

```rust
/// 끝 n개만 남긴다. `<T>`: 원소 타입은 부르는 쪽이 정한다(제네릭).
pub fn keep_last<T>(items: &mut Vec<T>, n: usize) {
    let skip = items.len().saturating_sub(n);
    items.drain(..skip);
}
```

Python `python/claims/parse.py:17-23`

```python
class ParseError(Exception):
    """줄이 깨진 이유. kind는 KIND_NAMES의 칸 번호."""

    def __init__(self, kind: int, message: str):
        super().__init__(message)
        self.kind = kind
        self.message = message  # str(e)도 이 문장 (Exception의 기본 모양)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`Payment`에는 `Display`를 구현하지 않았습니다. `format!("{}", payment)`로 영수증 문자열을 만들려 하면 E0277(`Payment`는 `Display`를 구현하지 않음)입니다. 화면에 어떤 모양으로 보일지 정하지 않은 값은 찍을 수 없습니다.

Python은 모든 객체가 기본 문자열 모양을 가집니다. `dataclass`라서 `Payment(claim_id='CLM00000009', amount=185300)`가 그대로 영수증 문장이 됩니다. 오류는 아니지만, 원하는 모양인지는 실행해 봐야 압니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/10-rust.txt`):

```text
바꾼 곳: rust/src/process.rs:77
- tally.record_payment(&payment);
+ tally.record_payment(&payment);
+ let receipt = format!("{}", payment); // 영수증 문자열 만들기
$ cargo check (에러 1개)
error[E0277]: `Payment` doesn't implement `std::fmt::Display`
   --> src/process.rs:78:41
    |
 78 |             let receipt = format!("{}", payment); // 영수증 문자열 만들기
    |                                    --   ^^^^^^^ `Payment` cannot be formatted with the default formatter
    |                                    |
    |                                    required by this formatting parameter
    |
help: the trait `std::fmt::Display` is not implemented for `Payment`
   --> src/model.rs:104:1
    |
104 | pub struct Payment {
    | ^^^^^^^^^^^^^^^^^^
    = note: in format strings you may be able to use `{:?}` (or {:#?} for pretty-print) instead
```

Python 실수한 줄 (`concepts/tryit/10.py`):

```python
receipt = f"{payment}"  # ← 같은 코드: Rust에서는 Display가 없어 E0277
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/10.py
영수증 문자열: Payment(claim_id='CLM00000009', amount=185300)
오류 없음: dataclass가 만든 기본 모양이 그대로 나온다
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/process.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/process.rs`).

```text
원래: tally.record_payment(&payment);
바꿈: tally.record_payment(&payment); ⏎ let receipt = format!("{}", payment); // 영수증 문자열 만들기
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/10.py`.

`python3 -I tools/check_tryit.py 10`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
