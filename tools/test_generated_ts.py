"""Tái chạy các ca nghiệm thu P-C01 trên bản sao tạm."""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMANDS_SOURCE = Path("docs/phat-trien/hop-dong/lenh_nen_v0.toml")
ERRORS_SOURCE = Path("docs/phat-trien/hop-dong/loi.toml")
CATALOG_SOURCE = Path("docs/phat-trien/sqlite/danh_muc_ma.toml")
COMMANDS_FILE = Path("app/src/lib/bridge/gen/commands.ts")
CODES_FILE = Path("app/src/lib/types/gen/codes.ts")


class GeneratedTypeScriptTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for relative in (
            COMMANDS_SOURCE, ERRORS_SOURCE, CATALOG_SOURCE,
            COMMANDS_FILE, Path("tools/gen_ts.py"),
            Path("tools/check_generated_ts.py"),
        ):
            target = self.root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, target)
        shutil.copytree(
            ROOT / CODES_FILE.parent, self.root / CODES_FILE.parent, dirs_exist_ok=True,
        )

    def run_tool(self, name):
        return subprocess.run(
            [sys.executable, f"tools/{name}.py"], cwd=self.root,
            capture_output=True, text=True, encoding="utf-8",
        )

    def regenerate(self):
        result = self.run_tool("gen_ts")
        self.assertEqual(result.returncode, 0, result.stderr)

    def read(self, relative):
        return (self.root / relative).read_text(encoding="utf-8")

    def test_signatures_and_wire_calls_match_command_catalog(self):
        names = tomllib.loads(self.read(COMMANDS_SOURCE))["lenh"]
        wrappers = re.findall(
            r"export function (\w+)\(req: (\w+)\): Promise<(\w+)> \{\s*"
            r'return invoke<(\w+)>\("([^"]+)", \{ req \}\)\.catch\(throwAppError\);',
            self.read(COMMANDS_FILE),
        )
        expected = []
        for command in names:
            stem = command.title().replace("_", "")
            name = stem[0].lower() + stem[1:]
            expected.append((name, stem + "Req", stem + "Res", stem + "Res", command))
        self.assertCountEqual(wrappers, expected)
        self.assertEqual(self.read(COMMANDS_FILE).count("return invoke<"), len(names))

    def test_constants_match_catalog_values(self):
        catalog = tomllib.loads(self.read(CATALOG_SOURCE))
        errors = tomllib.loads(self.read(ERRORS_SOURCE))["ma"]
        blocks = re.findall(
            r"export const (\w+) = (\{.*?\}) as const;", self.read(CODES_FILE), re.DOTALL,
        )
        self.assertEqual(
            {name: json.loads(value) for name, value in blocks},
            {
                "KIND": {key: key for key in catalog["kind"]},
                "OPEN_KIND": {
                    group: {key: key for key in data["ma"]}
                    for group, data in catalog["ma_mo"].items()
                },
                "EVENT_KIND": {key: key for key in catalog["event_kind"]},
                "SETTING_KEY": {
                    scope: {key: key for key in keys}
                    for scope, keys in catalog["setting"].items()
                },
                "ERROR_CODE": {key: key for key in errors},
                "ERROR_RETRY": {key: entry["retry"] for key, entry in errors.items()},
            },
        )

    def test_types_use_imports_or_documented_placeholders(self):
        types = self.root / CODES_FILE.parent
        commands = tomllib.loads(self.read(COMMANDS_SOURCE))["lenh"]
        for available in (None, "VaultOpenReq", "VaultOpenRes"):
            with self.subTest(available=available):
                for stem in ("VaultOpenReq", "VaultOpenRes"):
                    (types / f"{stem}.ts").unlink(missing_ok=True)
                if available:
                    (types / f"{available}.ts").write_text(
                        f"export type {available} = {{ path: string }};\n", encoding="utf-8",
                    )
                self.regenerate()
                output = self.read(COMMANDS_FILE)
                for command in commands:
                    for suffix in ("Req", "Res"):
                        stem = command.title().replace("_", "") + suffix
                        imported = f'import type {{ {stem} }} from "../../types/gen/{stem}";'
                        placeholder = f"type {stem} = unknown; // Chờ ts-rs sinh kiểu."
                        if (types / f"{stem}.ts").is_file():
                            self.assertIn(imported, output)
                            self.assertNotIn(placeholder, output)
                        else:
                            self.assertIn(placeholder, output)
                            self.assertNotIn(imported, output)

    def test_checker_requires_catalogued_request_and_response_names(self):
        # Nghiệm thu P-C06: tên kiểu phải chứa đúng tiền tố của lệnh trong danh mục.
        types = self.root / CODES_FILE.parent
        for suffix in ("Req", "Res"):
            name = f"CfgDiagMark{suffix}"
            (types / f"{name}.ts").write_text(
                f"export type {name} = unknown;\n", encoding="utf-8",
            )
        self.regenerate()
        result = self.run_tool("check_generated_ts")
        self.assertEqual(result.returncode, 0, result.stderr)

        for suffix in ("Req", "Res"):
            name = f"DiagMark{suffix}"
            (types / f"{name}.ts").write_text(
                f"export type {name} = unknown;\n", encoding="utf-8",
            )
        result = self.run_tool("check_generated_ts")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("/DiagMarkReq.ts", result.stderr)
        self.assertIn("/DiagMarkRes.ts", result.stderr)

    def test_second_generation_preserves_bytes_and_mtime(self):
        self.regenerate()
        paths = [self.root / relative for relative in (COMMANDS_FILE, CODES_FILE)]
        for path in paths:
            os.utime(path, (1_700_000_000, 1_700_000_000))
        before = [(path.read_bytes(), path.stat().st_mtime_ns) for path in paths]
        self.regenerate()
        self.assertEqual(
            [(path.read_bytes(), path.stat().st_mtime_ns) for path in paths], before,
        )

    def test_checker_rejects_each_changed_source_until_regenerated(self):
        for relative, stale in (
            (COMMANDS_SOURCE, [COMMANDS_FILE]),
            (CATALOG_SOURCE, [CODES_FILE]),
            (ERRORS_SOURCE, [COMMANDS_FILE, CODES_FILE]),
        ):
            with self.subTest(source=relative):
                path = self.root / relative
                with path.open("a", encoding="utf-8") as source:
                    source.write("\n# Nghiệm thu P-C01: đổi nguồn trước khi sinh lại.\n")
                result = self.run_tool("check_generated_ts")
                self.assertEqual(result.returncode, 1, result.stderr)
                for output in stale:
                    self.assertIn(output.as_posix(), result.stderr)
                self.regenerate()
                result = self.run_tool("check_generated_ts")
                self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
