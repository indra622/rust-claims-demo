#!/bin/sh
# 왼쪽에는 앱, 오른쪽에는 장면을 조작할 셸을 띄운다.
# 사용: sh demo/start.sh [-r] [csv]     (기본 data/claims.csv, 없으면 만든다)
#       -r: 이미 떠 있는 세션을 닫고 새로 띄움 (코드를 고친 뒤 다시 볼 때). 없으면 기존 세션에 붙음
#       끝내기: ./demo/stop.sh
# 환경 변수: THREADS(기본 8), SESSION(기본 claims-demo), CARGO_TARGET_DIR,
#            MEASURE_OUT (앱에서 b로 잰 hyperfine 결과 폴더, 기본: 임시 폴더 아래 claims-measure),
#            NO_ATTACH=1 (띄우기만 하고 붙지 않음: 자동 검사용), COLS/ROWS (붙지 않을 때 창 크기, 기본 160x45)
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
RESTART=0
case "${1:-}" in
  -r|--restart) RESTART=1; shift ;;
esac
CSV=${1:-data/claims.csv}
THREADS=${THREADS:-8}
SESSION=${SESSION:-claims-demo}
TARGET=${CARGO_TARGET_DIR:-$ROOT/rust/target}
case "$TARGET" in
  /*) ;;
  *) TARGET=$ROOT/$TARGET ;;
esac
BIN=$TARGET/release/claims
MEASURE_OUT=${MEASURE_OUT:-${TMPDIR:-/tmp}/claims-measure}

for tool in tmux cargo python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "${tool}이 필요합니다." >&2; exit 1; }
done
PREVIOUS=
if tmux has-session -t "=$SESSION" 2>/dev/null; then
  if [ "$RESTART" = 1 ]; then
    PREVIOUS=$(tmux display-message -p -t "=$SESSION:" '#{session_id}')
  elif [ "${NO_ATTACH:-0}" = 1 ]; then
    echo "tmux 세션 ${SESSION}이 이미 있습니다. 새로 띄우려면: ./demo/start.sh -r" >&2
    exit 1
  else
    echo "이미 떠 있는 세션 ${SESSION}에 붙습니다. 새로 띄우려면: ./demo/start.sh -r"
    exec tmux attach -t "=$SESSION"
  fi
fi

if [ ! -f "$CSV" ]; then
  echo "${CSV}이 없어 만듭니다 (시드 42, 100만 건)."
  python3 -I data/gen.py --out "$CSV"
fi

echo "Rust를 미리 빌드하고 검사합니다. bacon의 첫 검사가 라이브러리(crate) 컴파일로 오래 걸리지 않게 하려는 것입니다."
(cd rust && CARGO_TARGET_DIR="$TARGET" cargo build --release -q && CARGO_TARGET_DIR="$TARGET" cargo check -q)
[ -x "$BIN" ] || { echo "실행 파일을 찾지 못했습니다: $BIN" >&2; exit 1; }
rm -f rust/.bacon-locations

if [ -n "$PREVIOUS" ]; then
  [ "$(tmux display-message -p -t "=$SESSION:" '#{session_id}')" = "$PREVIOUS" ] || {
    echo "빌드 중 발표 세션이 바뀌어 재시작을 중단합니다." >&2
    exit 1
  }
  tmux kill-session -t "$PREVIOUS"
fi

# tmux 서버가 이미 떠 있으면 새 칸은 이 셸의 환경 변수를 물려받지 않는다. 그래서 env로 직접 넘긴다.
tmux new-session -d -s "$SESSION" -x "${COLS:-160}" -y "${ROWS:-45}" -c "$ROOT" \
  env CARGO_TARGET_DIR="$TARGET" sh -c '"$@"; exec "${SHELL:-sh}"' sh \
  "$BIN" run "$CSV" --threads "$THREADS" --measure-out "$MEASURE_OUT"
tmux split-window -dh -t "=$SESSION:" -l 40% -c "$ROOT" \
  env CARGO_TARGET_DIR="$TARGET" DEMO_CSV="$CSV" sh demo/panel-help.sh

if [ "${NO_ATTACH:-0}" = 1 ]; then
  echo "발표 화면을 띄웠습니다. 보려면: tmux attach -t ${SESSION}"
else
  tmux attach -t "=$SESSION"
fi
