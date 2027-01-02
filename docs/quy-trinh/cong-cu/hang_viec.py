#!/usr/bin/env python3
"""Xếp hàng việc cho các phiên tự động (lam-tu-dong.md mục 4 đến 8). Chỉ đọc, không đổi gì, trừ `nhan`.

    python3 docs/quy-trinh/cong-cu/hang_viec.py tiep 0-1       # PR cần sửa hoặc làm tiếp, mã có chữ số cuối 0 hoặc 1
    python3 docs/quy-trinh/cong-cu/hang_viec.py lam 0-1        # phiếu mới nhận được
    python3 docs/quy-trinh/cong-cu/hang_viec.py duyet 0-1      # PR đang chờ duyệt: CI xong trước, hết thì PR CI đang chạy
    python3 docs/quy-trinh/cong-cu/hang_viec.py mo-phong le    # ba phiếu nên mô phỏng (le hoặc chan)
    python3 docs/quy-trinh/cong-cu/hang_viec.py gop            # PR đã Đạt và ngưỡng gộp
    python3 docs/quy-trinh/cong-cu/hang_viec.py nhan 1234      # gắn nhãn trạng thái cho một PR; không có số là mọi PR đang mở (TL); --thu chỉ in

Thứ tự: làn gấp đứng trước, rồi phiếu mở khóa nhiều phiếu nhất, tính cả phiếu mở khóa gián tiếp.
Làn gấp: mã P-U…, phiếu có dòng «- **Gấp**», và mọi phiếu chưa xong mà các phiếu đó phải chờ.
"""
import json
import re
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from functools import cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
import check_phieu_doc as tickets  # noqa: E402
import phieu_pr_mo as prs  # noqa: E402

PAIRS = ["0-1", "2-3", "4-5", "6-7", "8-9"]
CODE = re.compile(r"\bP-[A-Z]\d{2}\b")
APPROVED = re.compile(r"\*\*Mô phỏng\*\* (#\d+ đã duyệt|miễn)")
HELD = re.compile(r"(?m)^- \*\*Tạm giữ\*\*")
URGENT = re.compile(r"(?m)^- \*\*Gấp\*\*")
AGAIN = re.compile(r"\*\*Mô phỏng\*\* #\d+ cần vòng 2")
LIGHT = ("Thẳng", "Thường")  # nhận được mà không cần mô phỏng (chủ dự án 31/12 22:03)
NOT_WORK = re.compile(r"^(TL\b|Gộp đợt|\[đo\]|\[Mô phỏng\]|.*[Bb]áo cáo|Kết quả kiểm tra)")
BUSY = timedelta(hours=2)  # lượt duyệt đã khai báo
ACTIVE = timedelta(hours=1)  # người làm còn dấu hiệu đang làm
WORKING = re.compile(r"^\**(Đang sửa|Tiếp tục phiên|Còn đang làm)")
RELEASED = re.compile(r"^\**(Nhả việc|Không có môi trường)")
DECISION = re.compile(r"^\**Quyết định TL")
WAITS_CI = re.compile(r"Đạt, chờ CI")
KEY_UNLOCKS = 3


def api(path):
    return json.loads(subprocess.run(["gh", "api", path], check=True, capture_output=True, text=True).stdout)


def unlocks(heads):
    """Mã → số phiếu chưa xong phải chờ nó, trực tiếp hay gián tiếp."""
    waiting = {}
    for head in heads:
        if head["status"] != "xong":
            for dep in head["deps"]:
                waiting.setdefault(dep, set()).add(head["code"])
    result = {}
    for head in heads:
        seen, stack = set(), [head["code"]]
        while stack:
            for code in waiting.get(stack.pop(), ()):
                if code not in seen:
                    seen.add(code)
                    stack.append(code)
        result[head["code"]] = len(seen - {head["code"]})
    return result


def urgent_codes(heads):
    """Làn gấp, kể cả phiếu đứng chặn trước nó: không làm phiếu chặn thì phiếu gấp không mở được."""
    left = {head["code"]: head for head in heads if head["status"] != "xong"}
    stack = [code for code, head in left.items() if code.startswith("P-U") or URGENT.search(head["text"][:12000])]
    found = set()
    while stack:
        code = stack.pop()
        if code in left and code not in found:
            found.add(code)
            stack.extend(left[code]["deps"])
    return found


def cleared(head):
    """Đã qua mô phỏng: có dấu đã duyệt hoặc miễn; Hạng Thẳng, Thường thì không cần, trừ khi TL ghi «cần vòng 2»."""
    text = head["text"][:12000]
    return bool(APPROVED.search(text)) or (tickets.tier_of(text) in LIGHT and not AGAIN.search(text))


def pair_of(code):
    return PAIRS[int(code[-1]) // 2]


def pick(items, pair):
    """Việc của cặp mình; cặp mình hết thì mượn việc đứng cuối của cặp còn từ hai việc trở lên."""
    mine = [item for item in items if pair_of(item[0]) == pair]
    if mine:
        return mine, ""
    others = [[item for item in items if pair_of(item[0]) == other] for other in PAIRS if other != pair]
    others = sorted((group for group in others if len(group) >= 2), key=len, reverse=True)
    # Mỗi cặp hết việc mượn một nhóm khác nhau, theo thứ tự cặp.
    idle = [p for p in PAIRS if not any(pair_of(item[0]) == p for item in items)]
    turn = idle.index(pair)
    return ([others[turn][-1]], " (mượn)") if turn < len(others) else ([], "")


def when(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


@cache
def notes_of(name, number):
    """Bình luận và báo cáo của PR, cũ trước."""
    notes = [(when(n["created_at"]), n["body"] or "") for n in prs.gh_pages(f"repos/{name}/issues/{number}/comments?per_page=100")]
    notes += [(when(n["submitted_at"]), n["body"] or "") for n in prs.gh_pages(f"repos/{name}/pulls/{number}/reviews?per_page=100") if n.get("submitted_at")]
    return sorted(notes, key=lambda note: note[0])


def is_report(body):
    return bool(
        re.search(r"Ý chính|Báo cáo duyệt|Kết luận", body[:600]) and re.search(r"Đạt|Cần sửa|Dừng vá", body)
        and not re.match(r"\**(Quyết định TL|TL\b)", body)
    )


def verdict(body):
    # Mẫu báo cáo có sẵn mục «Dừng vá»; ghi «Không áp dụng» thì không phải.
    if re.search(r"^#+ .*Dừng vá[^\n]*\n+(?!\W*(?:Không|Chưa))", body, re.M):
        return "dừng vá"
    found = re.search(r"Cần sửa|Đạt", body)
    return "cần sửa" if found and found[0] == "Cần sửa" else "đạt"


def review_state(name, pr):
    """Trạng thái duyệt của commit đầu nhánh: (nhãn, ghi chú)."""
    notes = notes_of(name, pr["number"])
    reports = [n for n in notes if is_report(n[1])]
    current = [n for n in reports if pr["head"]["sha"][:8] in n[1]]
    claims = [n for n in notes if n[1].startswith("Đang duyệt")]
    if claims and datetime.now(timezone.utc) - claims[-1][0] < BUSY and not any(r[0] > claims[-1][0] for r in reports):
        return "đang duyệt", ""
    if not current:
        return "chờ duyệt", "vòng sau" if reports else "vòng 1"
    body = current[-1][1]
    question = "còn câu hỏi cho chủ dự án" if re.search(r"(?<!hông )(?<!hưa )[Cc]ần chủ dự án (trả lời|chọn|quyết)", body[:900]) else ""
    return verdict(body), question


def work_state(name, pr):
    """Việc còn lại của người làm: SỬA, TIẾP hoặc trống (không có việc, hay đang có người làm)."""
    now = datetime.now(timezone.utc)
    pushed = when(api(f"repos/{name}/commits/{pr['head']['sha']}")["commit"]["committer"]["date"])
    notes = notes_of(name, pr["number"])
    claims = [n for n in notes if WORKING.match(n[1]) or RELEASED.match(n[1])]
    working = bool(claims) and WORKING.match(claims[-1][1]) and now - claims[-1][0] < ACTIVE
    if pr["draft"]:
        return "" if working or now - pushed < ACTIVE else "TIẾP"
    asked = [n for n in notes if n[0] > pushed and (is_report(n[1]) or DECISION.match(n[1]))]
    if not asked or (working and claims[-1][0] > asked[-1][0]):
        # PR đã Đạt mà xung đột thì TL gỡ lúc gộp đợt.
        stuck = not working and review_state(name, pr)[0] == "chờ duyệt" and conflicted(name, pr)
        return "SỬA (lấy main, gỡ xung đột, xin duyệt lại)" if stuck else ""
    asked_at, last = asked[-1]
    if DECISION.match(last) and any(n[0] > asked_at and re.match(r"\**Xin duyệt", n[1]) for n in notes):
        return ""  # Quyết định TL không cần đổi mã, người làm đã xin duyệt lại.
    if DECISION.match(last) or verdict(last) == "cần sửa":
        return "SỬA"
    # Đạt lúc CI chưa xong (chủ dự án đồng ý 2/1/2027 17:16): CI đỏ sau đó thì về người làm, không nằm quên.
    late_red = WAITS_CI.search(last[:900]) and ci_state(name, pr).startswith("CI đỏ")
    return "SỬA (đã Đạt, sau đó CI đỏ: xem job đỏ)" if late_red else ""


def waits_for_lead(name, pr):
    """Người làm dừng chờ TL mà sau đó chưa có Quyết định TL hay câu trả lời nào."""
    asked = False
    for _, body in notes_of(name, pr["number"]):
        if re.match(r"\W*(Quyết định TL|TL (trả lời|báo))", body):
            asked = False
        elif re.search(r"chờ TL", body[:200], re.I):
            asked = True
    return asked


def conflicted(name, pr):
    """PR xung đột với `main` thì GitHub không chạy CI: chờ mãi không ai duyệt, nên trả về người làm."""
    return api(f"repos/{name}/pulls/{pr['number']}")["mergeable"] is False


DRAFT_MARK = "PR nháp, chưa chạy đủ"  # tên job ở .github/workflows/kiem.yml


def ci_state(name, pr):
    runs = api(f"repos/{name}/commits/{pr['head']['sha']}/check-runs?per_page=100")["check_runs"]
    if not runs or any(run["status"] != "completed" for run in runs):
        return "CI chưa xong"
    # Một commit có thể có nhiều lượt (chuyển khỏi nháp thì lượt nháp bị hủy): mỗi job chỉ xét lượt mới nhất.
    # Lượt bị hủy trước khi trải ma trận để lại tên còn nguyên «${{ matrix… }}», không có lượt mới trùng tên: bỏ qua.
    runs = {run["name"]: run for run in sorted(runs, key=lambda run: run["id"]) if "${{" not in run["name"]}.values()
    # Lượt mới nhất chạy lúc PR còn nháp nên đã bỏ qua các job nặng (tools/ci_scope.sh): chưa phải CI xanh.
    if any(run["name"] == DRAFT_MARK and run["conclusion"] == "success" for run in runs):
        return "CI chưa xong"
    bad = [run["name"] for run in runs if run["conclusion"] not in ("success", "skipped", "neutral")]
    return "CI đỏ: " + ", ".join(bad) if bad else "CI xanh"


# Nhãn do `nhan` quản: (mẫu tên, màu, mô tả). Nhãn khác trên PR không bị đụng.
LABELS = [
    (r"đang làm", "1d76db", "PR nháp, hoặc đang có người làm lần đầu"),
    (r"chờ làm tiếp", "bfd4f2", "PR nháp không ai đẩy gì hơn một giờ"),
    (r"đang sửa (vòng \d+|theo TL)", "0e7490", "Đang có người sửa theo góp ý của vòng đó"),
    (r"cần sửa (vòng \d+|theo TL)", "d93f0b", "Duyệt vòng đó chưa đạt, CI đỏ, hoặc có Quyết định TL; chưa ai nhận sửa"),
    (r"chờ duyệt vòng \d+", "fbca04", "Đã xin duyệt, chưa ai nhận"),
    (r"đang duyệt vòng \d+", "8250df", "Đang có người duyệt"),
    (r"đạt vòng \d+", "0e8a16", "Đã duyệt Đạt ở vòng đó"),
    (r"dừng vá", "5c2d00", "Người duyệt dừng vá, chờ TL hay chủ dự án"),
    (r"trong đợt gộp", "006b75", "Đã nằm trong một PR «Gộp đợt» đang mở"),
    (r"đợt gộp", "006b75", "PR ghép nhiều PR đã Đạt"),
    (r"mô phỏng vòng \d+", "d4c5f9", "Báo cáo mô phỏng phiếu, không gộp"),
    (r"báo cáo", "ededed", "Báo cáo định kỳ, không gộp"),
    (r"gấp", "b60205", "Phiếu gấp, hoặc chặn một phiếu gấp"),
    (r"CI đỏ", "e11d21", "Có job CI đỏ ở commit mới nhất"),
    (r"CI chưa xong", "c5def5", "CI đang chờ máy hoặc đang chạy"),
    (r"chờ TL", "f59e0b", "Người làm đang dừng, chờ TL trả lời"),
    (r"chờ chủ dự án", "ff5ca8", "Có câu cần chủ dự án quyết"),
]


def stage(name, pr):
    """Nhãn trạng thái của một PR phiếu, kèm số vòng duyệt."""
    now = datetime.now(timezone.utc)
    notes = notes_of(name, pr["number"])
    reports = []
    for note in notes:
        # Báo cáo đăng hai nơi, hay sửa rồi đăng lại ngay, vẫn là một vòng.
        if is_report(note[1]) and not (reports and note[0] - reports[-1][0] < timedelta(minutes=15)):
            reports.append(note)
    done = len(reports)
    claims = [n for n in notes if WORKING.match(n[1]) or RELEASED.match(n[1])]
    working = claims and WORKING.match(claims[-1][1]) and now - claims[-1][0] < ACTIVE
    handed = claims and any(n[0] > claims[-1][0] and re.match(r"\**(Xin duyệt|Đang duyệt|Đã sửa)", n[1]) for n in notes)
    which = f"vòng {done}" if done else "theo TL"
    if pr["draft"]:
        if work_state(name, pr):
            return "chờ làm tiếp"
        return f"đang sửa vòng {done}" if done else "đang làm"
    if working and not handed and claims[-1][0] > (reports[-1][0] if reports else pr_opened(pr)):
        return f"đang sửa {which}"
    if work_state(name, pr):
        return f"cần sửa {which}"
    state, _ = review_state(name, pr)
    if state == "dừng vá":
        return "dừng vá"
    return {"đạt": f"đạt vòng {done}", "cần sửa": f"cần sửa vòng {done}"}.get(state, f"{state} vòng {done + 1}")


def pr_opened(pr):
    return when(pr["created_at"])


def batch_members(opened):
    """Số các PR nằm trong một PR «Gộp đợt» đang mở, đọc từ danh sách ở thân PR."""
    return {int(n) for pr in opened if pr["title"].startswith("Gộp đợt") for n in re.findall(r"(?m)^- #(\d+) · P-", pr["body"] or "")}


def wanted_labels(name, pr, urgent, batched):
    title = pr["title"]
    code = CODE.search(title)
    if title.startswith("Gộp đợt"):
        labels = ["đợt gộp"]
    elif title.startswith("[Mô phỏng]"):
        again = re.search(r"vòng (\d+)", title)
        return [f"mô phỏng vòng {again[1] if again else 1}"]
    elif NOT_WORK.match(title) or not code:
        return [] if title.startswith("TL") else ["báo cáo"]
    else:
        labels = [stage(name, pr)]
        labels += ["trong đợt gộp"] if pr["number"] in batched else []
        labels += ["gấp"] if code[0] in urgent else []
        labels += ["chờ TL"] if waits_for_lead(name, pr) else []
        labels += ["chờ chủ dự án"] if review_state(name, pr)[1].startswith("còn câu hỏi") else []
    if not pr["draft"] and pr["number"] not in batched:  # đã vào đợt thì xem CI của đợt
        ci = ci_state(name, pr)
        labels += ["CI chưa xong"] if ci == "CI chưa xong" else ["CI đỏ"] if ci.startswith("CI đỏ") else []
    return labels


def write(method, path, body):
    subprocess.run(["gh", "api", "-X", method, path, "--input", "-"], input=json.dumps(body), check=True, capture_output=True, text=True)


def label_prs(name, opened, urgent, dry, only):
    """Gắn nhãn cho các PR số `only`, trống là mọi PR đang mở. Gắn nhãn không làm CI chạy: `kiem.yml` không nghe sự kiện `labeled`."""
    ours = re.compile("|".join(f"(?:{pattern})" for pattern, *_ in LABELS))
    known = {label["name"] for label in prs.gh_pages(f"repos/{name}/labels?per_page=100")}
    batched = batch_members(opened)
    changed = 0
    chosen = [pr for pr in opened if not only or pr["number"] in only]
    for pr in sorted(chosen, key=lambda pr: -pr["number"]):
        had = [label["name"] for label in pr["labels"]]
        want = wanted_labels(name, pr, urgent, batched)
        print(f"#{pr['number']} {' · '.join(want) or '(không gắn)'} · {pr['title'][:60]}")
        labels = [label for label in had if not ours.fullmatch(label)] + want
        if set(labels) == set(had):
            continue
        changed += 1
        if dry:
            continue
        for label in set(want) - known:
            color, text = next((color, text) for pattern, color, text in LABELS if re.fullmatch(pattern, label))
            write("POST", f"repos/{name}/labels", {"name": label, "color": color, "description": text})
            known.add(label)
        write("PUT", f"repos/{name}/issues/{pr['number']}/labels", {"labels": labels})
    print(f"{'Sẽ đổi' if dry else 'Đã đổi'} nhãn ở {changed} trên {len(chosen)} PR")


def main(argv):
    if not argv or argv[0] not in ("tiep", "lam", "duyet", "mo-phong", "gop", "nhan"):
        print(__doc__)
        return 1
    mode = argv[0]
    heads = tickets.all_headers()
    count = unlocks(heads)
    name = prs.repo()
    opened = prs.gh_pages(f"repos/{name}/pulls?state=open&per_page=100")
    taken = {code for pr in opened for code in CODE.findall(pr["title"])}
    urgent = urgent_codes(heads)
    rank = lambda item: (item[0] not in urgent, -count.get(item[0], 0), item[0][3:], item[0])
    flag = lambda code: "GẤP · " if code in urgent else ""

    if mode in ("tiep", "lam", "duyet") and (len(argv) < 2 or argv[1] not in PAIRS):
        print(f"cần một cặp: {', '.join(PAIRS)}")
        return 1
    if mode == "mo-phong" and (len(argv) < 2 or argv[1] not in ("le", "chan")):
        print("cần le hoặc chan")
        return 1

    if mode == "nhan":
        label_prs(name, opened, urgent, "--thu" in argv, {int(arg) for arg in argv[1:] if arg.isdigit()})
        return 0

    if mode == "lam":
        ready = [
            (h["code"], h["title"]) for h in heads
            if h["status"] == "san_sang" and h["code"] not in taken
            # Cỡ L nhận được khi gồm nhiều Phần, hoặc khi mô phỏng đã duyệt đúng cỡ đó.
            and (h["size"].strip() in ("S", "M") or re.search(r"^## Phần 2", h["text"], re.M) or APPROVED.search(h["text"][:12000]))
            and h["lane"].strip() != "W" and tickets.tier_of(h["text"]) != "TL"
            and cleared(h) and not HELD.search(h["text"][:12000])
        ]
        found, borrowed = pick(sorted(ready, key=rank), argv[1])
        for code, title in found:
            print(f"{flag(code)}{code} · mở khóa {count[code]}{borrowed} · {title}")
        print(f"Cặp {argv[1]}: {len(found)} · cả repo còn {len(ready)}" if found else "Không có phiếu")
        return 0

    if mode == "mo-phong":
        odd = argv[1] == "le"
        todo = [
            (h["code"], h["title"], AGAIN.search(h["text"][:12000]) is not None, h["status"]) for h in heads
            if h["status"] in ("san_sang", "cho") and h["code"] not in taken and h["lane"].strip() != "W"
            and tickets.tier_of(h["text"]) != "TL" and not cleared(h)
            and not HELD.search(h["text"][:12000])  # phiếu Tạm giữ chờ TL viết lại
            and (int(h["code"][-1]) % 2 == 1) == odd
        ]
        todo.sort(key=lambda t: (t[0] not in urgent, not t[2], t[3] != "san_sang", *rank(t)))
        for code, title, again, status in todo[:3]:
            print(f"{flag(code)}{code} · {'VÒNG 2' if again else 'vòng 1'} · {status} · mở khóa {count[code]} · {title}")
        print(f"Còn {len(todo)} phiếu {'lẻ' if odd else 'chẵn'} cần mô phỏng" if todo else "Không có phiếu")
        return 0

    work = []
    owner_seen = {h["code"] for h in heads if tickets.tier_of(h["text"]) == "TL"}  # phiếu TL do chủ dự án xem
    for pr in opened:
        found = CODE.search(pr["title"])
        if found and found[0] not in owner_seen and not NOT_WORK.match(pr["title"]):
            work.append((found[0], pr["title"], pr))
    if mode == "tiep":
        mine = sorted((w for w in work if pair_of(w[0]) == argv[1] and (w[2]["head"]["repo"] or {}).get("full_name") == w[2]["base"]["repo"]["full_name"]), key=rank)
        todo = [(code, title, pr, work_state(name, pr)) for code, title, pr in mine]
        for code, title, pr, state in todo:
            if state:
                print(f"{flag(code)}{state} #{pr['number']} · {code} · mở khóa {count.get(code, 0)} · nhánh {pr['head']['ref']} · {title}")
        if not any(state for *_, state in todo):
            print("Không có PR cần làm tiếp")
        return 0
    everyone = work
    work = [w for w in work if not w[2]["draft"]]
    if mode == "duyet":
        finished, running = [], []
        for code, title, pr in work:
            state, note = review_state(name, pr)
            if state != "chờ duyệt":
                continue
            if work_state(name, pr):
                continue  # còn Quyết định TL chưa làm, hoặc phải lấy main: việc của người làm
            if ci_state(name, pr) != "CI chưa xong":
                finished.append((code, title, pr, note))
            else:
                running.append((code, title, pr, note + " · CI ĐANG CHẠY"))
        order = lambda w: (w[0] not in urgent, w[3].startswith("vòng 1"), *rank(w))
        # CI xong trước. Hết loại đó, kể cả để mượn, mới tới PR CI đang chạy (chủ dự án đồng ý 2/1/2027 17:16).
        found, borrowed = pick(sorted(finished, key=order), argv[1])
        if not found:
            found, borrowed = pick(sorted(running, key=order), argv[1])
        for code, title, pr, note in found:
            print(f"{flag(code)}#{pr['number']} · {note}{borrowed} · mở khóa {count.get(code, 0)} · {pr['head']['sha']} · {title}")
        if not found:
            print("Không có PR chờ duyệt")
        return 0

    for code, title, pr in sorted(everyone, key=rank):
        if waits_for_lead(name, pr):
            print(f"CHỜ TL   #{pr['number']} {flag(code)}{code} · mở khóa {count.get(code, 0)} · người làm đang dừng, trả lời trước khi gộp")
    passed = []
    for code, title, pr in sorted(work, key=rank):
        state, note = review_state(name, pr)
        ci = ci_state(name, pr)
        ok = state == "đạt" and ci == "CI xanh" and not note
        passed += [code] if ok else []
        print(f"{'GỘP ĐƯỢC' if ok else '—       '} #{pr['number']} {flag(code)}{code} · mở khóa {count.get(code, 0)} · {state} · {ci}{' · ' + note if note else ''}")
    key = [code for code in passed if count.get(code, 0) >= KEY_UNLOCKS]
    go = len(key) >= 2 or len(passed) >= 4
    print(f"\nGộp được {len(passed)}, trong đó {len(key)} PR mở khóa từ {KEY_UNLOCKS} phiếu. {'ĐỦ NGƯỠNG: gộp một đợt' if go else 'Chưa đủ ngưỡng (2 PR mở khóa nhiều, hoặc 4 PR bất kỳ)'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
