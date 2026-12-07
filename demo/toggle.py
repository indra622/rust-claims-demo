"""장면 1, 2, 4의 "주석 한 줄"을 켜고 끈다. 표준 라이브러리만 쓴다.

사용:
    python3 -I demo/toggle.py 1 on      # 장면 1 줄의 주석을 푼다 -> bacon에 E0382
    python3 -I demo/toggle.py 1 off     # 다시 주석으로 -> 에러 사라짐
    python3 -I demo/toggle.py status    # 세 장면의 현재 상태

편집기에서 해당 줄 맨 앞의 `// `를 직접 지우고 저장해도 된다. 이 스크립트는 그 일을 대신하고,
저장한 뒤 bacon에 "다시 검사" 신호(bacon --send rerun)를 보내 기다리는 시간을 없앤다.
"""

import os
import shutil
import subprocess
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "rust", "src")
SCENES = {
    "1": ("process.rs", "[장면 1] 이 줄의 주석을 풀면"),
    "2": ("model.rs", "[장면 2] 이 줄의 주석을 풀면"),
    "4": ("lib.rs", "[장면 4] 이 줄의 주석을 풀면"),
}


def find(scene):
    name, marker = SCENES[scene]
    path = os.path.join(ROOT, name)
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    hits = [i for i, line in enumerate(lines) if marker in line]
    if len(hits) != 1:
        raise SystemExit(f"장면 {scene}: 표시 줄을 {len(hits)}개 찾음 ({name}). 1개여야 함")
    return path, lines, hits[0]


def is_on(line):
    return not line.lstrip().startswith("//")


def set_state(scene, on):
    path, lines, i = find(scene)
    line = lines[i]
    indent = line[: len(line) - len(line.lstrip())]
    body = line.lstrip()
    if on and not is_on(line):
        lines[i] = indent + body[3:] if body.startswith("// ") else indent + body[2:]
    elif not on and is_on(line):
        lines[i] = indent + "// " + body
    # 임시 파일에 쓰고 이름을 바꿔 덮는다(많은 편집기의 저장 방식).
    # 이 컴퓨터의 bacon 3.26은 같은 파일을 제자리에서 고치는 저장을 자주 놓쳤다. docs/presenting.md의 "bacon 주의" 참고.
    tmp = path + ".toggle-tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))
    os.replace(tmp, path)
    print(f"장면 {scene}: {'켜짐' if on else '꺼짐'} ({os.path.basename(path)} {i + 1}번 줄)")
    poke_bacon()


def poke_bacon():
    """bacon이 떠 있으면 바로 다시 검사하라고 알린다(bacon.toml의 listen = true).

    파일 감시만으로도 대개 몇 초 안에 다시 검사하지만, 이 컴퓨터에서는 가끔 놓쳤다.
    bacon이 없거나 꺼져 있으면 아무 일도 하지 않는다.
    """
    rust_dir = os.path.dirname(ROOT)
    if shutil.which("bacon") and os.path.exists(os.path.join(rust_dir, ".bacon.socket")):
        subprocess.run(["bacon", "--send", "rerun"], cwd=rust_dir, capture_output=True)


def main(argv):
    if argv == ["status"]:
        for scene in SCENES:
            path, lines, i = find(scene)
            print(f"장면 {scene}: {'켜짐' if is_on(lines[i]) else '꺼짐'} ({os.path.basename(path)} {i + 1}번 줄)")
        return 0
    if len(argv) == 2 and argv[0] in SCENES and argv[1] in ("on", "off"):
        set_state(argv[0], argv[1] == "on")
        return 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
