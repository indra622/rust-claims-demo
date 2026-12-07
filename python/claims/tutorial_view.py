"""튜토리얼 화면 배치. (Rust 판 rust/src/tutorial_view.rs와 같은 일을 한다)

화면을 직접 그리지 않고 "어느 자리에 어떤 칸을, 어떤 줄로" 채울지만 계산한다(layout).
그리기는 tui.py가 한다. 그래서 curses 없이도 테스트에서 칸이 넘치는지 확인할 수 있다.

화면 (위에서 아래로): 설명과 Rust/Python 대비, 청구 한 건 따라가기, 코드 나란히 보기(왼쪽 Rust, 오른쪽 Python).
키 안내 줄은 tui.py가 그린다. 배치는 Rust 판과 같다.
x를 누르면 코드 자리에 "직접 해 보기"가 나온다: 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과(둘 다 저장한 실제 출력).
"""

import unicodedata
from dataclasses import dataclass, field

from .tutorial import (
    LEVELS,
    TRACKED_ID,
    anchors,
    items,
    load_steps,
    mistake_lines,
    region_label,
    snippet,
    track,
    tryit_text,
)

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


def wrap_widths(text, first, rest):
    """띄어쓰기 단위로 접는다. 첫 줄은 first칸, 나머지는 rest칸. 한 낱말이 한 줄보다 길 때만 글자 단위로 자른다."""
    out, current = [], ""
    for word in text.split(" "):
        room = rest if out else first
        candidate = word if not current else current + " " + word
        if width(candidate) <= room:
            current = candidate
            continue
        if current:
            out.append(current)
        room = rest if out else first
        pieces = hard_wrap(word, room)
        current = pieces.pop()
        out.extend(pieces)
    out.append(current)
    return out


def word_wrap(text, cols):
    """띄어쓰기 단위로 나눈다. 설명 글용."""
    return wrap_widths(text, cols, cols)


def hang(head, body, indent, cols):
    """head는 첫 줄에 그대로 두고 body를 접는다. 이어지는 줄은 indent칸 들여 쓴다."""
    pieces = wrap_widths(body, max(8, cols - width(head)), max(8, cols - indent))
    return [head + pieces[0]] + [" " * indent + piece for piece in pieces[1:]]


def code_wrap(line, cols):
    """코드 한 줄을 접는다. 첫 줄은 원래 들여쓰기 그대로, 이어지는 줄은 두 칸 더 들인다."""
    body = line.lstrip(" ")
    indent = len(line) - len(body)
    return hang(line[:indent], body, indent + 2, cols)


def output_wrap(line, cols):
    """컴파일러 출력 한 줄을 접는다. " 76 |     코드"처럼 줄 번호 칸이 있으면 이어지는 줄을 "| " 뒤에 맞춘다."""
    i = line.find("|")
    if i < 0 or any(c not in " 0123456789" for c in line[:i]):
        return code_wrap(line, cols)
    body = line[i + 1:].lstrip(" ")
    head = line[: len(line) - len(body)]
    return hang(head, body, min(i + 2, width(head)), cols)


# 줄 = [(글자, 색 이름), ...]. 색 이름은 tui.py가 curses 색으로 바꾼다.


def labeled(label, color, text, cols):
    pad = width(label)
    rows = []
    for i, part in enumerate(word_wrap(text, max(10, cols - pad))):
        rows.append([(label if i == 0 else " " * pad, color), (part, "")])
    return rows


CONTRAST_HEAD = "같은 실수를 하면 (언제 알게 되나, 누가 막아 주나)"


def explain_rows(step, cols):
    """설명 칸의 줄들: 설명, Rust/Python 대비, Python의 보완 수단."""
    rows = []
    for text in step.explain:
        rows += labeled("• ", "cyan", text, cols)
    rows.append([(CONTRAST_HEAD, "gray")])
    rows += labeled("Rust    ", "red", step.rust_vs.line(), cols)
    rows += labeled("Python  ", "blue", step.python_vs.line(), cols)
    if step.note:
        rows += labeled("참고    ", "gray", step.note, cols)
    return rows


def track_rows(step, cols):
    rows = []
    for line in track(step.number):
        rows += labeled("  ", "", line, cols)
    return rows


def gutter_of(lines):
    return max((len(str(it[1])) if it[0] == "code" else 1 for it in lines), default=1)


def item_rows(item, gutter, cols, highlight):
    """코드 칸의 한 줄(구분 줄 또는 코드 줄)을 화면 줄로. 강조 줄은 ▶ 표시와 노란 글자."""
    if item[0] == "gap":
        return [[(t, "gray")] for t in code_wrap(f"{'':>{gutter}} ⋮ {item[1]}", cols)]
    _, number, text = item
    rows = []
    for m, piece in enumerate(code_wrap(text, max(8, cols - gutter - 3))):
        n = f"{number:>{gutter}}" if m == 0 else " " * gutter
        bar, color = (" ▶ ", "yellow") if highlight else (" │ ", "")
        rows.append([(n, "gray"), (bar, "yellow" if highlight else "gray"), (piece, color)])
    return rows


def code_columns(step, rust_cols, python_cols):
    """코드 나란히 보기: (왼쪽 Rust 줄들, 오른쪽 Python 줄들). 짝은 같은 높이에 오도록 짧은 쪽에 빈 줄을 넣는다."""
    rust = items(snippet(step.number, "rust"))
    python = items(snippet(step.number, "python"))
    marks = anchors(step)
    lit_r = {r for r, _, h in marks if h and r is not None}
    lit_p = {p for _, p, h in marks if h and p is not None}
    gr, gp = gutter_of(rust), gutter_of(python)

    def rows_r(i):
        return item_rows(rust[i], gr, rust_cols, i in lit_r)

    def rows_p(j):
        return item_rows(python[j], gp, python_cols, j in lit_p)

    left, right = [], []

    def even():
        while len(left) < len(right):
            left.append([(" " * gr, ""), (" │ ", "gray")])
        while len(right) < len(left):
            right.append([(" " * gp, ""), (" │ ", "gray")])

    i = j = 0
    for r, p, _ in marks:
        if r is None or p is None:
            continue
        for k in range(i, r):
            left += rows_r(k)
        for k in range(j, p):
            right += rows_p(k)
        even()
        left += rows_r(r)
        right += rows_p(p)
        even()
        i, j = r + 1, p + 1
    for k in range(i, len(rust)):
        left += rows_r(k)
    for k in range(j, len(python)):
        right += rows_p(k)
    return left, right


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
        rows += [[(t, color)] for t in output_wrap(line, cols)]
    return rows


def python_try_rows(step, cols):
    """(머리 줄들, 출력 줄들). 넘치면 출력의 끝을 남긴다."""
    head = [[(f"실수한 줄 ({step.python_mistake}):", "gray")]]
    for m in mistake_lines(step):
        head += [[(t, "yellow")] for t in code_wrap(m, cols)]
    head.append([(f"$ python3 -I {step.python_mistake}", "gray")])
    lines = (tryit_text(step.number, "python") or "").rstrip("\n").split("\n")
    out = []
    for i, line in enumerate(lines):
        color = "blue" if i == len(lines) - 1 else ""
        out += [[(t, color)] for t in code_wrap(line, cols)]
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
    title = f"{s.number}/{len(STEPS)} {s.title} ({LEVELS.get(s.level, s.level)})"
    panels.append(Panel(y, 0, len(explain) + 2, cols, title, "cyan", explain))
    y += len(explain) + 2
    if not show_try:
        tracked = track_rows(s, inner)
        title = fit_title(
            f"청구 한 건 따라가기: {TRACKED_ID} (실손, 185,300원), Python에서 실제로 나온 값",
            f"따라가기: {TRACKED_ID}, Python 실제 값",
            cols,
        )
        panels.append(Panel(y, 0, len(tracked) + 2, cols, title, "green", tracked))
        y += len(tracked) + 2
    body_h = top + height - y
    left_w = cols // 2
    right_w = cols - left_w
    if not show_try:
        columns = code_columns(s, left_w - 2, right_w - 2)
        for x, w, lang, color, rows in [(0, left_w, "rust", "red", columns[0]), (left_w, right_w, "python", "blue", columns[1])]:
            regions = snippet(s.number, lang)
            name = "Python" if lang == "python" else "Rust"
            title = fit_title(f"{name} {region_label(regions)}", f"{name} {region_label(regions).rsplit('/', 1)[-1]}", w)
            rows, hidden = keep_head(rows, body_h - 2, "소스에서 보세요")
            panels.append(Panel(y, x, body_h, w, title, color, rows, hidden))
        return panels
    # 직접 해 보기: 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과
    rows, hidden = keep_head(rust_try_rows(s.number, left_w - 2), body_h - 2, f"concepts/tryit/{s.number}-rust.txt")
    title = fit_title("Rust: 컴파일 에러 (cargo check 실제 출력, 저장)", "Rust: 컴파일 에러", left_w)
    panels.append(Panel(y, 0, body_h, left_w, title, "red", rows, hidden))
    head, out = python_try_rows(s, right_w - 2)
    rows, _ = keep_tail(head, out, body_h - 2)
    title = fit_title("Python: 같은 실수의 실행 결과 (실제 출력, 저장)", "Python: 실행 결과", right_w)
    panels.append(Panel(y, left_w, body_h, right_w, title, "blue", rows))
    return panels


def contents_rows(cols):
    rows = []
    intro = [
        "청구 처리기 코드에 실제로 쓰인 Rust 개념을 한 단계에 하나씩 봅니다. 같은 실수를 Python으로 하면 어떻게 되는지도 나란히 봅니다.",
        "단계마다: 설명, Rust와 Python 대비(언제 알게 되나, 누가 막아 주나), 청구 한 건 따라가기, 코드 나란히 보기(왼쪽 Rust, 오른쪽 Python, ▶는 차이 나는 줄), x로 직접 해 보기.",
        "튜토리얼은 속도를 다루지 않습니다.",
        "따라가는 청구: CLM00000009 (시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료). 모든 단계에서 같은 청구를 봅니다.",
    ]
    for text in intro:
        rows += labeled("• ", "cyan", text, cols)
    rows.append([("", "")])
    colors = {"배운것": "green", "1주차": "green", "3주차": "green", "4주차": "green", "일부": "yellow"}
    for s in STEPS:
        name = f"{s.number.lstrip('0'):>2}. {s.title}"
        rows.append([(f"  {name}" + " " * max(0, 32 - width(name)), ""), (LEVELS.get(s.level, ""), colors.get(s.level, "gray"))])
    rows.append([("", "")])
    rows += labeled("  ", "gray", "Enter나 →: 1단계부터. 숫자 키: 그 단계로 바로 (10~14단계는 두 숫자를 1초 안에). t나 Esc: 대시보드로.", cols)
    return rows
