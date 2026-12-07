#!/bin/sh
# demo/start.sh의 오른쪽 아래 칸에 처음 보여 줄 안내.
CSV=${DEMO_CSV:-data/claims.csv}
cat <<TEXT
[조작용 셸] 여기서 장면을 켜고 끕니다. 위 칸의 bacon이 바뀐 파일을 보고 다시 검사합니다.

  python3 -I demo/toggle.py 1 on    장면 1 이중 지급   -> E0382
  python3 -I demo/toggle.py 2 on    장면 2 보류 상태   -> E0004 (두 곳)
  python3 -I demo/toggle.py 4 on    장면 4 데이터 경쟁 -> E0499
  python3 -I demo/toggle.py 1 off   되돌리기 (2, 4도 같음)
  python3 -I demo/toggle.py status  지금 상태

  Python 쪽:  python3 -I python/app.py bench ${CSV} --demo double-pay
  튜토리얼:  왼쪽 앱에서 t. ←/→ 넘기기, 숫자 키로 바로 가기, x 직접 해 보기
  데이터 보기: 왼쪽 앱에서 v. g 9804 Enter(깨진 줄), f 걸러 보기, c CLM00000009, Esc 돌아가기
  속도 측정:  왼쪽 앱에서 b (hyperfine: 실행 시간 재는 도구). Tab: 화면 바꾸기
  Python 판:  python3 -I python/app.py run ${CSV}  (여기서도 t 튜토리얼, v 데이터 보기)
  hyperfine 직접: hyperfine --warmup 1 --runs 5 'python3 -I python/app.py bench ${CSV} --threads 8'
TEXT
