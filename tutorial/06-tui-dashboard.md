# 06장. TUI 대시보드와 안내 패널

- 태그: `step-06`
- 이번 장에서 늘어나는 기능: `run`(대시보드), `tutorial`(단계별 안내), `run --guide`(= `tutorial`)
- Rust: `ratatui` + crossterm(ratatui가 다시 내보내는 것을 씀). Python: 표준 라이브러리 `curses`.

## 지금 만드는 것

터미널 전체를 쓰는 화면(TUI, 글자로 그리는 사용자 화면)입니다. 구성은 두 구현이 같습니다.

```text
제목 줄: 구현 이름 [지금 화면: 대시보드, 튜토리얼 단계, 속도 측정] | 파일 | 스레드 수
진행: 진행 막대, 처리한 줄 수, 초당 처리 건수, 경과 시간
상태별 건수(지급, 반려, 정밀 심사, 오류, 지급 총액) | 스레드별 처리량 막대
작업 내용: run 모드는 최근 오류, 튜토리얼은 단계 결과
안내: 지금 / Rust / Python  (Python 판은 지금 / Python / Rust)
도움말(키 안내 줄): 지금 화면에서 누를 수 있는 키만 보여 줌
```

## 실행

```sh
(cd rust && cargo build --release)
rust/target/release/claims run data/claims.csv --threads 4          # CARGO_TARGET_DIR를 바꿨다면 그 아래 release/claims
rust/target/release/claims tutorial data/claims.csv --threads 4
python3 -I python/app.py run data/claims.csv --threads 4
python3 -I python/app.py tutorial data/claims.csv --threads 4
```

| 키 | run 모드(대시보드) | tutorial 모드 |
|---|---|---|
| `t` | 튜토리얼 열기 (후속 02) | 대시보드로 돌아가기 (후속 02) |
| `Enter`, `Space`, `→` | | 다음 단계 (4단계는 처리가 끝나야 넘어감) |
| `r` | 처리가 끝난 뒤 다시 실행 | |
| `Esc` | 끝내기 | 대시보드로 돌아가기 (후속 02) |
| `q` | 끝내기 | 끝내기 |

### 대시보드 안에서 튜토리얼 열기 (후속 02)

`step-06` 태그 때는 튜토리얼을 따로 `tutorial` 명령으로 띄웠습니다. 후속 02부터는 `run` 대시보드에서 **`t`** 를 누르면 같은 튜토리얼이 열리고, 튜토리얼 중 `t`나 `Esc`를 누르면 대시보드로 돌아옵니다. `tutorial` 명령과 `run --guide`도 그대로 씁니다. 화면 맨 아래 줄은 지금 쓸 수 있는 키만 보여 주는 메뉴입니다.

```text
 r 다시 실행 | b 속도 측정 | Tab 화면 전환 | t 튜토리얼 | q/Esc 끝내기             (Rust 대시보드)
 Enter 다음 단계 | b 속도 측정 | Tab 화면 전환 | t/Esc 대시보드로 | q 끝내기    (Rust 튜토리얼)
 r 다시 실행 | t 튜토리얼 | q/Esc 끝내기                                         (Python 대시보드)
```

(2026-12-07 발표 화면 왼쪽 칸 95칸에서 캡처한 줄. 처리나 측정이 도는 동안에는 앞에 `처리 중...`/`측정 중...`이 붙고 `r`, `Enter`, `b`는 빠집니다. 폭이 모자라면 "다시", "다음"처럼 짧은 설명으로 바뀝니다.)

들어갈 때 대시보드의 작업(`Job`)을 `saved_job`에 맡겨 두고, 돌아올 때 되찾습니다. Rust에서는 `self.saved_job = self.job.take();`처럼 씁니다. `Option::take`는 값을 꺼내고 그 자리에 `None`을 남깁니다. 한 값의 주인은 하나뿐이라서 "옮기기"를 이렇게 드러내 씁니다. Python은 `self.saved_job, self.job = self.job, None`처럼 이름만 바꿔 붙이면 됩니다.

Python 판의 `Esc`: curses는 `Esc`를 누르면 기본으로 1초 기다립니다(화살표 키 같은 여러 바이트 입력과 구분하려고). 바로 반응하도록 `curses.set_escdelay(25)`를 씁니다.

## 튜토리얼 단계

| 단계 | 실제로 실행하는 것 | 작업 내용 칸에 보이는 것 |
|---|---|---|
| 1 데이터 읽기 | 파일 읽기, 줄 나누기 | 파일 크기, 줄 수, 걸린 시간, 앞쪽 세 줄 |
| 2 상태 전이 | 앞쪽 청구를 심사, 지급 | 지급 3건, 반려 2건, 정밀 심사 2건의 흐름 |
| 3 오류 처리 | 모든 줄 읽기 검사 | 깨진 줄 수, 종류별 수, 처음 다섯 개 |
| 4 병렬 처리 | 스레드 N개로 전체 처리 | 진행 막대, 스레드별 막대, 최근 오류가 실시간으로 바뀜 |
| 5 집계 | 스레드별 집계표 합치기 | 스레드별 줄 수 합, 합계 확인, `RESULT` 줄 |

단계마다 안내 칸에 세 줄이 나옵니다: 지금 일어나는 일, 여기서 쓰인 Rust(또는 Python) 개념, 다른 언어에서는 어떻게 다른지. 문구는 `rust/src/guide.rs`, `python/claims/guide.py`에 있습니다.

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

Rust 튜토리얼 5단계:

```text
│스레드별 줄 수: 250,000 + 250,000 + 250,000 + 250,000 -> 합계 1,000,000              │
│지급 905,190 + 반려 79,754 + 정밀 심사 14,092 + 오류 964 = 1,000,000                 │
│합계 확인: 맞음                                                                      │
│지급 총액: 2,019,151,726,820원                                                       │
│RESULT lines=1000000 paid=905190 paid_total=2019151726820 rejected=79754 review=14092 errors=408/0/137/280/139/0
```

Python 튜토리얼 5단계도 같은 숫자를 보여 줍니다. Rust는 100만 건을 0.1초 안팎에 끝내서 진행 막대가 거의 바로 차고, Python은 1초 넘게 걸려 막대가 차오르는 모습이 보입니다(정확한 측정은 07장).

## 직접 해 볼 것

1. `rust/src/tui.rs`의 `Job::spawn`에서 `let shared = Arc::clone(&progress);`를 `let shared = &progress;`로 바꿔 보세요. `thread::spawn`의 스레드는 이 함수보다 오래 살 수 있어서 빌림을 넘길 수 없습니다. 실제로는 `error[E0597]: `progress` does not live long enough`와 `error[E0505]: cannot move out of `progress` because it is borrowed`가 나옵니다(rustc 1.96.1).
2. `python/claims/parallel.py`의 `Progress.add`에서 `with self.lock:`을 지우고 `run`을 여러 번 실행해 보세요. 대시보드 숫자는 "보여 주기용"이고 최종 결과는 스레드별 집계표에서 오므로 `RESULT` 줄은 그대로입니다. 어떤 숫자가 틀어질 수 있는지, 왜 최종 결과는 안전한지 설명해 보세요.
