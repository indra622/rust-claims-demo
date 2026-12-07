"""Python 판 실행 진입점.

python3 -I 로 실행해도 claims 패키지를 찾도록 이 파일이 있는 폴더를 sys.path 앞에 넣는다.
"""

import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from claims import comma  # noqa: E402
from claims.parallel import run_parallel  # noqa: E402
from claims.parse import KIND_NAMES, data_lines, read_text  # noqa: E402

USAGE = """사용법: python3 -I python/app.py <run|bench|tutorial> <csv> [--threads N] [--guide]
  run       대시보드 (--guide를 붙이면 tutorial과 같음)
  bench     화면 없이 결과와 측정값만 출력
  tutorial  기능 하나씩 실행하며 안내 패널을 보여 줌"""


def parse_args(raw):
    positional, threads, guide, i = [], 4, False, 0
    while i < len(raw):
        if raw[i] == "--threads":
            if i + 1 >= len(raw):
                raise ValueError("--threads 다음에 숫자가 필요함")
            value = raw[i + 1]
            if not (value.isascii() and value.isdigit() and int(value) >= 1):
                raise ValueError(f"--threads 값이 1 이상 정수가 아님: {value}")
            threads = int(value)
            i += 2
        elif raw[i] == "--guide":
            guide = True
            i += 1
        else:
            positional.append(raw[i])
            i += 1
    if len(positional) != 2:
        raise ValueError(USAGE)
    return {"command": positional[0], "path": positional[1], "threads": threads, "guide": guide}


def bench(args):
    start = time.perf_counter()
    try:
        text = read_text(args["path"])
    except OSError as e:
        print(f"{args['path']}을(를) 읽지 못함: {e}", file=sys.stderr)
        return 1
    lines = data_lines(text)
    result = run_parallel(lines, args["threads"])
    elapsed = time.perf_counter() - start

    print_tally(result.tally)
    per_thread = " / ".join(comma(n) for n in result.per_thread)
    print(f"스레드 {args['threads']}개, 스레드별 줄 수: {per_thread}")
    print(f"경과 시간: {elapsed:.3f}초 (파일 읽기 포함)")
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


def main(raw):
    try:
        args = parse_args(raw)
    except ValueError as e:
        print(e, file=sys.stderr)
        return 2
    if args["command"] == "bench":
        return bench(args)
    if args["command"] in ("run", "tutorial"):
        from claims import tui  # curses는 화면 모드에서만 불러온다

        mode = "tutorial" if args["command"] == "tutorial" or args["guide"] else "run"
        return tui.run(mode, args["path"], args["threads"])
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
