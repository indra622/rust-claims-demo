#!/bin/sh
# 오른쪽 칸이 닫히면 이 칸에서 시작한 bacon만 함께 끝낸다.
if command -v bacon >/dev/null 2>&1; then
  (cd rust && exec bacon --headless) </dev/null >/dev/null 2>&1 &
  watcher=$!
  trap 'kill "$watcher" 2>/dev/null; wait "$watcher" 2>/dev/null' EXIT
  trap 'exit' HUP TERM
else
  echo "bacon이 없어 장면을 바꿔도 컴파일 결과가 갱신되지 않습니다."
fi

cat <<TEXT
[조작용 셸] 왼쪽 앱의 컴파일러 상태를 보세요.

  python3 -I demo/toggle.py 1 on    이중 지급   E0382
  python3 -I demo/toggle.py 2 on    보류 상태   E0004
  python3 -I demo/toggle.py 4 on    데이터 경쟁 E0499

  python3 -I demo/toggle.py 1 off   끄기 (2, 4도 같음)
  python3 -I demo/toggle.py status  지금 상태

Python에서 같은 실수를 해 봅니다.
  python3 -I python/app.py bench "\$DEMO_CSV" --demo double-pay
  python3 -I python/app.py bench "\$DEMO_CSV" --demo hold

왼쪽 앱에서 t 튜토리얼  v 데이터  b 속도  ? 도움말
TEXT
"${SHELL:-sh}"
