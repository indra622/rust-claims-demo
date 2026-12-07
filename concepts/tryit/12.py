"""튜토리얼 12 직접 해 보기 (Python): 잠금 없이 같은 총액 고치기 (장면 4와 같음). 숫자는 실행마다 다르다."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.parallel import run_parallel  # noqa: E402
from claims.race import racy_paid_total  # noqa: E402

lines = [f"C{i:06d},실손,{1000 + i % 997},2026-03-02,완료" for i in range(500_000)]
correct = run_parallel(lines, 1).tally.paid_total
got, _ = racy_paid_total(lines, 8)  # ← 실수: 스레드 8개가 잠금 없이 같은 장부를 고침
print(f"정답 {correct:,}원, 잠금 없이 고친 결과 {got:,}원")
print(f"차이 {correct - got:,}원. 오류는 나지 않는다 (차이는 실행마다 다름)")
