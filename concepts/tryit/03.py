"""튜토리얼 03 직접 해 보기 (Python): 상태를 더했지만 match는 고치지 않음 (장면 2와 같음)."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims import demo  # noqa: E402
from claims.parse import parse_line  # noqa: E402
from claims.process import Tally, process_claim  # noqa: E402

LINES = ["CLM00000006,실손,70450,2026-03-05,보완중", TRACKED]  # 시드 42 데이터 7번, 10번 줄
demo.ENABLED.add("hold")  # ← 실수: "보류"(Hold) 상태를 켰지만 process_claim의 match는 그대로
tally = Tally()
for line in LINES:
    tally.lines += 1
    process_claim(parse_line(line), tally)
print(f"읽은 줄 {tally.lines}, 지급 {tally.paid}, 반려 {tally.rejected}, 정밀 심사 {tally.review}")
print(f"합계 확인: 센 건수 {tally.accounted()} / 읽은 줄 {tally.lines}")
print(f"{tally.lines - tally.accounted()}건이 어디에도 세지지 않았지만 오류는 없음")
