# 08장. 수명(lifetime) 맛보기

- 앱에서 보기: 대시보드에서 `t`를 누르고 `8` 키를 누르거나 `→`로 넘깁니다. `x`를 누르면 "직접 해 보기"가 나옵니다. 왼쪽에 Rust 컴파일 에러, 오른쪽에 같은 실수를 한 Python의 실행 결과가 나옵니다.
- 이 개념이 걸리는 앱 코드: `rust/src/tui.rs` `Job::spawn`(파일 내용 `text`와 줄 목록 `lines`), `rust/src/parse.rs` `data_lines`
- 아래 "자동" 칸(설명, Rust와 Python 대비, 따라가기 값, 코드, 출력)은 `python3 -I tools/tutorial_docs.py`가 실제 소스와 저장한 결과로 채웁니다. 손으로 고치지 마세요.

## 이 단계에서 배우는 것

<!-- 자동: 설명 -->
- 스터디 범위: **앞으로 배울 것 미리보기**
- 수명(lifetime)은 "빌린 값을 언제까지 쓸 수 있나"입니다. 줄 조각 목록 lines는 파일 내용 text를 빌립니다.
- 그래서 lines를 쓰는 동안에는 text를 버리거나 넘길 수 없습니다. 어기면 컴파일 오류(E0505)입니다.

같은 실수를 하면:

| | 언제 알게 되나 | 누가 막아 주나 | 무슨 일이 생기나 |
|---|---|---|---|
| Rust | 컴파일 때 | 컴파일러 | 줄 목록을 쓰는 중에 원문 text를 버리는 코드는 빌드되지 않습니다. |
| Python | 해당 없음 | - | Python에는 이 장치가 없습니다. 이름 하나라도 가리키면 객체가 남아서 이 실수가 생기지 않습니다. 대신 메모리를 언제 돌려줄지 코드로 정하지 못합니다. |
<!-- /자동 -->

수명(lifetime)은 "빌린 값을 언제까지 쓸 수 있나"를 컴파일러가 따지는 장치입니다. `data_lines(text: &str) -> Vec<&str>`는 수명 표시를 생략해 적었습니다. 풀어 쓰면 `fn data_lines<'a>(text: &'a str) -> Vec<&'a str>`입니다. "돌려주는 줄 조각들은 `text`와 같은 수명 `'a`를 가진다", 곧 `text`보다 오래 쓸 수 없다는 뜻입니다.

대시보드의 일 스레드(`Job::spawn`)는 파일 내용 `text`를 읽고, `text`를 빌린 줄 목록 `lines`로 `run_parallel`을 돌립니다. 둘이 같은 블록 안에 있고, `lines`를 다 쓴 뒤 블록이 끝나면서 함께 정리됩니다. 그래서 큰 파일도 줄마다 문자열을 복사하지 않고 처리합니다.

이 앱에서 수명을 직접 적어야 하는 곳은 없었습니다. 생략 규칙(빌려 받는 값이 하나면 돌려주는 빌림도 그 수명)으로 충분했습니다. 구조체 안에 빌린 값을 담을 때는 수명을 직접 적어야 합니다. 이 앱에는 그런 구조체가 없습니다.

## 청구 한 건 따라가기

따라가는 청구는 `CLM00000009`(시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료)입니다. 단계가 바뀌어도 같은 청구를 봅니다. 아래 값은 앱 안의 실제 함수에 이 청구를 넣어 나온 값입니다.

<!-- 자동: 따라가기 -->
Rust 앱에서 실제로 나온 값:

```text
let text = sample.csv 내용 (591바이트, 머리줄 + 12줄)
let lines = data_lines(&text)  ->  12줄, lines[8] = "CLM00000009,실손,185300,2026-03-25,완료"
lines[8]은 text의 415..458바이트를 빌림. lines를 다 쓴 뒤에야 text를 버릴 수 있음
```

Python 앱에서 실제로 나온 값:

```text
text = concepts/sample.csv 내용 (591바이트, 머리줄 + 12줄)
lines = data_lines(text) -> 12줄, lines[8] = 'CLM00000009,실손,185300,2026-03-25,완료'
del text 뒤에도 lines[8]을 그대로 씀 (Python은 가리키는 이름이 있으면 객체를 남겨 둠)
```
<!-- /자동 -->

## 코드 나란히 보기

소스의 `[튜토리얼 08 시작]` ~ `[튜토리얼 08 끝]` 표시 사이입니다. 앱 화면도 같은 구간을 보여 줍니다.

<!-- 자동: 코드 -->
화면에서는 왼쪽에 Rust, 오른쪽에 Python을 두고, 아래 표의 줄을 같은 높이에 맞춥니다. "차이" 줄은 ▶ 표시와 노란 글자로 강조합니다.

| Rust 줄 | Python 줄 | |
|---|---|---|
| 49: `let text = std::fs::read_to_string(&path).map_err(\|e\| format!("{}: {}", path, e))?;` | 72: `text = read_text(path)` | 짝 |
| 50: `let lines = data_lines(&text); // lines는 text를 빌린다: text보다 오래 쓸 수 없다` | 73: `lines = data_lines(text)  # 새 문자열 목록. text를 지워도 lines는 그대로 쓸 수 있다` | 차이 |
| 51: `let t0 = Instant::now();` | 74: `t0 = time.perf_counter()` | 짝 |
| 52: `let result = run_parallel(&lines, threads, &shared);` | 75: `result = run_parallel(lines, threads, self.progress)` | 짝 |

Rust `rust/src/parse.rs:130-133`

```rust
/// 각 줄은 text를 빌린 `&str`이라 복사가 없다.
/// 수명 생략. 풀어 쓰면 `<'a>(text: &'a str) -> Vec<&'a str>`:
/// 줄 조각은 text보다 오래 쓸 수 없다.
pub fn data_lines(text: &str) -> Vec<&str> {
```

Rust `rust/src/tui.rs:49-53`

```rust
let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?;
let lines = data_lines(&text); // lines는 text를 빌린다: text보다 오래 쓸 수 없다
let t0 = Instant::now();
let result = run_parallel(&lines, threads, &shared);
Ok((result, t0.elapsed().as_secs_f64()))
```

Python `python/claims/tui.py:71-76`

```python
try:
    text = read_text(path)
    lines = data_lines(text)  # 새 문자열 목록. text를 지워도 lines는 그대로 쓸 수 있다
    t0 = time.perf_counter()
    result = run_parallel(lines, threads, self.progress)
    self.output = ("ok", result, time.perf_counter() - t0)
```
<!-- /자동 -->

## 직접 해 보기 (`x`)

`lines`를 만든 바로 다음에 `drop(text)`로 `text`를 버리면 E0505(빌려준 값을 옮길 수 없음)입니다. 컴파일러는 `text`를 빌린 곳(`data_lines(&text)`), 버리려는 곳(`drop(text)`), 빌림을 나중에 쓰는 곳(`run_parallel(&lines, ...)`)을 모두 짚습니다.

Python에는 이런 장치가 없고, 이 실수 자체가 생기지 않습니다. `data_lines`가 만든 줄은 `text`와 따로 있는 새 문자열이고, 어떤 이름이든 객체를 가리키는 동안 그 객체는 남아 있기 때문입니다(참조 개수 세기와 쓰레기 수집, GC). 대신 메모리를 언제 돌려줄지 코드로 정하지 못합니다.

<!-- 자동: 해보기 -->
Rust (`cargo check` 실제 출력, `concepts/tryit/08-rust.txt`):

```text
바꾼 곳: rust/src/tui.rs:50
- let lines = data_lines(&text); // lines는 text를 빌린다: text보다 오래 쓸 수 없다
+ let lines = data_lines(&text); drop(text); // 다 읽었으니 text를 버리기
$ cargo check (에러 1개)
error[E0505]: cannot move out of `text` because it is borrowed
  --> src/tui.rs:50:49
   |
49 |             let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?;
   |                 ---- binding `text` declared here
50 |             let lines = data_lines(&text); drop(text); // 다 읽었으니 text를 버리기
   |                                    -----        ^^^^ move out of `text` occurs here
   |                                    |
   |                                    borrow of `text` occurs here
51 |             let t0 = Instant::now();
52 |             let result = run_parallel(&lines, threads, &shared);
   |                                       ------ borrow later used here
```

Python 실수한 줄 (`concepts/tryit/08.py`):

```python
del text  # ← 실수(Rust라면): 다 읽었으니 text를 버리기. Rust에서는 E0505
```

Python 실행 결과:

```text
$ python3 -I concepts/tryit/08.py
del text 뒤 lines[8]: CLM00000009,실손,185300,2026-03-25,완료
오류 없음: Python의 줄 문자열은 text와 따로 있는 새 객체다
```
<!-- /자동 -->

손으로 다시 확인하려면 `rust/src/tui.rs`에서 다음 줄을 바꾸고 `cd rust && cargo check`를 돌립니다. 확인한 뒤에는 되돌립니다(`git checkout rust/src/tui.rs`).

```text
원래: let lines = data_lines(&text); // lines는 text를 빌린다: text보다 오래 쓸 수 없다
바꿈: let lines = data_lines(&text); drop(text); // 다 읽었으니 text를 버리기
```

Python은 저장소 맨 위 폴더에서 `python3 -I concepts/tryit/08.py`.

`python3 -I tools/check_tryit.py 08`는 저장소를 임시 폴더에 복사해 같은 일을 하고, 저장한 출력과 지금 출력이 같은지 비교합니다(원본 소스는 건드리지 않음).
