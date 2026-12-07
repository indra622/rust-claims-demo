"""튜토리얼 13 직접 해 보기 (Python): with 없이 잠그고 풀기를 빠뜨림."""

import os
import sys

sys.path.insert(0, os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "python")))
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 따라가는 청구: 시드 42 데이터 10번 줄

import threading  # noqa: E402

from claims.parallel import Progress  # noqa: E402

progress = Progress(1)
progress.lock.acquire()  # ← 실수: with 없이 잠그고, release()를 빠뜨림
progress.recent.append("10번 줄까지 처리")
print("잠그고 목록에 추가: 오류 없음")
result = []
other = threading.Thread(target=lambda: result.append(progress.lock.acquire(timeout=0.2)))
other.start()
other.join()
print("다른 스레드가 0.2초 기다려 잠금을 얻었나:", result[0])
