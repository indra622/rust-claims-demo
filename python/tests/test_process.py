import unittest

from claims.model import Approve, Claim, Docs, Product, Reject, review
from claims.process import Tally, process_lines


class ProcessTest(unittest.TestCase):
    def test_counts_each_outcome(self):
        # Rust process.rs의 테스트와 같은 입력
        lines = [
            "C1,실손,1000,2026-03-02,완료",
            "C2,실손,2000,2026-03-02,누락",
            "C3,실손,약,2026-03-02,완료",
            "C4,자동차,500,2026-03-02,보완중",
        ]
        tally, recent = Tally(), []
        process_lines(lines, 2, tally, recent, 5)
        self.assertEqual(tally.lines, 4)
        self.assertEqual(tally.paid, 2)
        self.assertEqual(tally.paid_total, 1500)
        self.assertEqual(tally.rejected, 1)
        self.assertEqual(tally.error_total(), 1)
        self.assertEqual(recent, ['4번 줄: 금액이 0 이상 정수가 아님 "약"'])

    def test_review(self):
        c = Claim("C1", Product.MEDICAL, 1000, "2026-03-02", Docs.MISSING)
        self.assertIsInstance(review(c), Reject)
        c = Claim("C1", Product.MEDICAL, 1000, "2026-03-02", Docs.COMPLETE)
        self.assertIsInstance(review(c), Approve)

    def test_python_does_not_stop_double_pay(self):
        """Python에서는 같은 승인서로 두 번 지급해도 오류가 없다. 이것이 장면 1의 출발점이다."""
        c = Claim("C1", Product.MEDICAL, 1000, "2026-03-02", Docs.COMPLETE)
        approved = review(c).approved
        self.assertEqual(approved.pay(), approved.pay())


if __name__ == "__main__":
    unittest.main()
