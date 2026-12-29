"""Phục vụ nhánh đo tạm của P-B54: chép binary thử, tóm tắt thời gian mở và đóng kho."""
import json
import math
import re
import shutil
import sys
from collections import Counter, defaultdict

SLOW = 500  # cho_dong_worker_tim
OPEN = 2000  # mo_nguoi


def copy(build, target):
    found = {
        v["executable"]
        for v in map(json.loads, open(build, encoding="utf8"))
        if v.get("executable") and v["target"]["name"] == "lilikan" and v["profile"]["test"]
    }
    (exe,) = found
    shutil.copy(exe, target)


def stats(values):
    values = sorted(values)
    rank = lambda p: values[max(0, math.ceil(p * len(values)) - 1)]
    return f"n={len(values)} p50={rank(.5):.1f} p95={rank(.95):.1f} max={values[-1]:.1f}"


def stage(marks, at):
    """Chặng worker đang làm tại thời điểm `at`: mốc cuối cùng trước đó."""
    last = [name for name, ms in marks if ms <= at and name not in ("begin_close", "journal_closed", "worker_joined")]
    return last[-1] if last else "-"


def report(profile, *logs):
    samples = []
    for log in logs:
        text = open(log, encoding="utf8", errors="replace").read()
        batch = re.search(r"-lo(\d+)", log)[1]
        for line in re.findall(r"B54_OPEN_CLOSE (\{.*\})", text):
            samples.append(json.loads(line) | {"side": f"lo{batch}"})
        for line in re.findall(r"B54_(?:PREPARED|PASS).*", text):
            print(line)
        print("B54_RESULT", log, re.findall(r"^test result: .*", text, re.M) or "missing")
    groups = defaultdict(list)
    for s in samples:
        s["at"] = {}
        for name, ms in s["marks"]:
            s["at"].setdefault(name, ms)
        groups[s["case"], s["mode"], s["side"]].append(s)
    print(f"\n=== {profile}: ms")
    every = defaultdict(list)
    for key, items in sorted(groups.items()):
        label = f"{key[0]:<10} {key[1]:<7} {key[2]}"
        print(f"{label} open    {stats([s['open_ms'] for s in items])}")
        print(f"{label} close   {stats([s['close_ms'] for s in items])}")
        every[key[2], "open"] += [s["open_ms"] for s in items]
        every[key[2], "close"] += [s["close_ms"] for s in items]
        if True:
            done = [s["at"]["worker_done"] - s["at"]["begin_close"] for s in items]
            print(f"{label} worker  {stats(done)}")
            print(f"{label} handles {stats([s['close_ms'] - s['at']['worker_joined'] for s in items])}")
            print(f"{label} stage at close {dict(Counter(stage(s['marks'], 0) for s in items))}")
            every[key[2], "worker"] += done
    for (side, what), values in sorted(every.items()):
        limit = {"open": OPEN, "worker": SLOW}.get(what)
        over = f" over{limit}={sum(v >= limit for v in values)}" if limit else ""
        print(f"ALL {side} {what} {stats(values)}{over}")
    print("\n=== worker close >= 500 ms")
    for s in samples:
        if s["at"]["worker_done"] - s["at"]["begin_close"] >= SLOW:
            trail = [(n, round(ms)) for n, ms in s["marks"] if ms >= s["at"]["begin_close"] or n == stage(s["marks"], 0)]
            print(s["side"], s["case"], s["mode"], round(s["at"]["worker_done"] - s["at"]["begin_close"]), f"stage={stage(s['marks'], 0)}", trail)


if sys.argv[1] == "copy":
    copy(*sys.argv[2:])
else:
    report(*sys.argv[2:])
