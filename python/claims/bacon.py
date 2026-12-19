"""Rust 컴파일러 상태. rust/bacon.toml의 탭 구분 형식을 읽는다."""

import re
import socket
import time
from pathlib import Path


def diagnostics(text):
    # 항목마다 첫 위치만 표시한다. 에러 코드가 마지막 항목에만 붙기도 한다.
    items, codes = {}, {}
    single = None
    for line in text.splitlines():
        fields = line.split("\t", 6)
        if len(fields) < 6:
            continue
        index, kind, path, row, col, message = fields[:6]
        context = fields[6] if len(fields) > 6 else ""
        if match := re.search(r"--explain (E[0-9]{4})", context):
            codes[message] = match[1]
            if "For more information about this error, try" in context:
                single = match[1]
        path = re.sub(r"^.*/src/", "src/", path)
        items.setdefault(index, (kind, f"{path}:{row}:{col}", message))
    for kind, location, message in items.values():
        code = codes.get(message) or (single if kind == "error" else None)
        yield f"{kind} {code or '-'} {location} {message}"


class Compiler:
    def __init__(self):
        self.checked = 0
        self.running = False

    def status(self, path=Path("rust/.bacon-locations")):
        try:
            age = max(0, int(time.time() - path.stat().st_mtime))
            lines = list(diagnostics(path.read_text(encoding="utf-8")))
        except (OSError, UnicodeError):
            return ["검사 결과가 없습니다. sh demo/start.sh로 발표 화면을 열면 여기에 결과가 나옵니다."], "gray"
        if time.monotonic() - self.checked >= 1:
            self.checked = time.monotonic()
            try:
                with socket.socket(socket.AF_UNIX) as sock:
                    sock.settimeout(0.05)
                    sock.connect(str(path.with_name(".bacon.socket")))
                self.running = True
            except OSError:
                self.running = False
        when = f"{age}초 전 검사" if self.running else f"bacon 꺼짐, {age}초 전 마지막 검사 결과"
        errors = sum(line.startswith("error ") for line in lines)
        summary = f"에러 {errors}개, 경고 {len(lines) - errors}개 ({when})"
        if not lines:
            return [summary + ". 컴파일 통과."], "green"
        return [summary, *lines], "red" if errors else "yellow"
