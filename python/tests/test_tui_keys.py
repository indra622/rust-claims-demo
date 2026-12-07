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

    def test_arrows_digits_and_x(self):
        import curses

        a = self.app("run")
        a.on_key(ord("t"))
        a.on_key(10)  # Enter
        self.assertEqual(a.step, 1)
        a.on_key(curses.KEY_RIGHT)
        a.on_key(curses.KEY_LEFT)
        self.assertEqual(a.step, 1)
        a.on_key(ord("x"))
        self.assertTrue(a.show_try)
        a.on_key(curses.KEY_RIGHT)  # 단계를 옮기면 코드 화면으로
        self.assertEqual((a.step, a.show_try), (2, False))
        a.on_key(ord("7"))
        self.assertEqual(a.step, 7)
        a.on_key(ord("1"))
        a.on_key(ord("2"))  # 1초 안에 1, 2 -> 12단계
        self.assertEqual(a.step, 12)
        a.on_key(ord("1"))
        a.on_key(ord("4"))
        self.assertEqual(a.step, 14)
        a.on_key(10)  # 마지막 다음은 대시보드
        self.assertEqual((a.mode, a.quit), ("run", False))

    def test_menu_fits_95_columns(self):
        for mode in ("run", "tutorial"):
            for step in (0, 1, 14):
                a = self.app(mode)
                a.step = step
                text = "".join(t for t, _ in a.menu_text(95))
                self.assertLessEqual(width(text), 94, text)
                self.assertIn("t", [k[0] for k, _, _ in a.menu_items()])
        a = self.app("tutorial")
        a.step = 3
        self.assertIn("직접 해 보기", "".join(t for t, _ in a.menu_text(95)))


if __name__ == "__main__":
    unittest.main()
