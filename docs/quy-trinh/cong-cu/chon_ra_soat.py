#!/usr/bin/env python3
"""Chọn mục cho hai lượt đối chiếu định kỳ (docs/quy-trinh/ra-soat-dinh-ky.md). Chỉ đọc, không đổi gì.

    python3 docs/quy-trinh/cong-cu/chon_ra_soat.py hinh       # màn của app so với thiết kế
    python3 docs/quy-trinh/cong-cu/chon_ra_soat.py muc-dich   # chức năng so với mong muốn của dự án
    python3 docs/quy-trinh/cong-cu/chon_ra_soat.py --kiem     # mọi đường dẫn trong ra_soat.toml có thật

Thứ tự: mục chưa soát lần nào, rồi mục có mã hay thiết kế đổi từ lần soát trước, rồi mục soát lâu nhất.
"""
import re
import subprocess
import sys
import tomllib
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
KINDS = {"hinh": "bao-cao-doi-chieu-thiet-ke", "muc-dich": "bao-cao-doi-chieu-muc-dich"}
VN = timezone(timedelta(hours=7))


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)


def paths(item):
    boards = [f"docs/thiet-ke/bang/{name}.dc.html" for name in item["bang"]]
    return item["ma_nguon"], boards + item.get("tai_lieu", [])


def last_reports(branch):
    """Lần soát gần nhất của từng mục: mã -> (thời điểm, đường dẫn, commit main đã đọc)."""
    ref = f"refs/ra-soat/{branch}"
    fetched = git("fetch", "-q", "origin", f"+refs/heads/{branch}:{ref}")
    if fetched.returncode:
        if git("ls-remote", "--exit-code", "origin", f"refs/heads/{branch}").returncode == 2:
            return {}  # chưa có nhánh: lượt đầu tiên
        sys.exit(f"Không đọc được nhánh {branch}: {fetched.stderr.strip()}")
    found = {}
    for path in git("ls-tree", "-r", "--name-only", ref, f"{branch}/").stdout.split():
        match = re.search(r"/(\d{4}-\d\d-\d\d)/(\d{4})-(.+)\.md$", path)
        if match and (match[1], match[2]) >= found.get(match[3], ("", "", ""))[:2]:
            found[match[3]] = (match[1], match[2], path)
    result = {}
    for code, (day, hour, path) in found.items():
        text = git("show", f"{ref}:{path}").stdout
        sha = re.search(r"\*\*Main\*\* `?([0-9a-f]{40})", text)
        when = datetime.strptime(day + hour, "%Y-%m-%d%H%M").replace(tzinfo=VN)
        result[code] = (when, path, sha and sha[1])
    return result


def main():
    if len(sys.argv) != 2 or sys.argv[1] not in (*KINDS, "--kiem"):
        sys.exit(__doc__)
    data = tomllib.loads((ROOT / "docs/quy-trinh/cong-cu/ra_soat.toml").read_text(encoding="utf-8"))
    if sys.argv[1] == "--kiem":
        items = data["hinh"] + data["muc_dich"]
        missing = {p for item in items for group in paths(item) for p in group if not (ROOT / p).exists()}
        print("\n".join(sorted(missing)) or f"Đạt {len(items)} mục")
        sys.exit(bool(missing))
    kind = sys.argv[1]
    done = last_reports(KINDS[kind])
    now = datetime.now(VN)
    rows = []
    for order, item in enumerate(data[kind.replace("-", "_")]):
        code, docs = paths(item)
        if item["ma"] not in done:
            rows.append((0, 0, order, "chưa soát lần nào", item, None))
            continue
        when, path, sha = done[item["ma"]]
        if now - when < timedelta(hours=24):
            continue
        diff = git("diff", "--name-only", sha, "HEAD", "--", *code, *docs) if sha else None
        changed = diff is None or diff.returncode or diff.stdout.strip()
        reason = f"soát lần trước {when:%d/%m %H:%M}" + (", nay đã đổi" if changed else "")
        rows.append((1 if changed else 2, when.timestamp(), order, reason, item, path))
    if not rows:
        print("Không có mục nào cần soát")
        return
    rows.sort(key=lambda row: row[:3])
    for index, (*_, reason, item, path) in enumerate(rows[:3]):
        code, docs = paths(item)
        print(f"{'CHỌN' if index == 0 else 'kế tiếp'} {item['ma']} · {item['ten']} · {reason}")
        if index:
            continue
        if "mo" in item:
            print(f"  Mở: {item['mo']}")
        for label, values in (("Mã", code), ("Thiết kế và tài liệu", docs)):
            print(f"  {label}: " + ", ".join(values))
        if path:
            print(f"  Báo cáo trước: git show refs/ra-soat/{KINDS[kind]}:{path}")


if __name__ == "__main__":
    main()
