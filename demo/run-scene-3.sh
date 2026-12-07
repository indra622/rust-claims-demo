#!/bin/sh
# 장면 3: 스레드 1, 4, 8개로 두 구현의 bench를 한 번씩 돌려 처리 시간만 보여 준다.
# 사용: sh demo/run-scene-3.sh [csv] [Rust 실행 파일]
set -eu
CSV=${1:-data/claims.csv}
BIN=${2:-${CARGO_TARGET_DIR:-rust/target}/release/claims}
for n in 1 4 8; do
  printf 'Rust   스레드 %s: ' "$n"
  "$BIN" bench "$CSV" --threads "$n" | grep '^시간'
done
for n in 1 4 8; do
  printf 'Python 스레드 %s: ' "$n"
  python3 -I python/app.py bench "$CSV" --threads "$n" | grep '^시간'
done
