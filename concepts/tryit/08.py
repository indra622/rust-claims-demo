"""튜토리얼 08 직접 해 보기 (Python): 줄 목록을 쓰는 중에 원래 텍스트 버리기."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

from claims.parse import data_lines, read_text  # noqa: E402

text = read_text(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sample.csv"))
lines = data_lines(text)
del text  # ← 실수(Rust라면): 다 읽었으니 text를 버리기. Rust에서는 E0505
print("del text 뒤 lines[8]:", lines[8])
print("오류 없음: Python의 줄 문자열은 text와 따로 있는 새 객체다")
