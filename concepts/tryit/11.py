"""튜토리얼 11 직접 해 보기 (Python): 다 쓴 생성기를 또 쓰기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.process import Tally, process_lines  # noqa: E402

BROKEN = "CLM00009803,상해,약216220,2026-01-18,완료"  # 시드 42 데이터 9804번 줄
tally = Tally()
process_lines([TRACKED, BROKEN], 10, tally, [], 5)
parts = (str(n) for n in tally.errors)  # 생성기: 값을 하나씩 꺼내 준다
print("첫 번째 join:", "/".join(parts))
print("두 번째 join:", repr("/".join(parts)))  # ← 실수: 다 쓴 생성기를 또 씀
print("오류 없음")
