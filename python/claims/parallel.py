"""여러 스레드로 나눠 처리하고 결과를 합친다. (05장)

방법은 Rust 판과 같다. 줄 목록을 덩어리로 나누고, 스레드마다 자기 집계표를 쓰고, 끝나면 합친다.

주의: 이 컴퓨터의 Python 3.14.6은 GIL(전역 인터프리터 잠금)이 있는 일반 빌드다.
GIL은 "한 번에 한 스레드만 Python 코드를 실행한다"는 잠금이다. 그래서 순수 Python 계산은
스레드를 늘려도 빨라지지 않는다. (free-threaded 빌드 python3.14t는 예외로, GIL 없이 실행될 수 있다.)
"""

import threading
from dataclasses import dataclass, field

from .process import Tally, process_lines

KEEP_RECENT = 5


@dataclass
class ParallelResult:
    tally: Tally
    per_thread: list = field(default_factory=list)
    recent: list = field(default_factory=list)


def merge(total: Tally, other: Tally):
    total.lines += other.lines
    total.paid += other.paid
    total.paid_total += other.paid_total
    total.rejected += other.rejected
    total.review += other.review
    for i, n in enumerate(other.errors):
        total.errors[i] += n


def run_parallel(lines, threads) -> ParallelResult:
    threads = max(1, threads)
    chunk_size = max(1, -(-len(lines) // threads))  # 올림 나눗셈
    chunks = [lines[i:i + chunk_size] for i in range(0, len(lines), chunk_size)]
    results = [None] * len(chunks)

    def work(index, chunk):
        tally, recent = Tally(), []  # 스레드 전용 집계표
        process_lines(chunk, 2 + index * chunk_size, tally, recent, KEEP_RECENT)
        results[index] = (tally, recent)  # 자기 칸에만 쓴다

    workers = [threading.Thread(target=work, args=(i, c)) for i, c in enumerate(chunks)]
    for w in workers:
        w.start()
    for w in workers:
        w.join()

    out = ParallelResult(Tally())
    for tally, recent in results:
        out.per_thread.append(tally.lines)
        merge(out.tally, tally)
        out.recent.extend(recent)
    out.recent = out.recent[-KEEP_RECENT:]
    return out
