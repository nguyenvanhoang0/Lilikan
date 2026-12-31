#!/usr/bin/env python3
# Kiểm nhanh khi đang sửa (quyết định 08/12): chỉ chạy bộ kiểm của vùng đã đổi so với origin/main,
# in một dòng cho bộ đạt và tối đa 40 dòng cuối cho bộ hỏng. Bộ đầy đủ (AGENTS.md) chạy một lần trước bàn giao.
#
#   python3 tools/quick_check.py          vùng đã đổi
#   python3 tools/quick_check.py --e2e    thêm Playwright khi app/ đổi (chậm)
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TAIL = 40


def changed_paths() -> list[str]:
    base = subprocess.run(
        ["git", "merge-base", "HEAD", "origin/main"], cwd=ROOT, capture_output=True, text=True
    ).stdout.strip() or "origin/main"
    diff = subprocess.run(["git", "diff", "--name-only", base], cwd=ROOT, capture_output=True, text=True).stdout
    untracked = subprocess.run(
        ["git", "ls-files", "--others", "--exclude-standard"], cwd=ROOT, capture_output=True, text=True
    ).stdout
    return sorted({p for p in (diff + untracked).splitlines() if p})


def plan(paths: list[str], e2e: bool) -> list[tuple[str, list[str], Path]]:
    def touched(*prefixes: str) -> bool:
        return any(p.startswith(prefixes) for p in paths)

    checks = []
    rust = touched("crates/", "src-tauri/", "Cargo.") or touched("docs/phat-trien/sqlite/", "docs/phat-trien/hop-dong/")
    if rust:
        checks += [
            ("cargo fmt", ["cargo", "fmt", "--check"], ROOT),
            ("cargo clippy", ["cargo", "clippy", "-q", "--all-targets", "--", "-D", "warnings"], ROOT),
            ("cargo test", ["cargo", "test", "-q"], ROOT),
        ]
    if touched("docs/phat-trien/sqlite/"):
        checks.append(("kiem_tra.py", [sys.executable, "docs/phat-trien/sqlite/kiem_tra.py"], ROOT))
    if touched("docs/phat-trien/hop-dong/"):
        checks.append(("kiem_hop_dong.py", [sys.executable, "docs/phat-trien/hop-dong/kiem_hop_dong.py"], ROOT))
    for tool in sorted((ROOT / "tools").glob("check_*.py")):
        if tool.name == "check_generated_ts.py" and not rust:
            continue
        checks.append((tool.name, [sys.executable, str(tool)], ROOT))
    # Bảng, danh mục, hợp đồng và kiểu Rust sinh ra tệp TypeScript: đổi chúng mà không chạy phía app thì chỉ CI mới thấy đỏ
    # (chủ dự án chốt 31/12).
    generated = touched("docs/phat-trien/sqlite/", "docs/phat-trien/hop-dong/", "app/src/lib/types/gen/", "app/src/lib/bridge/gen/")
    ui = touched("app/")
    if (ui or generated) and (ROOT / "app" / "package.json").exists():
        app = ROOT / "app"
        checks.append(("pnpm check", ["pnpm", "run", "--silent", "check"], app))
        if not ui:
            checks.append(("node --test", ["node", "--test"], app))
    if ui and (ROOT / "app" / "package.json").exists():
        app = ROOT / "app"
        checks += [
            ("pnpm lint", ["pnpm", "run", "--silent", "lint"], app),
            ("pnpm format:check", ["pnpm", "run", "--silent", "format:check"], app),
            ("node --test", ["node", "--test"], app),
        ]
        if e2e:
            checks.append(("playwright", ["pnpm", "test", "--browser=chromium", "--reporter=line"], app))
    return checks


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    paths = changed_paths()
    if not paths:
        print("Không có thay đổi so với origin/main.")
        return 0
    checks = plan(paths, "--e2e" in sys.argv[1:])
    failed = 0
    for name, cmd, cwd in checks:
        try:
            result = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=900)
            output, code = result.stdout + result.stderr, result.returncode
        except subprocess.TimeoutExpired:
            output, code = "quá 900 giây", 1
        except FileNotFoundError as error:
            output, code = f"không chạy được: {error}", 1
        if code == 0:
            print(f"ĐẠT  {name}")
        else:
            failed += 1
            print(f"HỎNG {name} (mã {code}), {TAIL} dòng cuối:")
            print("\n".join(output.splitlines()[-TAIL:]))
    print(f"\n{len(checks) - failed}/{len(checks)} đạt · {len(paths)} tệp đổi")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
