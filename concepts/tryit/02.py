"""튜토리얼 02 직접 해 보기 (Python): enum 이름 오타."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.model import Product  # noqa: E402


def product_of(text):
    if text == "실손":
        return Product.MEDICL  # ← 실수: MEDICAL 오타
    return Product(text)


print("함수 정의: 오류 없음")
print("자동차 ->", product_of("자동차"))
print("실손 ->", product_of("실손"))
