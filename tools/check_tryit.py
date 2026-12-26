"""튜토리얼 "직접 해 보기"(x 키)의 저장된 결과가 지금 코드에서도 정말 나오는지 확인한다. 표준 라이브러리만 쓴다.

사용:
    python3 -I tools/check_tryit.py            # 확인만 (다르면 종료 코드 1)
    python3 -I tools/check_tryit.py --update   # 저장된 결과를 지금 결과로 다시 쓴다
    python3 -I tools/check_tryit.py 04 09      # 일부 단계만

하는 일 (concepts/steps.txt의 단계마다):
1. Rust: 저장소의 rust/, concepts/, python/claims/를 임시 폴더로 복사한다(원본은 건드리지 않음).
   복사본에 "러스트실수"를 적용한다: 한 줄 바꾸기, 또는 cargo feature 켜기.
   cargo check를 돌려 첫 에러의 코드(E0382 등)와 위치(파일:줄:칸)를 뽑는다.
   concepts/tryit/NN-rust.txt에 저장된 출력과 전체를 비교한다.
2. Python: concepts/tryit/NN.py를 실제로 실행하고, 출력을 concepts/tryit/NN-python.txt와 비교한다.
   "비교: 숫자무시" 단계는 숫자를 #으로 바꾼 뒤 비교한다(실행마다 숫자가 다름).

환경 변수: CARGO_TARGET_DIR (검사용 빌드 폴더. 없으면 임시 폴더 아래 tryit-target),
           TRYIT_WORK (임시 복사본을 만들 상위 폴더. 기본은 시스템 임시 폴더)
"""

import os
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "python"))

from claims.tutorial import load_steps  # noqa: E402

ERROR_HEAD = re.compile(r"^error\[(E\d{4})\]")
LOCATION = re.compile(r"^\s*--> (\S+):(\d+):(\d+)")


def copy_tree(work):
    ignore = shutil.ignore_patterns("target", ".bacon*", "__pycache__", os.path.basename(work))
    shutil.copytree(os.path.join(ROOT, "rust"), os.path.join(work, "rust"), ignore=ignore)
    shutil.copytree(os.path.join(ROOT, "concepts"), os.path.join(work, "concepts"), ignore=ignore)
    shutil.copytree(os.path.join(ROOT, "python", "claims"), os.path.join(work, "python", "claims"), ignore=ignore)


def apply_patch(work, mistake):
    """한 줄 바꾸기를 복사본에 적용한다. 돌려주는 값: (파일, 줄 번호, 원래 줄, 바꾼 줄들)."""
    path = os.path.join(work, mistake.path)
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    hits = [i for i, line in enumerate(lines) if line.strip() == mistake.old]
    if len(hits) != 1:
        raise SystemExit(f"{mistake.path}: 원래 줄을 {len(hits)}개 찾음 (1개여야 함): {mistake.old}")
    i = hits[0]
    indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
    new = [indent + part for part in mistake.new.split("\\n")]
    lines[i:i + 1] = new
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))
    return i + 1, new


def cargo_check(work, features, target):
    cmd = ["cargo", "check", "--color=never", "--message-format=human"]
    if features:
        cmd += ["--features", features]
    env = dict(os.environ, CARGO_TARGET_DIR=target, CARGO_TERM_COLOR="never")
    p = subprocess.run(cmd, cwd=os.path.join(work, "rust"), env=env, capture_output=True, text=True)
    return p.returncode, p.stderr


def first_error(stderr):
    """첫 에러 덩어리(빈 줄까지)와 에러 개수, 코드, 위치."""
    lines = stderr.split("\n")
    starts = [i for i, line in enumerate(lines) if ERROR_HEAD.match(line)]
    if not starts:
        return None
    block = []
    for line in lines[starts[0]:]:
        if block and line.strip() == "":
            break
        block.append(line.rstrip())
    code = ERROR_HEAD.match(block[0]).group(1)
    loc = next((LOCATION.match(line) for line in block if LOCATION.match(line)), None)
    where = f"{loc.group(1)}:{loc.group(2)}:{loc.group(3)}" if loc else "?"
    return block, len(starts), code, where


def rust_output(step, work, target):
    copy_tree(work)
    m = step.rust_mistake
    if m.kind == "feature":
        how = [f"바꾼 곳: cargo check --features {m.feature}", "(소스의 [장면] 코드가 켜짐. 장면 대본 demo/ 참고)"]
        status, stderr = cargo_check(work, m.feature, target)
    else:
        line_no, new = apply_patch(work, m)
        how = [f"바꾼 곳: {m.path}:{line_no}", f"- {m.old}"] + [f"+ {n.strip()}" for n in new]
        status, stderr = cargo_check(work, None, target)
    found = first_error(stderr)
    if status == 0 or found is None:
        return None, None, None, "컴파일이 통과함 (에러가 나야 함)\n" + stderr[-2000:]
    block, count, code, where = found
    more = f"(에러 {count}개 중 첫 번째)" if count > 1 else "(에러 1개)"
    text = "\n".join(how + ["$ cargo check " + more] + block) + "\n"
    return text, code, where, None


def normalize_python(text):
    return text.replace(ROOT + os.sep, "")


def python_output(step):
    p = subprocess.run(
        [sys.executable, "-I", step.python_mistake],
        cwd=ROOT,
        capture_output=True,
        text=True,
        timeout=120,
    )
    return normalize_python(p.stdout + p.stderr)


def no_digits(text):
    return re.sub(r"[0-9][0-9,]*", "#", text)


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        return None


def write(path, text):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def main(argv):
    update = "--update" in argv
    only = [a for a in argv if a != "--update"]
    tmp = tempfile.gettempdir()
    parent = os.environ.get("TRYIT_WORK") or tmp
    os.makedirs(parent, exist_ok=True)
    target = os.environ.get("CARGO_TARGET_DIR") or os.path.join(tmp, "claims-tryit-target")
    failed = 0
    for step in load_steps(ROOT):
        if only and step.number not in only:
            continue
        tag = f"[{step.number}] {step.title}"
        if step.rust_mistake is not None:
            path = os.path.join(ROOT, "concepts", "tryit", f"{step.number}-rust.txt")
            with tempfile.TemporaryDirectory(dir=parent, prefix="claims-tryit-") as work:
                text, code, where, err = rust_output(step, work, target)
            if err:
                print(f"{tag} Rust: 실패: {err}")
                failed += 1
            else:
                saved = read(path)
                if update:
                    write(path, text)
                    print(f"{tag} Rust: {code} {where} 저장함")
                elif saved == text:
                    print(f"{tag} Rust: {code} {where} 저장된 출력과 같음")
                else:
                    print(f"{tag} Rust: 저장된 출력과 다름. 지금: {code} {where}")
                    print(text)
                    failed += 1
        if step.python_mistake is not None:
            path = os.path.join(ROOT, "concepts", "tryit", f"{step.number}-python.txt")
            text = python_output(step)
            saved = read(path)
            same = saved is not None and (
                no_digits(saved) == no_digits(text) if step.loose else saved == text
            )
            last = text.strip().split("\n")[-1]
            if update:
                write(path, text)
                print(f"{tag} Python: 저장함 ({last})")
            elif same:
                print(f"{tag} Python: 저장된 출력과 같음 ({last})")
            else:
                print(f"{tag} Python: 저장된 출력과 다름. 지금 출력:\n{text}")
                failed += 1
    print("모두 같음" if failed == 0 else f"다른 곳 {failed}개")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
