# 11장. 반복자와 클로저

- 앱에서 보기: 대시보드에서 `t`를 누르고 `11` 키(1초 안에 두 숫자)를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/process.rs` `Tally::error_total`, `accounted`, `result_line`
- 아래 "자동" 칸(설명, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- 반복자(iterator)는 값을 하나씩 꺼내 줍니다. iter().sum(), map(...).collect()처럼 이어 붙여 씁니다.
- 클로저는 그 자리에서 만드는 이름 없는 함수입니다(|n| n.to_string()). collect에는 만들 타입을 알려 줘야 합니다.
- Python: 생성기(generator)가 비슷합니다. 생성기는 한 번 다 꺼내면 비어서, 두 번째에는 오류 없이 빈 결과가 나옵니다.
<!-- /자동 -->

반복자(iterator)는 값을 하나씩 꺼내 주는 것입니다. `self.errors.iter().sum()`은 오류 종류별 건수 6개를 하나씩 꺼내 더합니다. `result_line`의 `self.errors.iter().map(|n| n.to_string()).collect()`는 숫자 6개를 문자열 6개로 바꿔 `Vec<String>`에 모읍니다. `|n| n.to_string()`이 클로저(그 자리에서 만드는 이름 없는 함수)입니다.

반복자는 게으릅니다(lazy). `map`만 적으면 아무 일도 일어나지 않고, `sum`이나 `collect`처럼 끝을 맺는 함수가 불릴 때 한 번에 돕니다. `collect`는 무엇으로 모을지(`Vec`, `String` 등) 알아야 해서 타입을 적어 줍니다.

이 앱의 다른 반복자: 스레드 결과를 거둘 때 `handles.into_iter().map(|h| h.join()...).collect()`, 집계표를 합칠 때 `iter_mut().zip(...)`.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
process_lines([10번 줄, 9804번 줄]) -> errors [0, 0, 0, 1, 0, 0]
error_total() = errors.iter().sum() = 1
result_line() -> RESULT lines=2 paid=1 paid_total=185300 rejected=0 review=0 errors=0/0/0/1/0/0
```

Python 앱에서 실제로 나온 값:

```text
process_lines([10번 줄, 9804번 줄]) -> errors [0, 0, 0, 1, 0, 0]
error_total() = sum(errors) = 1
result_line() -> RESULT lines=2 paid=1 paid_total=185300 rejected=0 review=0 errors=0/0/0/1/0/0
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 11 시작]` ~ `[튜토리얼 11 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
Rust `rust/src/process.rs:19-30`

```rust
pub fn error_total(&self) -> u64 {
    self.errors.iter().sum()
}

/// 지급 + 반려 + 정밀 심사 + 오류 = 전체 줄. 이 식이 깨지면 어디선가 청구가 사라진 것이다.
pub fn accounted(&self) -> u64 {
    self.paid + self.rejected + self.review + self.error_total()
}

/// 두 구현을 비교하기 위한 한 줄 요약. 이 줄이 같으면 집계 결과가 같다.
pub fn result_line(&self) -> String {
    let errors: Vec<String> = self.errors.iter().map(|n| n.to_string()).collect();
```

Python `python/claims/process.py:20-31`

```python
def error_total(self) -> int:
    return sum(self.errors)

def accounted(self) -> int:
    """지급 + 반려 + 정밀 심사 + 오류. 전체 줄 수와 같아야 한다."""
    return self.paid + self.rejected + self.review + self.error_total()

def result_line(self) -> str:
    """두 구현을 비교하기 위한 한 줄 요약."""
    errors = "/".join(str(n) for n in self.errors)
    return (f"RESULT lines={self.lines} paid={self.paid} paid_total={self.paid_total} "
            f"rejected={self.rejected} review={self.review} errors={errors}")
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`let errors: Vec<String>`에서 타입을 지우면 E0282(타입을 알 수 없음)입니다. `collect`가 무엇을 만들지 모르기 때문입니다.

Python의 생성기(generator)도 게으르고, 한 번만 꺼낼 수 있습니다. 다 꺼낸 생성기를 다시 `join`하면 오류 없이 빈 문자열이 나옵니다. Rust에서 같은 반복자를 두 번 쓰면(`it.sum()`을 두 번) 이동한 값을 쓴 것이라 E0382입니다(rustc 1.96.1에서 확인).

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/11-rust.txt`):

```text
바꾼 곳: rust/src/process.rs:30
- let errors: Vec<String> = self.errors.iter().map(|n| n.to_string()).collect();
+ let errors = self.errors.iter().map(|n| n.to_string()).collect();
$ cargo check (에러 1개)
error[E0282]: type annotations needed
  --> src/process.rs:30:13
   |
30 |         let errors = self.errors.iter().map(|n| n.to_string()).collect();
   |             ^^^^^^
...
39 |             errors.join("/")
   |             ------ type must be known at this point
   |
help: consider giving `errors` an explicit type
   |
30 |         let errors: Vec<_> = self.errors.iter().map(|n| n.to_string()).collect();
   |                   ++++++++
```

Python 실수한 줄 (`concepts/tryit/11.py`):

```python
print("두 번째 join:", repr("/".join(parts)))  # ← 실수: 다 쓴 생성기를 또 씀
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/11.py
첫 번째 join: 0/0/0/1/0/0
두 번째 join: ''
오류 없음
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/process.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/process.rs`).

```text
원래: let errors: Vec<String> = self.errors.iter().map(|n| n.to_string()).collect();
바꿈: let errors = self.errors.iter().map(|n| n.to_string()).collect();
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/11.py`.

`python3 -I tools/check_tryit.py 11`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
