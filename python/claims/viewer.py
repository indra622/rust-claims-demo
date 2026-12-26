"""데이터 뷰어 (대시보드에서 v). CSV 줄을 표로 보고, 줄마다 판정과 이유를 보여 준다.

판정은 앱의 실제 처리 함수(parse_line, process_claim)를 그대로 불러서 만든다.
뷰어용으로 규칙을 따로 짜지 않는다. 규칙이 두 군데 있으면 언젠가 어긋나기 때문이다.
process_claim이 집계표의 어느 칸을 늘렸는지 보고 판정을 읽는다.
Rust 판(rust/src/viewer.rs)도 같은 방법, 같은 문장을 쓴다.

Python 판에만 있는 판정 "세지 않음": --demo hold(장면 2)를 켜면 process_claim이 보류 청구를
어느 칸에도 세지 않고 지나간다. 뷰어는 그 사실을 그대로 보여 준다.
"""

import time
import unicodedata

from . import comma
from .parse import ParseError, parse_line, read_text
from .process import Tally, process_claim
from .tutorial import TRACKED_ID

PAID, REJECTED, REVIEW, ERROR, UNCOUNTED = range(5)
LABELS = ["지급", "반려", "정밀 심사", "오류", "세지 않음"]
COLORS = ["green", "yellow", "magenta", "red", "gray"]
# 걸러 보기(f) 순서: 전체 -> 지급 -> 반려 -> 정밀 심사 -> 오류
FILTERS = [None, PAID, REJECTED, REVIEW, ERROR]


def width(text):
    return sum(2 if unicodedata.east_asian_width(ch) in ("W", "F") else 1 for ch in text)


def man_won(n):
    """3000000 -> "300만 원", 20000000 -> "2,000만 원" """
    return f"{comma(n // 10_000)}만 원"


def _classify(line):
    """(판정, 상품, 지급 횟수) 또는 ParseError. 이유 문장은 화면에 보이는 줄만 만든다."""
    try:
        claim = parse_line(line)
    except ParseError as e:
        return e
    tally = Tally()
    process_claim(claim, tally)
    if tally.paid > 0:
        kind = PAID
    elif tally.rejected > 0:
        kind = REJECTED
    elif tally.review > 0:
        kind = REVIEW
    else:
        kind = UNCOUNTED  # --demo hold일 때만 생긴다
    return kind, claim.product, tally.paid


def kind_of(line):
    """한 줄의 판정. 전체 줄을 걸러 볼 때 쓴다(이유 문장은 만들지 않음)."""
    out = _classify(line)
    return ERROR if isinstance(out, ParseError) else out[0]


def judge(line):
    """한 줄의 (판정, 이유)."""
    out = _classify(line)
    if isinstance(out, ParseError):
        return ERROR, out.message
    kind, product, paid = out
    limit = man_won(product.review_limit())
    if kind == PAID and paid > 1:
        return kind, f"{product.value} 기준 {limit} 이하라 지급 (같은 승인서로 {paid}번 지급)"
    if kind == PAID:
        return kind, f"{product.value} 기준 {limit} 이하라 지급"
    if kind == REJECTED:
        return kind, "서류 누락이라 반려"
    if kind == REVIEW:
        return kind, f"{product.value} 기준 {limit} 초과라 정밀 심사"
    return kind, "어느 칸에도 세지 않고 지나감 (process_claim의 match에 맞는 case가 없음)"


def split_lines(text):
    """parse.data_lines와 같은 줄 목록(머리줄 뺌). 데이터 줄 i는 파일의 i + 2번 줄이다."""
    if text.endswith("\n"):
        text = text[:-1]
    return [line.removesuffix("\r") for line in text.split("\n")[1:]]


# 표의 칸: (폭, 오른쪽 맞춤). 마지막 "이유" 칸은 남는 폭을 다 쓴다. Rust 판과 같다.
WIDTHS = [(1, False), (7, True), (11, False), (6, False), (12, True), (10, False), (6, False), (9, False)]
HEADER = ["", "줄", "청구번호", "상품", "금액(원)", "접수일", "서류", "판정", "이유"]
JOIN = "\0"  # 앞 칸이 이 칸 자리까지 이어 쓴다는 표시


def cells_of(file_line, line, kind, reason, tracked):
    """한 줄의 칸 내용. 깨진 줄은 청구번호부터 서류까지 자리에 원문을 그대로 보여 준다."""
    mark = "*" if tracked else ""
    if kind == ERROR:
        raw = f"원문: {line}" if line else "원문: (빈 줄)"
        return [mark, str(file_line), raw, JOIN, "", "", "", LABELS[kind], reason]
    f = line.split(",")
    amount = comma(int(f[2])) if f[2].isascii() and f[2].isdigit() else f[2]
    return [mark, str(file_line), f[0], f[1], amount, f[3], f[4], LABELS[kind], reason]


def fit(text, w, right=False):
    """폭 w에 맞춘다. 넘치면 잘라 끝에 "…"를 붙이고, 모자라면 빈칸으로 채운다."""
    tw = width(text)
    if tw > w:
        out, used = [], 0
        for ch in text:
            cw = width(ch)
            if used + cw + 1 > w:
                break
            out.append(ch)
            used += cw
        if w > 0:
            out.append("…")
            used += 1
        return "".join(out) + " " * (w - used)
    pad = " " * (w - tw)
    return pad + text if right else text + pad


def row_text(cells, cols):
    """칸 내용을 폭에 맞춰 한 줄로 붙인다."""
    out = ""
    i = 0
    while i < len(cells):
        text = cells[i]
        if i < len(WIDTHS):
            w, right = WIDTHS[i]
        else:
            w, right = max(0, cols - width(out)), False
        j = i + 1
        if j < len(cells) and cells[j] == JOIN:
            while j < len(WIDTHS) and cells[j] in (JOIN, ""):
                w += 1 + WIDTHS[j][0]
                j += 1
        out += fit(text, w, right)
        if j < len(cells):
            out += " "
        i = j
    return fit(out, cols)


class Viewer:
    def __init__(self, path, text=None):
        self.path = path
        t0 = time.perf_counter()
        self.error = None
        self.lines = []
        try:
            self.lines = split_lines(read_text(path) if text is None else text)
            self.note = f"{comma(len(self.lines))}줄을 읽음 ({time.perf_counter() - t0:.2f}초)"
        except (OSError, UnicodeDecodeError) as e:
            self.error = f"{path}: {e}"
            self.note = f"읽지 못함: {self.error}"
        self.kinds = None  # 전체 판정 결과 (bytearray). f를 처음 누를 때 만든다
        self.counts = None
        self.scan_secs = None
        self.filter = None
        self.matches = []  # 걸러 볼 때 맞는 데이터 줄 번호 목록
        self.pos = 0  # 지금 고른 줄: 보이는 목록 안의 순서
        self.top = 0
        self.page = 20
        # 마지막으로 직접 고른 데이터 줄(이동 키, g, c). 걸러 보기를 바꿀 때 이 줄부터 찾는다.
        # 그래서 g 9804 뒤 f를 여러 번 눌러도 "오류"에서 9804번 줄로 돌아온다.
        self.anchor = 0
        self.goto = None  # g를 누른 뒤 입력 중인 줄 번호
        self.last_filter_secs = None

    def shown(self):
        return len(self.matches) if self.filter is not None else len(self.lines)

    def index_at(self, k):
        return self.matches[k] if self.filter is not None else k

    def ensure_scan(self):
        if self.kinds is not None:
            return
        t0 = time.perf_counter()
        kinds = bytearray(len(self.lines))
        counts = [0] * 5
        for i, line in enumerate(self.lines):
            k = kind_of(line)
            kinds[i] = k
            counts[k] += 1
        self.kinds, self.counts = kinds, counts
        self.scan_secs = time.perf_counter() - t0

    def next_filter(self):
        """f: 걸러 보기를 다음 판정으로 바꾼다. 지금 줄과 가장 가까운(같거나 뒤의) 맞는 줄로 간다."""
        if self.error:
            return
        t0 = time.perf_counter()
        here = self.anchor
        self.ensure_scan()
        self.filter = FILTERS[(FILTERS.index(self.filter) + 1) % len(FILTERS)]
        if self.filter is None:
            self.matches = []
        else:
            want = self.filter
            self.matches = [i for i, k in enumerate(self.kinds) if k == want]
        self.jump_to_index(here)
        self.last_filter_secs = time.perf_counter() - t0
        self.note = f"걸러 보기를 바꾸는 데 {self.last_filter_secs:.3f}초"

    def jump_to_index(self, index):
        shown = self.shown()
        if shown == 0:
            self.pos = 0
            return
        if self.filter is not None:
            lo, hi = 0, len(self.matches)
            while lo < hi:  # index 이상인 첫 칸 (이분 탐색)
                mid = (lo + hi) // 2
                if self.matches[mid] < index:
                    lo = mid + 1
                else:
                    hi = mid
            self.pos = min(lo, shown - 1)
        else:
            self.pos = min(index, shown - 1)
        self.top = max(0, self.pos - max(1, self.page) // 3)

    def goto_line(self, file_line):
        """파일 줄 번호로 간다(머리줄이 1번 줄, 첫 데이터 줄이 2번 줄)."""
        self.jump_to_index(max(0, file_line - 2))
        self.anchor = max(0, file_line - 2)
        at = self.index_at(self.pos) + 2 if self.shown() else 0
        if at == file_line:
            self.note = f"{comma(file_line)}번 줄로 감"
        else:
            self.note = f"{comma(file_line)}번 줄은 지금 걸러 보기에 없어 {comma(at)}번 줄로 감"

    def goto_tracked(self):
        """c: 튜토리얼에서 따라가는 청구로. 걸러 보기를 풀고 간다."""
        prefix = TRACKED_ID + ","
        for i, line in enumerate(self.lines):
            if line.startswith(prefix):
                self.filter, self.matches = None, []
                self.jump_to_index(i)
                self.anchor = i
                self.note = f"{TRACKED_ID}는 {i + 2}번 줄"
                return
        self.note = f"이 파일에는 {TRACKED_ID}가 없음"

    def move_by(self, delta):
        shown = self.shown()
        if shown:
            self.pos = min(max(0, self.pos + delta), shown - 1)
            self.anchor = self.index_at(self.pos)

    def on_key(self, ch, keys):
        """키 하나를 처리한다. 대시보드로 돌아가야 하면 True. keys는 curses 키 번호 모음."""
        if self.goto is not None:
            if ord("0") <= ch <= ord("9") and len(self.goto) < 9:
                self.goto += chr(ch)
            elif ch in keys["backspace"]:
                self.goto = self.goto[:-1]
            elif ch in keys["enter"]:
                n = int(self.goto) if self.goto else 0
                self.goto = None
                if n >= 2:
                    self.goto_line(n)
                else:
                    self.note = "데이터 줄은 2번 줄부터입니다"
            elif ch == 27:
                self.goto = None
            return False
        page = max(1, self.page)
        if ch in (27, ord("v")):
            return True
        if ch in (keys["up"], ord("k")):
            self.move_by(-1)
        elif ch in (keys["down"], ord("j")):
            self.move_by(1)
        elif ch == keys["ppage"]:
            self.move_by(-page)
        elif ch in (keys["npage"], ord(" ")):
            self.move_by(page)
        elif ch == keys["home"]:
            self.move_by(-self.shown())
        elif ch == keys["end"]:
            self.move_by(self.shown())
        elif ch == ord("g"):
            self.goto = ""
        elif ch == ord("f"):
            self.next_filter()
        elif ch == ord("c"):
            self.goto_tracked()
        return False

    # ---- 화면 내용 (그리기는 tui.py) -------------------------------------
    def head_rows(self):
        """위쪽 칸의 줄들: [(글자, 색 이름), ...] 목록."""
        shown = self.shown()
        label = "전체" if self.filter is None else LABELS[self.filter]
        color = "" if self.filter is None else COLORS[self.filter]
        place = "맞는 줄 없음" if shown == 0 else f"{comma(self.pos + 1)}번째 / {comma(shown)}건"
        rows = [[("걸러 보기: ", "gray"), (label, color), (f"  {place}  (전체 데이터 {comma(len(self.lines))}줄)", "")]]
        if self.counts is not None:
            row = [(f"전체 판정 ({self.scan_secs:.2f}초): ", "")]
            for i, k in enumerate([PAID, REJECTED, REVIEW, ERROR]):
                if i:
                    row.append((" | ", "gray"))
                row.append((f"{LABELS[k]} {comma(self.counts[k])}", COLORS[k]))
            if self.counts[UNCOUNTED]:
                row.append((f" | {LABELS[UNCOUNTED]} {comma(self.counts[UNCOUNTED])}", "red"))
            rows.append(row)
        else:
            rows.append([("f를 처음 누르면 전체 줄을 한 번 판정합니다. 그 전에는 화면에 보이는 줄만 판정합니다.", "gray")])
        if self.goto is not None:
            rows.append([("줄 번호: ", "yellow"), (f"{self.goto}_  (Enter: 가기, Esc: 그만)", "")])
        else:
            rows.append([(self.note, "cyan")])
        rows.append([(f"* 표시 = 튜토리얼에서 따라가는 청구 {TRACKED_ID} (c로 바로 가기)", "gray")])
        return rows

    def table_rows(self, rows, cols):
        """표의 줄들: (글자, 색 이름, 고른 줄인지) 목록. 첫 줄은 머리줄."""
        self.page = max(1, rows)
        if self.pos < self.top:
            self.top = self.pos
        elif self.pos >= self.top + rows:
            self.top = self.pos + 1 - rows
        out = [(row_text(HEADER, cols), "gray", False)]
        for k in range(self.top, min(self.shown(), self.top + rows)):
            i = self.index_at(k)
            line = self.lines[i]
            kind, reason = judge(line)
            tracked = line.startswith(TRACKED_ID + ",")
            out.append((row_text(cells_of(i + 2, line, kind, reason, tracked), cols), COLORS[kind], k == self.pos))
        return out

    def detail_rows(self):
        if not self.shown():
            return []
        i = self.index_at(self.pos)
        line = self.lines[i]
        kind, reason = judge(line)
        return [[(f"{i + 2}번 줄 원문: {line if line else '(빈 줄)'}", "")], [("판정: ", ""), (LABELS[kind], COLORS[kind]), (f". 이유: {reason}", "")]]

    def title(self):
        return "데이터 보기"
