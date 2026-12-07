# 12장. 스레드 안전: Send와 Sync

- 앱에서 보기: 대시보드에서 `t`를 누르고 `12` 키(1초 안에 두 숫자)를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parallel.rs` `run_parallel`(`thread::scope`, `spawn`, `join`), `Progress`, 장면 4(`demo/scene-4-data-race.md`)
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- Send는 "다른 스레드로 넘겨도 되는 타입", Sync는 "여러 스레드가 함께 빌려 봐도 되는 타입"입니다. 컴파일러가 타입마다 확인합니다.
- 고치는 빌림은 한 번에 하나뿐이라, 두 스레드가 잠금 없이 같은 총액을 고치면 컴파일 오류(E0499)입니다. 스레드는 자기 집계표를 돌려주고, join한 쪽이 소유권을 받습니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 여러 스레드가 잠금 없이 같은 총액을 고치는 코드는 빌드되지 않습니다. |
| Python | 모른 채 지나감 | 사람, 테스트 | 실행은 되고 총액이 틀어집니다. 틀어지는 크기는 실행마다 다릅니다. |

참고: threading.Lock으로 감싸면 맞는 값이 나오지만, 감쌀지는 사람이 정합니다. 틀어지는 정도는 기계와 빌드(GIL 유무)에 따라 다를 수 있습니다.
<!-- /자동 -->

`run_parallel`은 줄 목록을 스레드 수만큼 나누고, `thread::scope` 안에서 스레드를 만듭니다. `scope`는 "이 블록이 끝나기 전에 안에서 만든 스레드가 모두 끝난다"를 보장합니다. 그래서 스레드가 줄 목록 `lines`를 빌려 읽을 수 있습니다. 각 스레드는 자기 집계표를 만들어 쓰고, 마지막에 `(tally, recent)`를 돌려줍니다. `join`이 그 값을 받으면 소유권이 부른 쪽으로 넘어옵니다. 공유하지 않고 넘겨받으니 잠금이 필요 없습니다.

`Send`는 "다른 스레드로 넘겨도 된다", `Sync`는 "여러 스레드가 `&`로 함께 봐도 된다"는 표시입니다. 컴파일러가 타입마다 자동으로 정하고, `spawn`에 넘기는 값이 조건을 어기면 컴파일 오류입니다. 줄 목록(`&[&str]`)은 읽기만 하므로 함께 봐도 되고, 진행 상황 `Progress`는 칸이 모두 원자적 정수(`AtomicU64`)나 `Mutex`라서 `Sync`입니다. 대시보드의 화면 스레드와 일 스레드는 `Arc<Progress>`(여러 스레드가 함께 가지는 소유권)로 `Progress`를 함께 봅니다.

이 단계는 속도가 아니라 안전 이야기입니다. 속도 비교는 대시보드와 측정 화면(`b`)에서 봅니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
run_parallel(sample 12줄, 스레드 2) -> 스레드별 줄 수 [6, 6]
CLM00000009(lines[8])는 스레드 #2가 처리, 그 스레드의 집계표에 185,300원
join으로 돌려받아 합친 지급 총액 37,767,700원
```

Python 앱에서 실제로 나온 값:

```text
run_parallel(sample 12줄, 스레드 2) -> 스레드별 줄 수 [6, 6]
CLM00000009(lines[8])은 스레드 #2가 처리
합친 지급 총액 37,767,700원 (185,300원 포함). results[index]에 각자 씀
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 12 시작]` ~ `[튜토리얼 12 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 119: `(tally, recent) // 돌려주면 소유권이 join한 쪽으로 감` | 93: `results[index] = (tally, recent[-KEEP_RECENT:])  # 자기 칸에만 쓴다 (사람이 지킬 약속)` | 차이 |
| 124: `.map(\|h\| h.join().expect("작업 스레드가 비정상 종료함"))` | 101: `w.join()` | 짝 |

Rust `rust/src/parallel.rs:97-99`

```rust
let results: Vec<(Tally, Vec<String>)> = thread::scope(|s| {
    let mut handles = Vec::new();
    for (i, chunk) in lines.chunks(chunk_size).enumerate() {
```

Rust `rust/src/parallel.rs:119-126`

```rust
            (tally, recent) // 돌려주면 소유권이 join한 쪽으로 감
        }));
    }
    handles
        .into_iter()
        .map(|h| h.join().expect("작업 스레드가 비정상 종료함"))
        .collect()
});
```

Python `python/claims/parallel.py:93-93`

```python
results[index] = (tally, recent[-KEEP_RECENT:])  # 자기 칸에만 쓴다 (사람이 지킬 약속)
```

Python `python/claims/parallel.py:97-101`

```python
workers = [threading.Thread(target=work, args=(i, c)) for i, c in enumerate(chunks)]
for w in workers:
    w.start()
for w in workers:
    w.join()
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

장면 4와 같은 실수(cargo feature `demo-race`)입니다. 모든 스레드가 잠금 없이 같은 총액 `paid_total`을 고치려고, 스레드마다 `&mut paid_total`을 줍니다. 고치는 빌림은 한 번에 하나라서 두 번째 스레드에 줄 때 E0499입니다. 6장의 빌림 규칙이 데이터 경쟁(두 스레드가 같은 값을 동시에 읽고 쓰다 값이 사라지는 일)을 컴파일할 때 막습니다.

Python에는 이런 검사가 없습니다. 50만 건을 스레드 8개로 돌리면 실행은 되고 총액이 틀어집니다. 틀어지는 크기는 실행마다 다릅니다. 이 컴퓨터(Python 3.14.6, GIL이 있는 일반 빌드)에서 세 번 돌려 세 번 모두 틀어졌습니다. 다른 기계나 GIL 없는 free-threaded 빌드(`python3.14t`)에서는 결과가 다를 수 있습니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/12-rust.txt`):

```text
바꾼 곳: cargo check --features demo-race
(소스의 [장면] 코드가 켜짐. 장면 대본 demo/ 참고)
$ cargo check (에러 1개)
error[E0499]: cannot borrow `paid_total` as mutable more than once at a time
   --> src/race_demo.rs:22:25
    |
 20 |       thread::scope(|s| {
    |                      - has type `&'1 Scope<'1, '_>`
 21 |           for chunk in lines.chunks(size) {
 22 |               let total = &mut paid_total; // 스레드마다 "고칠 수 있는 빌림"을 하나씩 준다
    |                           ^^^^^^^^^^^^^^^ `paid_total` was mutably borrowed here in the previous iteration of the loop
 23 | /             s.spawn(move || {
 24 | |                 let mut log = Vec::new();
 25 | |                 for line in chunk {
 26 | |                     let Ok(claim) = parse_line(line) else { continue };
...   |
 34 | |             });
    | |______________- argument requires that `paid_total` is borrowed for `'1`
    |
note: requirement that the value outlives `'1` introduced here
   --> /opt/homebrew/Cellar/rust/1.96.1/lib/rustlib/src/rust/library/std/src/thread/scoped.rs:203:35
    |
203 |         F: FnOnce() -> T + Send + 'scope,
    |                                   ^^^^^^
```

Python 실수한 줄 (`concepts/tryit/12.py`):

```python
got, _ = racy_paid_total(lines, 8)  # ← 실수: 스레드 8개가 잠금 없이 같은 장부를 고침
```

Python 실행 결과 (숫자는 실행마다 다름):

```text
$ python3 -I concepts/tryit/12.py
정답 748,875,759원, 잠금 없이 고친 결과 426,092,638원
차이 322,783,121원. 오류는 나지 않는다 (차이는 실행마다 다름)
```
<!-- /자동 -->

손으로 다시 확인하려면:

```sh
cd rust && cargo check --features demo-race    # 소스를 고치지 않고 장면 코드를 켬
python3 -I concepts/tryit/12.py              # 저장소 맨 위 폴더에서
```

`python3 -I tools/check_tryit.py 12`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
