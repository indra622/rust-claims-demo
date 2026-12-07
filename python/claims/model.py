"""청구 한 건을 표현한다. (01장)

Rust의 enum과 struct에 대응하도록 Enum과 dataclass를 쓴다.
차이: 타입 표시(type hint)는 실행할 때 검사되지 않는다.
Claim(amount="12만원")처럼 잘못 넣어도 만들어진다.
"""

from dataclasses import dataclass
from enum import Enum


class Product(Enum):
    MEDICAL = "실손"
    AUTO = "자동차"
    ACCIDENT = "상해"
    FIRE = "화재"


class Docs(Enum):
    COMPLETE = "완료"
    MISSING = "누락"
    PENDING = "보완중"


@dataclass
class Claim:
    claim_id: str
    product: Product
    amount: int  # 원 단위 정수. float을 쓰면 합계에 오차가 생길 수 있다.
    received: str  # 접수일 "YYYY-MM-DD"
    docs: Docs


# ---------------------------------------------------------------------------
# 03장: 상태 전이. 접수(Claim) -> 심사(review) -> 승인(ApprovedClaim) -> 지급(Payment)
# ---------------------------------------------------------------------------


@dataclass
class Payment:
    claim_id: str
    amount: int


class ApprovedClaim:
    """심사를 통과한 청구. 밑줄(_claim)은 "건드리지 말라"는 약속일 뿐 막지는 않는다."""

    def __init__(self, claim: Claim):
        self._claim = claim

    @property
    def claim(self) -> Claim:
        return self._claim

    def pay(self) -> Payment:
        # 두 번 불러도 아무도 막지 않는다. 막으려면 "이미 지급함" 표시를 직접 두고 검사해야 한다.
        return Payment(self._claim.claim_id, self._claim.amount)


# 심사 결과. Rust의 enum Verdict에 대응하는 작은 클래스들.
@dataclass
class Approve:
    approved: ApprovedClaim


@dataclass
class Reject:
    claim: Claim


def review(claim: Claim):
    """심사. 넘겨준 claim은 호출한 쪽에서도 계속 쓸 수 있다(이동이 없다)."""
    if claim.docs is Docs.MISSING:
        return Reject(claim)
    return Approve(ApprovedClaim(claim))
