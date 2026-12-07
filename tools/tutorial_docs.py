"""tutorial/ 장별 문서의 "자동" 칸을 실제 소스와 저장한 결과로 채운다. 표준 라이브러리만 쓴다.

사용:
    python3 -I tools/tutorial_docs.py           # 채워 쓰기
    python3 -I tools/tutorial_docs.py --check   # 문서가 지금 소스와 같은지만 확인 (다르면 종료 코드 1)

문서 안의 다음 칸만 바꾸고, 사람이 쓴 나머지 글은 건드리지 않는다.
    <!-- 자동: 설명 -->     concepts/steps.txt의 설명
    <!-- 자동: 따라가기 --> Rust 값(concepts/track-rust.txt, cargo test가 확인)과 Python 값(실제 실행)
    <!-- 자동: 코드 -->     표시 주석 구간의 실제 코드와 파일:줄
    <!-- 자동: 해보기 -->   저장한 cargo check 출력과 Python 실행 출력 (tools/check_tryit.py가 확인)
    <!-- /자동 -->
"""

import glob
import os
import re
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "python"))

from claims import tutorial as t  # noqa: E402

BLOCK = re.compile(r"(<!-- 자동: (\S+) -->\n)(.*?)(<!-- /자동 -->)", re.S)


def rust_track():
    with open(os.path.join(ROOT, "concepts", "track-rust.txt"), encoding="utf-8") as f:
        sections, current = {}, None
        for line in f.read().split("\n"):
            if line.startswith("== "):
                current = line[3:]
                sections[current] = []
            elif current and line:
                sections[current].append(line)
    return sections


def fence(lang, lines):
    return f"```{lang}\n" + "\n".join(lines) + "\n```\n"


def explain(step):
    out = [f"- 스터디 범위: **{t.LEVELS[step.level]}**"]
    out += [f"- {text}" for text in step.explain]
    out.append(f"- Python: {step.python_note}")
    return "\n".join(out) + "\n"


def tracked(step, rust_values):
    return (
        "Rust 앱에서 실제로 나온 값:\n\n" + fence("text", rust_values[step.number])
        + "\nPython 앱에서 실제로 나온 값:\n\n" + fence("text", t.track(step.number))
    )


def code(step):
    out = []
    for lang, name, fence_lang in (("rust", "Rust", "rust"), ("python", "Python", "python")):
        for r in t.snippet(step.number, lang):
            end = r.start + len(r.lines) - 1
            out.append(f"{name} `{r.path}:{r.start}-{end}`\n\n" + fence(fence_lang, r.lines))
    return "\n".join(out)


def tryit(step):
    rust = t.tryit_text(step.number, "rust").rstrip("\n").split("\n")
    python = t.tryit_text(step.number, "python").rstrip("\n").split("\n")
    note = " (숫자는 실행마다 다름)" if step.loose else ""
    return (
        "Rust (`cargo check` 실제 출력, `concepts/tryit/" + step.number + "-rust.txt`):\n\n" + fence("text", rust)
        + "\nPython 실수한 줄 (`" + step.python_mistake + "`):\n\n" + fence("python", t.mistake_lines(step))
        + "\nPython 실행 결과" + note + ":\n\n" + fence("text", ["$ python3 -I " + step.python_mistake] + python)
    )


def fill(text, step, rust_values):
    makers = {
        "설명": lambda: explain(step),
        "따라가기": lambda: tracked(step, rust_values),
        "코드": lambda: code(step),
        "해보기": lambda: tryit(step),
    }

    def replace(m):
        if m.group(2) not in makers:
            raise SystemExit(f"모르는 자동 칸: {m.group(2)}")
        return m.group(1) + makers[m.group(2)]() + m.group(4)

    return BLOCK.sub(replace, text)


def doc_path(step):
    hits = glob.glob(os.path.join(ROOT, "tutorial", f"{step.number}-*.md"))
    if len(hits) != 1:
        raise SystemExit(f"tutorial/{step.number}-*.md 가 {len(hits)}개 (1개여야 함)")
    return hits[0]


def main(argv):
    check = "--check" in argv
    rust_values = rust_track()
    stale = []
    for step in t.load_steps():
        path = doc_path(step)
        with open(path, encoding="utf-8") as f:
            old = f.read()
        new = fill(old, step, rust_values)
        if new != old:
            stale.append(os.path.relpath(path, ROOT))
            if not check:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(new)
    if check and stale:
        print("소스와 어긋난 문서:", ", ".join(stale), "-> python3 -I tools/tutorial_docs.py 로 다시 채우기")
        return 1
    print("바꾼 문서: " + (", ".join(stale) if stale else "없음"))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
