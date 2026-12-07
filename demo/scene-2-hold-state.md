# 장면 2. "보류" 상태 추가

- 태그: `scene-2`
- 걸리는 시간: 약 4분
- 관련 튜토리얼 단계: 3단계 match와 빠짐없는 처리 ([tutorial/03-match.md](../tutorial/03-match.md)). 이전 판에서는 04장(match와 상태 추가)

## 이야기

업무 담당자가 요청합니다. "서류를 보완하는 중인 청구는 지급하지 말고 **보류**해 주세요." 개발자는 심사 결과에 "보류"를 더하고, 심사 함수에 규칙을 넣습니다. 그런데 결과를 **처리하는 곳**(집계, 화면)을 고치는 것을 잊었습니다. 두 언어에 같은 일을 합니다.

```rust
// rust/src/model.rs
pub enum Verdict {
    Approve(ApprovedClaim),
    Reject(Claim),
    Escalate(Claim),
    #[cfg(feature = "demo-hold")]
    Hold(Claim), // 보류 (서류 보완중)
}
// review() 안
#[cfg(feature = "demo-hold")]
if self.docs == Docs::Pending {
    return Verdict::Hold(self);
}
```

```python
# python/claims/model.py
@dataclass
class Hold:
    claim: Claim

# review() 안
if demo.enabled("hold") and claim.docs is Docs.PENDING:
    return Hold(claim)
```

처리하는 쪽(`rust/src/process.rs`, `python/claims/process.py`의 `match`)은 그대로 둡니다.

## 켜는 방법

| 구현 | 켜기 | 끄기 |
|---|---|---|
| Rust | `cargo build --release --features demo-hold` (또는 `#[cfg(feature = "demo-hold")]` 두 줄을 지움) | 플래그 없이 빌드 |
| Python | `bench`에 `--demo hold`를 붙임 | 붙이지 않음 |

### bacon 화면으로 보여 주기 (후속 01)

`sh demo/start.sh`로 띄운 화면에서는 빌드 명령 없이 **주석 한 줄**로 켜고 끕니다. 오른쪽 위 칸의 bacon(저장할 때마다 `cargo check`를 다시 돌리는 도구)과 왼쪽 앱의 "컴파일러 상태" 칸에 에러가 바로 뜹니다.

- 켜는 줄: `rust/src/model.rs` 119번 줄 `// Hold(Claim), // [장면 2] ...` (`Verdict` enum 안)
- 오른쪽 아래 칸에서 `python3 -I demo/toggle.py 2 on`
- 보이는 것(2026-12-07 후속 03 검증 때 캡처):

  ```text
  bacon:  rust  check  2 errors
          error[E0004]: non-exhaustive patterns: `Verdict::Hold(_)` not covered
             --> src/process.rs:73:11
  앱:     에러 2개, 경고 0개 (3초 전 검사)
          error E0004 src/process.rs:73:11 non-exhaustive patterns: `Verdict::Hold(_)` not covered
          error E0004 src/tutorial.rs:245:11 non-exhaustive patterns: `&Verdict::Hold(_)` not covered
  ```

  두 번째 위치가 본문(`scene-2` 태그)의 `tui.rs:222`가 아니라 `tutorial.rs:245`인 것은 후속 03에서 튜토리얼이 Rust 개념 화면으로 바뀌었기 때문입니다. 지금은 튜토리얼 3단계 화면이 "어느 갈래인가"를 보여 주려고 `Verdict`를 `match`합니다(`arm_name`). 에러의 뜻은 같습니다. 튜토리얼 3단계(match)에서 `x`를 누르면 같은 실수의 최신 출력(첫 번째 에러)이 나옵니다.
- 끄기: `python3 -I demo/toggle.py 2 off`

`toggle.py`는 줄을 바꾼 뒤 `bacon --send rerun`으로 "지금 다시 검사"를 알립니다. 이 컴퓨터에서는 bacon 3.26.0의 파일 감시만으로는 저장을 가끔 놓쳤기 때문입니다(자세한 기록은 docs/presenting.md의 "bacon 주의" 절). 편집기로 직접 고쳤는데 bacon 칸이 그대로라면 오른쪽 아래 칸에서 `(cd rust && bacon --send rerun)`을 실행하세요. 장면을 마치면 `python3 -I demo/toggle.py status`로 세 줄이 모두 꺼졌는지 확인합니다.

## 진행

1. "상태를 하나 더하는 것은 아주 흔한 변경입니다. 처리하는 곳을 하나 빠뜨리는 것도 흔합니다"라고 말합니다.
2. Rust 빌드를 실행합니다.

   ```sh
   cd rust && cargo build --release --features demo-hold
   ```

   보이는 것(이 컴퓨터, rustc 1.96.1 실제 출력):

   ```text
   error[E0004]: non-exhaustive patterns: `Verdict::Hold(_)` not covered
      --> src/process.rs:68:11
       |
    68 |     match claim.review() {
       |           ^^^^^^^^^^^^^^ pattern `Verdict::Hold(_)` not covered
       |
   note: `Verdict` defined here
      --> src/model.rs:105:10
       |
   105 | pub enum Verdict {
       |          ^^^^^^^
   ...
   112 |     Hold(Claim), // 보류 (서류 보완중)
       |     ---- not covered
       = note: the matched value is of type `Verdict`
   help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
       |
    82 ~         Verdict::Escalate(_claim) => tally.review += 1,
    83 ~         Verdict::Hold(_) => todo!(),
       |

   error[E0004]: non-exhaustive patterns: `Verdict::Hold(_)` not covered
      --> src/tui.rs:222:41
       |
   222 |             let (want, outcome) = match claim.review() {
       |                                         ^^^^^^^^^^^^^^ pattern `Verdict::Hold(_)` not covered
   ...
   error: could not compile `claims` (lib) due to 2 previous errors
   ```

   말할 것: "컴파일러가 고쳐야 할 곳을 **두 군데** 짚었습니다. 집계(`process.rs`)와 튜토리얼 화면입니다. 화면 코드는 제가 기억하지 못했던 곳입니다." (위 출력은 `scene-2` 태그 기준이라 화면 코드가 `tui.rs`입니다. 최신 `main`에서는 `tutorial.rs`입니다.)

3. Python을 실행합니다.

   ```sh
   python3 -I python/app.py bench data/claims.csv --threads 4 --demo hold
   ```

   보이는 것(이 컴퓨터, 100만 건, 실제 출력에서 줄 일부):

   ```text
   데모 켜짐: 장면 2: 서류 보완중인 청구를 "보류" 상태로 (처리하는 match는 그대로)
   전체 줄: 1,000,000
   지급: 836,487건, 총액 1,864,817,227,100원
   반려: 79,754건
   정밀 심사: 12,947건
   오류: 964건
   합계 확인: 지급+반려+정밀 심사+오류 = 930,152 / 전체 1,000,000 (안 맞음!)
   ```

   종료 코드는 0입니다.

   말할 것: "오류 없이 끝났습니다. 보류된 69,848건은 `match`의 어느 `case`에도 맞지 않아 **조용히 사라졌습니다**. 보류 건수는 어디에도 안 나옵니다. 지급이 줄어든 것은 맞는 변화라서, 숫자만 보면 '보류가 잘 적용됐구나' 하고 넘어갈 수도 있습니다."

4. 정리: "Python 3.10의 `match`는 모양이 Rust와 비슷하지만 빠진 경우를 검사하지 않습니다. Rust도 `_ => {}`(나머지 전부) 갈래를 써 두었다면 이 도움을 받지 못합니다. 상태를 나타내는 enum에는 `_`를 쓰지 않는 습관이 중요합니다."

## 고치는 방법 (보여 주기만, 커밋하지 않음)

`Tally`에 `hold` 칸을 더하고, `process.rs`에 `Verdict::Hold(_claim) => tally.hold += 1,`, 튜토리얼 화면 코드(최신 `main`에서는 `tutorial.rs`의 `arm_name`, `scene-2` 태그에서는 `tui.rs`)에 보류 갈래를 넣습니다. 그러면 빌드가 통과합니다. Python은 `case Hold(): tally.hold += 1`을 넣어야 하는데, 넣을 곳을 알려 주는 도구는 없습니다.

## 예상 질문

- "Python에서도 빠짐 검사를 할 수 있나요?" 타입 검사기(mypy, pyright)와 `typing.assert_never`를 쓰면 일부 경우를 실행 전에 잡을 수 있습니다. 표준 실행기(`python3`)는 검사하지 않습니다. 이 데모에서는 쓰지 않았고 확인하지 않았습니다.
