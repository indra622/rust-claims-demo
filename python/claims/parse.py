"""CSV 한 줄을 Claim으로 바꾼다. 실패하면 ParseError 예외를 던진다. (02장)

검사 순서(Rust 판과 같아야 오류 종류별 건수가 맞는다):
필드 수 -> 청구번호 -> 상품 -> 금액 -> 접수일 -> 서류 상태
"""

from .model import Claim, Docs, Product

KIND_NAMES = ["field_count", "empty_id", "product", "amount", "date", "docs"]
KINDS = len(KIND_NAMES)

_PRODUCTS = {p.value: p for p in Product}
_DOCS = {d.value: d for d in Docs}


# [튜토리얼 10 시작]
class ParseError(Exception):
    """줄이 깨진 이유. kind는 KIND_NAMES의 칸 번호."""

    def __init__(self, kind: int, message: str):
        super().__init__(message)
        self.kind = kind
        self.message = message  # str(e)도 이 문장이 된다(Exception이 기본 문자열 모양을 정함)
# [튜토리얼 10 끝]


# [튜토리얼 07 시작]
def parse_line(line: str) -> Claim:
    fields = line.split(",")  # 조각 5개: 모두 새 문자열 객체
    if len(fields) != 5:
        raise ParseError(0, f"필드가 {len(fields)}개 (5개여야 함)")
    claim_id, product_text, amount_text, date_text, docs_text = fields
    # [튜토리얼 07 끝]
    if not claim_id:
        raise ParseError(1, "청구번호가 비었음")
    # [튜토리얼 09 시작]
    product = _PRODUCTS.get(product_text)
    if product is None:
        raise ParseError(2, f'모르는 상품 "{product_text}"')
    amount = parse_amount(amount_text)
    if not is_date(date_text):
        raise ParseError(4, f'날짜 형식이 아님 "{date_text}"')
    docs = _DOCS.get(docs_text)
    if docs is None:
        raise ParseError(5, f'모르는 서류 상태 "{docs_text}"')
    # [튜토리얼 09 끝]
    # [튜토리얼 07 시작]
    return Claim(claim_id, product, amount, date_text, docs)
    # [튜토리얼 07 끝]


def parse_amount(text: str) -> int:
    # str.isdigit()은 "²", "١" 같은 유니코드 숫자도 참으로 본다. ASCII만 허용하려고 isascii()를 같이 쓴다.
    if not (0 < len(text) <= 12 and text.isascii() and text.isdigit()):
        raise ParseError(3, f'금액이 0 이상 정수가 아님 "{text}"')
    return int(text)


def is_date(text: str) -> bool:
    if len(text) != 10 or text[4] != "-" or text[7] != "-":
        return False
    digits = text[:4] + text[5:7] + text[8:]
    if not (digits.isascii() and digits.isdigit()):
        return False
    month, day = int(text[5:7]), int(text[8:])
    return 1 <= month <= 12 and 1 <= day <= 31


def data_lines(text: str) -> list[str]:
    """파일 내용을 데이터 줄 목록으로 나눈다. 첫 줄(머리줄)은 뺀다.

    str.splitlines()는 \\x1c, \\u2028 같은 문자에서도 줄을 나눠서 Rust의 split('\\n')과 결과가 달라질 수 있다.
    그래서 '\\n'으로만 나눈다.
    """
    if text.endswith("\n"):
        text = text[:-1]
    return [line.removesuffix("\r") for line in text.split("\n")[1:]]


def read_text(path: str) -> str:
    # newline=""로 열어야 Python이 줄바꿈 문자를 몰래 바꾸지 않는다.
    with open(path, encoding="utf-8", newline="") as f:
        return f.read()
