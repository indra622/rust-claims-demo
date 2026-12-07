"""터미널 대시보드(run)와 튜토리얼 모드(tutorial). 표준 라이브러리 curses만 쓴다. (06장)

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
from .guide import INTRO, OUTRO, STEPS
from .model import Approve, Escalate, Reject, review
from .parallel import Progress, run_parallel
from .parse import KIND_NAMES, KINDS, ParseError, data_lines, parse_line, read_text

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

    def __init__(self, path, text, threads):
        self.progress = Progress(threads)
        self.started = time.perf_counter()
        self.output = None  # ("ok", ParallelResult, 초) 또는 ("err", 메시지)
        self.finished_after = None
        self.thread = threading.Thread(target=self._work, args=(path, text, threads), daemon=True)
        self.thread.start()

    def _work(self, path, text, threads):
        try:
            if text is None:
                text = read_text(path)
            lines = data_lines(text)
            t0 = time.perf_counter()
            result = run_parallel(lines, threads, self.progress)
            self.output = ("ok", result, time.perf_counter() - t0)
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
        self.step = 0  # 0 = 시작 화면, 1..5 = 단계, 6 = 끝
        self.text = None
        self.job = None
        self.work_title = "작업 내용"
        self.work_lines = []
        self.saved_job = None  # 대시보드에서 t로 튜토리얼에 들어갈 때 맡겨 둔 대시보드 작업
        self.quit = False

    # ---- 키 입력 ---------------------------------------------------------
    def on_key(self, ch):
        # q는 어디서나 끝내기. Esc(27)는 튜토리얼 중이면 대시보드로, 아니면 끝내기.
        if ch == ord("q"):
            self.quit = True
            return
        if ch == 27:
            if self.mode == "tutorial":
                self.leave_tutorial()
            else:
                self.quit = True
            return
        if ch == ord("t"):
            if self.mode == "run":
                self.enter_tutorial()
            else:
                self.leave_tutorial()
            return
        job_done = self.job is None or self.job.is_done()
        if self.mode == "run":
            if ch == ord("r") and job_done:
                self.job = Job(self.path, None, self.threads)
        else:
            is_next = ch in (10, 13, curses.KEY_ENTER, ord(" "), curses.KEY_RIGHT)
            if is_next and job_done and self.step < 6:
                self.step += 1
                self.enter_step()

    def enter_tutorial(self):
        """대시보드에서 튜토리얼로. 대시보드 작업은 맡겨 두고 시작 화면(0단계)부터 연다."""
        self.saved_job, self.job = self.job, None
        self.mode = "tutorial"
        self.step = 0
        self.text = None
        self.work_title = "작업 내용"
        self.work_lines = []

    def leave_tutorial(self):
        """튜토리얼에서 대시보드로. 맡겨 둔 작업을 되찾고, 없으면(tutorial 명령으로 시작한 경우) 새로 돌린다."""
        self.job, self.saved_job = self.saved_job, None
        if self.job is None:
            self.job = Job(self.path, None, self.threads)
        self.mode = "run"
        self.text = None
        self.work_title = "최근 오류"
        self.work_lines = []

    # ---- 튜토리얼 단계: 들어갈 때 그 기능을 실제로 실행한다 ------------------
    def enter_step(self):
        if self.step == 1:
            self.step_read()
        elif self.step == 2:
            self.step_transitions()
        elif self.step == 3:
            self.step_errors()
        elif self.step == 4:
            self.work_title = "최근 오류 (처리 중에 들어오는 대로)"
            self.work_lines = []
            self.job = Job(self.path, self.text, self.threads)
        elif self.step == 5:
            self.step_summary()
        else:
            self.work_title = "끝"
            self.work_lines = ["t나 Esc를 누르면 대시보드로 돌아갑니다. q를 누르면 끝납니다."]

    def step_read(self):
        self.work_title = "1. 데이터 읽기: 결과"
        t0 = time.perf_counter()
        try:
            text = read_text(self.path)
        except OSError as e:
            self.work_lines = [f"읽기 실패: {e}", "q로 끝내고 경로를 확인하세요."]
            return
        lines = data_lines(text)
        secs = time.perf_counter() - t0
        size = len(text.encode("utf-8"))
        self.work_lines = [
            f"파일: {self.path} ({comma(size)} 바이트)",
            f"데이터 줄: {comma(len(lines))}개 (머리줄 제외), 읽고 나누는 데 {secs:.3f}초",
            "앞쪽 세 줄:",
        ] + [f"  {line}" for line in lines[:3]]
        self.text = text

    def step_transitions(self):
        self.work_title = "2. 상태 전이: 앞쪽 청구 몇 건"
        self.work_lines = []
        if self.text is None:
            return
        paid = rejected = escalated = 0
        for line in data_lines(self.text):
            try:
                claim = parse_line(line)
            except ParseError:
                continue
            label = f"{claim.claim_id} {claim.product.value} {comma(claim.amount)}원 서류 {claim.docs.value}"
            want, outcome = False, ""
            match review(claim):
                case Approve(approved):
                    payment = approved.pay()
                    paid += 1
                    want, outcome = paid <= 3, f"지급 (영수증 {comma(payment.amount)}원)"
                case Reject():
                    rejected += 1
                    want, outcome = rejected <= 2, "반려 (서류 누락)"
                case Escalate():
                    escalated += 1
                    want, outcome = escalated <= 2, "정밀 심사 (기준 금액 초과)"
            if want:
                self.work_lines.append(f"{label}  -> 심사 -> {outcome}")
            if paid >= 3 and rejected >= 2 and escalated >= 2:
                break

    def step_errors(self):
        self.work_title = "3. 오류 처리: 깨진 줄"
        self.work_lines = []
        if self.text is None:
            return
        lines = data_lines(self.text)
        kinds = [0] * KINDS
        first = []
        for i, line in enumerate(lines):
            try:
                parse_line(line)
            except ParseError as e:
                kinds[e.kind] += 1
                if len(first) < 5:
                    first.append(f"  {i + 2}번 줄: {e.message}")
        by_kind = ", ".join(f"{KIND_NAMES[k]} {comma(n)}" for k, n in enumerate(kinds))
        self.work_lines = [
            f"깨진 줄 {comma(sum(kinds))}개 / 전체 {comma(len(lines))}줄",
            f"종류별: {by_kind}",
            "처음 다섯 개:",
        ] + first

    def step_summary(self):
        self.work_title = "5. 집계: 최종 결과"
        if self.job is None or self.job.output is None or self.job.output[0] != "ok":
            self.work_lines = ["4단계 결과가 없습니다."]
            return
        result = self.job.output[1]
        t = result.tally
        parts = " + ".join(comma(n) for n in result.per_thread)
        self.work_lines = [
            f"스레드별 줄 수: {parts} -> 합계 {comma(t.lines)}",
            f"지급 {comma(t.paid)} + 반려 {comma(t.rejected)} + 정밀 심사 {comma(t.review)} "
            f"+ 오류 {comma(t.error_total())} = {comma(t.accounted())}",
            f"합계 확인: {'맞음' if t.accounted() == t.lines else '안 맞음!'}",
            f"지급 총액: {comma(t.paid_total)}원",
            t.result_line(),
        ]

    def guide(self):
        if self.mode == "tutorial":
            if self.step == 0:
                return INTRO
            if self.step <= 5:
                return STEPS[self.step - 1]
            return OUTRO
        if self.job is not None and self.job.is_done():
            return STEPS[4]
        if self.job is not None and self.job.progress.total_lines > 0:
            return STEPS[3]
        return STEPS[0]

    # ---- 그리기 -----------------------------------------------------------
    def draw(self, scr):
        scr.erase()
        rows, cols = scr.getmaxyx()
        guide_h, middle_h, gauge_h = 7, 8, 3
        work_h = max(4, rows - 1 - gauge_h - middle_h - guide_h - 1)
        y = 0
        self.draw_title(scr, y, cols)
        y += 1
        self.draw_gauge(scr, y, cols)
        y += gauge_h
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

    def draw_title(self, scr, y, cols):
        # 지금 화면 이름을 경로보다 앞에 둔다. 경로가 길면 오른쪽이 잘리기 때문이다.
        if self.mode == "tutorial":
            if self.step == 0:
                view = "튜토리얼 시작"
            elif self.step <= 5:
                view = f"튜토리얼 {self.step}/5 {STEPS[self.step - 1].title}"
            else:
                view = "튜토리얼 끝"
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
        self.box(scr, y, 0, h, cols, self.work_title)
        showing_job = self.mode == "run" or self.step == 4
        if self.job is not None and showing_job:
            with self.job.progress.lock:
                lines = list(self.job.progress.recent)
        else:
            lines = self.work_lines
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

    def menu_items(self):
        """지금 화면에서 쓸 수 있는 키 목록: (키, 긴 설명, 짧은 설명). Python 판에는 속도 측정 화면이 없다."""
        job_done = self.job is None or self.job.is_done()
        items = []
        if self.mode == "run":
            if job_done:
                items.append(("r", "다시 실행", "다시"))
            items.append(("t", "튜토리얼", "튜토리얼"))
            items.append(("q/Esc", "끝내기", "끝"))
        else:
            if job_done and self.step < 6:
                items.append(("Enter", "다음 단계", "다음"))
            items.append(("t/Esc", "대시보드로", "대시보드"))
            items.append(("q", "끝내기", "끝"))
        return items

    def menu_text(self, cols):
        """키 안내 줄을 (글자, 색 이름) 조각 목록으로. 폭이 모자라면 짧은 설명을 쓴다."""
        busy = not (self.job is None or self.job.is_done())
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
        app.work_title = "최근 오류"
        app.job = Job(path, None, threads)
    try:
        curses.wrapper(_main, app)
    except KeyboardInterrupt:
        pass
    return 0
