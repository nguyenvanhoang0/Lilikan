#!/usr/bin/env python3
# Chặn sửa tệp phiếu đang có người làm (docs/quy-trinh/phieu-viec.md, Sửa phiếu đã có người nhận).
#
# Quy tắc đã có từ 19/12: phiếu có PR mở thì TL không sửa tệp phiếu trên main mà đăng Quyết định TL
# lên PR. Ngày 21/12 quy tắc bị vượt vì TL chỉ kiểm PR mở một lần ở đầu đợt sửa, trong khi người làm
# nhận phiếu giữa lúc PR TL chờ gộp. Công cụ này kiểm từ cả hai phía, ngay lúc cần:
#
#   python3 tools/phieu_pr_mo.py --tl
#       Cho TL: chạy ngay trước commit và ngay trước lệnh gộp PR TL. Lấy các tệp docs/phieu/P-*.md mà
#       nhánh hiện tại đổi so với origin/main, báo phiếu nào đang có PR mở của người làm (tiêu đề chứa mã
#       phiếu, hoặc PR đó cũng sửa tệp phiếu). Mã thoát 2: bỏ tệp đó khỏi PR TL, đăng Quyết định TL.
#
#   python3 tools/phieu_pr_mo.py --nhan P-B18
#       Cho người làm, ở bước bat-dau: báo PR mở khác đang sửa tệp phiếu này mà không mang mã phiếu ở
#       tiêu đề (thường là PR TL). Mã thoát 2: chờ PR đó gộp rồi mới nhận, để không làm theo bản phiếu cũ.
#
# PR tiêu đề bắt đầu "[Mô phỏng]" không tính (mo-phong-phieu.md). PR của chính nhánh hiện tại không tính.
# Không gọi được GitHub (thiếu gh, không mạng, hết quyền) thì mã thoát 3: chưa kiểm được, không coi là đạt.
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PHIEU_DIR = ROOT / "docs" / "phieu"
CODE = re.compile(r"^(P-[A-Z]\d{2})-")
SIMULATION = "[Mô phỏng]"


def run(args: list[str]) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def repo() -> str:
    # Lấy owner/repo từ remote origin (chỉ dùng REST, không dùng GraphQL của gh repo view).
    url = run(["git", "remote", "get-url", "origin"]).strip()
    found = re.search(r"github\.com[:/]([^/]+/[^/]+?)(?:\.git)?$", url) or re.search(
        r"/git/([^/]+/[^/]+?)(?:\.git)?$", url
    )
    if not found:
        raise OSError(f"cannot read owner/repo from origin: {url}")
    return found.group(1)


def current_branch() -> str:
    return run(["git", "rev-parse", "--abbrev-ref", "HEAD"]).strip()


def gh_pages(path: str) -> list[dict]:
    # gh api --paginate nối các trang JSON; --slurp gom thành một mảng các trang.
    pages = json.loads(run(["gh", "api", "--paginate", "--slurp", path]))
    return [item for page in pages for item in page]


def open_prs(name: str) -> list[dict]:
    prs = gh_pages(f"repos/{name}/pulls?state=open&per_page=100")
    branch = current_branch()
    return [
        pr for pr in prs
        if not pr["title"].startswith(SIMULATION) and pr["head"]["ref"] != branch
    ]


def pr_files(name: str, number: int) -> set[str]:
    return {item["filename"] for item in gh_pages(f"repos/{name}/pulls/{number}/files?per_page=100")}


def ticket_path(code: str) -> str | None:
    matches = sorted(PHIEU_DIR.glob(f"{code}-*.md"))
    return str(matches[0].relative_to(ROOT)) if matches else None


def changed_tickets() -> dict[str, str]:
    run(["git", "fetch", "--quiet", "origin", "main"])
    names = run(["git", "diff", "--name-only", "origin/main...HEAD", "--", "docs/phieu/"]).split()
    names += run(["git", "diff", "--name-only", "HEAD", "--", "docs/phieu/"]).split()
    tickets = {}
    for path in names:
        found = CODE.match(Path(path).name)
        if found:
            tickets[found.group(1)] = path
    return tickets


def check_tl() -> int:
    tickets = changed_tickets()
    if not tickets:
        print("ĐẠT · nhánh không đổi tệp phiếu nào")
        return 0
    name = repo()
    prs = open_prs(name)
    files = {pr["number"]: pr_files(name, pr["number"]) for pr in prs}
    stops = []
    for code, path in sorted(tickets.items()):
        owners = [
            pr for pr in prs
            if re.search(rf"\b{re.escape(code)}\b", pr["title"]) or path in files[pr["number"]]
        ]
        for pr in owners:
            stops.append(f"{code}: PR #{pr['number']} ({pr['user']['login']}) đang mở · {pr['title']}")
    for line in stops:
        print(f"DỪNG · {line}")
    if stops:
        print(
            "\nKết luận: DỪNG. Bỏ các tệp phiếu trên khỏi PR TL (git checkout origin/main -- <tệp>), "
            "đăng Quyết định TL lên PR của người làm (phieu-viec.md, Sửa phiếu đã có người nhận)."
        )
        return 2
    print(f"ĐẠT · {len(tickets)} tệp phiếu không có PR mở của người làm: {', '.join(sorted(tickets))}")
    return 0


def check_claim(code: str) -> int:
    path = ticket_path(code)
    if path is None:
        print(f"DỪNG · không có tệp phiếu {code}")
        return 2
    name = repo()
    stops = []
    for pr in open_prs(name):
        if re.search(rf"\b{re.escape(code)}\b", pr["title"]):
            continue  # PR cùng mã do bước «Chưa ai nhận» của gate xử lý.
        if path in pr_files(name, pr["number"]):
            stops.append(f"PR #{pr['number']} ({pr['user']['login']}) đang sửa {path} · {pr['title']}")
    for line in stops:
        print(f"DỪNG · {line}")
    if stops:
        print("\nKết luận: DỪNG. Phiếu đang được sửa ở PR khác; chờ PR đó gộp rồi nhận, để không làm theo bản cũ.")
        return 2
    print(f"ĐẠT · không có PR nào khác đang sửa {path}")
    return 0


def main() -> int:
    args = sys.argv[1:]
    try:
        if args == ["--tl"]:
            return check_tl()
        if len(args) == 2 and args[0] == "--nhan":
            return check_claim(args[1])
    except (OSError, subprocess.CalledProcessError, json.JSONDecodeError) as error:
        detail = getattr(error, "stderr", "") or str(error)
        print(f"CHƯA KIỂM ĐƯỢC · không gọi được GitHub hoặc git: {detail.strip()[:300]}")
        return 3
    print("usage: python3 tools/phieu_pr_mo.py --tl | --nhan P-XNN", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
