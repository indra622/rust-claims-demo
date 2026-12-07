"""demo/ 셸 스크립트 검사: `$이름` 바로 뒤에 한글 같은 ASCII 밖 글자가 오면 안 된다.

C 로캘(예: SSH)에서는 sh가 한글 바이트를 변수 이름의 일부로 읽어 `CSV?: unbound variable`이 난다.
`${CSV}이`처럼 중괄호로 감싸야 한다. (후속 02, 커밋 29ac654의 재발 방지)
"""

import glob
import os
import re
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
BAD = re.compile(r"\$[A-Za-z_][A-Za-z_0-9]*(?=[^\x00-\x7f])")


class ShellScriptTest(unittest.TestCase):
    def test_no_bare_variable_before_non_ascii(self):
        scripts = glob.glob(os.path.join(ROOT, "**", "*.sh"), recursive=True)
        scripts = [p for p in scripts if "/target/" not in p]
        self.assertTrue(scripts)
        problems = []
        for path in scripts:
            with open(path, encoding="utf-8") as f:
                for n, line in enumerate(f, 1):
                    if BAD.search(line):
                        problems.append(f"{os.path.relpath(path, ROOT)}:{n}: {line.strip()}")
        self.assertEqual(problems, [])


if __name__ == "__main__":
    unittest.main()
