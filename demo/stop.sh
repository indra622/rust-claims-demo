#!/bin/sh
# demo/start.sh로 띄운 발표 화면(tmux 세션)을 닫는다.
# 사용: ./demo/stop.sh        (SESSION 환경 변수로 세션 이름을 바꿀 수 있음, 기본 claims-demo)
set -eu
SESSION=${SESSION:-claims-demo}
if tmux has-session -t "$SESSION" 2>/dev/null; then
  tmux kill-session -t "$SESSION"
  echo "발표 화면 ${SESSION}을 닫았습니다."
else
  echo "떠 있는 발표 화면 ${SESSION}이 없습니다."
fi
