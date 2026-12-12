#!/usr/bin/env python3
"""Kiểm độc lập gói thư mục v2 và các ca P-D03 bằng thư viện chuẩn."""

import argparse
import hashlib
import json
import re
import sqlite3
import tomllib
from collections import defaultdict
from contextlib import closing
from dataclasses import dataclass
from decimal import Decimal
from pathlib import Path, PurePosixPath
from tempfile import TemporaryDirectory
from uuid import UUID


HERE = Path(__file__).resolve().parent
FIXTURES = HERE / "mau-bo-tep"
with (HERE.parent / "sqlite/tham_so_mac_dinh.toml").open("rb") as stream:
    PACKAGE_PARAMS = tomllib.load(stream)["goi"]
FORMAT_VERSION = PACKAGE_PARAMS["phien_ban_dinh_dang"]["gia_tri"]
BATCH_RECORDS = PACKAGE_PARAMS["lo_ban_ghi"]["gia_tri"]
BATCH_BYTES = PACKAGE_PARAMS["lo_byte"]["gia_tri"] * 1024**2
# Phiên bản cây nội dung độc lập với phiên bản định dạng gói (17 §7.4).
CONTENT_SCHEMA = 1
MANIFEST = "manifest.json"
RECORD_DIRS = {"records/core", "records/documents", "records/references", "records/assets"}
KNOWN_CODECS = {"wiki"}
SHA256 = re.compile(r"[0-9a-f]{64}")


class PackageError(ValueError):
    def __init__(self, path, detail):
        self.path = path
        self.detail = detail
        super().__init__(f"{path}: {detail}")


@dataclass(frozen=True)
class Entry:
    path: str
    kind: str
    size: int
    sha256: str
    codec: str | None


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def is_hash(value):
    return isinstance(value, str) and SHA256.fullmatch(value) is not None


def asset_path(digest):
    return f"assets/{digest[:2]}/{digest}"


def relative_path(value):
    if isinstance(value, str) and value and not any(char in value for char in "\\:\0"):
        path = PurePosixPath(value)
        if (
            path.parts
            and not path.is_absolute()
            and ".." not in path.parts
            and path.as_posix() == value
        ):
            return path
    raise PackageError(MANIFEST, f"invalid relative path {value!r}")


def read_file(root, path):
    try:
        file = (root / path).resolve()
        if not file.is_relative_to(root):
            raise PackageError(path, "file resolves outside the package")
        return file.read_bytes()
    except FileNotFoundError as error:
        raise PackageError(path, "file is missing") from error
    except (OSError, RuntimeError) as error:
        raise PackageError(path, f"cannot read file: {error}") from error


def read_object(data, path, line=None):
    try:
        value = json.loads(data)
    except ValueError as error:
        detail = f"invalid JSON: {error}"
        raise PackageError(path, f"line {line}: {detail}" if line else detail) from error
    if not isinstance(value, dict):
        detail = "expected a JSON object"
        raise PackageError(path, f"line {line}: {detail}" if line else detail)
    return value


def entry_from_manifest(item, module_dirs):
    if not isinstance(item, dict):
        raise PackageError(MANIFEST, "expected an object in files")
    path = relative_path(item.get("path"))
    kind, size, digest, codec = (item.get(key) for key in ("kind", "bytes", "sha256", "codec"))
    if type(size) is not int or size < 0 or not is_hash(digest):
        raise PackageError(MANIFEST, f"invalid size or SHA-256 for {path}")
    parent = path.parent.as_posix()
    if kind == "records" and parent.startswith("records/modules/"):
        if not isinstance(codec, str) or module_dirs.get(codec) != parent:
            raise PackageError(MANIFEST, f"codec {codec!r} does not map to {parent} for {path}")
    elif codec is not None:
        raise PackageError(MANIFEST, f"unexpected codec on {path}")

    batch_name = re.fullmatch(r"[0-9]{6}\.jsonl", path.name)
    matches_layout = (
        (kind == "records" and batch_name and (parent in RECORD_DIRS or codec is not None))
        or (kind == "content" and batch_name and parent == "content")
        or (kind == "asset" and path.as_posix() == asset_path(digest))
        or (kind == "readable" and parent == "readable" and path.suffix == ".md")
    )
    if not matches_layout:
        raise PackageError(MANIFEST, f"invalid path for {kind!r} file: {path}")
    return Entry(path.as_posix(), kind, size, digest, codec)


def read_manifest(root):
    manifest = read_object(read_file(root, MANIFEST).decode("utf-8"), MANIFEST)
    version = manifest.get("format_version")
    if type(version) is not int or version != FORMAT_VERSION:
        raise PackageError(MANIFEST, f"unsupported format_version {version!r}")
    if "min_reader_format_version" in manifest:
        minimum = manifest["min_reader_format_version"]
        if type(minimum) is not int or not 1 <= minimum <= FORMAT_VERSION:
            raise PackageError(MANIFEST, f"unsupported min_reader_format_version {minimum!r}")
    module_dirs = manifest.get("module_codecs")
    if not isinstance(module_dirs, dict):
        raise PackageError(MANIFEST, "module_codecs must map codec names to directories")
    for codec, directory in module_dirs.items():
        path = relative_path(directory)
        if path.parts != ("records", "modules", codec):
            raise PackageError(MANIFEST, f"invalid directory {directory!r} for codec {codec!r}")

    files = manifest.get("files")
    if not isinstance(files, list):
        raise PackageError(MANIFEST, "files must be a list")
    entries = {}
    for item in files:
        entry = entry_from_manifest(item, module_dirs)
        if entry.path in entries:
            raise PackageError(MANIFEST, f"duplicate file entry {entry.path}")
        entries[entry.path] = entry
    unused_codecs = module_dirs.keys() - {entry.codec for entry in entries.values()}
    if unused_codecs:
        raise PackageError(MANIFEST, f"no batch declared for codec(s) {', '.join(sorted(unused_codecs))}")
    return entries, sorted(module_dirs.keys() - KNOWN_CODECS)


def checked_data(root, entry):
    data = read_file(root, entry.path)
    if len(data) != entry.size:
        raise PackageError(entry.path, f"size mismatch (expected {entry.size}, got {len(data)})")
    if sha256(data) != entry.sha256:
        raise PackageError(entry.path, "SHA-256 mismatch")
    return data


def batch_rows(data, path, record_limit):
    try:
        lines = data.decode("utf-8").removesuffix("\n").split("\n")
    except UnicodeDecodeError as error:
        raise PackageError(path, "batch is not UTF-8") from error
    if len(lines) > record_limit:
        raise PackageError(path, f"batch has {len(lines)} records, limit is {record_limit}")
    # Một bản ghi lớn theo 17 §7.2 được đặt riêng; giới hạn đọc của A18 chưa áp dụng ở đây.
    if len(data) > BATCH_BYTES and len(lines) != 1:
        raise PackageError(path, f"multi-record batch exceeds {BATCH_BYTES} bytes")
    for index, line in enumerate(lines, 1):
        yield read_object(line, path, index)


def content_key_digest(key):
    prefix = f"{CONTENT_SCHEMA}:"
    if isinstance(key, str) and key.startswith(prefix) and is_hash(key[len(prefix):]):
        return key[len(prefix):]
    return None


def canonical_json(value):
    # Theo 17 §5.3, serde_json và repr(float) cùng dùng chữ số ngắn nhất
    # giữ nguyên binary64. Miền viết thập phân của serde_json bắt đầu ở 1e-5.
    if isinstance(value, float):
        significand, scientific, exponent = repr(value).partition("e")
        if scientific:
            power = int(exponent)
            if power == -5:
                return format(Decimal(repr(value)), "f")
            return f"{significand}e{power:+d}"
    if isinstance(value, dict):
        fields = (
            f"{json.dumps(key, ensure_ascii=False)}:{canonical_json(value[key])}"
            for key in sorted(value)
        )
        return "{" + ",".join(fields) + "}"
    if isinstance(value, list):
        return "[" + ",".join(map(canonical_json, value)) + "]"
    return json.dumps(value, ensure_ascii=False, allow_nan=False)


def check_content(row, path):
    key, version, digest, tree = (row.get(name) for name in ("content_key", "schema_version", "sha256", "tree"))
    if (
        type(version) is not int
        or version != CONTENT_SCHEMA
        or not is_hash(digest)
        or content_key_digest(key) != digest
    ):
        raise PackageError(path, f"invalid content_key, schema_version or SHA-256 for {key!r}")
    if not isinstance(tree, dict):
        raise PackageError(path, f"expected a JSON tree for {key}")
    try:
        raw = canonical_json(tree).encode("utf-8")
    except ValueError as error:
        raise PackageError(path, f"cannot encode JSON tree for {key}") from error
    if sha256(raw) != digest:
        raise PackageError(path, f"canonical content SHA-256 mismatch for {key}")
    return key


def check_package(package, record_limit):
    root = package.resolve()
    try:
        entries, unknown_codecs = read_manifest(root)
    except UnicodeDecodeError:
        return [PackageError(MANIFEST, "manifest is not UTF-8")], []
    except PackageError as error:
        return [error], []

    contents = {}
    revision_keys = {}
    asset_refs = {}
    errors = []
    for entry in entries.values():
        try:
            data = checked_data(root, entry)
            if entry.kind == "content":
                for row in batch_rows(data, entry.path, record_limit):
                    key = check_content(row, entry.path)
                    if key in contents:
                        raise PackageError(entry.path, f"duplicate content row for {key}")
                    contents[key] = entry.path
            elif entry.kind == "records":
                for row in batch_rows(data, entry.path, record_limit):
                    kind, version = row.get("kind"), row.get("codec_version")
                    if not isinstance(kind, str) or not kind or type(version) is not int or version < 1:
                        raise PackageError(entry.path, "invalid record kind or codec_version")
                    # Nội dung codec mô-đun do bộ đọc mô-đun diễn giải.
                    if entry.codec is not None:
                        continue
                    if kind == "doc_revision":
                        key = row.get("content_key")
                        if content_key_digest(key) is None:
                            raise PackageError(entry.path, f"invalid revision content_key {key!r}")
                        revision_keys.setdefault(key, entry.path)
                    elif kind == "asset":
                        digest = row.get("sha256")
                        if not is_hash(digest):
                            raise PackageError(entry.path, "invalid asset record SHA-256")
                        asset_refs.setdefault(asset_path(digest), entry.path)
        except PackageError as error:
            errors.append(error)

    # Lô hỏng có thể làm thiếu dữ liệu cho kiểm tra chéo, nên chỉ so khi đã đọc đủ.
    if not errors:
        for key in sorted(revision_keys.keys() - contents.keys()):
            errors.append(PackageError(revision_keys[key], f"no content row for {key}"))
        for key in sorted(contents.keys() - revision_keys.keys()):
            errors.append(PackageError(contents[key], f"unreferenced content row for {key}"))
        for path in sorted(asset_refs.keys() - entries.keys()):
            errors.append(PackageError(asset_refs[path], f"asset file {path} is not declared"))
        actual = {
            file.relative_to(root).as_posix()
            for directory in ("records", "content", "assets")
            for file in (root / directory).rglob("*")
            if file.is_file()
        }
        for path in sorted(actual - entries.keys()):
            errors.append(PackageError(path, "file is not declared in the manifest"))
    return errors, unknown_codecs


def report(package, errors, unknown_codecs):
    for codec in unknown_codecs:
        print(f"NOTE · {package.name}/{MANIFEST}: unsupported module codec {codec!r}")
    for error in errors:
        print(f"FAIL · {package.name}/{error}")
    if not errors:
        print(f"OK · {package.name}")



def fixture_rows(package, path):
    return batch_rows((package / path).read_bytes(), path, BATCH_RECORDS)


def check_core_restore(package, expected_chapters):
    # Thử các lô mẫu trên DDL thật. Bộ kiểm định dạng của gói tùy ý vẫn chỉ đọc tệp.
    rows = defaultdict(list)
    for row in fixture_rows(package, "records/core/000001.jsonl"):
        rows[row["kind"]].append(row)
    tables = (
        ("scope", "scopes", "", "scope_id scope_kind created_utc_ms"),
        ("story", "stories", "story_id", "title created_utc_ms updated_utc_ms"),
        ("context", "contexts", "context_id", "scope_id context_kind name created_utc_ms"),
        ("volume", "volumes", "volume_id", "story_id title sort_key created_utc_ms"),
        ("chapter_kind", "chapter_kinds", "", "story_id kind_id name counts_in_order numbering builtin sort"),
        ("chapter", "chapters", "chapter_id", "story_id title kind_id created_utc_ms"),
        ("chapter_placement", "chapter_placements", "", "context_id chapter_id story_id volume_id sort_key"),
    )

    def sql_value(row, field):
        value = row.get(field, "main" if field == "kind_id" and row["kind"] == "chapter" else None)
        if value is not None and field.endswith("_id") and field != "kind_id":
            return UUID(value).bytes
        return value

    with closing(sqlite3.connect(":memory:")) as conn:
        conn.execute("PRAGMA foreign_keys = ON")
        for migration in sorted((HERE.parent / "sqlite/workspace/nen").glob("*.sql")):
            conn.executescript(migration.read_text(encoding="utf-8"))
        with conn:
            for kind in ("library", "story", "context", "volume", "chapter"):
                for row in rows[kind]:
                    identifier = UUID(row["id"]).bytes
                    scope = UUID(row.get("story_id", row.get("scope_id", row["id"]))).bytes
                    created = row.get("created_utc_ms", 1)
                    conn.execute(
                        "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, "
                        "created_utc_ms, updated_utc_ms) VALUES (?, ?, 'n2', ?, ?, ?)",
                        (identifier, kind, scope, created, row.get("updated_utc_ms", created)),
                    )
            for kind, table, primary, names in tables:
                fields = names.split()
                columns = [primary, *fields] if primary else fields
                for row in rows[kind]:
                    values = [sql_value(row, field) for field in fields]
                    if primary:
                        values.insert(0, UUID(row["id"]).bytes)
                    conn.execute(
                        f"INSERT INTO {table} ({', '.join(columns)}) "
                        f"VALUES ({', '.join('?' for _ in columns)})",
                        values,
                    )
        kinds = conn.execute(
            "SELECT kind_id, name, counts_in_order, numbering, builtin, sort "
            "FROM chapter_kinds ORDER BY kind_id"
        ).fetchall()
        assert kinds == [
            ("main", "Chương", 1, "main_seq", 1, 0),
            ("side", "Ngoại truyện", 1, "main_seq", 1, 0),
        ], kinds
        assert conn.execute("SELECT count(*) FROM stories").fetchone() == (1,)
        assert conn.execute("SELECT count(*) FROM chapters").fetchone() == (expected_chapters,)
        assert conn.execute("PRAGMA foreign_key_check").fetchall() == []


def check_shared_revision():
    package = FIXTURES / "goi-truyen"
    rows = list(fixture_rows(package, "records/documents/000001.jsonl"))
    revisions = {row["id"]: row for row in rows if row["kind"] == "doc_revision"}
    assert len(revisions) == 4
    assert len({row["content_key"] for row in revisions.values()}) == 3
    restored, = [row for row in revisions.values() if row["parent_revision_id"] is not None]
    source = revisions[restored["parent_revision_id"]]
    assert restored["save_kind"] == "restore", restored["save_kind"]
    assert restored["is_content_write"] == 0 and source["is_content_write"] == 1
    for field in ("doc_id", "version_id", "context_id", "content_key"):
        assert restored[field] == source[field], field
    assert restored["saved_utc_ms"] > source["saved_utc_ms"]
    head, = [row for row in rows if row["kind"] == "doc_head" and row["doc_id"] == source["doc_id"]]
    assert head["working_revision_id"] == restored["id"]
    assert head["last_content_write_utc_ms"] == source["saved_utc_ms"]
    tip, = [row for row in rows if row["kind"] == "doc_version_tip" and row["doc_id"] == source["doc_id"]]
    assert tip["revision_id"] == restored["id"]
    assert any(
        row["kind"] == "doc_pin" and row["reason_code"] == "version_source"
        and row["revision_id"] == source["id"] and row["reason_ref"] == restored["id"]
        for row in rows
    )


def check_number_encoding():
    row = next(fixture_rows(FIXTURES / "goi-truyen", "content/000001.jsonl"))
    # Đáp án của ca duyệt D lấy từ byte chưa nén mà lõi lưu.
    row["tree"]["attrs"] = {"weight": 1e-7}
    row["sha256"] = "65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604"
    row["content_key"] = f"1:{row['sha256']}"
    check_content(row, "content/000001.jsonl")

    # Hai phía biên dạng thập phân, số mũ dương và số 0 có dấu của binary64.
    literals = ("1e-7", "1e-6", "0.00001", "0.0001", "1000000000000000.0", "1e+16", "-0.0")
    tree_json = '{"attrs":{"values":[' + ",".join(literals) + ']},"type":"doc"}'
    digest = sha256(tree_json.encode("utf-8"))
    check_content(
        {"content_key": f"1:{digest}", "schema_version": CONTENT_SCHEMA,
         "sha256": digest, "tree": json.loads(tree_json)},
        "content/number-boundaries",
    )


def check_reader_requirement():
    with TemporaryDirectory() as directory:
        package = Path(directory)
        manifest = {"format_version": FORMAT_VERSION, "module_codecs": {}, "files": []}
        for minimum in (FORMAT_VERSION, FORMAT_VERSION + 1):
            manifest["min_reader_format_version"] = minimum
            (package / MANIFEST).write_text(json.dumps(manifest), encoding="utf-8")
            errors, _ = check_package(package, BATCH_RECORDS)
            if minimum == FORMAT_VERSION:
                assert not errors, errors
            else:
                assert len(errors) == 1 and errors[0].path == MANIFEST, errors
                assert "min_reader_format_version" in errors[0].detail


def run_regressions():
    failed = False
    for name, check, args in (
        ("A · goi-truyen SQLite", check_core_restore, (FIXTURES / "goi-truyen", 3)),
        ("B · shared restore revision", check_shared_revision, ()),
        ("C · goi-codec-la SQLite", check_core_restore, (FIXTURES / "goi-codec-la", 0)),
        ("D · content number encoding", check_number_encoding, ()),
        ("reader requirement", check_reader_requirement, ()),
    ):
        try:
            check(*args)
        except (AssertionError, sqlite3.Error, KeyError, ValueError) as error:
            print(f"FAIL · {name}: {error}")
            failed = True
        else:
            print(f"OK · {name}")
    return failed


def check_fixtures():
    failed = False
    for name, limit, expected_codecs in (
        ("goi-truyen", BATCH_RECORDS, []),
        ("goi-hai-lo", 4, []),
        ("goi-codec-la", BATCH_RECORDS, ["xyz"]),
    ):
        package = FIXTURES / name
        errors, unknown_codecs = check_package(package, limit)
        report(package, errors, unknown_codecs)
        if unknown_codecs != expected_codecs:
            print(f"FAIL · {name}/{MANIFEST}: expected unsupported codecs {expected_codecs}")
            failed = True
        failed |= bool(errors)

    # Chỉ đạt khi báo đúng tệp và đúng nguyên nhân đã gieo vào gói.
    bad_packages = {
        "sua-1-byte-lo": ("records/core/000001.jsonl", "SHA-256 mismatch"),
        "thieu-1-anh": (
            "assets/d3/d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb",
            "file is missing",
        ),
        "hash-sai-trong-manifest": ("records/documents/000001.jsonl", "SHA-256 mismatch"),
        "khoa-noi-dung-khong-co-dong": ("records/documents/000001.jsonl", "no content row"),
        "dong-noi-dung-thua": ("content/000001.jsonl", "unreferenced content row"),
        "revision-tro-khoa-la": ("records/documents/000001.jsonl", "invalid revision content_key"),
        "duong-dan-tuyet-doi": (MANIFEST, "invalid relative path"),
        "format-version-3": (MANIFEST, "unsupported format_version 3"),
    }
    for name, (path, cause) in bad_packages.items():
        package = FIXTURES / "hong" / name
        errors, unknown_codecs = check_package(package, BATCH_RECORDS)
        if len(errors) == 1 and errors[0].path == path and errors[0].detail.startswith(cause):
            print(f"OK · hong/{name}/{errors[0]}")
        else:
            print(f"FAIL · hong/{name}/{path}: expected {cause}")
            report(package, errors, unknown_codecs)
            failed = True
    regression_failed = run_regressions()
    return int(failed or regression_failed)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("package", type=Path, nargs="?", help="kiểm riêng một thư mục gói")
    parser.add_argument("--lo-ban-ghi", type=int, help="ngưỡng số bản ghi dùng khi kiểm riêng")
    args = parser.parse_args()
    if args.lo_ban_ghi is not None and (args.package is None or args.lo_ban_ghi < 1):
        parser.error("--lo-ban-ghi requires a package path and a positive value")
    if args.package is None:
        return check_fixtures()
    errors, codecs = check_package(args.package, args.lo_ban_ghi or BATCH_RECORDS)
    report(args.package, errors, codecs)
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
