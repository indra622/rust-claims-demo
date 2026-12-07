"""[장면 4] 잠금 없이 공유 총액을 여러 스레드가 고치는 잘못된 코드.

정상 코드(parallel.py)는 스레드마다 자기 집계표를 쓰고 끝에 합친다.
이 파일은 일부러 모든 스레드가 장부(Ledger) 하나의 총액을 잠금 없이 고친다.

재현에 대해 정직하게 적어 둔다 (이 컴퓨터, Python 3.14.6 GIL 빌드에서 확인):
- `ledger.paid_total += amount` 한 줄만으로는 결과가 틀어지는 것을 관찰하지 못했다.
  GIL 빌드에서 스레드 전환은 주로 함수 호출, 반복문 되돌아가기 같은 정해진 지점에서 일어나는데,
  이 한 줄은 읽기와 쓰기 사이에 그런 지점이 없기 때문이다. 그래도 "안전하다"는 보장은 아니다.
- 읽기와 쓰기 사이에 감사 로그 기록(Python 함수 호출) 같은 현실적인 작업이 끼면 결과가 틀어진다.
  얼마나 틀어지는지는 실행마다 다르다.
"""

import threading

from .model import Approve, review
from .parse import ParseError, parse_line


class Ledger:
    def __init__(self):
        self.paid_total = 0


class AuditLog:
    def __init__(self):
        self.lines = []

    def record(self, claim_id, amount):
        self.lines.append(f"{claim_id} 지급 {amount}원")


def racy_paid_total(lines, threads, with_audit=True):
    """모든 스레드가 같은 장부를 잠금 없이 고친다. 돌려주는 값: (장부 총액, 감사 로그 줄 수)."""
    ledger, audit = Ledger(), AuditLog()
    threads = max(1, threads)
    size = max(1, -(-len(lines) // threads))
    chunks = [lines[i:i + size] for i in range(0, len(lines), size)]

    def work(chunk):
        for line in chunk:
            try:
                claim = parse_line(line)
            except ParseError:
                continue
            match review(claim):
                case Approve(approved):
                    payment = approved.pay()
                    if with_audit:
                        current = ledger.paid_total  # 1. 총액 읽기
                        audit.record(payment.claim_id, payment.amount)  # 2. 감사 로그 기록
                        ledger.paid_total = current + payment.amount  # 3. 총액 쓰기
                    else:
                        ledger.paid_total += payment.amount

    workers = [threading.Thread(target=work, args=(c,)) for c in chunks]
    for w in workers:
        w.start()
    for w in workers:
        w.join()
    return ledger.paid_total, len(audit.lines)
