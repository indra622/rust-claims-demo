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

from . import comma
from . import tutorial_view as tv
from . import viewer as vw
from .guide import DASH_DONE, DASH_READING, DASH_RUNNING, INTRO
from .parallel import Progress, run_parallel
from .parse import data_lines, read_text

# 색 번호
CYAN, GREEN, YELLOW, MAGENTA, RED, BLUE, GRAY, TITLE, BAR = range(1, 10)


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
        except OSError as e:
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
        self.show_try = False  # x를 눌러 "직접 해 보기"를 보고 있는지
        self.digit = None  # (방금 누른 숫자, 시각). 1초 안에 숫자를 더 누르면 10~14단계로
        self.job = None
        self.saved_job = None  # 대시보드에서 t로 튜토리얼에 들어갈 때 맡겨 둔 대시보드 작업
        self.data_view = False  # v로 데이터 보기를 보고 있는지
        self.viewer = None  # 한 번 열면 남겨 두어 전체 판정 결과를 다시 쓴다
        self.quit = False

    # ---- 키 입력 ---------------------------------------------------------
    def on_key(self, ch):
        # q는 어디서나 끝내기.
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
            self.job = Job(self.path, self.threads)

    def on_tutorial_key(self, ch):
        """←/→ 또는 Enter로 이전/다음, 숫자 단계로, x 직접 해 보기, t/Esc 대시보드로."""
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
        elif ch == ord("x") and self.has_try():
            self.show_try = not self.show_try
        elif ord("0") <= ch <= ord("9"):
            self.on_digit(ch - ord("0"))

    def go(self, step):
        self.step = step
        self.show_try = False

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
        self.show_try = False

    def guide(self):
        if self.job is not None and self.job.is_done():
            return DASH_DONE
        if self.job is not None and self.job.progress.total_lines > 0:
            return DASH_RUNNING
        return DASH_READING

    # ---- 그리기 -----------------------------------------------------------
    def draw(self, scr):
        scr.erase()
        rows, cols = scr.getmaxyx()
        if self.mode == "tutorial":
            self.draw_title(scr, 0, cols)
            for panel in tv.layout(self.step, self.show_try, 1, rows - 2, cols):
                self.draw_panel(scr, panel)
            self.draw_help(scr, rows - 1, cols)
            scr.refresh()
            return
        if self.data_view:
            self.draw_title(scr, 0, cols)
            self.draw_data(scr, 1, rows - 2, cols)
            self.draw_help(scr, rows - 1, cols)
            scr.refresh()
            return
        guide_h, middle_h, gauge_h = 7, 8, 3
        # 세로 40줄 이상이면 "이 앱이 하는 일" 칸. 최근 오류 칸(5줄 + 테두리)은 남긴다.
        intro = intro_rows(cols) if rows >= 40 else []
        intro_h = min(len(intro) + 2, rows - 1 - gauge_h - middle_h - guide_h - 1 - 7) if intro else 0
        intro_h = intro_h if intro_h > 2 else 0
        work_h = max(4, rows - 1 - gauge_h - middle_h - guide_h - 1 - intro_h)
        y = 0
        self.draw_title(scr, y, cols)
        y += 1
        self.draw_gauge(scr, y, cols)
        y += gauge_h
        if intro_h:
            cyan = curses.color_pair(CYAN)
            self.box(scr, y, 0, intro_h, cols, "이 앱이 하는 일", cyan)
            for i, (label, text) in enumerate(intro[: intro_h - 2]):
                self.put(scr, y + 1 + i, 1, label, cyan | curses.A_BOLD)
                self.put(scr, y + 1 + i, 11, text, 0, cols - 12)
            y += intro_h
        left_w = cols * 42 // 100
        self.draw_counts(scr, y, 0, middle_h, left_w)
        self.draw_threads(scr, y, left_w, middle_h, cols - left_w)
        y += middle_h
        self.draw_work(scr, y, work_h, cols)
        y += work_h
        self.draw_guide(scr, y, guide_h, cols)
        y += guide_h
        self.draw_help(scr, y, cols)
        scr.refresh()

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
        # 지금 화면 이름을 경로보다 앞에 둔다. 경로가 길면 오른쪽이 잘리기 때문이다.
        if self.data_view:
            view = "데이터 보기"
        elif self.mode == "tutorial":
            if 1 <= self.step <= len(tv.STEPS):
                view = f"튜토리얼 {self.step}/{len(tv.STEPS)} {tv.STEPS[self.step - 1].title}"
            else:
                view = "튜토리얼 목차"
        else:
            view = "대시보드"
        text = f" Python 청구 처리기 [{view}] | {self.path} | 스레드 {self.threads}"
        text = clip(text, cols)
        self.put(scr, y, 0, text + " " * (cols - width(text)), curses.color_pair(TITLE) | curses.A_BOLD)

    def draw_gauge(self, scr, y, cols):
        self.box(scr, y, 0, 3, cols, "진행")
        inner = cols - 2
        if self.job is None:
            ratio, label = 0.0, "아직 시작 전"
        else:
            p = self.job.progress
            total, done, secs = p.total_lines, p.done(), self.job.elapsed()
            rate = done / secs if secs > 0 else 0
            ratio = done / total if total else 0.0
            if self.job.output is None:
                state = "파일 읽는 중" if total == 0 else "처리 중"
            elif self.job.output[0] == "ok":
                state = "완료"
            else:
                state = f"실패: {self.job.output[1]}"
            label = f"{state} {comma(done)}/{comma(total)}줄  초당 {comma(int(rate))}건  경과 {secs:.2f}초"
        label = clip(label, inner)
        pad = (inner - width(label)) // 2
        self.put(scr, y + 1, 1, " " * pad + label + " " * (inner - pad - width(label)))
        filled = int(min(1.0, ratio) * inner)
        if filled > 0:
            try:
                scr.chgat(y + 1, 1, filled, curses.color_pair(BAR))
            except curses.error:
                pass

    def draw_counts(self, scr, y, x, h, w):
        self.box(scr, y, x, h, w, "상태별 건수")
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

    def draw_threads(self, scr, y, x, h, w):
        self.box(scr, y, x, h, w, "스레드별 처리량")
        if self.job is None:
            return
        p = self.job.progress
        expected = max(1, -(-p.total_lines // max(1, len(p.per_thread))))
        bar_w = max(4, w - 2 - 16)
        rows = h - 2
        counts = list(p.per_thread)
        for i, done in enumerate(counts[:rows]):
            if i == rows - 1 and len(counts) > rows:
                self.put(scr, y + 1 + i, x + 1, f"... 외 {len(counts) - rows + 1}개 스레드")
                break
            filled = min(bar_w, round(done / expected * bar_w))
            yy = y + 1 + i
            self.put(scr, yy, x + 1, f"#{i + 1:<2} ")
            self.put(scr, yy, x + 5, "█" * filled, curses.color_pair(GREEN))
            self.put(scr, yy, x + 5 + filled, "░" * (bar_w - filled), curses.color_pair(GRAY))
            self.put(scr, yy, x + 5 + bar_w, f" {comma(done):>9}", 0, w - 6 - bar_w)

    def draw_work(self, scr, y, h, cols):
        self.box(scr, y, 0, h, cols, "최근 오류")
        lines = []
        if self.job is not None:
            with self.job.progress.lock:
                lines = list(self.job.progress.recent)
        for i, line in enumerate(lines[: h - 2]):
            self.put(scr, y + 1 + i, 1, line, 0, cols - 2)

    def draw_guide(self, scr, y, h, cols):
        g = self.guide()
        cyan = curses.color_pair(CYAN)
        self.box(scr, y, 0, h, cols, f"안내: {g.title}", cyan)
        rows = [("지금    ", g.now, CYAN), ("Python  ", g.python, BLUE), ("Rust    ", g.rust, RED)]
        yy = y + 1
        for label, text, color in rows:
            parts = wrap(text, cols - 2 - 8) or [""]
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
        """지금 화면에서 쓸 수 있는 키 목록: (키, 긴 설명, 짧은 설명). Python 판에는 속도 측정 화면이 없다."""
        job_done = self.job is None or self.job.is_done()
        items = []
        if self.data_view:
            if self.viewer.goto is not None:
                return [("숫자", "줄 번호", "번호"), ("Enter", "가기", "가기"), ("Esc", "그만", "그만")]
            return [("↑/↓ PgUp/PgDn", "이동", "이동"), ("g", "줄 번호로", "줄"), ("f", "걸러 보기", "거르기"),
                    ("c", "튜토리얼 청구", "청구"), ("Esc", "대시보드", "뒤로"), ("q", "끝내기", "끝")]
        if self.mode == "run":
            if job_done:
                items.append(("r", "다시 실행", "다시"))
            items.append(("v", "데이터 보기", "데이터"))
            items.append(("t", "튜토리얼", "튜토리얼"))
            items.append(("q/Esc", "끝내기", "끝"))
        else:
            if self.has_try():
                items.append(("x", "코드로 돌아가기" if self.show_try else "직접 해 보기", "코드" if self.show_try else "해 보기"))
            items.append(("←/→ 또는 Enter", "이전/다음", "이전/다음"))
            items.append(("1~14", "단계로", "단계"))
            items.append(("t/Esc", "대시보드로", "대시보드"))
            items.append(("q", "끝내기", "끝"))
        return items

    def menu_text(self, cols):
        """키 안내 줄을 (글자, 색 이름) 조각 목록으로. 폭이 모자라면 짧은 설명을 쓴다."""
        busy = self.mode == "run" and not self.data_view and not (self.job is None or self.job.is_done())
        for short in (False, True):
            parts = [(" ", "gray")]
            if busy:
                parts.append(("처리 중... ", "yellow"))
            for i, (key, long, brief) in enumerate(self.menu_items()):
                if i:
                    parts.append((" | ", "gray"))
                parts.append((key, "key"))
                parts.append((" " + (brief if short else long), "gray"))
            if sum(width(t) for t, _ in parts) <= cols - 1:
                break
        return parts

    def draw_help(self, scr, y, cols):
        colors = {
            "gray": curses.color_pair(GRAY),
            "yellow": curses.color_pair(YELLOW),
            "key": curses.color_pair(YELLOW) | curses.A_BOLD,
        }
        x = 0
        for text, color in self.menu_text(cols):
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
    curses.init_pair(TITLE, curses.COLOR_BLACK, curses.COLOR_CYAN)
    curses.init_pair(BAR, curses.COLOR_BLACK, curses.COLOR_GREEN)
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
