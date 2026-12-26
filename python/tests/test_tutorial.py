"""튜토리얼 14단계: 내용, 코드 조각과 실제 소스의 일치, 저장한 실행 결과, 화면 칸 맞춤."""

import os
import re
import subprocess
import sys
import tempfile
import unittest

from claims import tutorial as t
from claims import tutorial_view as tv
from claims.parse import data_lines, parse_line

ROOT = t.ROOT


def tracked_files():
    """git이 관리하는 파일 목록. git 폴더가 없으면(ZIP으로 받은 경우) 빌드 결과와 데이터를 뺀 모든 파일."""
    try:
        out = subprocess.run(["git", "ls-files", "--cached", "--others", "--exclude-standard"], cwd=ROOT,
                             capture_output=True, text=True, check=True).stdout
        return out.split("\n")
    except (OSError, subprocess.CalledProcessError):
        pass
    skip = {".git", "target", "__pycache__"}
    names = []
    for top, dirs, files in os.walk(ROOT):
        dirs[:] = [d for d in dirs if d not in skip]
        for f in files:
            name = os.path.relpath(os.path.join(top, f), ROOT)
            if name.startswith("data" + os.sep) and name.endswith(".csv"):
                continue
            names.append(name)
    return names


class StepsTest(unittest.TestCase):
    def test_fourteen_steps_with_code_in_both_languages(self):
        steps = t.load_steps()
        self.assertEqual([s.number for s in steps], [f"{i:02d}" for i in range(1, 15)])
        for s in steps:
            self.assertIn(s.level, t.LEVELS, s.number)
            self.assertTrue(2 <= len(s.explain) <= 3, s.number)
            for lang in ("rust", "python"):
                n = sum(len(r.lines) for r in t.snippet(s.number, lang))
                self.assertTrue(5 <= n <= 12, f"{s.number} {lang} 코드 {n}줄 (5~12줄이어야 함)")
            self.assertTrue(t.track(s.number), s.number)

    def test_contrasts_pairs_and_notes_are_well_formed(self):
        for s in t.load_steps():
            for c in (s.rust_vs, s.python_vs):
                self.assertIn(c.when, t.WHEN, s.number)
                self.assertTrue(c.text, s.number)
            self.assertEqual(s.rust_vs.when, "컴파일 때", s.number)
            self.assertTrue(any(p.highlight for p in s.pairs), f"{s.number}: 강조할 차이 줄이 없음")
            t.anchors(s)  # 짝마다 딱 한 줄, 위에서 아래 순서 (어기면 ValueError)

    def test_no_middle_dot_anywhere(self):
        """가운뎃점(U+00B7)은 쓰지 않는다(이 저장소의 표기 규칙). 저장소가 관리하는 모든 텍스트 파일을 본다."""
        files = tracked_files()
        bad = []
        for name in filter(None, files):
            path = os.path.join(ROOT, name)
            if not os.path.isfile(path):
                continue
            with open(path, "rb") as f:
                data = f.read()
            if "\u00b7".encode() in data:
                bad.append(name)
        self.assertEqual(bad, [], "가운뎃점이 있는 파일")

    def test_snippet_line_numbers_match_source(self):
        """화면에 보이는 줄 번호의 줄이 실제 파일의 그 줄과 같아야 한다."""
        for s in t.load_steps():
            for lang in ("rust", "python"):
                for r in t.snippet(s.number, lang):
                    with open(os.path.join(ROOT, r.path), encoding="utf-8") as f:
                        source = f.read().split("\n")
                    for k, line in enumerate(r.lines):
                        self.assertTrue(source[r.start - 1 + k].endswith(line), f"{r.path}:{r.start + k}")

    def test_rust_mistake_lines_exist_once(self):
        for s in t.load_steps():
            m = s.rust_mistake
            self.assertIsNotNone(m, s.number)
            if m.kind == "patch":
                with open(os.path.join(ROOT, m.path), encoding="utf-8") as f:
                    hits = [line for line in f.read().split("\n") if line.strip() == m.old]
                self.assertEqual(len(hits), 1, f"{s.number}: {m.path}에서 '{m.old}'")
            saved = t.tryit_text(s.number, "rust")
            self.assertRegex(saved, r"error\[E\d{4}\]", s.number)

    def test_saved_python_outputs_match_a_real_run(self):
        """저장한 Python 실행 결과가 지금 실행한 결과와 같아야 한다 (숫자무시 단계는 숫자를 빼고 비교)."""
        for s in t.load_steps():
            p = subprocess.run([sys.executable, "-I", s.python_mistake], cwd=ROOT, capture_output=True, text=True)
            now = (p.stdout + p.stderr).replace(ROOT + os.sep, "")
            saved = t.tryit_text(s.number, "python")
            if s.loose:
                digits = re.compile(r"[0-9][0-9,]*")
                self.assertEqual(digits.sub("#", saved), digits.sub("#", now), s.number)
            else:
                self.assertEqual(saved, now, s.number)
            self.assertTrue(t.mistake_lines(s), s.number)

    def test_sample_and_tracked_claim_come_from_seed_42_data(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "head.csv")
            subprocess.run(
                [sys.executable, "-I", os.path.join(ROOT, "data", "gen.py"), "--count", str(t.BROKEN_LINE_NO - 1), "--out", out],
                check=True,
                capture_output=True,
            )
            with open(out, encoding="utf-8", newline="") as f:
                lines = f.read().split("\n")
        self.assertEqual("\n".join(lines[:13]) + "\n", t.sample_text())
        self.assertEqual(lines[9], t.TRACKED)  # 10번 줄
        self.assertEqual(lines[t.BROKEN_LINE_NO - 1], t.BROKEN)
        self.assertEqual(data_lines(t.sample_text())[8], t.TRACKED)
        self.assertEqual(parse_line(t.TRACKED).claim_id, t.TRACKED_ID)


class DocsTest(unittest.TestCase):
    def test_tryit_keeps_existing_files_when_cargo_fails(self):
        with tempfile.TemporaryDirectory() as folder:
            work = os.path.join(folder, "work")
            os.mkdir(work)
            marker = os.path.join(work, "keep.txt")
            with open(marker, "w", encoding="utf-8") as f:
                f.write("keep")
            cargo = os.path.join(folder, "cargo")
            with open(cargo, "w", encoding="utf-8") as f:
                f.write("#!/bin/sh\nexit 1\n")
            os.chmod(cargo, 0o700)
            p = subprocess.run(
                [sys.executable, "-I", os.path.join(ROOT, "tools", "check_tryit.py"), "04"],
                env=dict(os.environ, TRYIT_WORK=work, PATH=folder),
                capture_output=True, text=True,
            )
            self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
            self.assertIn("Rust: 실패", p.stdout)
            self.assertEqual(os.listdir(work), ["keep.txt"])

    def test_tutorial_docs_match_source(self):
        """tutorial/*.md의 자동 칸(코드, 값, 출력)이 지금 소스와 같아야 한다."""
        p = subprocess.run(
            [sys.executable, "-I", os.path.join(ROOT, "tools", "tutorial_docs.py"), "--check"],
            capture_output=True,
            text=True,
        )
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)


class LayoutTest(unittest.TestCase):
    def flat(self, panels):
        return "\n".join("".join(text for text, _ in row) for p in panels for row in p.rows)

    def test_every_step_fits_95_and_160_columns(self):
        for cols, rows in ((95, 45), (160, 45)):
            for step in range(0, len(tv.STEPS) + 1):
                self.assertEqual(len(tv.layout(step, None, 1, rows - 2, cols)), 1)
                panels = tv.layout(step, "code", 1, rows - 2, cols)
                self.assertEqual(sum(p.overflow for p in panels), 0, f"{cols}x{rows} {step}단계")
                for p in panels:
                    self.assertLessEqual(len(p.rows), p.h - 2, f"{cols}x{rows} {step}단계 {p.title}")
                    self.assertLessEqual(p.x + p.w, cols)
                    self.assertLessEqual(p.y + p.h, rows - 1)
                    self.assertLessEqual(tv.width(p.title) + 2, p.w, p.title)
                    for row in p.rows:
                        self.assertLessEqual(sum(tv.width(text) for text, _ in row), p.w - 2, f"{step}단계 {row}")
                if step == 0:
                    continue
                s = tv.STEPS[step - 1]
                panels = tv.layout(step, "try", 1, rows - 2, cols)
                screen = self.flat(panels)
                rust = t.tryit_text(s.number, "rust")
                code = re.search(r"error\[E\d{4}\]", rust).group(0)
                self.assertIn(code, screen, f"{cols} {step}단계 에러 코드")
                at = next(x for x in rust.split("\n") if x.strip().startswith("-->")).strip()
                self.assertIn(at.replace(" ", ""), screen.replace(" ", "").replace("\n", ""), f"{cols} {step}단계 위치")
                last = t.tryit_text(s.number, "python").rstrip("\n").split("\n")[-1]
                self.assertIn(last[:12], screen, f"{cols} {step}단계 Python 마지막 줄")


if __name__ == "__main__":
    unittest.main()
