# 05장. 스레드와 Send/Sync

- 태그: `step-05`
- 이번 장에서 늘어나는 기능: `--threads N`으로 나눠 처리, 스레드별 줄 수, 경과 시간

## 지금 만드는 것

100만 줄을 스레드 N개가 나눠 처리합니다. 방법은 단순합니다.

1. 줄 목록을 N개 덩어리로 자릅니다.
2. 스레드마다 **자기 집계표**를 따로 씁니다. 다른 스레드와 같은 값을 고치지 않습니다.
3. 모든 스레드가 끝나면 집계표를 한 번에 더합니다(`merge`).

같은 값을 동시에 고치는 일이 없으니 잠금(lock)도 필요 없습니다. 스레드 수를 바꿔도 결과는 같아야 하고, 테스트(`same_result_for_any_thread_count`)가 1, 2, 3, 4, 8, 16, 2000개로 확인합니다.

## Rust 코드

`rust/src/parallel.rs`

```rust
let results: Vec<(Tally, Vec<String>)> = thread::scope(|s| {
    let mut handles = Vec::new();
    for (i, chunk) in lines.chunks(chunk_size).enumerate() {
        let first_line_no = 2 + i * chunk_size;
        handles.push(s.spawn(move || {
            let mut tally = Tally::default(); // 스레드 전용
            let mut recent = Vec::new();
            process_lines(chunk, first_line_no, &mut tally, &mut recent, KEEP_RECENT);
            (tally, recent)                   // 결과의 소유권을 돌려준다
        }));
    }
    handles.into_iter().map(|h| h.join().expect("...")).collect()
});
```

새 낱말 정리:

- **스레드(thread)**: 한 프로그램 안에서 동시에 도는 실행 흐름입니다. CPU 코어가 여러 개면 실제로 같은 순간에 돕니다.
- **`thread::scope`**: "이 블록이 끝나기 전에 안에서 만든 스레드가 모두 끝난다"를 보장합니다. 그래서 스레드가 바깥의 `lines`를 **빌려서** 읽어도 안전합니다. 2주차의 "스코프가 끝나면 drop"과 같은 생각입니다. 스레드가 끝나기 전에 `lines`가 사라질 일이 없습니다.
- **`move ||`**: 클로저(이름 없는 함수)가 쓰는 값을 그 안으로 이동합니다. 여기서는 `chunk`(빌린 조각)와 `first_line_no`(숫자)가 스레드로 넘어갑니다.
- **`Send`**: "이 값은 다른 스레드로 넘겨도 된다"는 표시입니다. `Tally`, `String`, `Vec`은 `Send`입니다. 컴파일러가 타입마다 자동으로 판단합니다.
- **`Sync`**: "이 값을 여러 스레드가 동시에 **빌려 읽어도** 된다"는 표시입니다. `&str` 목록은 읽기만 하므로 여러 스레드가 같이 빌려도 됩니다.
- 스레드가 돌려준 `(tally, recent)`는 `join`한 쪽으로 소유권이 넘어갑니다. 값을 "공유"하지 않고 "넘겨받는" 구조입니다.

## Python 대응 코드

`python/claims/parallel.py`

```python
def work(index, chunk):
    tally, recent = Tally(), []
    process_lines(chunk, 2 + index * chunk_size, tally, recent, KEEP_RECENT)
    results[index] = (tally, recent)      # 자기 칸에만 쓴다

workers = [threading.Thread(target=work, args=(i, c)) for i, c in enumerate(chunks)]
for w in workers: w.start()
for w in workers: w.join()
```

모양은 거의 같습니다. 큰 차이는 두 가지입니다.

1. **GIL(전역 인터프리터 잠금)**: 이 컴퓨터의 Python 3.14.6은 GIL이 있는 일반 빌드입니다. GIL은 "한 번에 한 스레드만 Python 코드를 실행한다"는 잠금입니다. 그래서 이 프로그램처럼 순수 Python 계산만 하는 작업은 스레드를 늘려도 거의 빨라지지 않습니다. 실제 수치는 07장과 장면 3에 있습니다. (free-threaded 빌드 `python3.14t`는 GIL 없이 실행될 수 있어 예외입니다. 이 데모에서는 재지 않았습니다.)
2. **아무도 검사하지 않는다**: Python에서는 여러 스레드가 같은 리스트나 숫자를 마음대로 고칠 수 있습니다. "자기 칸에만 쓴다"는 약속은 사람이 지켜야 합니다. 장면 4에서 이 약속을 어기면 어떻게 되는지 봅니다.

## Python에서 "잠금 없이 같은 값 고치기"는 정말 틀어질까?

장면 4를 준비하면서 이 컴퓨터(Python 3.14.6, GIL 빌드)에서 실제로 확인한 사실입니다.

- 총액 하나를 스레드 4개가 `ledger.paid_total += amount` **한 줄로만** 고치면, 10번 돌려 10번 다 맞았습니다. GIL 빌드에서는 스레드가 주로 함수 호출이나 반복문 되돌아가기 같은 정해진 지점에서 바뀌는데, 이 한 줄 안에는 그런 지점이 없기 때문입니다. 하지만 언어가 보장하는 동작은 아닙니다.
- 읽기와 쓰기 사이에 감사 로그 기록(Python 함수 호출 하나)을 넣으면, 스레드 4개와 8개에서 10번 모두 총액이 틀렸고 매번 다른 금액이 사라졌습니다.
- 그래서 장면 4는 "읽기 → 감사 로그 기록 → 쓰기" 모양으로 재현합니다. 숫자는 `demo/scene-4-data-race.md`에 있습니다.

## 무엇이 다른가

| 질문 | Rust | Python (GIL 빌드) |
|---|---|---|
| 스레드 4개로 순수 계산이 빨라지나? | 코어 수만큼 빨라질 수 있음 | 거의 그대로 (GIL) |
| 여러 스레드가 잠금 없이 같은 값을 고치면? | 컴파일 오류 E0499 | 실행됨. 읽기와 쓰기 사이에 다른 작업이 끼면 결과가 틀어짐 |
| 스레드로 넘기면 안 되는 값(`Rc`)을 넘기면? | 컴파일 오류 E0277 (`Send` 아님) | 해당 개념 없음 |

## 실행해 보기

```sh
python3 -I data/gen.py --out data/claims.csv          # 100만 건
(cd rust && cargo run -q --release -- bench ../data/claims.csv --threads 1)
(cd rust && cargo run -q --release -- bench ../data/claims.csv --threads 8)
python3 -I python/app.py bench data/claims.csv --threads 1
python3 -I python/app.py bench data/claims.csv --threads 8
```

마지막 `RESULT` 줄은 네 번 모두 같아야 합니다. 경과 시간을 비교해 보세요.

## 직접 해 볼 것

1. 스레드마다 집계표를 따로 두지 않고, 총액 하나를 모든 스레드가 고치게 바꿔 보세요.

   ```rust
   let mut paid_total = 0u64;
   thread::scope(|s| {
       for chunk in lines.chunks(1000) {
           let total = &mut paid_total; // 스레드마다 "고칠 수 있는 빌림"을 하나씩 준다
           s.spawn(move || {
               for line in chunk {
                   if let Ok(claim) = crate::parse::parse_line(line) {
                       *total += claim.amount;
                   }
               }
           });
       }
   });
   ```

   실제 출력(rustc 1.96.1, `step-05` 코드 기준. 이후 장에서 코드가 늘면 줄 번호는 달라질 수 있음)입니다.

   ```text
   error[E0499]: cannot borrow `paid_total` as mutable more than once at a time
      |
   84 |             let total = &mut paid_total; // 스레드마다 "고칠 수 있는 빌림"을 하나씩 준다
      |                         ^^^^^^^^^^^^^^^ `paid_total` was mutably borrowed here in the previous iteration of the loop
   ```

   "고칠 수 있는 빌림(`&mut`)은 한 번에 하나"라는 규칙이 스레드에도 그대로 적용됩니다. 고치는 방법은 지금 코드처럼 스레드별 값을 합치거나, `Mutex`(잠금)나 `AtomicU64`(원자적 정수)를 쓰는 것입니다.

2. 집계표를 `Rc<RefCell<Tally>>`로 감싸 스레드에 넘겨 보세요. `Rc`는 스레드 하나 안에서만 쓰는 공유 포인터입니다.

   ```text
   error[E0277]: `Rc<RefCell<Tally>>` cannot be sent between threads safely
       = help: within `{closure@src/parallel.rs:100:17: 100:24}`, the trait `Send` is not implemented for `Rc<RefCell<Tally>>`
   ```

   `Send`가 무엇인지 몰라도, 컴파일러가 "이건 스레드로 넘기면 안 된다"를 알려 줍니다. 여러 스레드가 함께 쓰는 공유 포인터는 `Arc`입니다.
