"""Chạy bộ thử phiên bản với chính rusqlite mà Cargo dựng cho lõi."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    build = subprocess.run(
        ["cargo", "build", "--locked", "-p", "lilikan-core", "--message-format=json"],
        cwd=ROOT, stdout=subprocess.PIPE, encoding="utf-8",
    )
    artifacts = [json.loads(line) for line in build.stdout.splitlines()]
    if build.returncode:
        for item in artifacts:
            if item["reason"] == "compiler-message" and item["message"]["rendered"]:
                print(item["message"]["rendered"], file=sys.stderr, end="")
        return build.returncode

    # Cargo chọn rlib từ đúng đồ thị phụ thuộc và feature của lõi.
    libraries = [
        (item["target"]["name"], Path(filename))
        for item in artifacts
        if item["reason"] == "compiler-artifact"
        for filename in item["filenames"]
        if filename.endswith(".rlib")
    ]
    [library] = [path for name, path in libraries if name == "rusqlite"]
    dependency_dirs = sorted({path.parent for _, path in libraries})
    link_args = [
        arg for directory in dependency_dirs for arg in ("-L", f"dependency={directory}")
    ]
    with tempfile.TemporaryDirectory() as directory:
        executable = Path(directory) / (
            "sqlite-version.exe" if os.name == "nt" else "sqlite-version"
        )
        subprocess.run(
            [
                "rustc", "--edition=2024", "--test", "tools/test_bundled_sqlite.rs",
                "--extern", f"rusqlite={library}", *link_args,
                "-o", str(executable),
            ],
            cwd=ROOT, check=True,
        )
        return subprocess.run([str(executable)], cwd=ROOT).returncode


if __name__ == "__main__":
    sys.exit(main())
