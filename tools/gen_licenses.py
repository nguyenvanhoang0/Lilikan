#!/usr/bin/env python3
"""Sinh `app/public/licenses.json`: giấy phép của phần mềm mã nguồn mở đi trong bộ cài Windows (phiếu P-C39).

Dùng: python3 tools/gen_licenses.py        (chạy trên máy người làm; lần đầu cần mạng để tải gói)

Chạy lại sau khi đổi thư viện; `tools/check_licenses.py` báo khi danh sách đã cũ. Tệp khóa không ghi giấy phép và không
tách được phần đi trong bộ cài, nên hỏi thẳng cargo và pnpm. Macro và phần trình dịch của Svelte cứ để vào danh sách:
thừa thì vô hại, lọc thì dễ sót.
"""
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import check_licenses as rules

TARGET = "x86_64-pc-windows-msvc"

LICENSE_FILE = re.compile(
    r"(licen[cs]e|copying|copyright|unlicense|notices?|patents|ofl|third[-_]party[-_](licen[cs]es?|notices?))([-_.].*)?",
    re.I)
# Tên có chữ của giấy phép nhưng không khớp mẫu trên: không lấy, chỉ in ra để người chạy xem lại.
LOOKS_LIKE_LICENSE = re.compile(r"licen[cs]e|copying|copyright|notice|patents", re.I)
NOT_A_LICENSE = {".rs", ".js", ".ts", ".yml", ".yaml", ".toml", ".json", ".spdx"}
SKIPPED_DIRS = {".git", ".github", "target", "node_modules"}
# Kho dùng SQLite thường, không dùng SQLCipher.
UNUSED = {("libsqlite3-sys", "sqlcipher")}
# Thư viện cho chọn một trong hai giấy phép: bỏ văn bản của vế không chọn, ghi một dòng thay chỗ (phiếu P-F70).
DECLINED = {
    ("zstd-sys", "zstd/COPYING"): "Zstandard cho chọn giấy phép BSD hoặc GPL-2.0. Lilikan dùng theo giấy phép BSD.",
}

# Nhận ra văn bản theo câu đặc trưng, vì tên tệp không nói đủ (`LICENSE` có thể là bất cứ giấy phép nào).
GRANT_MIT = "permission is hereby granted, free of charge, to any person obtaining a copy of this software"
GRANT_ISC = "permission to use, copy, modify, and/or distribute this software for any purpose"
GRANT_BSD = "redistribution and use in source and binary forms"
NO_ENDORSE = re.compile(r"neither the names?|names? of .{0,80}may not be used")


def covers(text: str) -> list[str]:
    """Mã của mọi giấy phép có toàn văn trong `text`; rỗng khi chỉ là lời dẫn hay thông báo bản quyền."""
    flat = " ".join(re.sub(r"[*#>=_“”\"]", " ", text).lower().split())
    kept_notice = re.search(r"permission notice .{0,40}shall be included", flat)
    found = {
        "MIT": GRANT_MIT in flat and kept_notice,
        "MIT-0": GRANT_MIT in flat and not kept_notice,
        "ISC": GRANT_ISC in flat and "provided that the above copyright notice" in flat,
        "0BSD": GRANT_ISC in flat and "provided that the above copyright notice" not in flat,
        "Apache-2.0": "terms and conditions for use, reproduction, and distribution" in flat,
        "BSD-3-Clause": GRANT_BSD in flat and NO_ENDORSE.search(flat),
        "BSD-2-Clause": GRANT_BSD in flat and not NO_ENDORSE.search(flat),
        "Zlib": "altered source versions must be plainly marked" in flat,
        "Unlicense": "this is free and unencumbered software released into the public domain" in flat,
        "CC0-1.0": "cc0 1.0 universal" in flat,
        "Unicode-3.0": "unicode license v3" in flat,
        "MPL-2.0": "mozilla public license" in flat and "1. definitions" in flat,
        "OFL-1.1": "sil open font license version 1.1" in flat,
    }
    return [code for code, matched in found.items() if matched]


MIT_BODY = """\
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""

BSD3_BODY = """\
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived from
   this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""

# Văn bản không có dòng bản quyền riêng, chép được từ gói khác trong danh sách.
SHARED_BODIES = ("MPL-2.0", "Apache-2.0")

# Nguồn: LICENSE.txt trong gói NuGet Microsoft.Web.WebView2 1.0.3650.58, bản mà webview2-com-sys nhúng tệp nạp.
WEBVIEW2_TEXT = """\
Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * The name of Microsoft Corporation, or the names of its contributors
may not be used to endorse or promote products derived from this
software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE."""

# Nguồn: giấy phép chung của NSIS, theo tệp bản quyền của gói Debian nsis-common 3.09. Phần nén bzip2 và LZMA có giấy
# phép khác nhưng không đi trong bộ cài: `tauri.conf.json` chọn nén zlib.
NSIS_TEXT = """\
Copyright (C) 1999-2021 Nullsoft and Contributors

This software is provided 'as-is', without any express or implied
warranty. In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must
     not claim that you wrote the original software. If you use this
     software in a product, an acknowledgment in the product
     documentation would be appreciated but is not required.

  2. Altered source versions must be plainly marked as such, and must
     not be misrepresented as being the original software.

  3. This notice may not be removed or altered from any source
     distribution."""

# Nguồn: LICENSE_MIT ở nhãn nsis_tauri_utils-v0.5.3 của github.com/tauri-apps/nsis-tauri-utils («Apache-2.0 OR MIT»).
# Số phiên bản là bản mà tauri-cli 2.11.5 tải về lúc đóng gói (đường dẫn tải ghi trong tauri-bundler của bản đó).
NSIS_UTILS_VERSION = "0.5.3"
NSIS_UTILS_COPYRIGHT = "Copyright (c) 2019 - 2022 Tauri Programme within The Commons Conservancy"

# `tauri.conf.json` chọn `offlineInstaller` nên trình cài của Microsoft nằm trong bộ cài.
WEBVIEW2_RUNTIME_TERMS = "https://developer.microsoft.com/microsoft-edge/api/eula/webview2"
WEBVIEW2_RUNTIME_TEXT = """\
Bộ cài Lilikan mang theo trình cài WebView2 Runtime. Đây là phần mềm của Microsoft, không phải mã nguồn mở, và dùng theo
điều khoản của Microsoft."""

# Nguồn: COPYRIGHT-library.html đi cùng bộ công cụ Rust («Apache-2.0 OR MIT», The Rust Project Developers).
RUST_COPYRIGHT = "Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)"


class Refused(Exception):
    pass


def run(command: list[str], cwd: Path) -> str:
    # Trên Windows pnpm là tệp .cmd nên phải tìm đường dẫn đầy đủ.
    program = shutil.which(command[0])
    if program is None:
        raise Refused(f"không tìm thấy {command[0]}")
    result = subprocess.run([program, *command[1:]], cwd=cwd, stdout=subprocess.PIPE)
    if result.returncode != 0:
        raise Refused(f"`{' '.join(command)}` lỗi (mã {result.returncode})")
    return result.stdout.decode()


def rust_packages() -> list[dict]:
    metadata = json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1",
                               "--filter-platform", TARGET], rules.ROOT))
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    pending = [key for key, package in packages.items() if package["name"] == "lilikan"]
    shipped = set()
    while pending:
        key = pending.pop()
        if key in shipped:
            continue
        shipped.add(key)
        # `kind` trống là phụ thuộc thường; phần chỉ để thử hay dựng không đi trong bộ cài.
        pending += [dep["pkg"] for dep in nodes[key]["deps"] if any(k["kind"] is None for k in dep["dep_kinds"])]
    return [
        {
            "name": package["name"],
            "version": package["version"],
            "license": package["license"],
            "authors": package["authors"],
            "source": package["repository"],
            "folder": Path(package["manifest_path"]).parent,
        }
        for package in (packages[key] for key in shipped)
        if package["name"] not in rules.OWN_PACKAGES
    ]


def js_packages() -> list[dict]:
    app = rules.ROOT / "app"
    # `pnpm licenses` đọc thư mục đã cài; cài lại cho khớp tệp khóa trước khi hỏi.
    run(["pnpm", "install", "--frozen-lockfile"], app)
    groups = json.loads(run(["pnpm", "licenses", "list", "--prod", "--json"], app))
    return [
        {
            "name": item["name"],
            "version": version,
            "license": code,
            "authors": [item["author"]] if item.get("author") else [],
            "source": item.get("homepage"),
            "folder": Path(folder),
        }
        for code, items in groups.items()
        for item in items
        for version, folder in zip(item["versions"], item["paths"], strict=True)
    ]


def license_files(package: dict) -> tuple[list[str], list[str], list[str]]:
    """Văn bản ở gốc gói, văn bản của mã ngoài nằm ở thư mục con, và tệp trông như giấy phép mà không lấy."""
    top, nested, skipped = [], [], []
    for folder, children, names in os.walk(package["folder"]):
        inside = Path(folder).relative_to(package["folder"])
        children[:] = sorted(c for c in children
                             if c not in SKIPPED_DIRS and (package["name"], (inside / c).as_posix()) not in UNUSED)
        for name in sorted(names):
            if Path(name).suffix.lower() in NOT_A_LICENSE:
                continue
            path = (inside / name).as_posix()
            if not LICENSE_FILE.fullmatch(name):
                if LOOKS_LIKE_LICENSE.search(name):
                    skipped.append(f"{package['name']} {package['version']}: {path}")
                continue
            text = DECLINED.get((package["name"], path)) or clean(
                (Path(folder) / name).read_bytes().decode("utf-8", "replace"))
            (top if inside == Path(".") else nested).append(text)
    return top, nested, skipped


def clean(text: str) -> str:
    lines = text.replace("\r\n", "\n").removeprefix("\ufeff").split("\n")
    return "\n".join(line.rstrip() for line in lines).strip("\n")


def standard_text(code: str, package: dict, shared: dict[str, str]) -> str:
    body = {"MIT": MIT_BODY, "BSD-3-Clause": BSD3_BODY, **shared}.get(code)
    if body is None:
        raise Refused(f"{package['name']} {package['version']}: không kèm văn bản {code} và lệnh chưa có văn bản chuẩn")
    # Bỏ thư điện tử: chỉ cần tên tác giả.
    authors = [re.sub(r"\s*[<(].*", "", author).strip() for author in package["authors"]]
    owner = ", ".join(filter(None, authors)) or f"the {package['name']} authors"
    return f"Copyright (c) {owner}\n\n{body}"


def describe(package: dict, shared: dict[str, str]) -> tuple[dict, list[str]]:
    """Một mục của danh sách cùng các văn bản phải kèm."""
    label = f"{package['name']} {package['version']}"
    if not package["license"]:
        raise Refused(f"{label}: không khai giấy phép")
    try:
        options = rules.allowed_alternatives(package["license"])
    except ValueError as error:
        raise Refused(f"{label}: không đọc được «{package['license']}»") from error
    if not options:
        raise Refused(f"{label}: «{package['license']}» ngoài danh sách cho phép")
    top, nested = package["top"], package["nested"]
    present = {code for text in top for code in covers(text)}
    # «Hoặc» thì kèm một vế: vế gói có sẵn văn bản, trong đó ưu tiên MIT.
    chosen = min(options, key=lambda option: (len(set(option) - present), "MIT" not in option))
    # Văn bản không nhận ra (lời dẫn, dòng bản quyền, mã chép từ nơi khác) thì giữ, chỉ bỏ vế không chọn.
    texts = [text for text in top if not covers(text) or set(covers(text)) & set(chosen)] + nested
    missing = [code for code in chosen if code not in present]
    texts += [standard_text(code, package, shared) for code in missing]
    entry = {"name": package["name"], "version": package["version"], "license": package["license"]}
    if missing:
        entry["synthesized"] = True
    if "MPL-2.0" in chosen:
        if not package["source"]:
            raise Refused(f"{label}: MPL-2.0 mà không khai địa chỉ mã nguồn")
        entry["source"] = package["source"]
    return entry, list(dict.fromkeys(texts))


def manual_entries(packages: list[dict]) -> list[tuple[dict, list[str]]]:
    """Phần không đến từ kho gói nào: ghi tay, nguồn ghi ở từng văn bản."""
    folder = next(package["folder"] for package in packages if package["name"] == "libsqlite3-sys")
    header = (folder / "sqlite3" / "sqlite3.h").read_text(encoding="utf-8")
    version = re.search(r'#define SQLITE_VERSION\s+"([\d.]+)"', header)
    blessing = re.search(r"The author disclaims copyright.*?never taking more than you give\.", header, re.S)
    if not version or not blessing:
        raise Refused("SQLite: không thấy số phiên bản hoặc câu tuyên bố phạm vi công cộng trong sqlite3.h")
    public_domain = re.sub(r"(?m)^\*\* ?", "", clean(blessing[0]))
    return [
        ({"name": "SQLite", "version": version[1], "license": rules.PUBLIC_DOMAIN}, [public_domain]),
        ({"name": "Microsoft WebView2 SDK", "version": "", "license": "BSD-3-Clause"}, [WEBVIEW2_TEXT]),
        ({"name": "Rust standard library", "version": "", "license": "Apache-2.0 OR MIT"},
         [f"{RUST_COPYRIGHT}\n\n{MIT_BODY}"]),
        ({"name": "NSIS", "version": "", "license": "Zlib"}, [NSIS_TEXT]),
        ({"name": "nsis_tauri_utils", "version": NSIS_UTILS_VERSION, "license": "Apache-2.0 OR MIT"},
         [f"{NSIS_UTILS_COPYRIGHT}\n\n{MIT_BODY}"]),
        ({"name": "Microsoft Edge WebView2 Runtime", "version": "", "license": rules.MICROSOFT_TERMS,
          "terms": WEBVIEW2_RUNTIME_TERMS}, [WEBVIEW2_RUNTIME_TEXT]),
    ]


def build() -> tuple[dict, list[str]]:
    packages = rust_packages() + js_packages()
    skipped = []
    for package in packages:
        package["top"], package["nested"], ignored = license_files(package)
        skipped += ignored
    shared = {}
    for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
        for text in package["top"]:
            for code in SHARED_BODIES:
                if covers(text) == [code]:
                    shared.setdefault(code, text)
    entries, refused = manual_entries(packages), []
    for package in packages:
        try:
            entries.append(describe(package, shared))
        except Refused as error:
            refused.append(str(error))
    # Nêu một lượt mọi gói phải xem lại.
    if refused:
        raise Refused("\n".join(sorted(refused)))
    entries.sort(key=lambda item: (item[0]["name"].lstrip("@").lower(), item[0]["version"]))
    indexes: dict[str, int] = {}
    listed = [{**entry, "texts": [indexes.setdefault(text, len(indexes)) for text in texts]} for entry, texts in entries]
    data = {
        "inputs": rules.fingerprints(rules.read_inputs()),
        "packages": listed,
        "texts": [{"covers": covers(text), "text": text} for text in indexes],
    }
    return {"digest": rules.list_digest(data), **data}, sorted(skipped)


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    try:
        data, skipped = build()
    except Refused as error:
        print(f"DỪNG, chưa ghi danh sách:\n{error}")
        return 1
    rules.LIST.write_text(json.dumps(data, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"Đã ghi {rules.LIST.relative_to(rules.ROOT).as_posix()}: "
          f"{len(data['packages'])} mục, {len(data['texts'])} văn bản.")
    if skipped:
        print("Tệp trông như giấy phép mà không lấy, cần xem lại:")
        print("\n".join(f"  {line}" for line in skipped))
    return 0


if __name__ == "__main__":
    sys.exit(main())
