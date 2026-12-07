import unittest

from claims.parallel import Progress, run_parallel


class ParallelTest(unittest.TestCase):
    def test_same_result_for_any_thread_count(self):
        # Rust parallel.rs의 테스트와 같은 입력
        lines = []
        for i in range(20000):
            r = i % 7
            if r == 0:
                lines.append(f"C{i},실손,{i * 10},2026-03-02,누락")
            elif r == 1:
                lines.append(f"C{i},화재,99999999,2026-03-02,완료")
            elif r == 2:
                lines.append("깨진 줄")
            else:
                lines.append(f"C{i},자동차,{i * 1000},2026-03-02,완료")
        one = run_parallel(lines, 1).tally
        for n in (2, 3, 4, 8, 16, 33):
            with self.subTest(threads=n):
                progress = Progress(n)
                self.assertEqual(run_parallel(lines, n, progress).tally, one)
                # 진행 상황 숫자도 최종 결과와 같아야 한다
                self.assertEqual(progress.done(), one.lines)
                self.assertEqual(progress.paid_total, one.paid_total)
        self.assertEqual(one.accounted(), 20000)


if __name__ == "__main__":
    unittest.main()
