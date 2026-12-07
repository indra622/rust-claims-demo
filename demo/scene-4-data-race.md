# 장면 4. 데이터 경쟁: 잠금 없이 공유 총액 고치기

- 태그: `scene-4`
- 걸리는 시간: 약 5분
- 관련 튜토리얼 단계: 6단계 빌림, 12단계 스레드 안전 ([tutorial/12-send-sync.md](../tutorial/12-send-sync.md)). 이전 판에서는 05장, 06장

## 이야기

"스레드마다 집계표를 따로 두고 나중에 합치는 게 번거롭다. 총액 변수 하나를 모두 같이 고치자." 그리고 지급할 때마다 감사 로그(누가 얼마를 지급받았는지 남기는 기록)를 씁니다. 순서는 **총액 읽기 → 감사 로그 기록 → 총액 쓰기**입니다.

```rust
// rust/src/race_demo.rs  (feature demo-race일 때만 컴파일됨)
let mut paid_total = 0u64;
thread::scope(|s| {
    for chunk in lines.chunks(size) {
        let total = &mut paid_total;
        s.spawn(move || {
            // ...
            let current = *total;                                       // 1. 총액 읽기
            audit_record(&mut log, &payment.claim_id, payment.amount);  // 2. 감사 로그 기록
            *total = current + payment.amount;                          // 3. 총액 쓰기
        });
    }
});
```

```python
# python/claims/race.py
current = ledger.paid_total                          # 1. 총액 읽기
audit.record(payment.claim_id, payment.amount)       # 2. 감사 로그 기록
ledger.paid_total = current + payment.amount         # 3. 총액 쓰기
```

## 켜는 방법

| 구현 | 켜기 |
|---|---|
| Rust | `cargo build --release --features demo-race` |
| Python | `bench`에 `--demo race` (비교용: `--demo race-plain`은 감사 로그 없이 `+=` 한 줄) |

Python `bench`는 정상 결과(스레드별 집계표의 합)를 먼저 내고, 같은 데이터로 잘못된 코드를 한 번 더 돌려 두 총액을 비교합니다.

### bacon 화면으로 보여 주기 (후속 01)

`sh demo/start.sh`로 띄운 화면에서는 빌드 명령 없이 **주석 한 줄**로 켜고 끕니다. 오른쪽 위 칸의 bacon(저장할 때마다 `cargo check`를 다시 돌리는 도구)과 왼쪽 앱의 "컴파일러 상태" 칸에 에러가 바로 뜹니다.

- 켜는 줄: `rust/src/lib.rs` 13번 줄 `// pub mod race_demo; // [장면 4] ...` (모듈을 컴파일 대상에 넣음)
- 오른쪽 아래 칸에서 `python3 -I demo/toggle.py 4 on`
- 보이는 것(2026-12-07 캡처):

  ```text
  bacon:  rust  check  1 error
          error[E0499]: cannot borrow `paid_total` as mutable more than once at a time
             --> src/race_demo.rs:22:25
  앱:     에러 1개, 경고 0개 (3초 전 검사)
          error E0499 src/race_demo.rs:22:25 cannot borrow `paid_total` as mutable more than once at a time
  ```

  (앱 칸이 좁으면 메시지 끝이 잘립니다.)
- 끄기: `python3 -I demo/toggle.py 4 off`

`toggle.py`는 줄을 바꾼 뒤 `bacon --send rerun`으로 "지금 다시 검사"를 알립니다. 이 컴퓨터에서는 bacon 3.26.0의 파일 감시만으로는 저장을 가끔 놓쳤기 때문입니다(자세한 기록은 docs/presenting.md의 "bacon 주의" 절). 편집기로 직접 고쳤는데 bacon 칸이 그대로라면 오른쪽 아래 칸에서 `(cd rust && bacon --send rerun)`을 실행하세요. 장면을 마치면 `python3 -I demo/toggle.py status`로 세 줄이 모두 꺼졌는지 확인합니다.

## 진행

1. "두 스레드가 같은 총액을 거의 동시에 읽고, 각자 더해서 쓰면 무슨 일이 생길까요?"라고 묻습니다. 칠판에 그립니다.

   ```text
   스레드 A: 총액 읽기 (100) ............ 쓰기 100+5 = 105
   스레드 B:        총액 읽기 (100) .. 쓰기 100+7 = 107   <- A가 더한 5가 사라짐
   ```

2. Rust 빌드를 실행합니다.

   ```sh
   cd rust && cargo build --release --features demo-race
   ```

   보이는 것(이 컴퓨터, rustc 1.96.1 실제 출력):

   ```text
   error[E0499]: cannot borrow `paid_total` as mutable more than once at a time
      --> src/race_demo.rs:22:25
       |
    20 |       thread::scope(|s| {
       |                      - has type `&'1 Scope<'1, '_>`
    21 |           for chunk in lines.chunks(size) {
    22 |               let total = &mut paid_total; // 스레드마다 "고칠 수 있는 빌림"을 하나씩 준다
       |                           ^^^^^^^^^^^^^^^ `paid_total` was mutably borrowed here in the previous iteration of the loop
    23 | /             s.spawn(move || {
   ...   |
    34 | |             });
       | |______________- argument requires that `paid_total` is borrowed for `'1`
   ...
   For more information about this error, try `rustc --explain E0499`.
   error: could not compile `claims` (lib) due to 1 previous error
   ```

   말할 것: "'고칠 수 있는 빌림(`&mut`)은 한 번에 하나'라는 규칙입니다. 스레드가 아니어도 같은 규칙인데, 스레드에서는 이 규칙이 곧 '데이터 경쟁 금지'가 됩니다. 실행해 보기도 전에 막혔습니다."

3. Python을 실행합니다. 두세 번 실행해 숫자가 매번 다른 것을 보여 줍니다.

   ```sh
   python3 -I python/app.py bench data/claims.csv --threads 4 --demo race
   ```

   보이는 것(이 컴퓨터, 100만 건, 실제 출력에서 줄 일부):

   ```text
   지급: 905,190건, 총액 2,019,151,726,820원
   [장면 4] 공유 총액(잠금 없음): 1,621,831,550,820원 / 정답 2,019,151,726,820원 -> 397,320,176,000원 사라짐
   [장면 4] 감사 로그 줄 수: 905,190 (지급 건수와 같아야 함)
   ```

   말할 것: "감사 로그는 905,190줄 다 남았는데 총액은 약 4천억 원이 모자랍니다. 오류는 없고 종료 코드도 0입니다. 다시 돌리면 다른 숫자가 나옵니다."

4. **정직하게 덧붙일 것**: 비교용을 실행합니다.

   ```sh
   python3 -I python/app.py bench data/claims.csv --threads 4 --demo race-plain
   ```

   ```text
   [장면 4] 공유 총액(잠금 없음): 2,019,151,726,820원 / 정답 2,019,151,726,820원 -> 같음
   ```

   말할 것: "감사 로그 없이 `ledger.paid_total += amount` 한 줄만 쓰면, 이 컴퓨터의 Python 3.14.6에서는 10번 돌려 10번 다 맞았습니다. GIL이 있는 빌드에서는 스레드가 주로 함수 호출이나 반복문 되돌아가기 같은 정해진 지점에서 바뀌는데, 이 한 줄 안에는 그런 지점이 없기 때문입니다. 그렇다고 이 코드가 안전하다는 **보장**은 없습니다. 읽기와 쓰기 사이에 함수 호출 하나(감사 로그 기록)만 끼어도 바로 틀어집니다. 실제 업무 코드에는 그런 작업이 늘 끼어 있습니다."

5. 고친 모습(보여 주기만): Rust는 총액을 `Mutex`로 감싸면 컴파일되고 정답이 나옵니다. 이 컴퓨터에서 스크래치 사본으로 확인했습니다(스레드 8개, 결과 2,019,151,726,820원).

   ```rust
   let paid_total = Mutex::new(0u64);
   // 스레드 안
   let mut guard = total.lock().unwrap();      // 잠금을 잡고
   let current = *guard;
   audit_record(&mut log, &payment.claim_id, payment.amount);
   *guard = current + payment.amount;          // guard가 사라질 때 잠금이 풀림
   ```

   Python도 `threading.Lock()`으로 감싸면 맞게 됩니다. 차이는 "잠금을 빼먹었을 때 누가 알려 주는가"입니다.

## 재현 기록 (이 컴퓨터, 2026-12-07)

Mac mini(Apple M4), Python 3.14.6 GIL 빌드, 시드 42의 100만 줄. 조건마다 10번 실행.

| 조건 | 총액이 틀린 횟수 | 사라진 금액 범위 |
|---|---:|---|
| `--demo race`, 스레드 4 | 10 / 10 | 89,723,033,500원 ~ 284,554,049,850원 |
| `--demo race`, 스레드 8 | 10 / 10 | 47,521,807,220원 ~ 765,304,052,450원 |
| `--demo race`, 스레드 1 | 0 / 10 | 없음 (스레드가 하나면 경쟁이 없음) |
| `--demo race-plain`(`+=` 한 줄), 스레드 4 | 0 / 10 | 없음 |

위 3번의 397,320,176,000원은 이 표와 별도로 한 번 더 실행한 값입니다. 사라지는 금액은 실행마다 크게 다릅니다. 이 기계와 이 Python 버전에서는 `--demo race`가 매번 재현됐지만, 다른 기계나 버전에서는 덜 틀어지거나 드물게 맞을 수도 있습니다. 발표 전에 그 자리의 기계에서 두세 번 돌려 보세요.

참고로 Rust 판의 감사 로그는 스레드마다 따로 두었습니다(컴파일 오류가 총액 하나에만 나오게 하려고). Python 판은 감사 로그 하나를 모든 스레드가 같이 씁니다. 리스트에 `append`하는 것은 GIL 빌드에서 한 번에 끝나는 작업이라 로그 줄 수는 틀어지지 않았습니다.
