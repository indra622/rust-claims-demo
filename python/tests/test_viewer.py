"""데이터 뷰어(v): 판정과 이유, 걸러 보기, 줄 번호로 가기. 두 앱 판정이 같은지(고정 샘플)."""

import os
import unittest

from claims import demo
from claims import viewer as vw
from claims.parse import data_lines

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FIXTURE = os.path.join(ROOT, "concepts", "viewer")
CURSES_KEYS = {"up": 259, "down": 258, "ppage": 339, "npage": 338, "home": 262, "end": 360, "backspace": (127, 263), "enter": (10, 13, 343)}


class JudgeTest(unittest.TestCase):
    def test_each_kind_with_reason(self):
        self.assertEqual(vw.judge("CLM00000009,실손,185300,2026-03-02,완료"), (vw.PAID, "실손 기준 300만 원 이하라 지급"))
        self.assertEqual(vw.judge("CLM1,자동차,20000001,2026-03-02,완료"), (vw.REVIEW, "자동차 기준 2,000만 원 초과라 정밀 심사"))
        self.assertEqual(vw.judge("CLM1,화재,999999999,2026-03-02,누락"), (vw.REJECTED, "서류 누락이라 반려"))
        self.assertEqual(vw.judge("CLM00009803,상해,약216220,2026-01-18,완료"), (vw.ERROR, '금액이 0 이상 정수가 아님 "약216220"'))

    def test_same_verdicts_as_fixture(self):
        """Rust 테스트(viewer.rs same_verdicts_as_fixture)도 같은 기대 결과와 비교한다."""
        with open(os.path.join(FIXTURE, "sample.csv"), encoding="utf-8", newline="") as f:
            lines = data_lines(f.read())
        with open(os.path.join(FIXTURE, "expected.tsv"), encoding="utf-8", newline="") as f:
            rows = f.read().splitlines()[1:]
        self.assertEqual(len(lines), len(rows))
        self.assertGreaterEqual(len(lines), 1000 + 900)
        kinds = set()
        for line, row in zip(lines, rows):
            _, _, label, reason = row.split("\t", 3)
            kind, mine = vw.judge(line)
            self.assertEqual((vw.LABELS[kind], mine), (label, reason), line)
            kinds.add(kind)
        self.assertEqual(kinds, {vw.PAID, vw.REJECTED, vw.REVIEW, vw.ERROR})

    def test_hold_demo_is_uncounted(self):
        """--demo hold(장면 2): 보류 청구는 어느 칸에도 세지 않는다. 뷰어가 그대로 보여 준다."""
        line = "CLM1,실손,1000,2026-03-02,보완중"
        self.assertEqual(vw.judge(line)[0], vw.PAID)
        demo.ENABLED.add("hold")
        try:
            self.assertEqual(vw.judge(line)[0], vw.UNCOUNTED)
        finally:
            demo.ENABLED.discard("hold")

    def test_row_fits_width(self):
        for line in ["CLM00000009,자동차,20000001,2026-03-02,완료", "CLM9,상해,약216220,2026-01-18,완료,추가,칸이,아주,많은,줄입니다"]:
            row = vw.row_text(vw.cells_of(9804, line, *vw.judge(line), True), 93)
            self.assertEqual(vw.width(row), 93)


class ViewerTest(unittest.TestCase):
    TEXT = "h\nCLM1,실손,1,2026-01-01,완료\nbad\nCLM00000009,실손,185300,2026-03-02,완료\nCLM2,실손,1,2026-01-01,누락\nbad2\n"

    def test_filter_goto_and_tracked(self):
        v = vw.Viewer("메모리", text=self.TEXT)
        v.next_filter()  # 지급
        self.assertEqual(v.shown(), 2)
        v.next_filter()  # 반려
        v.next_filter()  # 정밀 심사
        self.assertEqual(v.shown(), 0)
        v.next_filter()  # 오류
        self.assertEqual(v.matches, [1, 4])
        v.goto_line(4)  # 4번 줄은 지급 -> 그 뒤 첫 오류인 6번 줄로
        self.assertEqual(v.index_at(v.pos) + 2, 6)
        v.goto_tracked()
        self.assertEqual((v.filter, v.index_at(v.pos) + 2), (None, 4))
        v.goto_line(3)
        for _ in range(4):
            v.next_filter()  # 전체에서 지급, 반려, 정밀 심사, 오류
        self.assertEqual((v.filter, v.index_at(v.pos) + 2), (vw.ERROR, 3), "고른 줄(3번)로 돌아와야 함")
        v.next_filter()  # 오류 다음은 전체
        self.assertIsNone(v.filter)

    def test_keys(self):
        v = vw.Viewer("메모리", text=self.TEXT)
        for ch in [ord("g"), ord("5"), 10]:
            self.assertFalse(v.on_key(ch, CURSES_KEYS))
        self.assertEqual(v.index_at(v.pos) + 2, 5)
        v.on_key(CURSES_KEYS["home"], CURSES_KEYS)
        self.assertEqual(v.pos, 0)
        v.on_key(CURSES_KEYS["end"], CURSES_KEYS)
        self.assertEqual(v.pos, 4)
        self.assertTrue(v.on_key(27, CURSES_KEYS))
        self.assertTrue(v.on_key(ord("v"), CURSES_KEYS))


if __name__ == "__main__":
    unittest.main()
