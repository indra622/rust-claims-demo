"""Python 판 실행 진입점.

python3 -I 로 실행해도 claims 패키지를 찾도록 이 파일이 있는 폴더를 sys.path 앞에 넣는다.
"""

import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from claims import comma, demo  # noqa: E402
from claims.measure import max_rss_bytes  # noqa: E402
from claims.parallel import run_parallel  # noqa: E402
from claims.parse import KIND_NAMES, data_lines, read_text  # noqa: E402

USAGE = """사용법: python3 -I python/app.py <run|bench|tutorial> <csv> [--threads N] [--guide] [--demo 이름]
  run       대시보드 (--guide를 붙이면 tutorial과 같음). v: 데이터 보기
  bench     화면 없이 결과와 측정값만 출력
  tutorial  Rust 개념 튜토리얼(14단계)부터 엶. 끝나면 대시보드로 감
  --demo    라이브 데모 장면 켜기 (demo/ 대본 참고)"""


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
        elif raw[i] == "--demo":
            if i + 1 >= len(raw) or raw[i + 1] not in demo.NAMES:
                raise ValueError(f"--demo 다음에 이름이 필요함: {', '.join(demo.NAMES)}")
            demo.ENABLED.add(raw[i + 1])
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
    """화면 없이 처리하고 결과와 측정값만 출력한다. (측정은 docs/measure.md에서 자세히 다룬다)"""
    t0 = time.perf_counter()
    try:
        text = read_text(args["path"])
    except (OSError, UnicodeDecodeError) as e:
        print(f"{args['path']}을(를) 읽지 못함: {e}", file=sys.stderr)
        return 1
    lines = data_lines(text)
    read_s = time.perf_counter() - t0

    t1 = time.perf_counter()
    result = run_parallel(lines, args["threads"])
    process_s = time.perf_counter() - t1
    total_s = time.perf_counter() - t0

    print(f"구현: Python | 스레드 {args['threads']}개 | 파일 {args['path']}")
    for name in sorted(demo.ENABLED):
        print(f"데모 켜짐: {demo.NAMES[name]}")
    print_tally(result.tally)
    print(f"스레드별 줄 수: {' / '.join(comma(n) for n in result.per_thread)}")
    for name in ("race", "race-plain"):
        if demo.enabled(name):
            race_report(name, lines, args["threads"], result.tally.paid_total)
    print_timing("python", args["threads"], result.tally.lines, read_s, process_s, total_s, max_rss_bytes())
    return 0


def race_report(name, lines, threads, correct):
    """[장면 4] 잠금 없는 공유 총액과 정답(스레드별 집계표의 합)을 비교한다."""
    from claims.race import racy_paid_total

    total, audit_lines = racy_paid_total(lines, threads, with_audit=(name == "race"))
    diff = correct - total
    verdict = "같음" if diff == 0 else f"{comma(diff)}원 사라짐"
    print(f"[장면 4] 공유 총액(잠금 없음): {comma(total)}원 / 정답 {comma(correct)}원 -> {verdict}")
    if name == "race":
        print(f"[장면 4] 감사 로그 줄 수: {comma(audit_lines)} (지급 건수와 같아야 함)")


def print_timing(name, threads, lines, read_s, process_s, total_s, rss):
    """측정값 출력. 사람이 읽는 줄과, 스크립트가 읽는 TIMING 줄을 같이 찍는다."""
    rate = lines / process_s if process_s > 0 else 0.0
    rss_mb = None if rss is None else rss / 1_048_576
    print(f"시간: 읽기 {read_s:.3f}초 + 처리 {process_s:.3f}초 = {total_s:.3f}초")
    print(f"처리량: 초당 {comma(int(rate))}건 (처리 시간 기준)")
    print("최대 메모리(RSS): 측정 못 함" if rss_mb is None else f"최대 메모리(RSS): {rss_mb:.1f} MiB")
    rss_text = "NA" if rss_mb is None else f"{rss_mb:.1f}"
    print(f"TIMING impl={name} threads={threads} read_s={read_s:.4f} process_s={process_s:.4f} "
          f"total_s={total_s:.4f} rows_per_s={rate:.0f} max_rss_mib={rss_text}")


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
