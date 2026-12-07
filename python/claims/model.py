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
