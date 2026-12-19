"""Rust 컴파일러가 내보낸 위치와 오류를 Python 대시보드에서 읽는다."""

import tempfile
import unittest
from pathlib import Path

from claims.bacon import Compiler


class CompilerTest(unittest.TestCase):
    def test_missing_pass_and_hold(self):
        with tempfile.TemporaryDirectory() as folder:
            compiler = Compiler()
            path = Path(folder) / ".bacon-locations"
            self.assertIn("결과가 없습니다", compiler.status(path)[0][0])
            path.write_text("", encoding="utf-8")
            self.assertIn("컴파일 통과", compiler.status(path)[0][0])
            path.write_text(
                "1\terror\t/x/src/process.rs\t73\t11\tHold\tctx\n"
                "1\terror\t/x/src/model.rs\t119\t5\tHold\tctx\n"
                "2\terror\t/x/src/tutorial.rs\t247\t11\t&Hold\t"
                "For more information about this error, try `rustc --explain E0004`.\n",
                encoding="utf-8",
            )
            lines, color = compiler.status(path)
            self.assertEqual(color, "red")
            self.assertIn("에러 2개", lines[0])
            self.assertIn("bacon 꺼짐", lines[0])
            self.assertEqual(lines[1:], ["error E0004 src/process.rs:73:11 Hold",
                                         "error E0004 src/tutorial.rs:247:11 &Hold"])
