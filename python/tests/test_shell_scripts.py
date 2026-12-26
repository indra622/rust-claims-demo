"""demo/ 셸 스크립트 검사: `$이름` 바로 뒤에 한글 같은 ASCII 밖 글자가 오면 안 된다.

C 로캘(예: SSH)에서는 sh가 한글 바이트를 변수 이름의 일부로 읽어 `CSV?: unbound variable`이 난다.
`${CSV}이`처럼 중괄호로 감싸야 한다. (후속 02, 커밋 29ac654의 재발 방지)
"""

import glob
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
BAD = re.compile(r"\$[A-Za-z_][A-Za-z_0-9]*(?=[^\x00-\x7f])")


class ShellScriptTest(unittest.TestCase):
    def test_restart_builds_before_replacing_session_and_passes_csv_verbatim(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "demo").mkdir()
            (root / "rust").mkdir()
            csv = "student's sample.csv"
            (root / csv).touch()
            script = root / "demo/start.sh"
            script.write_bytes((Path(ROOT) / "demo/start.sh").read_bytes())
            (root / "demo/panel-help.sh").write_text('printf "%s" "$DEMO_CSV" > panel')
            (root / "release").mkdir()
            binary = root / "release/claims"
            binary.write_text('#!/bin/sh\nprintf "%s" "$2" > app\n')
            binary.chmod(0o700)
            driver = """
cargo() {
    echo "$1" >> "$LOG"
    if [ "$1" = "$FAIL" ]; then return 42; fi
    return 0
}
tmux() {
    case "$1" in
        has-session) [ "$3" = "=claims-demo" ] ;;
        display-message) echo '$7' ;;
        kill-session) echo "kill $3" >> "$LOG" ;;
        new-session|split-window)
            echo "$1" >> "$LOG"
            while [ "$1" != -c ]; do shift; done
            shift 2
            if [ "$#" = 1 ]; then sh -c "$1"; else "$@"; fi ;;
    esac
}
. "$0"
"""
            log = root / "calls"
            env = dict(os.environ, CARGO_TARGET_DIR=folder, NO_ATTACH="1", SHELL="/usr/bin/true",
                       SESSION="claims-demo", LOG=str(log))
            for failure, expected in [
                ("build", ["build"]),
                ("check", ["build", "check"]),
                ("", ["build", "check", "kill $7", "new-session", "split-window"]),
            ]:
                with self.subTest(failure=failure):
                    log.write_text("")
                    p = subprocess.run(["/bin/sh", "-c", driver, script, "-r", csv],
                                       env=dict(env, FAIL=failure), capture_output=True, text=True)
                    self.assertEqual(p.returncode, 42 if failure else 0, p.stderr)
                    self.assertEqual(log.read_text().splitlines(), expected)
            self.assertEqual((root / "app").read_text(), csv)
            self.assertEqual((root / "panel").read_text(), csv)

    def test_only_exact_session_name_can_be_closed(self):
        with tempfile.TemporaryDirectory() as folder:
            tmux = os.path.join(folder, "tmux")
            with open(tmux, "w", encoding="utf-8") as f:
                f.write("""#!/bin/sh
case "$1" in
    has-session) case claims-demo-notes in "$3"*) exit 0 ;; *) exit 1 ;; esac ;;
    kill-session) echo "다른 세션 종료 시도" >&2; exit 1 ;;
esac
""")
            os.chmod(tmux, 0o700)
            env = dict(os.environ, PATH=folder, SESSION="claims-demo")
            p = subprocess.run(["/bin/sh", os.path.join(ROOT, "demo", "stop.sh")],
                               env=env, capture_output=True, text=True)
            self.assertEqual(p.returncode, 0, p.stderr)
            self.assertIn("없습니다", p.stdout)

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
