"""튜토리얼 06 직접 해 보기 (Python): 자기 자신을 자기에게 더하기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.parallel import merge  # noqa: E402
from claims.process import Tally, process_lines  # noqa: E402

tally = Tally()
process_lines([TRACKED], 10, tally, [], 5)
print(f"합치기 전: 지급 {tally.paid}건, {tally.paid_total:,}원")
merge(tally, tally)  # ← 실수: 같은 객체를 "고칠 쪽"과 "읽을 쪽"에 함께 넘김
print(f"합친 뒤:   지급 {tally.paid}건, {tally.paid_total:,}원")
print("오류 없음")
