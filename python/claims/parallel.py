"""여러 스레드로 나눠 처리하고 결과를 합친다. (05장, 06장에서 진행 상황 공유를 더함)

방법은 Rust 판과 같다. 줄 목록을 덩어리로 나누고, 스레드마다 자기 집계표를 쓰고, 끝나면 합친다.

주의: 이 컴퓨터의 Python 3.14.6은 GIL(전역 인터프리터 잠금)이 있는 일반 빌드다.
GIL은 "한 번에 한 스레드만 Python 코드를 실행한다"는 잠금이다. 그래서 순수 Python 계산은
스레드를 늘려도 빨라지지 않는다. (free-threaded 빌드 python3.14t는 예외로, GIL 없이 실행될 수 있다.)

06장: 화면에 진행 상황을 보여 주려고 Progress를 공유한다. BATCH줄마다 잠금을 잡고 더한다.
Progress는 "보여 주기용"이고, 최종 결과는 스레드별 집계표를 합친 값이다.
"""

import collections
import threading
from dataclasses import dataclass, field

from .process import Tally, process_lines

KEEP_RECENT = 5
BATCH = 8192


@dataclass
class ParallelResult:
    tally: Tally
    per_thread: list = field(default_factory=list)
    recent: list = field(default_factory=list)


class Progress:
    """여러 스레드가 함께 고치는 진행 상황. 고칠 때는 lock을 잡는다(사람이 지켜야 하는 약속)."""

    def __init__(self, threads):
        self.lock = threading.Lock()
        self.total_lines = 0
        self.per_thread = [0] * max(1, threads)
        self.paid = 0
        self.paid_total = 0
        self.rejected = 0
        self.review = 0
        self.errors = 0
        self.recent = collections.deque(maxlen=KEEP_RECENT)

    def done(self):
        return sum(self.per_thread)

    # [튜토리얼 13 시작]
    def add(self, index, batch: Tally, recent):
        with self.lock:  # with 블록을 벗어나면 잠금이 풀린다
            self.per_thread[index] += batch.lines
            self.paid += batch.paid
            self.paid_total += batch.paid_total
            self.rejected += batch.rejected
            self.review += batch.review
            self.errors += batch.error_total()
            self.recent.extend(recent)
    # [튜토리얼 13 끝]


# [튜토리얼 06 시작]
def merge(total: Tally, other: Tally):
    total.lines += other.lines
    total.paid += other.paid
    total.paid_total += other.paid_total
    total.rejected += other.rejected
    total.review += other.review
    for i, n in enumerate(other.errors):
        total.errors[i] += n
# [튜토리얼 06 끝]


def run_parallel(lines, threads, progress=None) -> ParallelResult:
    threads = max(1, threads)
    if progress is None:
        progress = Progress(threads)
    chunk_size = max(1, -(-len(lines) // threads))  # 올림 나눗셈
    chunks = [lines[i:i + chunk_size] for i in range(0, len(lines), chunk_size)]
    results = [None] * len(chunks)
    progress.total_lines = len(lines)

    def work(index, chunk):
        tally, recent = Tally(), []  # 스레드 전용 집계표
        first_line_no = 2 + index * chunk_size
        # [튜토리얼 05 시작]
        for start in range(0, len(chunk), BATCH):
            part, part_recent = Tally(), []
            process_lines(chunk[start:start + BATCH], first_line_no + start, part, part_recent, KEEP_RECENT)
            merge(tally, part)
            recent.extend(part_recent)  # 문자열을 복사하지 않고 같은 객체를 함께 가리킨다
            progress.add(index, part, part_recent)
        # [튜토리얼 05 끝]
        # [튜토리얼 12 시작]
        results[index] = (tally, recent[-KEEP_RECENT:])  # 자기 칸에만 쓴다 (사람이 지키는 약속)
        # [튜토리얼 12 끝]

    # [튜토리얼 12 시작]
    workers = [threading.Thread(target=work, args=(i, c)) for i, c in enumerate(chunks)]
    for w in workers:
        w.start()
    for w in workers:
        w.join()
    # [튜토리얼 12 끝]

    # [튜토리얼 01 시작]
    out = ParallelResult(Tally())
    for tally, recent in results:
        out.per_thread.append(tally.lines)
        merge(out.tally, tally)
        out.recent.extend(recent)
    out.recent = out.recent[-KEEP_RECENT:]
    # [튜토리얼 01 끝]
    return out
