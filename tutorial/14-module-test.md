# 14장. 모듈과 공개 범위, 테스트

- 앱에서 보기: 대시보드에서 `t`를 누르고 `14` 키(1초 안에 두 숫자)를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/lib.rs`의 `pub mod`, `rust/src/model.rs` `ApprovedClaim`(비공개 칸), 각 파일의 `#[cfg(test)] mod tests`
- 아래 "자동" 칸(설명, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- 모듈(mod)은 코드를 나누는 단위이고, pub을 붙인 것만 밖에서 씁니다. ApprovedClaim의 칸은 pub이 없어 model 밖에서 직접 못 만듭니다.
- 그래서 승인서는 review()를 거쳐야만 생깁니다. #[test]를 붙인 함수는 cargo test로 실행하는 검사입니다.
- Python: 밑줄(_claim)은 "건드리지 말라"는 약속일 뿐입니다. 심사 없이 ApprovedClaim(claim)을 만들어도 막지 않습니다.
<!-- /자동 -->

`lib.rs`의 `pub mod model;` 같은 줄이 모듈(코드 묶음)을 선언합니다. 모듈 안의 것은 기본으로 비공개이고, `pub`을 붙인 것만 밖에서 씁니다. `ApprovedClaim`은 타입은 `pub`이지만 칸 `claim`에는 `pub`이 없습니다. 그래서 `model` 모듈 밖에서는 `ApprovedClaim { claim }`으로 직접 만들 수 없고, `Claim::review()`를 거쳐야만 승인서를 얻습니다. "심사를 통과한 청구만 지급한다"는 규칙을 타입과 공개 범위로 지킵니다.

`#[cfg(test)] mod tests`는 `cargo test` 때만 컴파일되는 테스트 모듈입니다. 같은 파일 안에 있어서 비공개 함수도 시험할 수 있습니다. `#[test]`를 붙인 함수 하나가 테스트 하나입니다. 따라가기 칸에 지금 저장소의 테스트 개수가 나옵니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
tracked_claim().review() -> Verdict::Approve -> 지급: 승인서는 review()에서만 나옴
rust/src 의 #[test] 함수 26개: cd rust && cargo test
```

Python 앱에서 실제로 나온 값:

```text
review(claim) -> Approve: 승인서는 심사에서 나옴 (밖에서 만드는 것도 막지는 않음)
python/tests/ 의 테스트 함수 22개: python3 -I -m unittest discover -s python/tests -t python
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 14 시작]` ~ `[튜토리얼 14 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
Rust `rust/src/model.rs:94-99`

```rust
/// 심사를 통과한 청구. 필드가 비공개(pub 없음)라서 이 모듈 밖에서는
/// `Claim::review`를 거치지 않고는 만들 수 없다.
#[derive(Debug)]
pub struct ApprovedClaim {
    claim: Claim,
}
```

Rust `rust/src/model.rs:188-191`

```rust
#[test]
fn missing_docs_are_rejected() {
    assert!(matches!(claim(1000, Docs::Missing).review(), Verdict::Reject(_)));
}
```

Python `python/claims/model.py:64-68`

```python
class ApprovedClaim:
    """심사를 통과한 청구. 밑줄(_claim)은 "건드리지 말라"는 약속일 뿐 막지는 않는다."""

    def __init__(self, claim: Claim):
        self._claim = claim
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`process.rs`에서 반려된 청구를 `crate::model::ApprovedClaim { claim }`으로 직접 승인서로 만들어 지급하려 하면 E0451(비공개 칸)입니다.

Python은 밑줄(`_claim`) 약속만 있어서, `ApprovedClaim(claim)`으로 서류 누락 청구(9번 줄 `CLM00000008`)를 심사 없이 지급할 수 있습니다. 오류는 나지 않습니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/14-rust.txt`):

```text
바꾼 곳: rust/src/process.rs:89
- Verdict::Reject(_claim) => tally.rejected += 1,
+ Verdict::Reject(claim) => tally.record_payment(&crate::model::ApprovedClaim { claim }.pay()),
$ cargo check (에러 1개)
error[E0451]: field `claim` of struct `ApprovedClaim` is private
  --> src/process.rs:89:87
   |
89 |         Verdict::Reject(claim) => tally.record_payment(&crate::model::ApprovedClaim { claim }.pay()),
   |                                                                                       ^^^^^ private field
```

Python 실수한 줄 (`concepts/tryit/14.py`):

```python
payment = ApprovedClaim(claim).pay()  # ← 실수: 서류 누락 청구를 심사 없이 승인서로 만듦
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/14.py
심사 결과: Reject
지급됨: Payment(claim_id='CLM00000008', amount=155530)
오류 없음
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/process.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/process.rs`).

```text
원래: Verdict::Reject(_claim) => tally.rejected += 1,
바꿈: Verdict::Reject(claim) => tally.record_payment(&crate::model::ApprovedClaim { claim }.pay()),
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/14.py`.

`python3 -I tools/check_tryit.py 14`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
