"""데이터 뷰어 판정 비교용 고정 샘플을 만든다. 표준 라이브러리만 쓴다.

사용:
    python3 -I tools/viewer_fixture.py [시드 42 데이터 CSV]   # 기본 data/claims.csv

만드는 파일 (두 앱의 테스트가 같이 읽는다):
- concepts/viewer/sample.csv: 머리줄 + 데이터 앞 1,000줄 + 그 뒤의 깨진 줄 전부
  + 시드 42 데이터에 없는 오류 종류(빈 청구번호, 모르는 서류 상태, 빈 줄)를 보여 주는 손으로 쓴 줄 3개
- concepts/viewer/expected.tsv: 샘플 줄마다 판정과 이유 (Python 판 viewer.judge 결과)
  칸: 샘플 줄 번호, 원래 파일 줄 번호(손으로 쓴 줄은 -), 판정, 이유

Rust 테스트(viewer.rs same_verdicts_as_fixture)와 Python 테스트(test_viewer.py)가
이 기대 결과와 각자의 판정을 비교한다. 둘 다 통과하면 두 앱의 판정과 이유가 같다.
"""

import os
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "python"))

from claims.parse import ParseError, parse_line, read_text  # noqa: E402
from claims.viewer import LABELS, judge, split_lines  # noqa: E402

HEAD = 1000
HANDMADE = [
    ",실손,185300,2026-03-02,완료",
    "CLM90000001,실손,185300,2026-03-02,분실",
    "",
]


def broken(line):
    try:
        parse_line(line)
    except ParseError:
        return True
    return False


def main():
    src = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "data", "claims.csv")
    text = read_text(src)
    header = text.split("\n", 1)[0].removesuffix("\r")
    lines = split_lines(text)
    picked = [(i + 2, line) for i, line in enumerate(lines[:HEAD])]
    picked += [(i + 2, line) for i, line in enumerate(lines) if i >= HEAD and broken(line)]
    picked += [("-", line) for line in HANDMADE]
    out = os.path.join(ROOT, "concepts", "viewer")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "sample.csv"), "w", encoding="utf-8", newline="") as f:
        f.write(header + "\n" + "".join(line + "\n" for _, line in picked))
    with open(os.path.join(out, "expected.tsv"), "w", encoding="utf-8", newline="") as f:
        f.write("샘플 줄\t원래 줄\t판정\t이유\n")
        for n, (orig, line) in enumerate(picked, start=2):
            kind, reason = judge(line)
            f.write(f"{n}\t{orig}\t{LABELS[kind]}\t{reason}\n")
    print(f"샘플 {len(picked)}줄 (앞 {HEAD}줄 + 깨진 줄 {len(picked) - HEAD - len(HANDMADE)}줄 + 손으로 쓴 줄 {len(HANDMADE)}줄)")


if __name__ == "__main__":
    main()
