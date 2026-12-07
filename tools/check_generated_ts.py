"""Kiểm các tệp TypeScript đã lưu khớp với các nguồn TOML."""

import sys

from gen_ts import CONTRACTS, ROOT, TYPES_DIR, command_type_stem, generate, read_toml


def unknown_command_types() -> list[str]:
    commands, _ = read_toml(CONTRACTS / "lenh_nen_v0.toml")
    expected = {
        command_type_stem(command) + suffix
        for command in commands["lenh"]
        for suffix in ("Req", "Res")
    }
    # ts-rs sinh một tệp cùng tên cho mỗi kiểu.
    return sorted(
        path.relative_to(ROOT).as_posix()
        for path in TYPES_DIR.rglob("*.ts")
        if path.is_file()
        and path.stem.endswith(("Req", "Res"))
        and path.stem not in expected
    )


def main() -> int:
    stale = []
    for path, content in generate().items():
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            stale.append(path.relative_to(ROOT).as_posix())
    unknown = unknown_command_types()
    for path in unknown:
        print(
            f"Generated command type has no matching command in lenh_nen_v0.toml: {path}",
            file=sys.stderr,
        )
    if stale:
        for path in stale:
            print(f"Generated file missing or stale: {path}", file=sys.stderr)
        print("Run python3 tools/gen_ts.py and commit the generated files.", file=sys.stderr)
    if stale or unknown:
        return 1
    print("Generated TypeScript matches its TOML sources.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
