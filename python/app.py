"""Python 판 실행 진입점.

python3 -I 로 실행해도 claims 패키지를 찾도록 이 파일이 있는 폴더를 sys.path 앞에 넣는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from claims import comma  # noqa: E402
from claims.parse import KIND_NAMES, KINDS, ParseError, data_lines, parse_line, read_text  # noqa: E402

USAGE = "사용법: python3 -I python/app.py bench <csv>"


def bench(path):
    """02장: 파일을 읽고 줄마다 parse_line을 불러 성공과 오류를 센다."""
    try:
        text = read_text(path)
    except OSError as e:
        print(f"{path}을(를) 읽지 못함: {e}", file=sys.stderr)
        return 1
    lines = data_lines(text)

    ok = 0
    errors = [0] * KINDS
    for i, line in enumerate(lines):
        try:
            parse_line(line)
            ok += 1
        except ParseError as e:  # 이 try를 빼먹어도 실행은 된다. 첫 깨진 줄에서 멈출 뿐이다.
            if sum(errors) < 3:
                print(f"  {i + 2}번 줄: {e.message}")
            errors[e.kind] += 1
    print(f"전체 줄: {comma(len(lines))}")
    print(f"읽은 청구: {comma(ok)}")
    print(f"오류: {comma(sum(errors))}")
    for kind, n in enumerate(errors):
        print(f"  {KIND_NAMES[kind]}: {comma(n)}")
    return 0


def main(argv):
    if len(argv) == 2 and argv[0] == "bench":
        return bench(argv[1])
    print(USAGE, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
