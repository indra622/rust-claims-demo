"""청구를 심사하고 결과를 센다. (03장부터)"""

from dataclasses import dataclass, field

from . import demo
from .model import Approve, Claim, Escalate, Payment, Reject, review
from .parse import KINDS, ParseError, parse_line


@dataclass
class Tally:
    lines: int = 0
    paid: int = 0
    paid_total: int = 0
    rejected: int = 0
    review: int = 0  # 04장: 정밀 심사
    errors: list = field(default_factory=lambda: [0] * KINDS)

    # [튜토리얼 11 시작]
    def error_total(self) -> int:
        return sum(self.errors)

    def accounted(self) -> int:
        """지급 + 반려 + 정밀 심사 + 오류. 전체 줄 수와 같아야 한다."""
        return self.paid + self.rejected + self.review + self.error_total()

    def result_line(self) -> str:
        """두 구현을 비교하기 위한 한 줄 요약."""
        errors = "/".join(str(n) for n in self.errors)
        return (f"RESULT lines={self.lines} paid={self.paid} paid_total={self.paid_total} "
                f"rejected={self.rejected} review={self.review} errors={errors}")
    # [튜토리얼 11 끝]

    def record_payment(self, payment: Payment):
        self.paid += 1
        self.paid_total += payment.amount


def notify(payment: Payment) -> bool:
    """지급 알림 발송(흉내). 청구번호가 7로 끝나면 실패한 것으로 친다."""
    return not payment.claim_id.endswith("7")


def process_claim(claim: Claim, tally: Tally):
    # Python 3.10부터 있는 match 문. Rust의 match와 모양은 비슷하지만
    # 빠진 경우가 있어도 아무 경고 없이 지나간다.
    # [튜토리얼 03 시작]
    match review(claim):
        case Approve(approved):
            payment = approved.pay()
            tally.record_payment(payment)
            # [튜토리얼 03 끝]

            # [장면 1] 알림이 실패하면 지급을 "다시 시도"하는 실수. --demo double-pay로 켠다.
            # Python은 아무 오류 없이 실행되고, 총액이 틀어진다.
            if demo.enabled("double-pay") and not notify(payment):
                again = approved.pay()  # 같은 승인서로 또 지급
                tally.record_payment(again)
        # [튜토리얼 03 시작]
        case Reject():
            tally.rejected += 1
        case Escalate():
            tally.review += 1
        # [튜토리얼 03 끝]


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
                recent.append(f"{first_line_no + i}번 줄: {e}")
            continue
        process_claim(claim, tally)
