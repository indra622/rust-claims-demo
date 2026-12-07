import unittest

from claims.parallel import run_parallel
from claims.race import racy_paid_total


class RaceDemoTest(unittest.TestCase):
    """장면 4 코드의 기본 동작만 확인한다. 경쟁이 "일어나는지"는 실행마다 달라서 테스트하지 않는다."""

    def test_single_thread_is_correct(self):
        lines = [f"C{i},실손,{i * 10},2026-03-02,완료" for i in range(1000)] + ["깨진 줄"]
        correct = run_parallel(lines, 1).tally.paid_total
        self.assertEqual(racy_paid_total(lines, 1, with_audit=True), (correct, 1000))
        self.assertEqual(racy_paid_total(lines, 1, with_audit=False)[0], correct)


if __name__ == "__main__":
    unittest.main()
