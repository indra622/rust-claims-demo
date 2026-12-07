# TUI 대시보드와 안내 패널 (이전 판 06장)

이 문서는 이전 판 튜토리얼(실행 순서 기준 7장)의 06장을 옮긴 것입니다. 후속 03에서 튜토리얼(`t`)이 Rust 개념 14단계(`tutorial/`)로 바뀌었습니다. 아래에서 튜토리얼 화면에 관한 내용은 후속 03 기준으로 고쳤고, 이전 판의 튜토리얼 5단계 설명은 태그 `step-06`~`followup-02`에 있습니다.

- 태그: `step-06`
- 이번 장에서 늘어나는 기능: `run`(대시보드), `tutorial`(단계별 안내), `run --guide`(= `tutorial`)
- Rust: `ratatui` + crossterm(ratatui가 다시 내보내는 것을 씀). Python: 표준 라이브러리 `curses`.

## 지금 만드는 것

터미널 전체를 쓰는 화면(TUI, 글자로 그리는 사용자 화면)입니다. 구성은 두 구현이 같습니다.

```text
제목 줄: 구현 이름 [지금 화면: 대시보드, 튜토리얼 단계, 속도 측정, 데이터 보기] | 파일 | 스레드 수
진행: 진행 막대, 처리한 줄 수, 초당 처리 건수, 경과 시간
이 앱이 하는 일: 하는 일, CSV 한 줄, 규칙 4개, 두 구현 (세로 40줄 이상일 때만, 후속 05)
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

| 키 | run 모드(대시보드) | 튜토리얼 (후속 03, 04) |
|---|---|---|
| `t` | 튜토리얼 열기 | 대시보드로 돌아가기 |
| `v` | 데이터 보기 열기 (키는 아래 "데이터 보기" 절) | |
| `Enter`, `Space`, `→` | | 다음 단계 (14단계 다음은 대시보드) |
| `←` | | 이전 단계 |
| `1`~`9`, `1` `0`~`1` `4` | | 그 단계로 바로 (두 자리는 1초 안에 이어 누름) |
| `x` | | 직접 해 보기: 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과 / 다시 누르면 코드로 |
| `r` | 처리가 끝난 뒤 다시 실행 | |
| `b`, `Tab` | 속도 측정, 화면 전환 (Rust 판만) | |
| `Esc` | 끝내기 | 대시보드로 돌아가기 |
| `q` | 끝내기 | 끝내기 |

### 대시보드 안에서 튜토리얼 열기 (후속 02)

`step-06` 태그 때는 튜토리얼을 따로 `tutorial` 명령으로 띄웠습니다. 후속 02부터는 `run` 대시보드에서 **`t`** 를 누르면 같은 튜토리얼이 열리고, 튜토리얼 중 `t`나 `Esc`를 누르면 대시보드로 돌아옵니다. `tutorial` 명령과 `run --guide`도 그대로 씁니다. 화면 맨 아래 줄은 지금 쓸 수 있는 키만 보여 주는 메뉴입니다.

```text
 r 다시 실행 | b 속도 측정 | Tab 화면 전환 | t 튜토리얼 | q/Esc 끝내기             (Rust 대시보드)
 r 다시 실행 | t 튜토리얼 | q/Esc 끝내기                                         (Python 대시보드)
 x 직접 해 보기 | ←/→ 또는 Enter 이전/다음 | 1~14 단계로 | t/Esc 대시보드로 | q 끝내기   (튜토리얼, 두 판 같음)
```

(대시보드 줄은 2026-12-07 후속 02 때 발표 화면 왼쪽 칸 95칸에서 캡처한 줄, 튜토리얼 줄은 후속 03 검증 때 캡처한 줄. 처리나 측정이 도는 동안에는 대시보드 줄 앞에 `처리 중...`/`측정 중...`이 붙고 `r`, `b`는 빠집니다. 폭이 모자라면 "다시", "해 보기"처럼 짧은 설명으로 바뀝니다. 튜토리얼 목차 화면에는 `x`가 없습니다.)

들어갈 때 대시보드의 작업(`Job`)을 `saved_job`에 맡겨 두고, 돌아올 때 되찾습니다. Rust에서는 `self.saved_job = self.job.take();`처럼 씁니다. `Option::take`는 값을 꺼내고 그 자리에 `None`을 남깁니다. 한 값의 주인은 하나뿐이라서 "옮기기"를 이렇게 드러내 씁니다. Python은 `self.saved_job, self.job = self.job, None`처럼 이름만 바꿔 붙이면 됩니다.

Python 판의 `Esc`: curses는 `Esc`를 누르면 기본으로 1초 기다립니다(화살표 키 같은 여러 바이트 입력과 구분하려고). 바로 반응하도록 `curses.set_escdelay(25)`를 씁니다.

## 튜토리얼 화면 (후속 03, 후속 04에서 고침)

튜토리얼은 대시보드를 실행하지 않는 "개념 설명 화면"입니다. 단계는 Rust 개념 14개이고, 목록과 장별 설명은 [`tutorial/`](../tutorial/)과 README의 "혼자 공부하기" 표에 있습니다. 한 단계 화면은 위에서 아래로:

```text
설명 2줄                              (concepts/steps.txt, 두 판이 같은 파일을 읽음)
같은 실수를 하면 (언제 알게 되나, 누가 막아 주나)
  Rust    (컴파일 때, 컴파일러) ...
  Python  (실행 중 오류 / 모른 채 지나감, 사람 / 테스트) ...
  참고    Python에서 일부 막는 도구 (있는 단계만)
청구 한 건 따라가기: CLM00000009를 실제 함수에 넣어 나온 값  (rust/src/tutorial.rs, python/claims/tutorial.py)
Rust 코드 (왼쪽) | Python 코드 (오른쪽)  (소스의 [튜토리얼 NN 시작]~[끝] 표시 구간, 파일:줄과 함께)
  steps.txt의 "짝:", "차이:" 줄은 같은 높이에 맞추고, "차이:" 줄은 ▶와 노란 글자로 강조
x: 코드 자리를 좌우로 나눠 왼쪽 cargo check 출력, 오른쪽 Python 실행 결과 (concepts/tryit/)
```

후속 04부터 Python 판도 Rust 판과 같이 왼쪽에 Rust, 오른쪽에 Python을 둡니다(두 판에서 같은 자리에 같은 언어가 보이게).

대시보드 아래의 안내 칸(지금 / Rust / Python)은 대시보드와 측정 화면에서만 나옵니다. 문구는 `rust/src/guide.rs`, `python/claims/guide.py`에 있습니다.

## 이 앱이 하는 일 칸과 데이터 보기 (후속 05)

### 이 앱이 하는 일 칸

대시보드 진행 막대 아래에 "이 앱이 하는 일" 칸이 있습니다. 문구는 `rust/src/guide.rs`의 `INTRO`, `python/claims/guide.py`의 `INTRO`(두 판 같음)이고 README 맨 앞과 같은 내용입니다.

- 발표 화면 왼쪽 칸(95x45)에서는 9줄 + 테두리 2줄을 씁니다. 그래도 진행, 상태별 건수, 지급 총액, 스레드별 처리량, 최근 오류(5줄), 컴파일러 상태, 안내 칸이 모두 그대로 보입니다. 최근 오류는 원래 5줄까지만 남기므로(`KEEP_RECENT`) 칸을 줄여도 잘리지 않습니다.
- 세로가 40줄보다 작으면(README의 최소 크기는 30줄) 소개 칸을 숨깁니다. 다른 칸이 밀리지 않게 하려는 것입니다. 이때 같은 내용은 README 맨 앞에 있습니다.

### 데이터 보기 (`v`)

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

대시보드도 끝나면 같은 숫자를 보여 줍니다. Rust는 100만 건을 0.1초 안팎에 끝내서 진행 막대가 거의 바로 차고, Python은 1초 넘게 걸려 막대가 차오르는 모습이 보입니다(정확한 측정은 [측정 문서](measure.md)).

## 직접 해 볼 것

1. `rust/src/tui.rs`의 `Job::spawn`에서 `let shared = Arc::clone(&progress);`를 `let shared = &progress;`로 바꿔 보세요. `thread::spawn`의 스레드는 이 함수보다 오래 살 수 있어서 빌림을 넘길 수 없습니다. 실제로는 `error[E0597]: `progress` does not live long enough`와 `error[E0505]: cannot move out of `progress` because it is borrowed`가 나옵니다(rustc 1.96.1).
2. `python/claims/parallel.py`의 `Progress.add`에서 `with self.lock:`을 지우고 `run`을 여러 번 실행해 보세요. 대시보드 숫자는 "보여 주기용"이고 최종 결과는 스레드별 집계표에서 오므로 `RESULT` 줄은 그대로입니다. 어떤 숫자가 틀어질 수 있는지, 왜 최종 결과는 안전한지 설명해 보세요.
