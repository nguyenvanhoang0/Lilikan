"""Phục vụ nhánh đo tạm của P-B54: chép binary thử và rút mốc khởi động từ nhật ký."""
import json
import re
import shutil
import sys

MARKS = [
    "job_enrolled_us", "fixture_entered_us", "webview_requested_us", "webview_built_us",
    "webview_loaded_us", "page_load_finished_us", "ready_signal_us", "ready_signal_seen_us", "elapsed_us",
]


def copy(build, target):
    found = {
        v["executable"]
        for v in map(json.loads, open(build, encoding="utf8"))
        if v.get("executable") and v["target"]["name"] == "lilikan" and v["profile"]["test"]
    }
    (exe,) = found
    shutil.copyfile(exe, target)


def report(side, path, group):
    text = open(path, encoding="utf8", errors="replace").read()
    result = re.findall(r"^test result: .*", text, re.M)
    print(f"B54_RESULT group={group} side={side} {result or 'missing'}")
    failed = sorted(set(re.findall(r"^    (tests::\S+|\w+(?:::\w+)+)$", text, re.M)))
    print(f"B54_FAILED group={group} side={side} {failed}")
    seen = {}
    for start in re.finditer(r"B52_STARTUP (?=\{)", text):
        try:
            trace, _ = json.JSONDecoder().raw_decode(text, start.end())
        except ValueError:
            print(f"B54_UNREADABLE group={group} side={side} at={start.start()}")
            continue
        if trace["mode"] != "close-busy":
            continue
        order = seen[trace["test"]] = seen.get(trace["test"], 0) + 1
        marks = {k: trace.get(k) for k in MARKS}
        print("B54_MARKS " + json.dumps({"group": group, "side": side, "test": trace["test"], "order": order, "class": trace["classification"], **marks}))


if sys.argv[1] == "copy":
    copy(*sys.argv[2:])
else:
    report(*sys.argv[2:])
