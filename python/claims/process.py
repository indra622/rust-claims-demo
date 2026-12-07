"""청구를 심사하고 결과를 센다. (03장부터)"""

from dataclasses import dataclass, field

from .model import Approve, Claim, Payment, Reject, review
from .parse import KINDS, ParseError, parse_line


@dataclass
class Tally:
    lines: int = 0
    paid: int = 0
    paid_total: int = 0
    rejected: int = 0
    errors: list = field(default_factory=lambda: [0] * KINDS)

    def error_total(self) -> int:
        return sum(self.errors)

    def record_payment(self, payment: Payment):
        self.paid += 1
        self.paid_total += payment.amount


def process_claim(claim: Claim, tally: Tally):
    # Python 3.10부터 있는 match 문. Rust의 match와 모양은 비슷하지만
    # 빠진 경우가 있어도 아무 경고 없이 지나간다.
    match review(claim):
        case Approve(approved):
            payment = approved.pay()
            tally.record_payment(payment)
        case Reject():
            tally.rejected += 1


def process_lines(lines, first_line_no, tally, recent, keep):
    """여러 줄을 차례로 처리한다. 최근 오류 메시지는 recent에 최대 keep개까지 남긴다."""
    for i, line in enumerate(lines):
        tally.lines += 1
        try:
            claim = parse_line(line)
        except ParseError as e:
            tally.errors[e.kind] += 1
            if keep > 0:
                if len(recent) == keep:
                    recent.pop(0)
                recent.append(f"{first_line_no + i}번 줄: {e.message}")
            continue
        process_claim(claim, tally)
