"""Python 판 실행 진입점.

python3 -I 로 실행해도 claims 패키지를 찾도록 이 파일이 있는 폴더를 sys.path 앞에 넣는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from claims import comma  # noqa: E402
from claims.parse import KIND_NAMES, data_lines, read_text  # noqa: E402
from claims.process import Tally, process_lines  # noqa: E402

USAGE = "사용법: python3 -I python/app.py bench <csv>"


def bench(path):
    try:
        text = read_text(path)
    except OSError as e:
        print(f"{path}을(를) 읽지 못함: {e}", file=sys.stderr)
        return 1
    lines = data_lines(text)

    tally, recent = Tally(), []
    process_lines(lines, 2, tally, recent, 3)

    print_tally(tally)
    return 0


def print_tally(t):
    print(f"전체 줄: {comma(t.lines)}")
    print(f"지급: {comma(t.paid)}건, 총액 {comma(t.paid_total)}원")
    print(f"반려: {comma(t.rejected)}건")
    print(f"정밀 심사: {comma(t.review)}건")
    print(f"오류: {comma(t.error_total())}건")
    for kind, n in enumerate(t.errors):
        print(f"  {KIND_NAMES[kind]}: {comma(n)}")
    ok = "맞음" if t.accounted() == t.lines else "안 맞음!"
    print(f"합계 확인: 지급+반려+정밀 심사+오류 = {comma(t.accounted())} / 전체 {comma(t.lines)} ({ok})")
    print(t.result_line())


def main(argv):
    if len(argv) == 2 and argv[0] == "bench":
        return bench(argv[1])
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
