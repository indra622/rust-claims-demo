"""튜토리얼 10 직접 해 보기 (Python): Display를 정하지 않은 값을 문자열로 찍기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.model import Approve, review  # noqa: E402
from claims.parse import parse_line  # noqa: E402

match review(parse_line(TRACKED)):
    case Approve(approved):
        payment = approved.pay()
        receipt = f"{payment}"  # ← 같은 코드: Rust에서는 Display가 없어 E0277
        print("영수증 문자열:", receipt)
print("오류 없음: dataclass가 만든 기본 모양이 그대로 나온다")
