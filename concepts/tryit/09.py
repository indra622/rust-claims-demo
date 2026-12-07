"""튜토리얼 09 직접 해 보기 (Python): 깨진 줄을 try 없이 읽기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.parse import parse_line  # noqa: E402

BROKEN = "CLM00009803,상해,약216220,2026-01-18,완료"  # 시드 42 데이터 9804번 줄
for line in [TRACKED, BROKEN]:
    claim = parse_line(line)  # ← 실수: 실패할 수 있는데 try 없이 부름
    print("읽음:", claim.claim_id)
print("여기까지 오지 못함")
