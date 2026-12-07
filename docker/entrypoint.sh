#!/bin/sh
# 컨테이너 진입점. 첫 낱말로 무엇을 띄울지 고르고, 나머지는 앱에 그대로 넘긴다.
#   rust [옵션]      Rust 판 대시보드 (기본)
#   python [옵션]    Python 판 대시보드
#   tutorial [옵션]  Rust 판 튜토리얼부터
#   bench [옵션]     화면 없이 두 구현의 결과와 측정값 (RESULT 줄이 같으면 결과가 같음)
#   그 밖의 명령     그대로 실행 (예: sh, python3 -I data/gen.py --count 1000)
set -e
cd /app
CSV=data/claims.csv
RUST=rust/target/release/claims

if [ ! -f "$CSV" ]; then
    python3 -I data/gen.py
fi

need_tty() {
    if [ ! -t 0 ] || [ ! -t 1 ]; then
        echo "화면(TUI)을 띄우려면 터미널이 필요합니다. docker run에 -it를 붙여 주세요." >&2
        echo "예: docker run -it --rm rust-claims-demo $1" >&2
        exit 2
    fi
}

cmd=${1:-rust}
[ $# -gt 0 ] && shift
case "$cmd" in
    rust)
        need_tty rust
        exec "$RUST" run "$CSV" "$@" ;;
    python)
        need_tty python
        exec python3 -I python/app.py run "$CSV" "$@" ;;
    tutorial)
        need_tty tutorial
        exec "$RUST" tutorial "$CSV" "$@" ;;
    bench)
        echo "== Rust"
        "$RUST" bench "$CSV" "$@"
        echo "== Python"
        python3 -I python/app.py bench "$CSV" "$@" ;;
    *)
        exec "$cmd" "$@" ;;
esac
