"""Kiểm các tệp TypeScript đã lưu khớp với hợp đồng v0."""

import sys

from gen_ts import ROOT, generate


def main() -> int:
    stale = []
    for path, content in generate().items():
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            stale.append(path.relative_to(ROOT).as_posix())
    if stale:
        for path in stale:
            print(f"Generated file missing or stale: {path}", file=sys.stderr)
        print("Run python3 tools/gen_ts.py and commit the generated files.", file=sys.stderr)
        return 1
    print("Generated TypeScript matches its TOML sources.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
