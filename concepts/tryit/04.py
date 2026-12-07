"""튜토리얼 04 직접 해 보기 (Python): 같은 승인서로 두 번 지급 (장면 1과 같음)."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.model import Approve, review  # noqa: E402
from claims.parse import parse_line  # noqa: E402
from claims.process import Tally  # noqa: E402

tally = Tally()
match review(parse_line(TRACKED)):
    case Approve(approved):
        tally.record_payment(approved.pay())
        tally.record_payment(approved.pay())  # ← 실수: 같은 승인서로 또 지급
print(f"지급 {tally.paid}건, 지급 총액 {tally.paid_total:,}원 (1건, 185,300원이어야 함)")
print("오류 없음")
