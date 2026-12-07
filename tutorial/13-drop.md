# 13장. Drop: 범위를 벗어나면 정리

- 앱에서 보기: 대시보드에서 `t`를 누르고 `13` 키(1초 안에 두 숫자)를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/tui.rs` `TerminalGuard`, `rust/src/parallel.rs` `Progress::add`의 잠금
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **2주차에 일부 배움 + 미리보기**
- 값이 범위(scope: 그 값을 쓸 수 있는 블록)를 벗어나면 Rust가 drop을 불러 정리합니다. 무엇을 정리할지는 Drop 트레이트로 정합니다.
- TerminalGuard는 사라질 때 터미널 화면을 되돌립니다. 잠금(MutexGuard)은 사라질 때 잠금을 풉니다. drop한 값은 다시 쓸 수 없습니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 잠금을 일찍 drop하고 그 뒤에 또 쓰면 빌드되지 않습니다(E0382). 잠금 풀기는 빠뜨릴 수 없습니다. |
| Python | 모른 채 지나감 | 사람 | with 없이 잠그고 release()를 빠뜨려도 오류가 없습니다. 다른 스레드가 잠금을 얻지 못합니다. |

참고: with 문을 쓰면 블록을 벗어날 때 잠금이 풀립니다. with를 쓸지는 사람이 정합니다.
<!-- /자동 -->

값이 범위(scope)를 벗어나면 Rust가 그 값의 drop을 부릅니다(2주차: 스코프가 끝나면 drop). `String`은 힙 버퍼를 돌려주고, 파일은 닫히고, 잠금은 풀립니다. 무엇을 할지는 `Drop` 트레이트로 정합니다.

`TerminalGuard`는 후속 03에서 새로 만들었습니다. 화면(TUI)은 시작할 때 터미널을 원시 모드(키를 바로 받는 모드)와 대체 화면으로 바꾸고, 끝날 때 되돌려야 합니다. `run_app` 안의 `let _restore = TerminalGuard;`는 `run_app`이 어떻게 끝나든(정상 끝, `?`로 오류 돌려주기) 범위를 벗어날 때 drop이 불려 `ratatui::restore()`를 부릅니다. 전에는 함수 끝에서 `restore()`를 직접 불렀습니다. 동작은 같고, 정리하는 곳이 한 곳으로 모였습니다. 이름을 `_restore`처럼 붙여야 합니다. `let _ = TerminalGuard;`라고 쓰면 그 줄에서 바로 drop됩니다(rustc 1.96.1에서 확인).

`Progress::add`의 `list`는 `MutexGuard`(잠금을 쥐고 있다는 표)입니다. `list`가 블록 끝에서 사라질 때 잠금이 풀립니다. 풀기를 빠뜨릴 수 없습니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
let list = recent.lock();  잡고 있는 동안 다른 쪽 try_lock() 성공? false
list가 사라진 뒤(drop) try_lock() 성공? true
TerminalGuard도 같은 방식: run_app이 끝나면 drop이 불려 터미널을 되돌림
```

Python 앱에서 실제로 나온 값:

```text
with progress.lock: 안에서 lock.locked() -> True
with 블록을 벗어난 뒤 lock.locked() -> False (with가 풀어 줌)
progress.recent -> ['CLM00000009 처리']
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 13 시작]` ~ `[튜토리얼 13 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 77: `let mut list = self.recent.lock().expect("잠금이 오염됨");` | 49: `with self.lock:  # with 블록을 벗어나면 잠금이 풀린다` | 차이 |

Rust `rust/src/parallel.rs:76-77`

```rust
// 잠금은 `list`가 사라질 때(블록 끝) 저절로 풀린다.
let mut list = self.recent.lock().expect("잠금이 오염됨");
```

Rust `rust/src/tui.rs:142-148`

```rust
/// 터미널을 되돌리는 보초. 사라질 때(함수 끝, `?`로 나갈 때) drop이 불린다.
struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        ratatui::restore();
    }
}
```

Python `python/claims/parallel.py:48-56`

```python
def add(self, index, batch: Tally, recent):
    with self.lock:  # with 블록을 벗어나면 잠금이 풀린다
        self.per_thread[index] += batch.lines
        self.paid += batch.paid
        self.paid_total += batch.paid_total
        self.rejected += batch.rejected
        self.review += batch.review
        self.errors += batch.error_total()
        self.recent.extend(recent)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`list`를 다 쓰기 전에 `drop(list)`로 일찍 버리면, 그 뒤의 `list.len()`이 이미 이동한 값을 쓰는 것이라 E0382입니다. `drop()`은 값을 가져가서(이동) 정리하는 보통 함수입니다.

Python은 `with` 문으로 정리 시점을 정합니다(`Progress.add`의 `with self.lock`). `with` 없이 `acquire()`만 하고 `release()`를 빠뜨리면 오류는 나지 않고, 다른 스레드가 잠금을 얻지 못합니다(실행 결과의 `False`).

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/13-rust.txt`):

```text
바꾼 곳: rust/src/parallel.rs:77
- let mut list = self.recent.lock().expect("잠금이 오염됨");
+ let mut list = self.recent.lock().expect("잠금이 오염됨");
+ drop(list); // 잠금을 일찍 풀기
$ cargo check (에러 1개)
error[E0382]: borrow of moved value: `list`
   --> src/parallel.rs:81:20
    |
 77 |             let mut list = self.recent.lock().expect("잠금이 오염됨");
    |                 -------- move occurs because `list` has type `std::sync::MutexGuard<'_, VecDeque<String>>`, which does not implement the `Copy` trait
 78 |             drop(list); // 잠금을 일찍 풀기
    |                  ---- value moved here
...
 81 |                 if list.len() == KEEP_RECENT {
    |                    ^^^^ value borrowed here after move
    |
    = note: borrow occurs due to deref coercion to `VecDeque<String>`
note: deref defined here
   --> /opt/homebrew/Cellar/rust/1.96.1/lib/rustlib/src/rust/library/std/src/sync/poison/mutex.rs:726:5
    |
726 |     type Target = T;
    |     ^^^^^^^^^^^
```

Python 실수한 줄 (`concepts/tryit/13.py`):

```python
progress.lock.acquire()  # ← 실수: with 없이 잠그고, release()를 빠뜨림
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/13.py
잠그고 목록에 추가: 오류 없음
다른 스레드가 0.2초 기다려 잠금을 얻었나: False
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/parallel.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/parallel.rs`).

```text
원래: let mut list = self.recent.lock().expect("잠금이 오염됨");
바꿈: let mut list = self.recent.lock().expect("잠금이 오염됨"); ⏎ drop(list); // 잠금을 일찍 풀기
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/13.py`.

`python3 -I tools/check_tryit.py 13`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
