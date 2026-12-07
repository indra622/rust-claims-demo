"""Python 판 실행 진입점.

python3 -I 로 실행해도 claims 패키지를 찾도록 이 파일이 있는 폴더를 sys.path 앞에 넣는다.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from claims import comma  # noqa: E402
from claims.model import Claim, Docs, Product  # noqa: E402


def main():
    # 01장: 아직 파일을 읽지 않는다. 청구 한 건을 손으로 만들어 출력해 본다.
    claim = Claim("CLM00000001", Product.MEDICAL, 120_000, "2026-03-02", Docs.COMPLETE)
    print(f"{claim.claim_id} | {claim.product.value} | {comma(claim.amount)}원 | "
          f"{claim.received} | 서류 {claim.docs.value}")


if __name__ == "__main__":
    main()
