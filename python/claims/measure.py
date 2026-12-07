"""bench 모드의 자체 측정: 최대 메모리. (07장)"""

import sys


def max_rss_bytes():
    """프로세스가 지금까지 쓴 최대 RSS(바이트). 읽지 못하면 None."""
    try:
        import resource  # Unix에만 있는 표준 모듈
    except ImportError:
        return None
    raw = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    # macOS는 바이트, Linux는 킬로바이트 단위로 돌려준다.
    return raw if sys.platform == "darwin" else raw * 1024
