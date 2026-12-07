"""튜토리얼 01 직접 해 보기 (Python): 바꾸지 않을 값을 바꾸고, 타입이 다른 값을 넣기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims import parallel  # noqa: E402
from claims.model import Payment  # noqa: E402
from claims.parse import parse_line  # noqa: E402
from claims.process import Tally  # noqa: E402

parallel.KEEP_RECENT = 0  # ← 실수: "바꾸지 않을 값"도 다시 대입된다
print("KEEP_RECENT = 0 대입: 오류 없음")
claim = parse_line(TRACKED)
claim.amount = "185300"  # ← 실수: 타입 표시는 int인데 str을 넣어도 막지 않는다
print(f"claim.amount = {claim.amount!r} 대입: 오류 없음")
tally = Tally()
tally.record_payment(Payment(claim.claim_id, claim.amount))  # 여기서야 실행 중 오류
