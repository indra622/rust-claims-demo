"""라이브 데모 장면용 스위치. `--demo 이름`으로 켠다. 대본은 demo/ 폴더에 있다.

Rust 판은 같은 실수를 cargo feature(`--features demo-...`)로 켜며, 그쪽은 컴파일 오류가 난다.
Python은 같은 실수가 그대로 실행된다.
"""

NAMES = {
    "double-pay": "장면 1: 알림이 실패하면 같은 승인서로 다시 지급",
    "race": "장면 4: 잠금 없이 공유 총액 고치기 (읽기와 쓰기 사이에 감사 로그 기록)",
    "race-plain": "장면 4 비교: 잠금 없이 공유 총액 고치기 (+= 한 줄, 감사 로그 없음)",
    "hold": "장면 2: 서류 보완중인 청구를 \"보류\" 상태로 (처리하는 match는 그대로)",
}

ENABLED = set()


def enabled(name):
    return name in ENABLED
