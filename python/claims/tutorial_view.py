"""튜토리얼 화면 배치. (Rust 판 rust/src/tutorial_view.rs와 같은 일을 한다)

화면을 직접 그리지 않고 "어느 자리에 어떤 칸을, 어떤 줄로" 채울지만 계산한다(layout).
그리기는 tui.py가 한다. 그래서 curses 없이도 테스트에서 칸이 넘치는지 확인할 수 있다.

화면 (위에서 아래로): 설명 | 청구 한 건 따라가기 | Python 코드 · Rust 코드 (좌우) | (키 안내는 tui.py)
x를 누르면 코드 자리에 "직접 해 보기"(Python 실행 결과와 저장한 cargo check 출력)가 나온다.
"""

import unicodedata
from dataclasses import dataclass, field

from .tutorial import (
    LEVELS,
    TRACKED_ID,
    load_steps,
    mistake_lines,
    region_label,
    snippet,
    track,
    tryit_text,
)

WIDE = 150  # 이보다 넓으면 직접 해 보기도 좌우로 나눈다

STEPS = load_steps()


def char_width(ch):
    return 2 if unicodedata.east_asian_width(ch) in ("W", "F") else 1


def width(text):
    return sum(char_width(ch) for ch in text)


def hard_wrap(text, cols):
    """칸 수 기준으로 글자 단위로 나눈다. 코드와 출력용."""
    cols = max(1, cols)
    out, current, used = [], "", 0
    for ch in text:
        w = char_width(ch)
        if used + w > cols and current:
            out.append(current)
            current, used = "", 0
        current += ch
        used += w
    out.append(current)
    return out


def word_wrap(text, cols):
    """띄어쓰기 단위로 나눈다. 설명 글용."""
    out, current = [], ""
    for word in text.split(" "):
        candidate = word if not current else current + " " + word
        if width(candidate) <= cols:
            current = candidate
            continue
        if current:
            out.append(current)
        pieces = hard_wrap(word, cols)
        current = pieces.pop()
        out.extend(pieces)
    out.append(current)
    return out


# 줄 = [(글자, 색 이름), ...]. 색 이름은 tui.py가 curses 색으로 바꾼다.


def labeled(label, color, text, cols):
    pad = width(label)
    rows = []
    for i, part in enumerate(word_wrap(text, max(10, cols - pad))):
        rows.append([(label if i == 0 else " " * pad, color), (part, "")])
    return rows


def explain_rows(step, cols):
    rows = []
    for text in step.explain:
        rows += labeled("• ", "cyan", text, cols)
    rows += labeled("Python  ", "blue", step.python_note, cols)
    return rows


def track_rows(step, cols):
    rows = []
    for line in track(step.number):
        rows += labeled("  ", "", line, cols)
    return rows


def code_rows(regions, cols):
    gutter = max((len(str(r.start + len(r.lines))) for r in regions), default=1)
    body = max(8, cols - gutter - 3)
    rows = []
    for k, r in enumerate(regions):
        if k > 0:
            rows += [[(t, "gray")] for t in hard_wrap(f"{'':>{gutter}} ⋮ {r.path}:{r.start}", cols)]
        for j, line in enumerate(r.lines):
            for m, piece in enumerate(hard_wrap(line, body)):
                number = f"{r.start + j:>{gutter}}" if m == 0 else " " * gutter
                rows.append([(number, "gray"), (" │ ", "gray"), (piece, "")])
    return rows


def rust_try_rows(number, cols):
    text = tryit_text(number, "rust") or ""
    rows = []
    for line in text.rstrip("\n").split("\n"):
        if line.startswith("error"):
            color = "red"
        elif line.lstrip().startswith("-->"):
            color = "cyan"
        elif line.startswith(("바꾼 곳", "+ ", "(소스")):
            color = "yellow"
        elif line.startswith(("- ", "$ ")):
            color = "gray"
        else:
            color = ""
        rows += [[(t, color)] for t in hard_wrap(line, cols)]
    return rows


def python_try_rows(step, cols):
    """(머리 줄들, 출력 줄들). 넘치면 출력의 끝을 남긴다."""
    head = [[(f"실수한 줄 ({step.python_mistake}):", "gray")]]
    for m in mistake_lines(step):
        head += [[(t, "yellow")] for t in hard_wrap(m, cols)]
    head.append([(f"$ python3 -I {step.python_mistake}", "gray")])
    lines = (tryit_text(step.number, "python") or "").rstrip("\n").split("\n")
    out = []
    for i, line in enumerate(lines):
        color = "blue" if i == len(lines) - 1 else ""
        out += [[(t, color)] for t in hard_wrap(line, cols)]
    return head, out


@dataclass
class Panel:
    y: int
    x: int
    h: int
    w: int
    title: str
    color: str
    rows: list = field(default_factory=list)
    overflow: int = 0  # 넘쳐서 못 보여 준 줄 수


def keep_head(rows, height, more):
    if len(rows) > height > 0:
        hidden = len(rows) - (height - 1)
        return rows[: height - 1] + [[(f"… {hidden}줄 더 ({more})", "gray")]], hidden
    return rows, 0


def keep_tail(head, out, height):
    room = height - len(head)
    if len(out) > room > 0:
        hidden = len(out) - (room - 1)
        return head + [[(f"… 앞 {hidden}줄 생략", "gray")]] + out[hidden:], 0
    return head + out, 0


def fit_title(long, short, w):
    return long if width(long) + 2 <= w else short


def layout(step_no, show_try, top, height, cols):
    """튜토리얼 본문(제목 줄과 키 안내 줄 사이)의 칸 목록. top은 시작 줄, height는 쓸 수 있는 줄 수."""
    if step_no == 0 or step_no > len(STEPS):
        rows = contents_rows(cols - 2)
        shown, hidden = keep_head(rows, height - 2, "창을 키우세요")
        return [Panel(top, 0, height, cols, "Python 판 Rust 개념 튜토리얼: 목차", "cyan", shown, hidden)]
    s = STEPS[step_no - 1]
    inner = cols - 2
    panels = []
    explain = explain_rows(s, inner)
    y = top
    title = f"{s.number}/{len(STEPS)} {s.title} · {LEVELS.get(s.level, s.level)}"
    panels.append(Panel(y, 0, len(explain) + 2, cols, title, "cyan", explain))
    y += len(explain) + 2
    if not show_try:
        tracked = track_rows(s, inner)
        title = fit_title(
            f"청구 한 건 따라가기: {TRACKED_ID} (실손, 185,300원) · Python에서 실제로 나온 값",
            f"따라가기: {TRACKED_ID} · Python 실제 값",
            cols,
        )
        panels.append(Panel(y, 0, len(tracked) + 2, cols, title, "green", tracked))
        y += len(tracked) + 2
    body_h = top + height - y
    if not show_try:
        left_w = cols // 2
        for x, w, lang, color in [(0, left_w, "python", "blue"), (left_w, cols - left_w, "rust", "red")]:
            regions = snippet(s.number, lang)
            name = "Python" if lang == "python" else "Rust"
            title = fit_title(f"{name} {region_label(regions)}", f"{name} {region_label(regions).rsplit('/', 1)[-1]}", w)
            rows, hidden = keep_head(code_rows(regions, w - 2), body_h - 2, "소스에서 보세요")
            panels.append(Panel(y, x, body_h, w, title, color, rows, hidden))
        return panels
    # 직접 해 보기
    if cols >= WIDE:
        left_w = cols // 2
        boxes = [(y, 0, body_h, left_w), (y, left_w, body_h, cols - left_w)]
    else:
        head, out = python_try_rows(s, inner)
        py_need = len(head) + len(out) + 2
        rust_need = len(rust_try_rows(s.number, inner)) + 2
        py_h = py_need if py_need + rust_need <= body_h else min(py_need, max(8, body_h // 3))
        boxes = [(y, 0, py_h, cols), (y + py_h, 0, body_h - py_h, cols)]
    (py_y, py_x, py_h, py_w), (r_y, r_x, r_h, r_w) = boxes
    head, out = python_try_rows(s, py_w - 2)
    rows, _ = keep_tail(head, out, py_h - 2)
    title = fit_title("Python: 이 실수를 실제로 실행한 결과 (저장)", "Python: 실행 결과", py_w)
    panels.append(Panel(py_y, py_x, py_h, py_w, title, "blue", rows))
    rows, hidden = keep_head(rust_try_rows(s.number, r_w - 2), r_h - 2, f"concepts/tryit/{s.number}-rust.txt")
    title = fit_title("Rust: 같은 실수 · cargo check 실제 출력 (미리 실행해 저장)", "Rust: cargo check 실제 출력", r_w)
    panels.append(Panel(r_y, r_x, r_h, r_w, title, "red", rows, hidden))
    return panels


def contents_rows(cols):
    rows = []
    intro = [
        "청구 처리기 코드에 실제로 쓰인 Rust 개념을 한 단계에 하나씩 짚고, Python에서는 어떤지 나란히 봅니다.",
        "단계마다: 설명, 청구 한 건 따라가기, Python 코드와 Rust 코드 나란히 보기, x로 직접 해 보기(이 개념을 어기면 생기는 일).",
        "따라가는 청구: CLM00000009 (시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료). 모든 단계에서 같은 청구를 봅니다.",
    ]
    for text in intro:
        rows += labeled("• ", "cyan", text, cols)
    rows.append([("", "")])
    colors = {"배운것": "green", "일부": "yellow"}
    for s in STEPS:
        name = f"{s.number.lstrip('0'):>2}. {s.title}"
        rows.append([(f"  {name}" + " " * max(0, 32 - width(name)), ""), (LEVELS.get(s.level, ""), colors.get(s.level, "gray"))])
    rows.append([("", "")])
    rows += labeled("  ", "gray", "Enter나 →: 1단계부터. 숫자: 그 단계로 바로 (10~14는 두 숫자를 1초 안에). t나 Esc: 대시보드로.", cols)
    return rows
