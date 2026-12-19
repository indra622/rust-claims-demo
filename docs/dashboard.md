# 대시보드와 튜토리얼

Rust 판은 ratatui와 crossterm, Python 판은 표준 라이브러리 curses로 터미널에 화면을 그립니다. 두 판의 기본 화면은 같습니다.

| 위치 | 보이는 내용 |
|---|---|
| 제목 줄 | 언어, 처리 중인 비율 또는 완료한 줄 수와 걸린 시간, 스레드 수, 파일 |
| 이 앱이 하는 일 | 판정 순서와 줄마다 판정을 보는 방법. 두 판이 같은 문구를 네 줄로 보여 줍니다. |
| 상태별 건수와 지급 총액 | 지급, 반려, 정밀 심사, 오류 건수와 지급한 금액 |
| 컴파일러 상태 (bacon) | 두 판 모두 Rust 소스의 검사 결과를 보여 줍니다. [발표 화면](presenting.md)에서 장면을 켜면 에러 코드와 위치가 나옵니다. |
| 키 줄 | `t` 튜토리얼, `v` 데이터, `?` 도움말, `q` 끝내기. Rust 판에는 `b` 속도도 있습니다. |

`?`를 누르면 화면별 키를 봅니다. 대시보드에서는 초당 처리 건수와 읽기, 병렬 처리, 집계 설명도 나옵니다. 아무 키나 한 번 누르면 원래 화면으로 돌아옵니다. 도움말을 닫는 키는 원래 화면에 전달되지 않습니다.

Rust 판의 `b` 화면에서 위쪽 막대는 두 구현의 실행 시간입니다. 아래쪽 스레드별 처리량은 대시보드 작업에서 각 스레드가 처리한 줄 수입니다. `Tab`으로 측정을 시작하지 않고 이 화면을 열 수도 있습니다. Python 판은 `bench` 출력에서 스레드별 줄 수를 확인하세요.

## 실행

```sh
(cd rust && cargo build --release)
rust/target/release/claims run data/claims.csv --threads 4          # CARGO_TARGET_DIR를 바꿨다면 그 아래 release/claims
rust/target/release/claims tutorial data/claims.csv --threads 4
python3 -I python/app.py run data/claims.csv --threads 4
python3 -I python/app.py tutorial data/claims.csv --threads 4
```

## 튜토리얼

`t`로 목차를 열고 숫자로 단계를 고릅니다. `←`와 `→`로 앞뒤로 이동합니다. `Enter`와 `Space`도 다음 단계로 갑니다. 단계마다 설명과 두 언어에서 같은 실수를 하면 언제 누가 발견하는지만 먼저 나옵니다.

- `c`를 누르면 청구 `CLM00000009` 한 건을 실제 함수에 넣은 값과 코드가 나옵니다. 왼쪽은 Rust, 오른쪽은 Python입니다. 대응하는 줄을 같은 높이에 두고 다른 줄은 ▶와 노란색으로 표시합니다.
- `x`를 누르면 왼쪽에 Rust 컴파일 에러, 오른쪽에 Python 실행 결과가 나옵니다. `concepts/tryit/`에 저장한 실제 출력입니다.
- 같은 키를 다시 누르거나 다른 단계로 가면 설명만 남습니다. `t`나 `Esc`로 대시보드로 돌아갑니다.

들어갈 때 대시보드의 작업(`Job`)을 `saved_job`에 맡겨 두고, 돌아올 때 되찾습니다. Rust에서는 `self.saved_job = self.job.take();`처럼 씁니다. `Option::take`는 값을 꺼내고 그 자리에 `None`을 남깁니다. 한 값의 주인은 하나뿐이라서 "옮기기"를 이렇게 드러내 씁니다. Python은 `self.saved_job, self.job = self.job, None`처럼 이름만 바꿔 붙이면 됩니다.

Python 판의 `Esc`: curses는 `Esc`를 누르면 기본으로 1초 기다립니다(화살표 키 같은 여러 바이트 입력과 구분하려고). 바로 반응하도록 `curses.set_escdelay(25)`를 씁니다.

`tutorial`이나 `run --guide`로 시작하면 목차부터 열립니다. 이때는 대시보드로 돌아갈 때 청구 처리를 시작합니다.

## 데이터 보기 (`v`)

```text
위 칸:    걸러 보기 상태, "몇 번째 / 몇 건", 전체 판정 결과(판정별 건수와 걸린 초), 안내 또는 줄 번호 입력
표:       줄 | 청구번호 | 상품 | 금액(원) | 접수일 | 서류 | 판정 | 이유   (판정별 색, 고른 줄은 반전)
          깨진 줄은 청구번호부터 서류까지 자리에 "원문: ..."을 그대로 보여 줌. 맨 앞 * = CLM00000009
고른 줄:  원문 전체와 판정, 이유 전체
```

| 키 | 하는 일 |
|---|---|
| `↑`/`↓` (또는 `k`/`j`) | 한 줄 |
| `PgUp`/`PgDn` (`Space`도 다음 화면) | 한 화면 |
| `Home`/`End` | 맨 앞, 맨 끝 |
| `g` 숫자 `Enter` | 그 파일 줄 번호로. 머리줄이 1번 줄이라 첫 데이터 줄은 2번 줄. 걸러 보는 중이면 그 줄이나 그 뒤의 첫 맞는 줄로 |
| `f` | 걸러 보기: 전체 → 지급 → 반려 → 정밀 심사 → 오류 → 전체. 마지막으로 고른 줄(`g`, 이동 키, `c`)부터 찾음 |
| `c` | `CLM00000009`(튜토리얼에서 따라가는 청구)로. 걸러 보기를 풂 |
| `v`, `Esc` | 대시보드로 (줄 번호 입력 중 `Esc`는 입력만 그만) |
| `q` | 끝내기 |

판정을 만드는 방법(두 판 같음, `rust/src/viewer.rs`, `python/claims/viewer.py`):

1. `parse_line(줄)`이 실패하면 오류. 이유는 `ParseError`의 문장 그대로(예: `금액이 0 이상 정수가 아님 "약216220"`).
2. 성공하면 빈 집계표로 `process_claim(claim, &mut tally)`를 부르고, 집계표의 어느 칸이 늘었는지 봅니다(지급, 반려, 정밀 심사). 이유는 상품과 그 상품의 기준 금액(`review_limit`)으로 씁니다. 예: `실손 기준 300만 원 초과라 정밀 심사`
3. 뷰어용 규칙은 따로 없습니다. 처리 규칙이 바뀌면 뷰어 판정도 같이 바뀝니다.

Rust 판은 `process_claim` 결과의 `match`를 쓰지 않고 집계표 칸만 봅니다. 그래서 장면 2(`Verdict`에 "보류" 추가)를 켜도 E0004는 지금처럼 두 곳(`process.rs`, `tutorial.rs`)에만 납니다. Python 판에서 `--demo hold`를 켜면 보류 청구는 어느 칸에도 세지 않으므로 뷰어에 판정 "세지 않음"으로 나옵니다.

100만 줄을 미리 다 판정해 두지 않습니다. 표에는 화면에 보이는 줄만 그때 판정하고, `f`를 처음 누를 때 전체 줄을 한 번 판정해(Rust 약 0.14초, Python 약 1.5초, docs/measure.md "요약") 판정별 줄 번호 목록을 만듭니다. 그 뒤의 `f`는 그 결과만 다시 걸러서 Rust 0.001초 아래, Python 0.02초 아래입니다.

## Rust: 화면 스레드와 일 스레드가 Progress를 함께 본다

`rust/src/parallel.rs`

```rust
pub struct Progress {
    pub total_lines: AtomicU64,
    pub per_thread: Vec<AtomicU64>,
    pub paid: AtomicU64,
    // ...
    pub recent: Mutex<VecDeque<String>>,
}
```

- **`AtomicU64`(원자적 정수)**: 여러 스레드가 잠금 없이 동시에 더해도 숫자가 틀어지지 않는 정수입니다. `fetch_add`로 더합니다.
- **`Mutex`(잠금)**: 한 번에 한 스레드만 안의 값을 만지게 합니다. `lock()`이 돌려준 값이 사라지면(스코프 끝) 잠금이 자동으로 풀립니다. 2주차의 drop이 여기서도 일합니다.
- 모든 필드가 원자적 정수나 `Mutex`라서, `&Progress`(공유 빌림)만으로 여러 스레드가 고칠 수 있습니다. 컴파일러는 이것을 `Sync`로 판단합니다. 05장의 `let mut paid_total: u64`는 그렇지 않아서 E0499가 났습니다.
- 스레드는 8,192줄마다 한 번씩만 `Progress`에 더합니다. 줄마다 더하면 스레드들이 같은 숫자를 두고 다퉈 느려집니다.

`rust/src/tui.rs`

```rust
let progress = Arc::new(Progress::new(threads));
let shared = Arc::clone(&progress);           // 같은 Progress의 소유권 하나 더
let handle = thread::spawn(move || {
    // ... run_parallel(&lines, threads, &shared)
});
```

- **`Arc`**: 여러 스레드가 **함께 가지는 소유권**입니다. 마지막 주인이 사라질 때 값이 drop됩니다. 05장의 `thread::scope`와 달리 `thread::spawn`은 화면 반복문보다 오래 살 수 있어서, 빌림 대신 `Arc`로 소유권을 나눠 줍니다.
- 05장의 `Rc`는 같은 일을 하지만 스레드 하나 안에서만 씁니다. 스레드로 넘기면 E0277(`Send` 아님)입니다.

## Python 대응 코드

```python
class Progress:
    def __init__(self, threads):
        self.lock = threading.Lock()
        ...
    def add(self, index, batch, recent):
        with self.lock:            # 잠금은 사람이 기억해서 잡는다
            self.per_thread[index] += batch.lines
            ...
```

Python에서는 어떤 객체든 여러 스레드가 함께 쓸 수 있습니다. `with self.lock:`을 빼먹어도 실행되고, 경우에 따라 숫자가 틀어집니다. 장면 4에서 이 일을 실제로 재현합니다.

## 실제 화면 (이 컴퓨터, tmux 120x34, 100만 건, 스레드 4)

이전 판 Rust 튜토리얼 5단계(태그 `step-06`~`followup-02`의 화면):

```text
│스레드별 줄 수: 250,000 + 250,000 + 250,000 + 250,000 -> 합계 1,000,000              │
│지급 905,190 + 반려 79,754 + 정밀 심사 14,092 + 오류 964 = 1,000,000                 │
│합계 확인: 맞음                                                                      │
│지급 총액: 2,019,151,726,820원                                                       │
│RESULT lines=1000000 paid=905190 paid_total=2019151726820 rejected=79754 review=14092 errors=408/0/137/280/139/0
```

지금 대시보드도 집계 결과는 같습니다. 제목 줄의 경과 시간에는 파일 읽기와 화면 갱신 대기가 포함될 수 있습니다. 속도를 비교할 때는 [측정 문서](measure.md)를 참고하세요.

## 직접 해 볼 것

1. `rust/src/tui.rs`의 `Job::spawn`에서 `let shared = Arc::clone(&progress);`를 `let shared = &progress;`로 바꿔 보세요. `thread::spawn`의 스레드는 이 함수보다 오래 살 수 있어서 빌림을 넘길 수 없습니다. 실제로는 `error[E0597]: `progress` does not live long enough`와 `error[E0505]: cannot move out of `progress` because it is borrowed`가 나옵니다(rustc 1.96.1).
2. `python/claims/parallel.py`의 `Progress.add`에서 `with self.lock:`을 지우고 `run`을 여러 번 실행해 보세요. 대시보드 숫자는 "보여 주기용"이고 최종 결과는 스레드별 집계표에서 오므로 `RESULT` 줄은 그대로입니다. 어떤 숫자가 틀어질 수 있는지, 왜 최종 결과는 안전한지 설명해 보세요.
