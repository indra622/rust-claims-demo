"""튜토리얼: Rust 개념 14단계. (Rust 판 rust/src/tutorial.rs와 같은 일을 한다)

- 단계 내용(제목, 설명, 직접 해 보기)은 concepts/steps.txt에서 읽는다. 두 앱이 같은 파일을 쓴다.
- 코드 조각은 실제 소스의 표시 주석 "[튜토리얼 NN 시작]" ~ "[튜토리얼 NN 끝]" 사이를 그대로 보여 준다.
  그래서 소스를 고치면 화면의 코드도 같이 바뀐다.
- "청구 한 건 따라가기"는 시드 42 데이터 10번 줄 청구 하나를 실제 함수에 넣어 나온 값을 보여 준다.
"""

import os
from dataclasses import dataclass, field

from . import comma
from .model import Approve, Escalate, Payment, Reject, review
from .parallel import Progress, merge, run_parallel
from .parse import _PRODUCTS, ParseError, data_lines, parse_line
from .process import Tally, process_lines

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))

TRACKED_ID = "CLM00000009"
TRACKED = "CLM00000009,실손,185300,2026-03-25,완료"  # 시드 42 데이터 10번 줄
BROKEN_LINE_NO = 9804
BROKEN = "CLM00009803,상해,약216220,2026-01-18,완료"  # 시드 42 데이터 9804번 줄 (금액 앞에 "약")

LEVELS = {
    "1주차": "스터디 1주차에 배운 것",
    "3주차": "스터디 3주차에 배운 것",
    "4주차": "스터디 4주차에 배운 것",
    "배운것": "스터디 2주차까지 배운 것",
    "일부": "2주차에 일부 배움 + 미리보기",
    "미리보기": "앞으로 배울 것 미리보기",
}

RUST_SOURCES = [
    "rust/src/model.rs",
    "rust/src/parse.rs",
    "rust/src/process.rs",
    "rust/src/parallel.rs",
    "rust/src/tui.rs",
]
PYTHON_SOURCES = [
    "python/claims/model.py",
    "python/claims/parse.py",
    "python/claims/process.py",
    "python/claims/parallel.py",
    "python/claims/tui.py",
]


@dataclass
class Mistake:
    kind: str  # "patch"(한 줄 바꾸기) 또는 "feature"(cargo feature 켜기)
    path: str = ""
    old: str = ""
    new: str = ""
    feature: str = ""


WHEN = ["컴파일 때", "실행 중 오류", "모른 채 지나감", "해당 없음"]  # 실수를 언제 알게 되나


@dataclass
class Contrast:
    when: str  # 언제 알게 되나 (WHEN 중 하나)
    who: str  # 누가 막아 주나 (비면 해당 없음)
    text: str

    @staticmethod
    def parse(value):
        parts = [p.strip() for p in value.split(" | ")]
        if len(parts) != 3:
            raise ValueError(f"steps.txt 대비 형식이 틀림(언제 | 누가 | 문장): {value}")
        return Contrast(*parts)

    def line(self):
        """화면에 보이는 한 줄: (컴파일 때, 컴파일러) 문장"""
        return f"({self.when}) {self.text}" if not self.who else f"({self.when}, {self.who}) {self.text}"


@dataclass
class Pair:
    """코드 나란히 보기의 짝. 각 쪽은 그 단계 코드 조각에서 딱 한 줄에 들어 있는 글자. None이면 그쪽은 없음("-")."""

    rust: str
    python: str
    highlight: bool

    @staticmethod
    def parse(value, highlight):
        parts = [p.strip() for p in value.split(" | ")]
        if len(parts) != 2:
            raise ValueError(f"steps.txt 짝/차이 형식이 틀림(Rust | Python): {value}")
        rust, python = [None if p == "-" else p for p in parts]
        return Pair(rust, python, highlight)


@dataclass
class Step:
    number: str  # "01".."14"
    title: str
    level: str
    explain: list = field(default_factory=list)
    rust_vs: "Contrast" = None  # 같은 실수를 Rust에서 하면
    python_vs: "Contrast" = None  # 같은 실수를 Python에서 하면
    note: str = ""  # Python에서 이 실수를 일부 막는 수단 (없으면 빈 문자열)
    pairs: list = field(default_factory=list)  # 코드 나란히 보기에서 같은 높이에 둘 줄 (Pair)
    rust_mistake: Mistake = None
    python_mistake: str = None  # 저장소 기준 경로
    loose: bool = False  # 실행마다 숫자가 달라짐


def load_steps(root=ROOT):
    with open(os.path.join(root, "concepts", "steps.txt"), encoding="utf-8") as f:
        return parse_steps(f.read())


def parse_steps(text):
    steps = []
    for raw in text.split("\n"):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("== "):
            number, title = [part.strip() for part in line[3:].split("|", 1)]
            steps.append(Step(number, title, ""))
            continue
        key, value = [part.strip() for part in line.split(":", 1)]
        step = steps[-1]
        if key == "배움":
            step.level = value
        elif key == "설명":
            step.explain.append(value)
        elif key == "러스트대비":
            step.rust_vs = Contrast.parse(value)
        elif key == "파이썬대비":
            step.python_vs = Contrast.parse(value)
        elif key == "보완":
            step.note = value
        elif key in ("짝", "차이"):
            step.pairs.append(Pair.parse(value, key == "차이"))
        elif key == "러스트실수":
            parts = [p.strip() for p in value.split(" | ")]  # 코드 속 |n| 와 헷갈리지 않게 앞뒤 공백까지 본다
            if parts[0] == "기능":
                step.rust_mistake = Mistake("feature", feature=parts[1])
            else:
                step.rust_mistake = Mistake("patch", path=parts[1], old=parts[2], new=parts[3])
        elif key == "파이썬실수":
            step.python_mistake = value
        elif key == "비교":
            step.loose = value == "숫자무시"
        else:
            raise ValueError(f"steps.txt: 모르는 열쇠 {key}")
    return steps


# ---- 코드 조각 -------------------------------------------------------------


@dataclass
class Region:
    path: str  # 저장소 기준 경로
    start: int  # 첫 코드 줄 번호 (1부터)
    lines: list  # 들여쓰기를 공통만큼 걷어 낸 줄들


def marker(number, which):
    return f"[튜토리얼 {number} {which}]"


def regions_in(path, text, number):
    """한 파일에서 그 단계의 표시 구간을 모두 찾는다. 구간 안의 다른 단계 표시 줄은 뺀다."""
    out, current, start = [], None, 0
    for i, line in enumerate(text.split("\n")):
        if marker(number, "시작") in line:
            current, start = [], i + 2
        elif marker(number, "끝") in line:
            if current is None:
                raise ValueError(f"{path}:{i + 1}: 시작 없이 끝 표시")
            out.append(Region(path, start, dedent(current)))
            current = None
        elif current is not None and "[튜토리얼 " in line:
            raise ValueError(f"{path}:{i + 1}: 구간 안에 다른 표시가 있음")
        elif current is not None:
            current.append(line)
    if current is not None:
        raise ValueError(f"{path}: {number} 끝 표시가 없음")
    return out


def dedent(lines):
    indents = [len(x) - len(x.lstrip()) for x in lines if x.strip()]
    cut = min(indents) if indents else 0
    return [x[cut:] for x in lines]


def snippet(number, language, root=ROOT):
    sources = RUST_SOURCES if language == "rust" else PYTHON_SOURCES
    out = []
    for path in sources:
        with open(os.path.join(root, path), encoding="utf-8") as f:
            out.extend(regions_in(path, f.read(), number))
    return out


def region_label(regions):
    """화면 제목용: rust/src/model.rs:80-88 (여러 파일이면 첫 구간 다음에 '외 N곳')."""
    if not regions:
        return "(조각 없음)"
    first = regions[0]
    label = f"{first.path}:{first.start}-{first.start + len(first.lines) - 1}"
    return label if len(regions) == 1 else f"{label} 외 {len(regions) - 1}곳"


def items(regions):
    """코드 칸의 줄 목록: ("gap", "경로:줄") 또는 ("code", 줄 번호, 코드)."""
    out = []
    for k, r in enumerate(regions):
        if k > 0:
            out.append(("gap", f"{r.path}:{r.start}"))
        out += [("code", r.start + j, line) for j, line in enumerate(r.lines)]
    return out


def _find_one(lines, probe):
    hits = [i for i, it in enumerate(lines) if it[0] == "code" and probe in it[2]]
    if len(hits) != 1:
        raise ValueError(f"'{probe}'가 든 줄이 {len(hits)}개 (1개여야 함)")
    return hits[0]


def anchors(step, root=ROOT):
    """짝을 줄 자리로 바꾼다: [(Rust 자리, Python 자리, 강조)]. 두 쪽 다 있는 짝은 위에서 아래 순서여야 한다."""
    rust = items(snippet(step.number, "rust", root))
    python = items(snippet(step.number, "python", root))
    out, last_r, last_p = [], -1, -1
    for pair in step.pairs:
        r = None if pair.rust is None else _find_one(rust, pair.rust)
        p = None if pair.python is None else _find_one(python, pair.python)
        if r is not None and p is not None:
            if r <= last_r or p <= last_p:
                raise ValueError(f"{step.number}단계: 짝 '{pair.rust}'의 순서가 앞 짝보다 위")
            last_r, last_p = r, p
        out.append((r, p, pair.highlight))
    return out


def tryit_text(number, which, root=ROOT):
    """저장된 직접 해 보기 결과. which는 "rust" 또는 "python"."""
    path = os.path.join(root, "concepts", "tryit", f"{number}-{which}.txt")
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        return None


def mistake_lines(step, root=ROOT):
    """Python 실수 파일에서 "# ←" 표시가 붙은 줄(실수한 줄)만 뽑는다."""
    if not step.python_mistake:
        return []
    with open(os.path.join(root, step.python_mistake), encoding="utf-8") as f:
        return [line.strip() for line in f.read().split("\n") if "# ←" in line]


def sample_text(root=ROOT):
    with open(os.path.join(root, "concepts", "sample.csv"), encoding="utf-8", newline="") as f:
        return f.read()


# ---- 청구 한 건 따라가기 (Python 판의 실제 값) --------------------------------


def track(number):
    """그 단계에서 따라가는 청구(CLM00000009)가 어떻게 바뀌는지, 실제 함수를 불러 나온 값."""
    claim = parse_line(TRACKED)
    if number == "01":
        tally = Tally()
        before = tally.paid_total
        tally.record_payment(Payment(claim.claim_id, claim.amount))
        return [
            f"line = {TRACKED!r}  (str)",
            f"claim = parse_line(line) -> claim.amount = {claim.amount} ({type(claim.amount).__name__})",
            f"tally = Tally() -> tally.paid_total = {before}",
            f"tally.record_payment(...) 뒤 tally.paid_total = {tally.paid_total} (같은 이름, 안의 값이 바뀜)",
        ]
    if number == "02":
        return [
            f"claim_id={claim.claim_id!r}  product=Product.{claim.product.name} ({claim.product.value!r})",
            f"amount={claim.amount}  received={claim.received!r}  docs=Docs.{claim.docs.name} ({claim.docs.value!r})",
            f"type(claim) = {type(claim).__name__}, type(claim.docs) = {type(claim.docs).__name__}",
        ]
    if number == "03":
        out = []
        for line_no, line in [(10, TRACKED), (9, "CLM00000008,실손,155530,2026-02-10,누락")]:
            c = parse_line(line)
            match review(c):
                case Approve():
                    arm = "case Approve -> 지급"
                case Reject():
                    arm = "case Reject -> 반려"
                case Escalate():
                    arm = "case Escalate -> 정밀 심사"
                case _:
                    arm = "어느 case에도 안 맞음"
            out.append(f"{line_no}번 줄 {c.claim_id} 서류 {c.docs.value}: review() -> {arm}")
        return out
    if number == "04":
        verdict = review(claim)
        payment = verdict.approved.pay()
        again = verdict.approved.pay()
        return [
            f"verdict = review(claim) -> {type(verdict).__name__}(ApprovedClaim)",
            f"payment = approved.pay() -> {payment}",
            f"approved는 그대로 남아 또 부를 수 있음: approved.pay() -> {again}",
        ]
    if number == "05":
        payment = review(claim).approved.pay()
        copied = payment.claim_id[:]  # str은 바꿀 수 없어서 [:]도 같은 객체를 돌려준다
        return [
            f"payment.amount = {payment.amount} (int, 바꿀 수 없는 값이라 함께 가리켜도 안전)",
            f"payment.claim_id is claim.claim_id -> {payment.claim_id is claim.claim_id} (복사 없이 같은 객체)",
            f"claim_id[:] is claim_id -> {copied is payment.claim_id} (str은 복사본을 만들 필요가 없음)",
        ]
    if number == "06":
        tally = Tally()
        payment = review(claim).approved.pay()
        tally.record_payment(payment)
        total = Tally()
        merge(total, tally)
        return [
            f"tally.record_payment(payment) -> paid {tally.paid}, paid_total {tally.paid_total:,}",
            f"payment는 그대로: {payment}",
            f"merge(total, tally) -> total.paid_total {total.paid_total:,}, tally.paid_total {tally.paid_total:,}",
        ]
    if number == "07":
        fields = TRACKED.split(",")
        return [
            f"line.split(',') -> {fields}",
            f"fields[2] = {fields[2]!r}: line과 따로 있는 새 str 객체",
            f"claim.claim_id == fields[0] -> {claim.claim_id == fields[0]}",
        ]
    if number == "08":
        text = sample_text()
        lines = data_lines(text)
        size = len(text.encode("utf-8"))
        del text
        return [
            f"text = concepts/sample.csv 내용 ({size}바이트, 머리줄 + 12줄)",
            f"lines = data_lines(text) -> {len(lines)}줄, lines[8] = {lines[8]!r}",
            "del text 뒤에도 lines[8]을 그대로 씀 (Python은 가리키는 이름이 있으면 객체를 남겨 둠)",
        ]
    if number == "09":
        try:
            parse_line(BROKEN)
            broken = "통과(이상함)"
        except ParseError as e:
            broken = f"ParseError 예외: {e}"
        return [
            f"parse_line(10번 줄) -> Claim({claim.claim_id}, ...)",
            f"parse_line({BROKEN_LINE_NO}번 줄) -> {broken}",
            f"_PRODUCTS.get('실손') -> Product.{_PRODUCTS.get('실손').name}, _PRODUCTS.get('생명') -> {_PRODUCTS.get('생명')}",
        ]
    if number == "10":
        try:
            parse_line(BROKEN)
            e = None
        except ParseError as err:
            e = err
        payment = review(claim).approved.pay()
        return [
            f"f\"{{payment}}\" -> {payment}",
            f"f\"{BROKEN_LINE_NO}번 줄: {{e}}\" -> {BROKEN_LINE_NO}번 줄: {e}",
            f"recent[-2:] (어떤 원소 목록이든) -> {[1, 2, 3][-2:]}, {['가', '나', '다'][-2:]}",
        ]
    if number == "11":
        tally = Tally()
        process_lines([TRACKED, BROKEN], 10, tally, [], 5)
        return [
            f"process_lines([10번 줄, {BROKEN_LINE_NO}번 줄]) -> errors {tally.errors}",
            f"error_total() = sum(errors) = {tally.error_total()}",
            f"result_line() -> {tally.result_line()}",
        ]
    if number == "12":
        lines = data_lines(sample_text())
        result = run_parallel(lines, 2)
        chunk = -(-len(lines) // 2)
        who = lines.index(TRACKED) // chunk + 1
        return [
            f"run_parallel(sample 12줄, 스레드 2) -> 스레드별 줄 수 {result.per_thread}",
            f"{TRACKED_ID}(lines[{lines.index(TRACKED)}])은 스레드 #{who}가 처리",
            f"합친 지급 총액 {comma(result.tally.paid_total)}원 (185,300원 포함). results[index]에 각자 씀",
        ]
    if number == "13":
        progress = Progress(1)
        with progress.lock:
            inside = progress.lock.locked()
            progress.recent.append(f"{TRACKED_ID} 처리")
        after = progress.lock.locked()
        return [
            f"with progress.lock: 안에서 lock.locked() -> {inside}",
            f"with 블록을 벗어난 뒤 lock.locked() -> {after} (with가 풀어 줌)",
            f"progress.recent -> {list(progress.recent)}",
        ]
    if number == "14":
        tests_dir = os.path.join(ROOT, "python", "tests")
        count = 0
        for name in sorted(os.listdir(tests_dir)):
            if name.startswith("test_") and name.endswith(".py"):
                with open(os.path.join(tests_dir, name), encoding="utf-8") as f:
                    count += sum(1 for line in f if line.strip().startswith("def test_"))
        verdict = review(claim)
        return [
            f"review(claim) -> {type(verdict).__name__}: 승인서는 심사에서 나옴 (밖에서 만드는 것도 막지는 않음)",
            f"python/tests/ 의 테스트 함수 {count}개: python3 -I -m unittest discover -s python/tests -t python",
        ]
    return []
