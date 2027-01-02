#!/usr/bin/env python3
"""Chọn tệp thử Playwright cần chạy cho một PR, theo tệp đã đổi (phiếu P-C51).

    python3 tools/ci_specs.py --base HEAD^1        chọn theo thay đổi từ HEAD^1 tới HEAD, ghi vào GITHUB_OUTPUT
    python3 tools/ci_specs.py --base "$(git merge-base origin/main HEAD)"   xem trước tại máy, sau khi commit
    python3 tools/ci_specs.py --check              mỗi thư mục màn có nhóm, mỗi nhóm có thật

Kết quả:
    specs   các tệp thử, cách nhau bằng dấu cách; rỗng là mọi tệp
    skip    biểu thức cho --grep-invert, bỏ ca lặp theo chủ đề và cỡ màn; rỗng là không bỏ ca nào

Chỉ chạy ở PR nộp duyệt. Đợt gộp, main, chạy tay và nhãn `chạy-đủ` không gọi tới đây nên luôn chạy mọi ca.

Mỗi tệp thử ghi nhóm ở dòng đầu, ví dụ `// nhóm: search, library`. Tên nhóm là tên thư mục màn trong
`app/src/lib/features/`, tên thư mục dùng chung (`ui`, `shell`, `editor`, `workspace`, `app`…), hoặc `chinh` cho nhóm
luôn chạy. Tệp chưa ghi nhóm thì luôn chạy. Quan hệ giữa các màn đọc từ `import` trong mã.

Chỉ bỏ ca khi chắc: tệp chưa biết loại thì chạy mọi ca.
"""

import argparse
import json
import os
import pathlib
import re
import subprocess
import sys

# TL đồng ý bật sau khi xem bảng chạy thử ở phiếu P-C51. Tắt thì chỉ in ra sẽ chọn gì, CI chạy đủ.
ENABLED = True

MAIN = "chinh"
REPEAT_TAG = "@lap"
SRC = "app/src/"
FEATURES = SRC + "lib/features/"
BRIDGE = SRC + "lib/bridge/"
TESTS = "app/tests/"
COMMANDS = BRIDGE + "gen/commands.ts"
SAMPLE_ENTRY = BRIDGE + "sample-commands.ts"
CODE = (".ts", ".svelte", ".js")
# Thư mục dùng chung: đổi thì chạy mọi tệp thử, chỉ bỏ ca lặp.
SHARED = ("app/", "lib/bridge/", "lib/editor/", "lib/i18n/", "lib/samples/", "lib/shell/", "lib/text/", "lib/types/", "lib/workspace/")
# Mã và dữ liệu mà trang trong trình duyệt không nạp.
OUTSIDE_APP = ("crates/", "src-tauri/", "tools/", "docs/")

# Ảnh chụp đính vào PR và ghi chú, không có gì nạp.
NOT_LOADED = ("app/screenshots/", "app/README.md")
PUBLIC = "app/public/"

REGISTER = re.compile(re.escape(FEATURES) + r"[\w-]+/register(\.sample)?\.ts")
HEADER = re.compile(r"^// nhóm:(.*)$")
SPEC_NAME = re.compile(r"[\w.-]+\.spec\.js", re.ASCII)
IMPORT = re.compile(
    r"""\b(?:import|export)\s+(?P<type>type\s+)?(?P<names>[\w*${}\s,]*?)\s*\bfrom\s*["'](?P<from>[^"']+)["']"""
    r"""|\bimport\s*["'](?P<bare>[^"']+)["']"""
    r"""|(?P<typeof>typeof\s+)?\bimport\(\s*["'](?P<call>[^"']+)["']\s*\)"""
)
QUOTED = re.compile(r"""["'`]([\w./-]+)["'`]""")
# Phần đầu cố định của một chuỗi ghép: `settings.job.${phase}`.
TEMPLATE = re.compile(r"`([\w.-]+)\$\{")
# Chỉ chú thích đứng đầu dòng: `/*` giữa dòng có thể nằm trong chuỗi, như "../features/*/register.ts".
COMMENT = re.compile(r"^[ \t]*/\*.*?\*/|^\s*//[^\n]*$", re.S | re.M)
STRING = re.compile(r"""(["'`])(?:\\.|(?!\1)[^\\\n])*\1""")
TYPE_START = re.compile(r"^(?:import type|(?:export )?(?:declare )?(?:type|interface))\s+[\w{*]", re.M)


class Everything(Exception):
    """Không thu hẹp được; `repeats` là chạy cả ca lặp."""

    def __init__(self, reason, repeats=False):
        super().__init__(reason)
        self.repeats = repeats


class Tree:
    """Mã của app ở commit đang kiểm, cùng bản trước thay đổi của từng tệp."""

    def __init__(self, root, before=lambda path: None):
        self.root = pathlib.Path(root)
        self.before = before
        self.specs = {p.name: self.read(TESTS + p.name) for p in sorted((self.root / TESTS).glob("*.spec.js"))}
        self.groups = {name: spec_groups(text) for name, text in self.specs.items()}
        folder = self.root / FEATURES
        self.features = sorted(p.name for p in folder.iterdir() if p.is_dir()) if folder.is_dir() else []
        self.code = {
            path: (self.root / path).read_text(encoding="utf-8")
            for path in sorted(
                p.relative_to(self.root).as_posix() for p in (self.root / SRC).rglob("*") if p.suffix in CODE
            )
            if ".test." not in path
        }
        self.strings = None
        self.heads = None
        self.importers = {}
        for path, text in self.code.items():
            for target in self.runtime_imports(path, text):
                self.importers.setdefault(target, set()).add(path)

    def read(self, path):
        target = self.root / path
        return target.read_text(encoding="utf-8") if target.is_file() else None

    def runtime_imports(self, path, text):
        """Tệp được nạp lúc chạy; import chỉ lấy kiểu thì `pnpm run check` đã bắt lỗi."""
        for match in IMPORT.finditer(text):
            if match["type"] or match["typeof"]:
                continue
            names = (match["names"] or "").strip()
            if names.startswith("{"):
                items = [item.strip() for item in names.strip("{}").split(",") if item.strip()]
                if items and all(item.startswith("type ") for item in items):
                    continue
            name = (match["from"] or match["bare"] or match["call"]).split("?")[0]
            if not name.startswith("."):
                continue
            base = os.path.normpath(os.path.join(os.path.dirname(path), name)).replace(os.sep, "/")
            for candidate in (base, base + ".ts", base + "/index.ts"):
                if candidate in self.code:
                    yield candidate
                    break

    def known_groups(self):
        shared = {name.rstrip("/").rsplit("/", 1)[-1] for name in SHARED} | {"ui"}
        return {MAIN, *self.features, *shared}

    def users(self, path):
        """Màn dùng lại tệp này, đi ngược theo import. Dừng ở `src/app/`, nơi ghép mọi màn: nhóm ca chính lo phần đó."""
        found, seen, queue = set(), {path}, [path]
        while queue:
            current = queue.pop()
            if current.startswith(FEATURES):
                found.add(feature_of(current))
            elif current != path and not current.startswith(SRC + "app/"):
                raise Everything(f"{path} được phần dùng chung nạp ({current})")
            if current.startswith(SRC + "app/"):
                continue
            for user in self.importers.get(current, ()):
                if user not in seen:
                    seen.add(user)
                    queue.append(user)
        return found

    def sample_users(self, path):
        """Màn gọi các lệnh mà tệp mẫu này trả lời."""
        commands = set(re.findall(r"^export function (\w+)", self.code.get(COMMANDS, ""), re.M))
        answered = commands & words(self.code.get(path, ""))
        if path == SAMPLE_ENTRY or not answered:
            raise Everything(f"{path} dùng cho mọi màn mẫu")
        found = set()
        for name, text in self.code.items():
            if name.startswith(FEATURES) and answered & words(text):
                found |= self.users(name)
        specs = {name for name, text in self.specs.items() if answered & words(text)}
        return found, specs

    def key_users(self, path):
        """Màn có chữ đổi trong một tệp `vi.json`. Khóa không thuộc màn nào, hoặc phần dùng chung cũng đọc, thì chạy mọi tệp."""
        old, new = self.before(path), self.read(path)
        if old is None or new is None:
            old = old or "{}"
            new = new or "{}"
        try:
            old, new = json.loads(old), json.loads(new)
        except ValueError:
            raise Everything(f"không đọc được {path}") from None
        changed = sorted(key for key in {*old, *new} if old.get(key) != new.get(key))
        found = set()
        for key in changed:
            feature = key.split(".")[0].replace("_", "-")
            if feature not in self.features:
                raise Everything(f"khóa {key} không thuộc màn nào")
            found.add(feature)
            readers = self.key_readers(key)
            if not readers and key in new:
                raise Everything(f"không thấy chỗ đọc khóa {key}")
            for name in sorted(readers):
                # Chữ ở sổ đăng ký màn hiện trên thanh công cụ của mọi trang.
                if not name.startswith(FEATURES) or REGISTER.fullmatch(name):
                    raise Everything(f"khóa {key} dùng ở {name}")
                found |= self.users(name)
        return found

    def key_readers(self, key):
        """Tệp viết ra khóa này, hoặc viết phần đầu của nó rồi ghép tiếp: `settings.job.${phase}`, `${base}.${reason}`."""
        if self.heads is None:
            self.heads = {}
            for name, text in self.code.items():
                for head in set(TEMPLATE.findall(text)):
                    self.heads.setdefault(head, set()).add(name)
            for value, names in self.quoted().items():
                # Chuỗi một từ («settings») có ở khắp nơi, không phải phần đầu của khóa.
                if "." in value:
                    for end in ("",) if value.endswith((".", "_")) else (".", "_"):
                        self.heads.setdefault(value + end, set()).update(names)
        found = set(self.quoted().get(key, ()))
        for head, names in self.heads.items():
            if "." in head and key.startswith(head):
                found |= names
        return found

    def quoted(self):
        """Tệp mã theo từng chuỗi trong ngoặc mà nó viết ra: khóa chữ, tên tệp."""
        if self.strings is None:
            self.strings = {}
            for name, text in self.code.items():
                for value in set(QUOTED.findall(text)):
                    self.strings.setdefault(value, []).append(name)
        return self.strings

    def read_by_other_tests(self, path):
        """Bộ thử Node của app hoặc bộ thử Rust đọc tệp này; hai bộ đó có bước riêng ở CI."""
        name = re.compile(rf"[/\"'`]{re.escape(path.rsplit('/', 1)[-1])}[\"'`]")
        places = ((SRC, "*.test.js"), ("crates", "*.rs"), ("src-tauri/src", "*.rs"))
        return any(name.search(p.read_text(encoding="utf-8")) for folder, kind in places for p in (self.root / folder).rglob(kind))

    def mentions(self, path):
        """Tệp thử đọc tệp này, trực tiếp hay qua tệp trong `tests/support/`."""
        names = import_names(path)
        folder = self.root / TESTS / "support"
        support = {p.name: p.read_text(encoding="utf-8") for p in folder.glob("*.js")} if folder.is_dir() else {}
        found, queue = set(), [names]
        seen = set()
        while queue:
            wanted = queue.pop()
            pattern = re.compile("|".join(rf"[/\"'`]{re.escape(name)}[\"'`]" for name in sorted(wanted)))
            found |= {name for name, text in self.specs.items() if pattern.search(text)}
            for name, text in support.items():
                if name not in seen and pattern.search(text):
                    seen.add(name)
                    queue.append(import_names(name))
        return found


def import_names(path):
    """Tên viết trong mã khi đọc tệp này; tệp mã của app còn được import không kèm đuôi."""
    name = path.rsplit("/", 1)[-1]
    return {name, name.rsplit(".", 1)[0]} if name.endswith((".js", ".ts")) else {name}


def words(text):
    return set(re.findall(r"\b[a-z]\w+\b", text))


def feature_of(path):
    return path[len(FEATURES) :].split("/")[0]


def spec_groups(text):
    match = HEADER.match(text.split("\n", 1)[0].rstrip("\r"))
    return {name.strip() for name in match[1].split(",") if name.strip()} if match else set()


def runtime_lines(text):
    """Phần còn lại lúc chạy của một tệp TypeScript: bỏ chú thích (có mã băm của hợp đồng) và khai báo kiểu."""
    text, kept, at = COMMENT.sub("", text), [], 0
    while start := TYPE_START.search(text, at):
        kept.append(text[at : start.start()])
        at = declaration_end(text, start.start())
    kept.append(text[at:])
    return [line for line in "".join(kept).split("\n") if line.strip()]


def declaration_end(text, at):
    """Chỗ hết một khai báo kiểu: ngoặc đóng của `interface`, hoặc dấu chấm phẩy ngoài mọi ngoặc."""
    interface = re.match(r"(?:export )?(?:declare )?interface\b", text[at:])
    depth = 0
    index = at - 1
    while (index := index + 1) < len(text):
        if string := STRING.match(text, index):
            # Ngoặc, chấm phẩy trong chuỗi không phải cú pháp.
            index = string.end() - 1
        elif text[index] in "{([":
            depth += 1
        elif text[index] in "})]":
            depth -= 1
            if interface and depth == 0 and text[index] == "}":
                return index + 1
        elif text[index] == ";" and depth == 0:
            return index + 1
    return len(text)


def only_adds(old, new):
    """Mọi dòng cũ còn nguyên, đúng thứ tự: hàm mới chưa có ai gọi, trừ tệp cũng đổi trong PR."""
    lines = iter(new)
    return all(line in lines for line in old)


class Choice:
    def __init__(self, tree, files):
        self.tree = tree
        self.groups = {MAIN: "luôn chạy"}
        self.edited = set()
        self.read_by = {}
        self.everything = None
        self.repeats = False
        for path in files:
            try:
                self.add(path)
            except Everything as reason:
                # Đi hết danh sách: tệp sau có thể cần cả ca lặp.
                self.everything = self.everything or str(reason)
                if reason.repeats and not self.repeats:
                    self.repeats, self.everything = True, str(reason)

    def need(self, groups, path):
        for group in groups:
            self.groups.setdefault(group, path)

    def add(self, path):
        name = path.rsplit("/", 1)[-1]
        if path == "tools/ci_specs.py":
            raise Everything(f"{path} đổi cách chọn ca", repeats=True)
        if path.startswith(TESTS):
            self.add_test_file(path, name)
        elif path.startswith(SRC):
            self.add_source(path)
        elif path.startswith(OUTSIDE_APP):
            self.need_specs(self.tree.mentions(path), path)
        elif path.startswith(PUBLIC):
            self.add_public(path)
        elif "/" not in path and (path.startswith("Cargo.") or path.endswith(".md")) or path.startswith(NOT_LOADED):
            return
        else:
            raise Everything(f"{path} chưa biết loại", repeats=True)

    def need_specs(self, specs, path):
        for spec in specs:
            self.read_by.setdefault(spec, path)

    def add_public(self, path):
        """Tệp tải lúc chạy: chạy nhóm của màn tải nó."""
        readers = [name for value, names in self.tree.quoted().items() if value.lstrip("/") == path[len(PUBLIC) :] for name in names]
        if not readers or not all(name.startswith(FEATURES) for name in readers):
            raise Everything(f"{path} không thuộc riêng màn nào", repeats=True)
        self.need({feature_of(name) for name in readers}, path)

    def add_test_file(self, path, name):
        if path == TESTS + name and name.endswith(".spec.js"):
            if name not in self.tree.specs:
                return  # đã xóa
            if not SPEC_NAME.fullmatch(name):
                raise Everything(f"tên tệp thử {path} có ký tự lạ", repeats=True)
            self.edited.add(name)
        elif name.endswith((".png", ".test.js")) or name.startswith("test-"):
            return
        else:
            specs = self.tree.mentions(path)
            if not specs and not self.tree.read_by_other_tests(path):
                raise Everything(f"không thấy bộ thử nào đọc {path}", repeats=True)
            self.need_specs(specs, path)

    def add_source(self, path):
        inner = path[len(SRC) :]
        if ".test." in path:
            return
        if path.endswith(".ts") and self.same_at_runtime(path):
            return
        if path.endswith("vi.json"):
            self.need(self.tree.key_users(path), path)
        elif REGISTER.fullmatch(path):
            # Mã, thứ tự, tên của màn nằm chung một sổ mà mọi trang đều nạp (lượt đỏ của P-B72, 25/12).
            raise Everything(f"{path} đổi sổ đăng ký màn")
        elif path.startswith(FEATURES) and path.count("/") > FEATURES.count("/"):
            self.need({feature_of(path)} | self.tree.users(path), path)
        elif path.startswith((SRC + "lib/types/gen/", BRIDGE + "gen/")):
            raise Everything(f"{path} đổi giá trị lúc chạy")
        elif re.fullmatch(re.escape(BRIDGE) + r"sample-[\w-]+\.ts", path):
            groups, specs = self.tree.sample_users(path)
            self.need(groups, path)
            self.need_specs(specs, path)
        elif path.endswith(".css") or not inner.startswith(SHARED):
            raise Everything(f"{path} đổi cách vẽ của mọi màn", repeats=True)
        else:
            raise Everything(f"{path} dùng chung cho nhiều màn")

    def same_at_runtime(self, path):
        """Chỉ đổi chú thích hay kiểu, mà kiểu thì `pnpm run check` lo; hoặc thêm lệnh mới vào tệp lệnh sinh tự động."""
        old, new = (runtime_lines(text or "") for text in (self.tree.before(path), self.tree.read(path)))
        return old == new or path == COMMANDS and only_adds(old, new)

    def specs(self):
        """Tệp thử sẽ chạy kèm lý do; None là mọi tệp."""
        if self.everything:
            return None
        chosen = {}
        for name, groups in self.tree.groups.items():
            if name in self.edited:
                chosen[name] = "PR sửa tệp này"
            elif name in self.read_by:
                chosen[name] = f"đọc {self.read_by[name]}"
            elif not groups:
                chosen[name] = "chưa ghi nhóm"
            elif groups & set(self.groups):
                chosen[name] = "nhóm " + ", ".join(sorted(groups & set(self.groups)))
        return chosen

    def outputs(self):
        """Tham số cho Playwright. Ca lặp của tệp thử mà PR sửa vẫn chạy."""
        chosen = self.specs()
        # Mỗi tệp là một biểu thức: dấu «/» phía trước để `search.spec.js` không kéo theo `live-search.spec.js`.
        specs = "" if chosen is None else " ".join(f"/{re.escape(name)}" for name in chosen)
        if self.repeats:
            return {"specs": specs, "skip": ""}
        kept = "|".join(re.escape(name) for name in sorted(self.edited))
        # Playwright so biểu thức với chuỗi «tệp tên-ca nhãn».
        return {"specs": specs, "skip": (f"^(?!.*({kept})).*" if kept else "") + REPEAT_TAG + r"\b"}

    def report(self):
        chosen, total = self.specs(), len(self.tree.specs)
        lines = []
        if chosen is None:
            lines.append(f"Chạy cả {total} tệp thử: {self.everything}.")
        else:
            lines.append(f"Chạy {len(chosen)} trên {total} tệp thử, bỏ {total - len(chosen)}.")
            lines += [f"  nhóm {group}: {reason}" for group, reason in sorted(self.groups.items())]
            lines += [f"  {name}: {reason}" for name, reason in chosen.items()]
        if self.repeats:
            lines.append("Giữ ca lặp theo chủ đề và cỡ màn.")
        else:
            lines.append(f"Bỏ ca lặp ({REPEAT_TAG}), trừ ở tệp thử mà PR sửa.")
        return lines


def check(tree):
    """Lỗi làm bộ kiểm đỏ, và lời nhắc."""
    known = tree.known_groups()
    used = set().union(*tree.groups.values()) if tree.groups else set()
    errors = [f"nhóm «{name}» ở {spec} không có thật" for spec, groups in tree.groups.items() for name in sorted(groups - known)]
    errors += [f"màn {name} không có tệp thử nào ghi nhóm «{name}»" for name in tree.features if name not in used]
    if MAIN not in used:
        errors.append(f"nhóm «{MAIN}» không có tệp thử nào")
    notes = [f"{spec} chưa ghi nhóm ở dòng đầu (`// nhóm: …`) nên chạy ở mọi PR" for spec, groups in tree.groups.items() if not groups]
    return errors, notes


def git(*args):
    return subprocess.run(["git", "-c", "core.quotePath=false", *args], capture_output=True, text=True, encoding="utf-8")


def main():
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("--base")
    parser.add_argument("--check", action="store_true")
    options = parser.parse_args()
    if options.check:
        errors, notes = check(Tree(pathlib.Path.cwd()))
        for note in notes:
            print(f"::notice::{note}")
        for error in errors:
            print(f"::error::{error}")
        print(f"Nhóm tệp thử: {len(errors)} lỗi, {len(notes)} nhắc.")
        return 1 if errors else 0

    # Không gộp đổi tên thành một dòng, như tools/ci_scope.sh.
    diff = git("diff", "--no-renames", "--name-only", options.base, "HEAD")
    if diff.returncode:
        print(f"Chạy đủ: không đọc được thay đổi từ {options.base}", file=sys.stderr)
        return 0

    def before(path):
        shown = git("show", f"{options.base}:{path}")
        return shown.stdout if shown.returncode == 0 else None

    choice = Choice(Tree(pathlib.Path.cwd(), before), diff.stdout.splitlines())
    print("\n".join(choice.report()), file=sys.stderr)
    outputs = choice.outputs()
    if not ENABLED:
        print("Chưa bật: lượt này vẫn chạy mọi ca (phiếu P-C51).", file=sys.stderr)
        outputs = dict.fromkeys(outputs, "")
    lines = "".join(f"{name}={value}\n" for name, value in outputs.items())
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
            out.write(lines)
    else:
        print(lines, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
