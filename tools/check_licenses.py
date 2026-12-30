#!/usr/bin/env python3
"""Kiểm danh sách giấy phép của phần mềm mã nguồn mở đi trong bộ cài (phiếu P-C39). Chỉ dùng Python, không cần mạng.

Dùng: python3 tools/check_licenses.py

GP-01  Danh sách còn đúng với hai tệp khóa và mục phụ thuộc của mọi tệp khai gói: so dấu vết lưu trong danh sách.
GP-02  Danh sách không bị sửa tay: so dấu vết của chính nó.
GP-03  Mỗi mục có giấy phép thuộc danh sách cho phép và kèm đủ văn bản: «hoặc» cần một vế, «và» cần mọi vế.
GP-04  Mục MPL-2.0 kèm liên kết mã nguồn.
GP-05  Các ca tự thử của chính phép kiểm này.
"""
import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIST = ROOT / "app" / "public" / "licenses.json"
COMMAND = "python3 tools/gen_licenses.py"

LOCK_FILES = ("Cargo.lock", "app/pnpm-lock.yaml")
MANIFESTS = (
    "Cargo.toml",
    "src-tauri/Cargo.toml",
    "src-tauri/src/webview2/Cargo.toml",
    "crates/lilikan-core/Cargo.toml",
    "vendor/tauri-plugin-single-instance/Cargo.toml",
    "app/package.json",
)
# Gói của chính Lilikan: không vào danh sách.
OWN_PACKAGES = frozenset({"lilikan", "lilikan-core", "lilikan-webview2"})
ALLOWED = frozenset({
    "MIT", "MIT-0", "ISC", "OFL-1.1", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "0BSD", "Zlib", "Unlicense",
    "CC0-1.0", "Unicode-3.0", "MPL-2.0",
})
# SQLite không có giấy phép, chỉ có câu tuyên bố phạm vi công cộng.
PUBLIC_DOMAIN = "Public Domain"

RUST_SECTIONS = ("dependencies", "build-dependencies", "dev-dependencies")
JS_SECTIONS = ("dependencies", "devDependencies", "optionalDependencies", "peerDependencies", "pnpm")


def digest(value) -> str:
    return hashlib.sha256(json.dumps(value, ensure_ascii=False, sort_keys=True).encode()).hexdigest()


def alternatives(expression: str) -> list[tuple[str, ...]]:
    """Các cách thỏa biểu thức giấy phép, mỗi cách là mọi mã phải kèm. «/» đọc là «hoặc»; «và» chặt hơn «hoặc»."""
    tokens = re.findall(r"[()/]|[^\s()/]+", expression)

    def take(expected=None):
        if not tokens or (expected and tokens[0] != expected):
            raise ValueError(f"cannot read license expression: {expression!r}")
        return tokens.pop(0)

    def either():
        options = both()
        while tokens and tokens[0] in ("OR", "/"):
            take()
            options = options + both()
        return options

    def both():
        options = single()
        while tokens and tokens[0] == "AND":
            take()
            right = single()
            options = [tuple(dict.fromkeys(a + b)) for a in options for b in right]
        return options

    def single():
        if tokens and tokens[0] == "(":
            take()
            options = either()
            take(")")
            return options
        code = take()
        if code in ("AND", "OR", "/", ")"):
            raise ValueError(f"cannot read license expression: {expression!r}")
        return [(code,)]

    options = either()
    # Còn chữ thừa (ví dụ «WITH …»): không đoán.
    if tokens:
        raise ValueError(f"cannot read license expression: {expression!r}")
    return options


def allowed_alternatives(expression: str) -> list[tuple[str, ...]]:
    return [option for option in alternatives(expression) if ALLOWED.issuperset(option)]


def dependency_sections(path: str, text: str) -> dict:
    if path.endswith(".json"):
        manifest = json.loads(text)
        return {key: manifest[key] for key in JS_SECTIONS if key in manifest}
    manifest = tomllib.loads(text)
    workspace = manifest.get("workspace", {})
    # `features` bật được phụ thuộc tùy chọn, `patch` đổi nguồn của gói: cả hai đổi danh sách mà không đổi tên phụ thuộc.
    kept = {key: manifest[key] for key in (*RUST_SECTIONS, "target", "features", "patch") if key in manifest}
    kept["workspace"] = {key: workspace[key] for key in ("members", "exclude", "dependencies") if key in workspace}
    return kept


def lock_content(path: str, text: str):
    if not path.endswith(".lock"):
        return text
    packages = tomllib.loads(text).get("package", [])
    # Nâng số phiên bản của chính Lilikan không đổi thư viện nào.
    return [{k: v for k, v in p.items() if not (k == "version" and p["name"] in OWN_PACKAGES)} for p in packages]


def fingerprints(files: dict[str, str]) -> dict[str, str]:
    """Đường dẫn → dấu vết. Chỉ tính nội dung đổi được danh sách, nên chú thích và kiểu xuống dòng không làm đỏ."""
    result = {}
    for path, raw in files.items():
        text = raw.replace("\r\n", "\n")
        result[path] = digest(lock_content(path, text) if path in LOCK_FILES else dependency_sections(path, text))
    return result


def read_inputs(root: Path = ROOT) -> dict[str, str]:
    return {path: (root / path).read_bytes().decode() for path in (*LOCK_FILES, *MANIFESTS)}


def list_digest(data: dict) -> str:
    return digest([data["packages"], data["texts"]])


def problems(data: dict, files: dict[str, str]) -> list[str]:
    found = []
    for path, value in fingerprints(files).items():
        if data["inputs"].get(path) != value:
            found.append(f"GP-01 {path} đã đổi từ lúc sinh danh sách")
    if data["digest"] != list_digest(data):
        found.append("GP-02 danh sách bị sửa tay hoặc thiếu mục")
    for package in data["packages"]:
        label = f"{package['name']} {package['version']}".strip()
        texts = [data["texts"][index] for index in package["texts"]]
        if package["license"] == PUBLIC_DOMAIN:
            covered = bool(texts)
        else:
            codes = {code for text in texts for code in text["covers"]}
            covered = any(codes.issuperset(option) for option in allowed_alternatives(package["license"]))
        if not covered:
            found.append(f"GP-03 {label} ({package['license']}): ngoài danh sách cho phép hoặc thiếu văn bản")
        if "MPL-2.0" in package["license"] and not package.get("source"):
            found.append(f"GP-04 {label}: thiếu liên kết mã nguồn")
    return found


def self_test() -> list[str]:
    """Ca đỏ của chính phép kiểm, trên dữ liệu dựng tại chỗ."""
    files = {
        "Cargo.lock": '[[package]]\nname = "lilikan"\nversion = "1.0.0"\n\n[[package]]\nname = "a"\nversion = "1.0.0"\n',
        "src-tauri/Cargo.toml": '[dependencies]\na = "1"\n\n[dev-dependencies]\nb = "1"\n',
        "app/package.json": '{"dependencies": {"c": "1"},\n "devDependencies": {"d": "1"}}',
    }
    data = {
        "inputs": fingerprints(files),
        "packages": [
            {"name": "a", "version": "1.0.0", "license": "MIT AND BSD-3-Clause", "texts": [0, 1]},
            {"name": "c", "version": "1.0.0", "license": "MPL-2.0", "source": "https://example.org", "texts": [2]},
        ],
        "texts": [{"covers": [code], "text": code} for code in ("MIT", "BSD-3-Clause", "MPL-2.0")],
    }
    data["digest"] = list_digest(data)

    def codes(packages=None, **changed):
        now = data if packages is None else {**data, "packages": packages}
        # Danh sách mới có dấu vết đúng, để ca chỉ đỏ vì lỗi nó nhắm tới.
        if packages is not None and not changed.pop("stale", False):
            now = {**now, "digest": list_digest(now)}
        return {problem[:5] for problem in problems(now, {**files, **changed.get("files", {})})}

    first, second = data["packages"]
    moved_rust = {"src-tauri/Cargo.toml": '[dependencies]\na = "1"\nb = "1"\n\n[dev-dependencies]\n'}
    moved_js = {"app/package.json": '{"dependencies": {"c": "1", "d": "1"}, "devDependencies": {}}'}
    cases = {
        "accepts an untouched list": codes() == set(),
        "ignores line endings": codes(files={p: t.replace("\n", "\r\n") for p, t in files.items()}) == set(),
        "ignores the version of Lilikan itself": codes(
            files={"Cargo.lock": files["Cargo.lock"].replace("1.0.0", "2.0.0", 1)}) == set(),
        "sees a library upgrade": codes(
            files={"Cargo.lock": files["Cargo.lock"].replace('"a"\nversion = "1', '"a"\nversion = "2')}) == {"GP-01"},
        "sees a Rust test library becoming a runtime one": codes(files=moved_rust) == {"GP-01"},
        "sees a JS test library becoming a runtime one": codes(files=moved_js) == {"GP-01"},
        "sees a removed entry": codes([first], stale=True) == {"GP-02"},
        "wants every side of AND": codes([{**first, "texts": [0]}, second]) == {"GP-03"},
        "refuses a license outside the list": codes([{**first, "license": "GPL-3.0"}, second]) == {"GP-03"},
        "wants a source link for MPL": codes([first, {**second, "source": ""}]) == {"GP-04"},
        "accepts OR with one allowed side": allowed_alternatives("GPL-2.0 OR MIT") == [("MIT",)],
        "reads a slash as OR": alternatives("MIT/Apache-2.0") == [("MIT",), ("Apache-2.0",)],
        "binds AND tighter than OR": alternatives("MIT OR ISC AND Zlib") == [("MIT",), ("ISC", "Zlib")],
        "respects parentheses": alternatives("(MIT OR ISC) AND Zlib") == [("MIT", "Zlib"), ("ISC", "Zlib")],
    }
    return [f"GP-05 {name}" for name, passed in cases.items() if not passed]


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    data = json.loads(LIST.read_text(encoding="utf-8"))
    broken = self_test()
    stale = problems(data, read_inputs())
    for line in broken + stale:
        print(f"HỎNG {line}")
    if stale:
        print(f"Sinh lại danh sách bằng `{COMMAND}` rồi commit {LIST.relative_to(ROOT).as_posix()}.")
    if broken or stale:
        return 1
    print(f"ĐẠT: {len(data['packages'])} mục giấy phép, {len(data['texts'])} văn bản.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
