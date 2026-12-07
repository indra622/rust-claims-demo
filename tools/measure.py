"""두 구현의 bench를 여러 번 돌려 중앙값을 내고, RESULT 줄이 모두 같은지 확인한다. (07장)

표준 라이브러리만 쓴다. 결과는 --out 폴더에 raw.json(모든 실행)과 summary.md(표)로 남긴다.

사용 예:
    python3 -I tools/measure.py --csv data/claims.csv --rust-bin <release/claims> --out <폴더>
"""

import argparse
import json
import os
import platform
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
PY_APP = os.path.join(HERE, "..", "python", "app.py")


def run_once(cmd):
    out = subprocess.run(cmd, capture_output=True, text=True, check=True).stdout
    result = next(line for line in out.splitlines() if line.startswith("RESULT "))
    timing_line = next(line for line in out.splitlines() if line.startswith("TIMING "))
    timing = dict(item.split("=", 1) for item in timing_line.split()[1:])
    return result, timing


def sh(cmd):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "알 수 없음"


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--csv", required=True)
    p.add_argument("--rust-bin", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--runs", type=int, default=5)
    p.add_argument("--threads", default="1,2,4,8")
    args = p.parse_args()
    os.makedirs(args.out, exist_ok=True)

    env = {
        "model": sh(["sysctl", "-n", "hw.model"]),
        "cpu": sh(["sysctl", "-n", "machdep.cpu.brand_string"]),
        "ncpu": sh(["sysctl", "-n", "hw.ncpu"]),
        "os": f"{platform.system()} {platform.release()} {platform.machine()}",
        "rustc": sh(["rustc", "-V"]),
        "python": sys.version.split()[0],
        "gil_enabled": getattr(sys, "_is_gil_enabled", lambda: True)(),
    }
    threads_list = [int(t) for t in args.threads.split(",")]
    impls = {
        "rust": lambda n: [args.rust_bin, "bench", args.csv, "--threads", str(n)],
        "python": lambda n: [sys.executable, "-I", PY_APP, "bench", args.csv, "--threads", str(n)],
    }

    raw, results = [], set()
    # 같은 조건을 연달아 돌리지 않고 번갈아 돌려, 시간에 따른 기계 상태 변화가 한쪽에 몰리지 않게 한다.
    for run in range(args.runs):
        for name, make in impls.items():
            for n in threads_list:
                result, timing = run_once(make(n))
                results.add(result)
                raw.append({**timing, "run": run, "impl": name, "threads": n, "result": result})
                print(f"run {run} {name:6} threads={n}: process_s={timing['process_s']}", file=sys.stderr)

    rows = []
    for name in impls:
        base = None
        for n in threads_list:
            sel = [r for r in raw if r["impl"] == name and r["threads"] == n]
            med = statistics.median(float(r["process_s"]) for r in sel)
            total = statistics.median(float(r["total_s"]) for r in sel)
            rss = statistics.median(float(r["max_rss_mib"]) for r in sel if r["max_rss_mib"] != "NA")
            if base is None:
                base = med
            rows.append((name, n, med, total, int(len_lines(sel) / med), base / med, rss))

    with open(os.path.join(args.out, "raw.json"), "w", encoding="utf-8") as f:
        json.dump({"env": env, "args": vars(args), "runs": raw}, f, ensure_ascii=False, indent=1)

    lines = [
        "# 측정 결과",
        "",
        f"- 기계: {env['model']}, {env['cpu']}, 논리 CPU {env['ncpu']}개, {env['os']}",
        f"- 도구: {env['rustc']}, Python {env['python']} (GIL 켜짐: {env['gil_enabled']})",
        f"- 입력: `{os.path.basename(args.csv)}`, 같은 조건 {args.runs}번 실행의 중앙값",
        "- 처리 시간: 파일을 읽고 줄로 나눈 뒤부터 집계가 끝날 때까지. 전체 시간: 파일 읽기 포함(프로세스 시작은 제외).",
        "",
        "| 구현 | 스레드 | 처리 시간(초) | 전체 시간(초) | 초당 처리 건수 | 1스레드 대비 | 최대 RSS(MiB) |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]
    for name, n, med, total, rate, speedup, rss in rows:
        lines.append(f"| {name} | {n} | {med:.3f} | {total:.3f} | {rate:,} | {speedup:.2f}배 | {rss:.1f} |")
    lines += ["", f"RESULT 줄 종류 수: {len(results)} (1이면 모든 실행의 집계 결과가 같음)", ""]
    lines += [f"    {r}" for r in sorted(results)]
    summary = "\n".join(lines) + "\n"
    with open(os.path.join(args.out, "summary.md"), "w", encoding="utf-8") as f:
        f.write(summary)
    print(summary)
    return 0 if len(results) == 1 else 1


def len_lines(sel):
    return int(sel[0]["result"].split()[1].split("=")[1])


if __name__ == "__main__":
    sys.exit(main())
