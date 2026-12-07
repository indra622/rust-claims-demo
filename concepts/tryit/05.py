"""튜토리얼 05 직접 해 보기 (Python): 복사했다고 생각했지만 같은 리스트."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.process import Tally, process_lines  # noqa: E402

BROKEN = "CLM00009803,상해,약216220,2026-01-18,완료"  # 시드 42 데이터 9804번 줄
part_recent = []
process_lines([BROKEN], 9804, Tally(), part_recent, 5)
recent = part_recent  # ← 실수: 내 몫을 따로 둔다고 생각했지만 이름만 하나 더 붙음
part_recent.clear()  # 다음 묶음을 받으려고 비우기
print("recent:", recent)
print("recent is part_recent:", recent is part_recent)
print("오류 없음. 따로 두려면 part_recent.copy()를 써야 한다")
