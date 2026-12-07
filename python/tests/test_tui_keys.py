"""t / Esc / q 키 전환과 키 안내 줄 폭 (화면은 띄우지 않는다)."""

import unittest

from claims.tui import App, width


class TuiKeyTest(unittest.TestCase):
    def app(self, mode):
        return App(mode, "/없는/파일.csv", 2)

    def test_t_and_esc_switch(self):
        a = self.app("run")
        a.on_key(ord("t"))
        self.assertEqual((a.mode, a.step, a.quit), ("tutorial", 0, False))
        a.on_key(27)  # 튜토리얼 중 Esc: 대시보드로
        self.assertEqual((a.mode, a.quit), ("run", False))
        a.on_key(ord("t"))
        a.on_key(ord("t"))  # t로도 돌아온다
        self.assertEqual((a.mode, a.quit), ("run", False))
        a.on_key(27)  # 대시보드에서 Esc: 끝내기 (예전과 같음)
        self.assertTrue(a.quit)

        b = self.app("tutorial")
        b.on_key(ord("q"))
        self.assertTrue(b.quit)

    def test_menu_fits_95_columns(self):
        for mode in ("run", "tutorial"):
            a = self.app(mode)
            text = "".join(t for t, _ in a.menu_text(95))
            self.assertLessEqual(width(text), 94, text)
            self.assertIn("t", [k[0] for k, _, _ in a.menu_items()])


if __name__ == "__main__":
    unittest.main()
