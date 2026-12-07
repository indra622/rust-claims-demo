"""보험 청구 CSV 생성기 (Python 표준 라이브러리만 사용).

같은 --seed와 --count를 주면 언제나 같은 파일이 나온다.
깨진 줄을 일부러 조금(기본 0.1%) 섞어서 오류 처리를 연습할 수 있게 한다.

사용 예:
    python3 -I data/gen.py                         # 1,000,000건 -> data/claims.csv
    python3 -I data/gen.py --count 1000 --out data/small.csv
"""

import argparse
import datetime
import random
import sys

HEADER = "claim_id,product,amount,received_date,docs"

# (상품 이름, 비율, 금액 중앙값(원)). 금액은 로그정규분포로 뽑는다.
PRODUCTS = [
    ("실손", 50, 300_000),
    ("자동차", 25, 3_000_000),
    ("상해", 15, 1_000_000),
    ("화재", 10, 5_000_000),
]
# (서류 상태, 비율)
DOCS = [("완료", 85), ("누락", 8), ("보완중", 7)]

START = datetime.date(2026, 1, 1)
MAX_AMOUNT = 9_999_999_999  # 100억 원 미만으로 자른다


def weighted(rng, table):
    names = [row[0] for row in table]
    weights = [row[1] for row in table]
    return rng.choices(names, weights=weights)[0]


def good_row(rng, i):
    name = weighted(rng, PRODUCTS)
    median = next(m for n, _, m in PRODUCTS if n == name)
    amount = int(rng.lognormvariate(0.0, 1.0) * median) // 10 * 10
    amount = max(10, min(amount, MAX_AMOUNT))
    day = START + datetime.timedelta(days=rng.randrange(334))
    docs = weighted(rng, DOCS)
    return [f"CLM{i:08d}", name, str(amount), day.isoformat(), docs]


def break_row(rng, fields):
    """정상 줄 하나를 여러 방식으로 망가뜨린다."""
    kind = rng.randrange(7)
    if kind == 0:  # 필드 하나 빠짐
        return ",".join(fields[:4])
    if kind == 1:  # 금액에 글자
        fields[2] = "약" + fields[2]
    elif kind == 2:  # 음수 금액
        fields[2] = "-" + fields[2]
    elif kind == 3:  # 천 단위 쉼표가 들어가 필드 수가 늘어남
        fields[2] = f"{int(fields[2]):,}"
    elif kind == 4:  # 없는 날짜
        fields[3] = "2026-13-45"
    elif kind == 5:  # 모르는 상품
        fields[1] = "생명"
    else:  # 빈 줄
        return ""
    return ",".join(fields)


def main(argv=None):
    parser = argparse.ArgumentParser(description="보험 청구 CSV 생성기")
    parser.add_argument("--count", type=int, default=1_000_000, help="데이터 줄 수 (머리줄 제외)")
    parser.add_argument("--seed", type=int, default=42, help="난수 시드")
    parser.add_argument("--broken", type=float, default=0.001, help="깨진 줄 비율")
    parser.add_argument("--out", default="data/claims.csv", help="출력 파일")
    args = parser.parse_args(argv)

    rng = random.Random(args.seed)
    broken = 0
    with open(args.out, "w", encoding="utf-8", newline="") as f:
        f.write(HEADER + "\n")
        for i in range(1, args.count + 1):
            fields = good_row(rng, i)
            if rng.random() < args.broken:
                f.write(break_row(rng, fields) + "\n")
                broken += 1
            else:
                f.write(",".join(fields) + "\n")
    print(f"{args.out}: {args.count:,}줄 (깨진 줄 {broken:,}개), 시드 {args.seed}", file=sys.stderr)


if __name__ == "__main__":
    main()
