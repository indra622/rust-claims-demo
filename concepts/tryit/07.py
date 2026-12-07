"""튜토리얼 07 직접 해 보기 (Python): 조각을 그대로 보관하기. Python에서는 문제가 아니다."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

import tracemalloc  # noqa: E402

from claims.parse import parse_line  # noqa: E402

line = TRACKED
tracemalloc.start()
fields = line.split(",")
size, _ = tracemalloc.get_traced_memory()
tracemalloc.stop()
print(f"split 한 번에 새로 잡은 메모리: {size}바이트 (조각 5개를 새 문자열로 만듦)")
claim = parse_line(line)
claim.claim_id = fields[0]  # ← 같은 코드: Rust에서는 &str을 String 칸에 넣어 E0308
print("claim.claim_id = fields[0]: 오류 없음 (원래부터 새 문자열이라 복사가 따로 필요 없음)")
