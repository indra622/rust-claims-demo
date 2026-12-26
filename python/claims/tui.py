"""터미널 대시보드(run)와 튜토리얼(t 키, 또는 tutorial 명령). 표준 라이브러리 curses만 쓴다.

튜토리얼 화면 배치는 tutorial_view.py가 계산하고, 내용은 tutorial.py와 concepts/steps.txt에 있다.

화면을 그리는 스레드(이 파일의 반복문)와 일하는 스레드(run_parallel)는 따로 돈다.
둘은 Progress 객체 하나를 함께 본다. Python에서는 아무 객체나 여러 스레드가 함께 쓸 수 있고,
잠금을 잡는 것은 사람이 지켜야 하는 약속이다.
"""

import curses
import locale
import threading
import time
import unicodedata

from . import bacon, comma
from . import tutorial_view as tv
from . import viewer as vw
from .guide import DASH_DONE, DASH_READING, DASH_RUNNING, INTRO
from .parallel import Progress, run_parallel
from .parse import data_lines, read_text

# 색 번호
CYAN, GREEN, YELLOW, MAGENTA, RED, BLUE, GRAY, TITLE = range(1, 9)


def width(text):
    """화면에서 차지하는 칸 수. 한글 같은 넓은 글자는 두 칸이다."""
    return sum(2 if unicodedata.east_asian_width(ch) in ("W", "F") else 1 for ch in text)


def clip(text, cols):
    """화면 칸 수 cols에 맞게 자른다."""
    out, used = [], 0
    for ch in text:
        w = 2 if unicodedata.east_asian_width(ch) in ("W", "F") else 1
        if used + w > cols:
            break
        out.append(ch)
        used += w
    return "".join(out)


def wrap(text, cols):
    """칸 수 기준으로 줄을 나눈다."""
    lines, current = [], ""
    for ch in text:
        if width(current + ch) > cols:
            lines.append(current)
            current = ""
            if ch == " ":
                continue  # 이어지는 줄은 공백으로 시작하지 않게 한다
        current += ch
    if current:
        lines.append(current)
    return lines


class Job:
    """뒤에서 도는 처리 작업 하나."""

    def __init__(self, path, threads):
        self.progress = Progress(threads)
        self.started = time.perf_counter()
        self.output = None  # ("ok", ParallelResult, 초) 또는 ("err", 메시지)
        self.finished_after = None
        self.thread = threading.Thread(target=self._work, args=(path, threads), daemon=True)
        self.thread.start()

    def _work(self, path, threads):
        # [튜토리얼 08 시작]
        try:
            text = read_text(path)
            lines = data_lines(text)  # 새 문자열 목록. text를 지워도 lines는 그대로 쓸 수 있다
            t0 = time.perf_counter()
            result = run_parallel(lines, threads, self.progress)
            self.output = ("ok", result, time.perf_counter() - t0)
        # [튜토리얼 08 끝]
        except (OSError, UnicodeDecodeError) as e:
            self.output = ("err", f"{path}: {e}")
        self.finished_after = time.perf_counter() - self.started

    def is_done(self):
        return self.output is not None

    def elapsed(self):
        if self.finished_after is not None:
            return self.finished_after
        return time.perf_counter() - self.started


class App:
    def __init__(self, mode, path, threads):
        self.mode = mode  # "run" 또는 "tutorial"
        self.path = path
        self.threads = threads
        self.step = 0  # 0 = 목차, 1..14 = 개념 단계
        self.detail = None
        self.help_open = False
        self.compiler = bacon.Compiler()
        self.digit = None  # (방금 누른 숫자, 시각). 1초 안에 숫자를 더 누르면 10~14단계로
        self.job = None
        self.saved_job = None  # 대시보드에서 t로 튜토리얼에 들어갈 때 맡겨 둔 대시보드 작업
        self.data_view = False  # v로 데이터 보기를 보고 있는지
        self.viewer = None  # 한 번 열면 남겨 두어 전체 판정 결과를 다시 쓴다
        self.quit = False

    # ---- 키 입력 ---------------------------------------------------------
    def on_key(self, ch):
        if self.help_open or ch == ord("?"):
            self.help_open = not self.help_open
            return
        if ch == ord("q"):
            self.quit = True
            return
        if self.mode == "tutorial":
            self.on_tutorial_key(ch)
            return
        if self.data_view:
            if self.viewer.on_key(ch, curses_keys()):
                self.data_view = False  # v나 Esc: 대시보드로
            return
        if ch == 27:  # 대시보드에서 Esc는 끝내기
            self.quit = True
        elif ch == ord("t"):
            self.enter_tutorial()
        elif ch == ord("v"):
            if self.viewer is None:
                self.viewer = vw.Viewer(self.path)
            self.data_view = True
        elif ch == ord("r") and (self.job is None or self.job.is_done()):
            self.viewer = None
            self.job = Job(self.path, self.threads)

    def on_tutorial_key(self, ch):
        """←/→ 또는 Enter로 이전/다음, 숫자 단계로, c 코드, x 직접 해 보기, t/Esc 대시보드로."""
        last = len(tv.STEPS)
        if ch in (27, ord("t")):
            self.leave_tutorial()
        elif ch in (10, 13, curses.KEY_ENTER, ord(" "), curses.KEY_RIGHT):
            if self.step >= last:
                self.leave_tutorial()  # 마지막 단계 다음은 대시보드
            else:
                self.go(self.step + 1)
        elif ch == curses.KEY_LEFT:
            self.go(max(0, self.step - 1))
        elif ch == ord("c") and self.step:
            self.detail = None if self.detail == "code" else "code"
        elif ch == ord("x") and self.has_try():
            self.detail = None if self.detail == "try" else "try"
        elif ord("0") <= ch <= ord("9"):
            self.on_digit(ch - ord("0"))

    def go(self, step):
        self.step = step
        self.detail = None

    def has_try(self):
        """지금 단계에 "직접 해 보기"가 있는지. 없으면 x를 숨긴다."""
        return 1 <= self.step <= len(tv.STEPS) and tv.STEPS[self.step - 1].python_mistake is not None

    def on_digit(self, d):
        """1~9는 바로 그 단계로. 1을 누르고 1초 안에 0~4를 누르면 10~14단계로."""
        last = len(tv.STEPS)
        if self.digit is not None:
            first, at = self.digit
            self.digit = None
            n = first * 10 + d
            if time.monotonic() - at < 1.0 and 10 <= n <= last:
                self.go(n)
                return
        if 1 <= d <= min(9, last):
            self.go(d)
        if d * 10 <= last:
            self.digit = (d, time.monotonic())

    def enter_tutorial(self):
        """대시보드에서 튜토리얼로. 대시보드 작업은 맡겨 두고(뒤에서 계속 돈다) 목차부터 연다."""
        self.saved_job, self.job = self.job, None
        self.mode = "tutorial"
        self.go(0)

    def leave_tutorial(self):
        """튜토리얼에서 대시보드로. 맡겨 둔 작업을 되찾고, 없으면(tutorial 명령으로 시작한 경우) 새로 돌린다."""
        self.job, self.saved_job = self.saved_job, None
        if self.job is None:
            self.job = Job(self.path, self.threads)
        self.mode = "run"
        self.detail = None

    # ---- 그리기 -----------------------------------------------------------
    def draw(self, scr):
        scr.erase()
        rows, cols = scr.getmaxyx()
        self.draw_title(scr, 0, cols)
        if self.help_open:
            self.draw_help(scr, cols)
            self.put(scr, rows - 1, 0, " 아무 키나 누르면 도움말을 닫습니다.")
        else:
            if self.mode == "tutorial":
                for panel in tv.layout(self.step, self.detail, 1, rows - 2, cols):
                    self.draw_panel(scr, panel)
            elif self.data_view:
                self.draw_data(scr, 1, rows - 2, cols)
            else:
                self.draw_dashboard(scr, cols)
            self.draw_menu(scr, rows - 1, cols)
        scr.refresh()

    def draw_dashboard(self, scr, cols):
        intro = intro_rows(cols)
        cyan = curses.color_pair(CYAN)
        self.box(scr, 1, 0, len(intro) + 2, cols, "이 앱이 하는 일", cyan)
        for i, (label, text) in enumerate(intro):
            self.put(scr, 2 + i, 1, label, cyan | curses.A_BOLD)
            self.put(scr, 2 + i, 11, text, 0, cols - 12)
        y = len(intro) + 3
        self.draw_counts(scr, y, 0, 7, cols)
        lines, color = self.compiler.status()
        attr = self.colors()[color]
        self.box(scr, y + 7, 0, 5, cols, "컴파일러 상태 (bacon)", attr)
        if len(lines) == 2:
            lines = [lines[0], *tv.word_wrap(lines[1], cols - 2)]
        for i, line in enumerate(lines[:3]):
            self.put(scr, y + 8 + i, 1, line, attr if i == 0 else 0, cols - 2)

    def put(self, scr, y, x, text, attr=0, cols=None):
        rows, max_cols = scr.getmaxyx()
        if y < 0 or y >= rows or x >= max_cols:
            return
        limit = max_cols - x if cols is None else min(cols, max_cols - x)
        if y == rows - 1:
            limit -= 1  # 오른쪽 아래 칸에 쓰면 curses가 오류를 낸다
        try:
            scr.addstr(y, x, clip(text, limit), attr)
        except curses.error:
            pass

    def box(self, scr, y, x, h, w, title, attr=0):
        if h < 2 or w < 2:
            return
        self.put(scr, y, x, "┌" + "─" * (w - 2) + "┐", attr)
        for i in range(1, h - 1):
            self.put(scr, y + i, x, "│", attr)
            self.put(scr, y + i, x + w - 1, "│", attr)
        self.put(scr, y + h - 1, x, "└" + "─" * (w - 2) + "┘", attr)
        self.put(scr, y, x + 1, f" {title} ", attr, w - 2)

    def draw_panel(self, scr, p):
        """tutorial_view가 계산한 칸 하나를 그린다."""
        colors = self.colors()
        self.box(scr, p.y, p.x, p.h, p.w, p.title, colors[p.color])
        for i, row in enumerate(p.rows[: p.h - 2]):
            x = p.x + 1
            for text, color in row:
                self.put(scr, p.y + 1 + i, x, text, colors[color], p.x + p.w - 1 - x)
                x += tv.width(text)

    def colors(self):
        return {
            "": 0,
            "cyan": curses.color_pair(CYAN),
            "green": curses.color_pair(GREEN),
            "yellow": curses.color_pair(YELLOW),
            "red": curses.color_pair(RED) | curses.A_BOLD,
            "magenta": curses.color_pair(MAGENTA),
            "blue": curses.color_pair(BLUE) | curses.A_BOLD,
            "gray": curses.color_pair(GRAY) | curses.A_DIM,
        }

    def draw_title(self, scr, y, cols):
        if self.data_view:
            view = "데이터 보기"
        elif self.mode == "tutorial":
            if 1 <= self.step <= len(tv.STEPS):
                view = f"튜토리얼 {self.step}/{len(tv.STEPS)} {tv.STEPS[self.step - 1].title}"
            else:
                view = "튜토리얼 목차"
        elif self.job is None:
            view = "대시보드"
        elif self.job.output is None:
            p = self.job.progress
            view = f"처리 중 {p.done() * 100 // p.total_lines}%" if p.total_lines else "파일 읽는 중"
        elif self.job.output[0] == "ok":
            view = f"완료 {comma(self.job.progress.done())}줄 {self.job.elapsed():.2f}초"
        else:
            view = f"실패: {self.job.output[1]}"
        self.put(scr, y, 0, " Python ", curses.color_pair(TITLE) | curses.A_BOLD)
        self.put(scr, y, 8, f" 청구 처리기  {view}  |  스레드 {self.threads}  |  {self.path}", curses.A_BOLD)

    def draw_counts(self, scr, y, x, h, w):
        self.box(scr, y, x, h, w, "상태별 건수와 지급 총액")
        p = self.job.progress if self.job else None
        rows = [
            ("지급", p.paid if p else 0, "건", GREEN),
            ("반려", p.rejected if p else 0, "건", YELLOW),
            ("정밀 심사", p.review if p else 0, "건", MAGENTA),
            ("오류", p.errors if p else 0, "건", RED),
            ("지급 총액", p.paid_total if p else 0, "원", CYAN),
        ]
        for i, (label, n, unit, color) in enumerate(rows):
            if i >= h - 2:
                break
            self.put(scr, y + 1 + i, x + 1, label + " " * (10 - width(label)), curses.color_pair(color), w - 2)
            self.put(scr, y + 1 + i, x + 11, f"{comma(n):>18}{unit}", 0, w - 12)

    def draw_guide(self, scr, y, h, cols, g):
        cyan = curses.color_pair(CYAN)
        self.box(scr, y, 0, h, cols, f"안내: {g.title}", cyan)
        rows = [("지금    ", g.now, CYAN), ("Python  ", g.python, BLUE), ("Rust    ", g.rust, RED)]
        yy = y + 1
        for label, text, color in rows:
            parts = tv.word_wrap(text, cols - 2 - 8) or [""]
            for j, part in enumerate(parts):
                if yy >= y + h - 1:
                    return
                if j == 0:
                    self.put(scr, yy, 1, label, curses.color_pair(color) | curses.A_BOLD)
                self.put(scr, yy, 9, part, 0, cols - 10)
                yy += 1

    def draw_data(self, scr, y, h, cols):
        """데이터 보기: 위 칸(걸러 보기, 판정 수), 표, 고른 줄. 내용은 viewer.py가 만든다."""
        v = self.viewer
        colors = self.colors()
        head_h, detail_h = 6, 5
        table_h = max(4, h - head_h - detail_h)
        self.box(scr, y, 0, head_h, cols, v.title())
        for i, row in enumerate(v.head_rows()[: head_h - 2]):
            x = 1
            for text, color in row:
                self.put(scr, y + 1 + i, x, text, colors[color], cols - 1 - x)
                x += width(text)
        ty = y + head_h
        self.box(scr, ty, 0, table_h, cols, "줄마다 판정 (parse_line + process_claim 결과)")
        for i, (text, color, chosen) in enumerate(v.table_rows(table_h - 3, cols - 2)):
            attr = colors[color] | (curses.A_REVERSE if chosen else 0)
            if i == 0:
                attr = colors["gray"] | curses.A_BOLD
            self.put(scr, ty + 1 + i, 1, text, attr, cols - 2)
        dy = ty + table_h
        self.box(scr, dy, 0, detail_h, cols, "고른 줄")
        yy = dy + 1
        for row in v.detail_rows():
            text = "".join(t for t, _ in row)
            for k, part in enumerate(wrap(text, cols - 2)):
                if yy >= dy + detail_h - 1:
                    break
                if k == 0 and len(row) > 1:  # 판정 줄: 판정 이름만 색을 입힌다
                    x = 1
                    for t, color in row:
                        self.put(scr, yy, x, t, colors[color] | (curses.A_BOLD if color else 0), cols - 1 - x)
                        x += width(t)
                else:
                    self.put(scr, yy, 1, part, 0, cols - 2)
                yy += 1

    def menu_items(self):
        if self.data_view:
            if self.viewer.goto is not None:
                items = [("숫자", "줄 번호"), ("Enter", "가기"), ("Esc", "취소")]
            else:
                items = [("↑/↓", "이동"), ("g", "줄 번호"), ("f", "걸러 보기"), ("c", "청구"), ("Esc", "대시보드")]
        elif self.mode == "tutorial":
            items = [("←/→", "이전/다음"), ("1~14", "단계")]
            if self.step:
                items.append(("c", "코드 닫기" if self.detail == "code" else "코드"))
            if self.has_try():
                items.append(("x", "직접 해 보기 닫기" if self.detail == "try" else "직접 해 보기"))
            items.append(("t/Esc", "대시보드"))
        else:
            items = [("t", "튜토리얼"), ("v", "데이터")]
        return items + [("?", "도움말"), ("q", "끝")]

    def draw_help(self, scr, cols):
        if self.mode == "tutorial":
            lines = [
                "← 이전 단계    → / Enter / Space 다음 단계    t / Esc 대시보드",
                "1~14 단계 선택 (두 자리 숫자는 1초 안에 이어서 누르세요.)",
                "c 청구 한 건과 두 언어의 코드    x Rust 컴파일 에러와 Python 실행 결과",
                "같은 키를 다시 누르면 설명만 남습니다. 단계를 옮겨도 설명부터 봅니다.",
            ]
        elif self.data_view:
            lines = [
                "↑/↓ 또는 k/j 한 줄    PgUp/PgDn 한 화면    Space 다음 화면    Home/End 처음과 끝",
                "g 줄 번호 입력    Enter 이동    Backspace 한 자리 지우기    Esc 입력 취소",
                "f 전체, 지급, 반려, 정밀 심사, 오류 순으로 봅니다. 전체에서 네 번 누르면 오류만 보입니다.",
                "c 청구 CLM00000009로 이동    v / Esc 대시보드",
            ]
        else:
            lines = [
                "t 튜토리얼    v 데이터 보기    r 처리 후 다시 실행    Esc 끝내기",
                "v를 누른 뒤 전체에서 f를 네 번 누르면 오류만 보입니다.",
                "bacon은 Rust 소스가 바뀌면 cargo check를 실행해 컴파일 오류를 찾습니다.",
            ]
            if self.job:
                rate = self.job.progress.done() / max(self.job.elapsed(), 1e-9)
                lines.append(f"파일 읽기 포함 초당 {comma(int(rate))}건")
            for i, guide in enumerate((DASH_READING, DASH_RUNNING, DASH_DONE)):
                self.draw_guide(scr, 8 + 7 * i, 7, cols, guide)
        self.box(scr, 1, 0, 7, cols, "도움말")
        for i, line in enumerate(lines + ["q 끝내기    ? 도움말"]):
            self.put(scr, i + 2, 1, line, 0, cols - 2)

    def menu_text(self):
        parts = [(" ", "gray")]
        for key, label in self.menu_items():
            parts.extend([(key, "key"), (f" {label}  ", "gray")])
        return parts

    def draw_menu(self, scr, y, cols):
        colors = {
            "gray": curses.color_pair(GRAY),
            "key": curses.color_pair(YELLOW) | curses.A_BOLD,
        }
        x = 0
        for text, color in self.menu_text():
            self.put(scr, y, x, text, colors[color])
            x += width(text)


def curses_keys():
    """데이터 보기가 쓰는 curses 키 번호. viewer.py는 curses를 몰라도 되게 여기서 넘긴다."""
    return {
        "up": curses.KEY_UP, "down": curses.KEY_DOWN, "ppage": curses.KEY_PPAGE, "npage": curses.KEY_NPAGE,
        "home": curses.KEY_HOME, "end": curses.KEY_END,
        "backspace": (curses.KEY_BACKSPACE, 127, 8), "enter": (10, 13, curses.KEY_ENTER),
    }


def intro_rows(cols):
    """"이 앱이 하는 일" 칸의 줄들: (꼬리표, 내용) 목록. 꼬리표(10칸) 뒤에 띄어쓰기 단위로 접는다."""
    rows = []
    for label, text in INTRO:
        for i, part in enumerate(tv.word_wrap(text, max(20, cols - 2 - 10))):
            rows.append((label if i == 0 else "", part))
    return rows


def _main(scr, app):
    curses.curs_set(0)
    curses.start_color()
    curses.use_default_colors()
    curses.init_pair(CYAN, curses.COLOR_CYAN, -1)
    curses.init_pair(GREEN, curses.COLOR_GREEN, -1)
    curses.init_pair(YELLOW, curses.COLOR_YELLOW, -1)
    curses.init_pair(MAGENTA, curses.COLOR_MAGENTA, -1)
    curses.init_pair(RED, curses.COLOR_RED, -1)
    curses.init_pair(BLUE, curses.COLOR_BLUE, -1)
    curses.init_pair(GRAY, curses.COLOR_WHITE, -1)
    curses.init_pair(TITLE, curses.COLOR_BLACK, curses.COLOR_YELLOW)
    curses.set_escdelay(25)  # Esc 한 번에 바로 반응하게 (기본은 1초 기다림)
    scr.timeout(50)
    while not app.quit:
        app.draw(scr)
        ch = scr.getch()
        if ch != -1:
            app.on_key(ch)


def run(mode, path, threads):
    locale.setlocale(locale.LC_ALL, "")  # 한글을 제대로 그리려면 필요하다
    app = App(mode, path, threads)
    if mode == "run":
        app.job = Job(path, threads)
    try:
        curses.wrapper(_main, app)
    except KeyboardInterrupt:
        pass
    return 0
