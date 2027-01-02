"""Tái chạy các ca nghiệm thu P-C01, P-C06 và P-C09 trên bản sao tạm."""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import textwrap
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COMMANDS_SOURCE = Path("docs/phat-trien/hop-dong/lenh_nen_v0.toml")
ERRORS_SOURCE = Path("docs/phat-trien/hop-dong/loi.toml")
CATALOG_SOURCE = Path("docs/phat-trien/sqlite/danh_muc_ma.toml")
PARAMS_SOURCE = Path("docs/phat-trien/sqlite/tham_so_mac_dinh.toml")
COMMANDS_FILE = Path("app/src/lib/bridge/gen/commands.ts")
CODES_FILE = Path("app/src/lib/types/gen/codes.ts")
PARAMS_FILE = Path("app/src/lib/types/gen/params.ts")
# Job Lõi Rust chia theo loại bộ thử (P-C45). Ba nhóm cờ này phủ mọi bộ thử của Cargo đúng một lần.
RUST_TEST_SHARDS = {"1/2": ("--bins --test '*'", "--doc"), "2/2": ("--lib",)}
RUST_TEST_SCOPES = {"Linux": "--workspace", "Windows": "--workspace --exclude lilikan"}


class GeneratedTypeScriptTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for relative in (
            COMMANDS_SOURCE, ERRORS_SOURCE, CATALOG_SOURCE, PARAMS_SOURCE,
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

    def commit_fixture(self):
        for args in (
            ("init", "-q"),
            ("add", "."),
            ("-c", "user.name=Test", "-c", "user.email=test@example.com",
             "commit", "--no-gpg-sign", "-qm", "Fixture"),
        ):
            subprocess.run(["git", *args], cwd=self.root, check=True)

    def workflow_job(self, workflow, job_name):
        # Dừng tại job kế tiếp để lệnh của job khác không thể làm ca này xanh.
        job = workflow.split(f"\n  {job_name}:\n", 1)[1]
        return re.split(r"^  [\w-]+:", job, maxsplit=1, flags=re.MULTILINE)[0]

    def generated_check_command(self, workflow, job_name, test_commands):
        job = self.workflow_job(workflow, job_name)
        step = re.search(
            r"^      - name: Kiểu TypeScript sinh ra đã được commit\n"
            # Dòng `if:` tùy chọn (bước chỉ chạy khi PR có đổi mã, thêm ở #103).
            r"(?:        if: [^\n]+\n)?"
            r"        shell: bash\n"
            r"        run: (?P<command>[^\n]+)\n"
            r"(?P<block>(?:^          [^\n]*\n)*)",
            job, re.MULTILINE,
        )
        self.assertIsNotNone(step, job_name)
        for test_command in test_commands:
            self.assertIn(f"\n      - run: {test_command}\n", job[:step.start()], job_name)
        command = step["command"]
        return textwrap.dedent(step["block"]) if command == "|" else command

    def run_rust_generated_check(self):
        workflow = (ROOT / ".github/workflows/kiem.yml").read_text(encoding="utf-8")
        command = self.generated_check_command(workflow, "rust", (
            f"cargo test --no-fail-fast {scope} {target}"
            for scope in RUST_TEST_SCOPES.values()
            for targets in RUST_TEST_SHARDS.values() for target in targets
        ))
        tauri_command = self.generated_check_command(workflow, "tauri", (
            "cargo test --no-fail-fast -p lilikan",
        ))
        # Hai job dùng cùng lệnh nên chỉ cần chạy một lần trên mỗi cây thử.
        self.assertEqual(command, tauri_command)
        return subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", command], cwd=self.root,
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

    def test_rust_check_rejects_untracked_diag_mark_exports(self):
        # Nghiệm thu P-C06: tái hiện hai đầu ra ts-rs của P-C05 tại cdc25f6.
        self.commit_fixture()
        exports = {
            "DiagMarkReq": "{ op_id: OpId, observation: DiagObservation, }",
            "DiagMarkRes": "{ accepted: boolean, }",
        }
        for name, fields in exports.items():
            path = self.root / CODES_FILE.with_name(f"{name}.ts")
            path.write_text(f"export type {name} = {fields};\n", encoding="utf-8")

        result = self.run_rust_generated_check()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        for name in exports:
            self.assertIn(f"/gen/{name}.ts", result.stderr)

    def test_rust_check_rejects_changes_in_both_generated_directories(self):
        # Nghiệm thu P-C06: Git phải thấy cả tệp mới lẫn tệp đã theo dõi bị sửa.
        self.commit_fixture()
        for relative in (CODES_FILE, COMMANDS_FILE):
            with self.subTest(directory=relative.parent):
                path = self.root / relative.with_name("Extra.ts")
                path.write_text("export type Extra = string;\n", encoding="utf-8")
                result = self.run_rust_generated_check()
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(f"?? {path.relative_to(self.root).as_posix()}", result.stdout)
                path.unlink()

        path = self.root / CODES_FILE.with_name("OpId.ts")
        with path.open("a", encoding="utf-8") as output:
            output.write("\n")
        result = self.run_rust_generated_check()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(path.relative_to(self.root).as_posix(), result.stdout)

    def test_rust_shards_split_every_test_target_once_per_os(self):
        # Nghiệm thu P-C45: thêm, bớt hay lặp một lệnh thử ở phần nào cũng đỏ.
        workflow = (ROOT / ".github/workflows/kiem.yml").read_text(encoding="utf-8")
        job = self.workflow_job(workflow, "rust")
        self.assertIn(f"\n        shard: [{', '.join(RUST_TEST_SHARDS)}]\n", job)
        steps = []
        for command, condition in re.findall(
            r"^ +(?:- )?run: (cargo test[^\n]*)\n(?: +if: ([^\n]+)\n)?", job, re.MULTILINE,
        ):
            shard = re.findall(r"matrix\.shard == '([^']+)'", condition)
            system = re.findall(r"runner\.os == '([^']+)'", condition)
            steps.append((command, shard, system))
        self.assertCountEqual(steps, [
            (f"cargo test --no-fail-fast {scope} {target}", [shard], [system])
            for system, scope in RUST_TEST_SCOPES.items()
            for shard, targets in RUST_TEST_SHARDS.items() for target in targets
        ])
        self.assertEqual(job.count("cargo test"), len(steps))

    def test_a_failed_rust_step_keeps_the_other_steps_running(self):
        # Nghiệm thu P-C50, hàng 19: một phần đỏ không hủy phần kia, và ca trong tài liệu vẫn chạy sau ca đỏ.
        workflow = (ROOT / ".github/workflows/kiem.yml").read_text(encoding="utf-8")
        job = self.workflow_job(workflow, "rust")
        self.assertIn("\n    strategy:\n      fail-fast: false\n", job)
        conditions = re.findall(r"run: cargo test[^\n]* --doc\n +if: ([^\n]+)\n", job)
        self.assertEqual(len(conditions), len(RUST_TEST_SCOPES))
        for condition in conditions:
            self.assertIn("!cancelled() && steps.clippy.outcome == 'success'", condition)

    def test_rust_shards_check_generated_types_and_cache_separately(self):
        # Nghiệm thu P-C45: phần này không sinh lại kiểu của phần kia, và hai phần không dùng chung đệm.
        workflow = (ROOT / ".github/workflows/kiem.yml").read_text(encoding="utf-8")
        job = self.workflow_job(workflow, "rust")
        self.assertRegex(
            job,
            r"\n      - name: Kiểu TypeScript sinh ra đã được commit\n"
            r"        if: \$\{\{ !cancelled\(\) \}\}\n",
        )
        self.assertRegex(
            job,
            r"\n      - uses: Swatinem/rust-cache@v2\n        with:\n(?: +#[^\n]*\n)*"
            r"          key: \$\{\{ matrix\.shard \}\}\n",
        )

    def test_rust_check_accepts_a_clean_generated_tree(self):
        # Nghiệm thu P-C06: đầu ra đúng hợp đồng và đã commit phải đạt.
        self.commit_fixture()
        result = self.run_rust_generated_check()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_second_generation_preserves_bytes_and_mtime(self):
        self.regenerate()
        paths = [self.root / relative for relative in (COMMANDS_FILE, CODES_FILE, PARAMS_FILE)]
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

    def test_checker_rejects_changed_parameter_value_until_regenerated(self):
        # Nghiệm thu P-C09: đổi giá trị thật trong bản sao của danh mục.
        source = self.read(PARAMS_SOURCE)
        default = tomllib.loads(source)["luu"]["tu_luu_lang"]
        old_value = default["gia_tri"]
        unit = default["don_vi"]
        new_value = old_value + 1
        updated, count = re.subn(
            rf"^(tu_luu_lang = \{{ gia_tri = ){old_value},",
            lambda match: f"{match[1]}{new_value},",
            source,
            flags=re.MULTILINE,
        )
        self.assertEqual(count, 1)
        (self.root / PARAMS_SOURCE).write_text(updated, encoding="utf-8")

        result = self.run_tool("check_generated_ts")
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn(PARAMS_FILE.as_posix(), result.stderr)
        self.assertNotIn(CODES_FILE.as_posix(), result.stderr)
        self.assertNotIn(COMMANDS_FILE.as_posix(), result.stderr)

        self.regenerate()
        result = self.run_tool("check_generated_ts")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(f'"tu_luu_lang": {new_value}, // Đơn vị: {unit}', self.read(PARAMS_FILE))


if __name__ == "__main__":
    unittest.main()
