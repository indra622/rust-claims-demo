"""대시보드와 측정 화면 아래 안내 칸 문구가 발표 화면 왼쪽 칸(95칸)에서 잘리지 않는지 본다.

안내 칸은 높이 7줄(테두리 빼면 5줄)이다. 줄마다 앞에 8칸 이름표("지금    ", "Rust    ")가 붙고
단어 단위로 접힌다. Rust 판 문구(rust/src/guide.rs)와 Python 판 문구(claims/guide.py)를 같이 본다.
"""

import os
import re
import unittest

from claims import guide
from claims.tutorial_view import word_wrap

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
INSIDE = 93  # 95칸에서 좌우 테두리를 뺀 폭
ROWS = 5
LABEL = "x" * 8


def rows_needed(texts):
    return sum(len(word_wrap(LABEL + t, INSIDE)) for t in texts)


class GuideFitTest(unittest.TestCase):
    def test_python_guides_fit(self):
        for name in ("DASH_READING", "DASH_RUNNING", "DASH_DONE"):
            g = getattr(guide, name)
            with self.subTest(name=name):
                self.assertLessEqual(rows_needed([g.now, g.python, g.rust]), ROWS)

    def test_rust_guides_fit(self):
        with open(os.path.join(ROOT, "rust", "src", "guide.rs"), encoding="utf-8") as f:
            src = f.read()
        found = re.findall(r"pub const (\w+): Guide = Guide \{(.*?)\};", src, re.S)
        self.assertEqual(len(found), 5)
        for name, body in found:
            texts = [
                re.search(key + r': "((?:[^"\\]|\\.)*)"', body).group(1).replace('\\"', '"')
                for key in ("now", "rust", "python")
            ]
            with self.subTest(name=name):
                self.assertLessEqual(rows_needed(texts), ROWS)

    def test_intro_same_in_both_and_fits(self):
        """"이 앱이 하는 일" 칸: 두 판 문구가 같고, 95칸에서 11줄 안(최근 오류 칸을 줄이지 않는 한도)."""
        with open(os.path.join(ROOT, "rust", "src", "guide.rs"), encoding="utf-8") as f:
            src = f.read()
        body = re.search(r"pub const INTRO: \[\(&str, &str\); 4\] = \[(.*?)\n\];", src, re.S).group(1)
        rust = re.findall(r'\("((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)"\)', body)
        self.assertEqual([tuple(x) for x in rust], [tuple(x) for x in guide.INTRO])
        rows = sum(len(word_wrap(text, INSIDE - 10)) for _, text in guide.INTRO)
        self.assertLessEqual(rows, 11)


if __name__ == "__main__":
    unittest.main()
