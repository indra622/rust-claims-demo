"""대시보드 아래의 안내 패널 문구: "지금 일어나는 일 / Python / Rust".

Rust 판(rust/src/guide.rs)과 같은 문구다. 튜토리얼(t) 문구는 concepts/steps.txt에 있다.
"""

from dataclasses import dataclass


@dataclass(frozen=True)
class Guide:
    title: str
    now: str
    python: str
    rust: str


# 대시보드: 파일을 읽는 중.
DASH_READING = Guide(
    "데이터 읽기",
    "CSV 파일 전체를 메모리로 읽고 줄 단위로 나눕니다. 첫 줄(머리줄)은 뺍니다.",
    'open(..., newline="")로 읽고 split("\\n")으로 나눕니다. 실패하면 OSError 예외가 납니다. 줄마다 새 문자열 객체가 생깁니다.',
    "read_to_string이 Result를 돌려줍니다. 줄 목록은 원래 문자열을 빌린 조각(&str)이라 줄을 복사하지 않습니다.",
)

# 대시보드: 스레드가 처리하는 중.
DASH_RUNNING = Guide(
    "병렬 처리",
    "스레드 여러 개가 줄을 나눠 처리합니다. 오른쪽 막대가 스레드별 처리량입니다.",
    "threading으로 스레드를 만들지만 GIL 때문에 한 번에 한 스레드만 Python 코드를 실행합니다. 순수 계산은 거의 빨라지지 않습니다.",
    "스레드가 코어마다 동시에 돕니다. 공유 값을 잠금 없이 고치는 코드는 컴파일 오류 E0499입니다.",
)

# 대시보드: 처리가 끝남.
DASH_DONE = Guide(
    "집계",
    "스레드별 집계표를 더해 최종 결과를 만듭니다. 합계 확인으로 사라진 청구가 없는지 봅니다.",
    '스레드마다 자기 집계표를 쓰고 끝나면 더합니다. "자기 칸에만 쓴다"는 약속은 사람이 지켜야 합니다.',
    "스레드가 돌려준 집계표의 소유권을 join한 쪽이 넘겨받습니다. 약속을 어기는 코드는 컴파일되지 않습니다.",
)
