"""튜토리얼 14 직접 해 보기 (Python): 심사 없이 승인서를 만들어 지급."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.model import ApprovedClaim, review  # noqa: E402
from claims.parse import parse_line  # noqa: E402

claim = parse_line("CLM00000008,실손,155530,2026-02-10,누락")  # 시드 42 데이터 9번 줄
print("심사 결과:", type(review(claim)).__name__)
payment = ApprovedClaim(claim).pay()  # ← 실수: 서류 누락 청구를 심사 없이 승인서로 만듦
print("지급됨:", payment)
print("오류 없음")
