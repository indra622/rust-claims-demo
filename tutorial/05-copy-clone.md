# 05장. Copy와 Clone

- 앱에서 보기: 대시보드에서 `t`를 누르고 `5` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/parallel.rs` 스레드 안의 묶음 처리 반복문, `rust/src/model.rs`의 `#[derive(Clone, Copy)]`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **스터디 2주차까지 배운 것**
- u64 같은 작은 값은 Copy 타입입니다. 넘기면 복사되어 원래 변수를 계속 씁니다. String과 Vec은 넘기면 이동합니다.
- 이동한 뒤에도 원래 값이 필요하면 clone(복제)으로 따로 복사합니다. 복사는 메모리를 더 쓰므로 필요한 곳에만 씁니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 복사하지 않고 넘긴 목록을 또 쓰면 빌드되지 않습니다(E0382). |
| Python | 모른 채 지나감 | 사람 | 대입(recent = part_recent)은 같은 리스트에 이름을 하나 더 붙일 뿐입니다. 한쪽을 비우면 다른 쪽도 비고, 오류는 없습니다. |
<!-- /자동 -->

스레드는 8,192줄(`BATCH`)마다 처리 결과를 두 군데에 보냅니다. 화면에 보여 줄 진행 상황(`progress.add`)과 자기 몫의 최근 오류(`recent`)입니다. `progress.add`는 `part_recent`를 값으로 받아 가져갑니다(이동). 그래서 그 전에 `recent.extend(part_recent.iter().cloned())`로 문자열을 하나씩 복사해 내 몫을 남깁니다. 오류 메시지는 묶음마다 많아야 5개라 복사하는 양이 작습니다.

반대로 `line_no`, `b` 같은 정수(`usize`)는 Copy 타입이라 넘겨도 원래 변수가 그대로 남습니다. `Product`와 `Docs` enum에는 `#[derive(Clone, Copy)]`를 붙여 정수처럼 다룹니다. `Claim`에는 Clone을 일부러 붙이지 않았습니다. 청구서는 복사하지 않고 넘겨주는 물건이기 때문입니다.

`clone()`이 언제나 깊은 복사는 아닙니다(예: `Rc::clone`은 가리키는 개수만 늘림). 여기서 쓰는 `String`의 clone은 힙에 새 버퍼를 잡아 바이트를 복사합니다. 따라가기 칸의 "같은 메모리인가: false"가 그 증거입니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
let amount = payment.amount;  ->  amount = 185300, payment.amount = 185300 (둘 다 씀)
let copy = payment.claim_id.clone();  ->  copy = "CLM00000009" (11바이트 새로 복사)
같은 메모리인가: false (원본과 복사본이 따로 있음)
```

Python 앱에서 실제로 나온 값:

```text
payment.amount = 185300 (int, 바꿀 수 없는 값이라 함께 가리켜도 안전)
payment.claim_id is claim.claim_id -> True (복사 없이 같은 객체)
claim_id[:] is claim_id -> True (str은 복사본을 만들 필요가 없음)
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 05 시작]` ~ `[튜토리얼 05 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 107: `for (b, batch) in chunk.chunks(BATCH).enumerate() {` | 85: `for start in range(0, len(chunk), BATCH):` | 짝 |
| 111: `process_lines(batch, line_no, &mut part, &mut part_recent, KEEP_RECENT);` | 87: `process_lines(chunk[start:start + BATCH], first_line_no + start, part, part_recent, KEEP_RECENT)` | 짝 |
| 112: `tally.merge(&part);` | 88: `merge(tally, part)` | 짝 |
| 113: `recent.extend(part_recent.iter().cloned());` | 89: `recent.extend(part_recent)  # 복사 없이 같은 문자열 객체를 가리킴` | 차이 |
| 114: `progress.add(i, &part, part_recent);` | 90: `progress.add(index, part, part_recent)` | 차이 |

Rust `rust/src/parallel.rs:107-115`

```rust
for (b, batch) in chunk.chunks(BATCH).enumerate() {
    let mut part = Tally::default();
    let mut part_recent = Vec::new();
    let line_no = first_line_no + b * BATCH;
    process_lines(batch, line_no, &mut part, &mut part_recent, KEEP_RECENT);
    tally.merge(&part);
    recent.extend(part_recent.iter().cloned());
    progress.add(i, &part, part_recent);
}
```

Python `python/claims/parallel.py:85-90`

```python
for start in range(0, len(chunk), BATCH):
    part, part_recent = Tally(), []
    process_lines(chunk[start:start + BATCH], first_line_no + start, part, part_recent, KEEP_RECENT)
    merge(tally, part)
    recent.extend(part_recent)  # 복사 없이 같은 문자열 객체를 가리킴
    progress.add(index, part, part_recent)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`.iter().cloned()`를 빼고 `recent.extend(part_recent)`로 쓰면 `part_recent`가 `recent` 쪽으로 이동합니다. 다음 줄 `progress.add(i, &part, part_recent)`가 이미 이동한 값을 쓰므로 E0382입니다.

Python 앱의 `recent.extend(part_recent)`는 원소를 새 리스트에 옮겨 담으므로 문제가 없습니다. 실수는 `recent = part_recent`처럼 대입으로 "복사했다"고 생각할 때 생깁니다. 대입은 같은 리스트에 이름을 하나 더 붙일 뿐이라, 다른 쪽에서 비우면 같이 비워집니다(실행 결과의 `recent: []`). 오류는 나지 않습니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/05-rust.txt`):

```text
바꾼 곳: rust/src/parallel.rs:113
- recent.extend(part_recent.iter().cloned());
+ recent.extend(part_recent);
$ cargo check (에러 1개)
error[E0382]: use of moved value: `part_recent`
   --> src/parallel.rs:114:44
    |
109 |                     let mut part_recent = Vec::new();
    |                         --------------- move occurs because `part_recent` has type `Vec<String>`, which does not implement the `Copy` trait
...
113 |                     recent.extend(part_recent);
    |                                   ----------- value moved here
114 |                     progress.add(i, &part, part_recent);
    |                                            ^^^^^^^^^^^ value used here after move
```

Python 실수한 줄 (`concepts/tryit/05.py`):

```python
recent = part_recent  # ← 실수: 내 몫을 따로 둔다고 생각했지만 이름만 하나 더 붙음
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/05.py
recent: []
recent is part_recent: True
오류 없음. 따로 두려면 part_recent.copy()를 써야 한다
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/parallel.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/parallel.rs`).

```text
원래: recent.extend(part_recent.iter().cloned());
바꿈: recent.extend(part_recent);
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/05.py`.

`python3 -I tools/check_tryit.py 05`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
