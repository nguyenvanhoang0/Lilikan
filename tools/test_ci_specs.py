"""Bộ thử của tools/ci_specs.py (phiếu P-C51): chọn đúng tệp thử theo thay đổi, và chạy mọi ca khi không chắc."""

import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

import ci_specs  # noqa: E402

COMMANDS = """// docs/hop-dong/lenh.toml · SHA-256 aaaa
import { invoke } from "@tauri-apps/api/core";
import type { SearchQueryReq } from "../../types/gen/SearchQueryReq";
export function searchQuery(req: SearchQueryReq) {
  return invoke("search_query", { req });
}
"""
FILES = {
    "app/src/app/App.svelte": '<script>import Search from "../lib/features/search/SearchPage.svelte"; import Wiki from "../lib/features/wiki/Wiki.svelte"; t("library.open");</script>',
    "app/src/app/main.ts": 'import { sample } from "../lib/bridge/sample-commands";\nimport { find } from "../lib/bridge/sample-search";\n',
    "app/src/lib/features/search/SearchPage.svelte": '<script>import { searchQuery } from "../../bridge/gen/commands"; import { rows } from "./rows"; t("search.title");</script>',
    "app/src/lib/features/search/rows.ts": "export const rows = 1;\nexport interface Row {}\n",
    "app/src/lib/features/search/tabs.ts": "export const tabs = 1;\n",
    "app/src/lib/features/quick/Quick.svelte": '<script>import { rows } from "../search/rows"; t("search.placeholder");</script>',
    "app/src/lib/features/wiki/Wiki.svelte": '<script>import type { Row } from "../search/rows"; import { type Row as R } from "../search/rows";</script>',
    "app/src/lib/features/library/Library.svelte": "<script></script>",
    "app/src/lib/workspace/layout.ts": 'import { tabs } from "../features/search/tabs";\n',
    "app/src/lib/ui/Button.svelte": "<button></button>",
    "app/src/lib/shell/Toast.svelte": "<p></p>",
    "app/src/lib/bridge/gen/commands.ts": COMMANDS,
    "app/src/lib/bridge/sample-commands.ts": "export const sample = 1;\n",
    "app/src/lib/bridge/sample-search.ts": "export const find = { searchQuery() {} };\n",
    "app/src/lib/bridge/sample-helper.ts": "export const helper = 1;\n",
    "app/src/lib/types/gen/SearchQueryReq.ts": "// Sinh\nexport type SearchQueryReq = { text: string };\n",
    "app/src/lib/types/gen/params.ts": "// SHA-256 aaaa\nexport const PARAMS = { a: 1 };\n",
    "app/src/lib/i18n/vi.json": json.dumps({"search.title": "Tìm", "search.placeholder": "Gõ", "library.open": "Mở", "shell.close": "Đóng"}),
    "app/tests/core.spec.js": "// nhóm: chinh\n",
    "app/tests/search.spec.js": "// nhóm: search\n",
    "app/tests/live-search.spec.js": "// nhóm: search, library\n",
    "app/tests/quick.spec.js": "// nhóm: quick\n",
    "app/tests/wiki.spec.js": '// nhóm: wiki\nimport { rows } from "./support/rows.js";\n',
    "app/tests/library.spec.js": "// nhóm: library\nawait readFile('./fixtures/shelf.json')\n",
    "app/tests/support/rows.js": 'import "./deep.js";\n',
    "app/tests/support/deep.js": "export {};\n",
    "app/tests/support/lonely.js": "export {};\n",
    "app/tests/fixtures/shelf.json": "{}",
}
CORE, SEARCH, LIVE, QUICK, WIKI, LIBRARY = (f"{name}.spec.js" for name in ("core", "search", "live-search", "quick", "wiki", "library"))
REPEATS = re.compile(r"@lap\b")


class CiSpecs(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        for name, text in FILES.items():
            self.write(name, text)

    def write(self, name, text):
        target = self.root / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def choose(self, *files):
        """Lựa chọn khi PR đổi `files`. Tệp mã còn nguyên nội dung mẫu thì thêm một dòng, để là có đổi lúc chạy."""
        for name in files:
            target = self.root / name
            if name.endswith(".ts") and target.is_file() and target.read_text(encoding="utf-8") == FILES.get(name):
                self.write(name, FILES[name] + "export const added = 1;\n")
        return ci_specs.Choice(ci_specs.Tree(self.root, FILES.get), files)

    def edit(self, name, text):
        self.write(name, text)
        return self.choose(name)

    def assertSpecs(self, choice, *expected):
        self.assertEqual(sorted(choice.specs() or ["mọi tệp"]), sorted(expected))
        self.assertFalse(choice.repeats)

    def assertEverything(self, choice, repeats=False):
        self.assertIsNone(choice.specs(), choice.report())
        self.assertEqual(choice.repeats, repeats)
        self.assertEqual(choice.outputs(), {"specs": "", "skip": "" if repeats else r"@lap\b"})

    def test_row_1_generated_types_run_the_core_group(self):
        contract = "docs/phat-trien/hop-dong/lenh_nen_v0.toml"
        types = "app/src/lib/types/gen/SearchQueryReq.ts"
        self.write(types, "// Sinh\nexport type SearchQueryReq = { text: string, page: number };\n")
        # Lệnh mới: mã băm ở đầu tệp đổi, thêm import kiểu và một hàm chưa ai gọi.
        self.write(ci_specs.COMMANDS, COMMANDS.replace("aaaa", "bbbb") + 'export function searchStop() {\n  return invoke("search_stop");\n}\n')
        new = "app/src/lib/types/gen/SearchStopReq.ts"
        self.write(new, "export type SearchStopReq = null;\n")
        self.assertSpecs(self.choose(contract, types, new, ci_specs.COMMANDS, "crates/a.rs"), CORE)
        # Hợp đồng đổi chỉ làm mã băm trong tệp giá trị đổi.
        params = "app/src/lib/types/gen/params.ts"
        self.assertSpecs(self.edit(params, FILES[params].replace("aaaa", "bbbb")), CORE)

    def test_row_1_types_in_any_script(self):
        path = "app/src/lib/workspace/layout.ts"
        declared = "export interface Place {}\nexport type Half = { a: 1; b: 2 } | null;\ninterface Inner {\n  a: { b: string };\n}\n"
        self.assertSpecs(self.edit(path, "// Ghi chú\n" + declared + FILES[path]), CORE)
        self.assertEverything(self.edit(path, declared + "run();\n" + FILES[path]))
        self.assertEverything(self.edit(path, FILES[path] + "interface Inner {}\nrun();\n"))

    def test_row_1_generated_values_run_everything(self):
        self.assertEverything(self.edit("app/src/lib/types/gen/params.ts", "// SHA-256 bbbb\nexport const PARAMS = { a: 2 };\n"))
        self.assertEverything(self.edit(ci_specs.COMMANDS, COMMANDS.replace('"search_query"', '"search_find"')))

    def test_row_2_screen_runs_its_group_and_screens_that_reuse_it(self):
        self.assertSpecs(self.choose("app/src/lib/features/search/SearchPage.svelte"), CORE, SEARCH, LIVE)
        # `quick` nạp rows.ts lúc chạy; `wiki` chỉ lấy kiểu.
        self.assertSpecs(self.choose("app/src/lib/features/search/rows.ts"), CORE, SEARCH, LIVE, QUICK)
        # Phần dùng chung nạp tệp của màn thì mọi màn đều chịu ảnh hưởng.
        self.assertEverything(self.choose("app/src/lib/features/search/tabs.ts"))

    def test_row_2_and_3_text_keys(self):
        def keys(**changes):
            text = json.loads(FILES["app/src/lib/i18n/vi.json"])
            text.update({name.replace("__", "."): value for name, value in changes.items()})
            return self.edit("app/src/lib/i18n/vi.json", json.dumps(text))

        self.assertSpecs(keys(search__title="Tìm kiếm"), CORE, SEARCH, LIVE)
        self.assertSpecs(keys(search__placeholder="Gõ chữ"), CORE, SEARCH, LIVE, QUICK)
        self.assertEverything(keys(shell__close="Đóng lại"))
        self.assertEverything(keys(library__open="Mở Thư viện"))  # App.svelte đọc khóa này
        self.assertEverything(self.edit("app/src/lib/i18n/vi.json", "{"))

    def test_row_2_and_3_keys_read_in_pieces_or_through_another_screen(self):
        def key(name, *readers):
            """Khóa `name` đổi chữ, khi các tệp `readers` (đường dẫn, mã) đọc nó."""
            text = json.loads(FILES["app/src/lib/i18n/vi.json"]) | {"search.old": "Cũ"}
            for path, code in readers:
                self.write(path, code)
            tree = ci_specs.Tree(self.root, lambda path: json.dumps(text))
            self.write("app/src/lib/i18n/vi.json", json.dumps(text | {name: "Mới"}))
            return ci_specs.Choice(tree, ["app/src/lib/i18n/vi.json"])

        wiki, app = "app/src/lib/features/wiki/Wiki.svelte", "app/src/app/App.svelte"
        # Tệp đọc khóa được màn khác nạp: `quick` nạp rows.ts.
        rows = ("app/src/lib/features/search/rows.ts", 'export const rows = t("search.row");\n')
        self.assertSpecs(key("search.row", rows), CORE, SEARCH, LIVE, QUICK)
        # Khóa ghép từ phần đầu cố định: khuôn, nối chuỗi, phần đầu để ở biến.
        for code in ("t(`search.job.${phase}`)", "t(`search.job.que${end}`)", 't("search.job." + phase)', 'const base = "search.job"; t(`${base}.${phase}`)', 'const key = "search.job.queued"; t(`${key}_tip`)'):
            with self.subTest(code=code):
                name = "search.job.queued_tip" if "_tip" in code else "search.job.queued"
                self.assertSpecs(key(name, (wiki, code)), CORE, SEARCH, LIVE, WIKI)
                self.write(wiki, FILES[wiki])
                self.assertEverything(key(name, (app, FILES[app] + code)))
                self.write(app, FILES[app])
        # Phần đầu của khóa khác thì không tính, và một từ trong ngoặc không phải phần đầu.
        other = (wiki, 't(`search.jobs.${phase}`); open("search"); t("search.job.queue")')
        known = (rows[0], 'export const rows = t("search.job.queued");\n')
        self.assertSpecs(key("search.job.queued", other, known), CORE, SEARCH, LIVE, QUICK)
        # Không thấy chỗ nào đọc: không chắc nên chạy mọi tệp.
        self.assertEverything(key("search.nowhere"))

    def test_row_3_text_in_the_register_shows_on_every_page(self):
        self.write("app/src/lib/features/search/register.ts", 'export default { labelKey: "search.title" };\n')
        text = json.loads(FILES["app/src/lib/i18n/vi.json"]) | {"search.title": "Tìm kiếm"}
        self.assertEverything(self.edit("app/src/lib/i18n/vi.json", json.dumps(text)))

    def test_row_5_strings_are_not_read_as_syntax(self):
        path = "app/src/lib/shell/registry.ts"
        before = 'const files = glob("../features/*/register.ts");\n/** Ghi chú\n * dài. */\nexport type Mark = "(" | ";";\nexport function ready() {\n  return seen;\n}\n/* hết */\n'
        for old, new, changed in (("seen;", "true;", True), ("/*/reg", "/a/reg", True), ("hết", "xong", False), ("dài", "ngắn", False), ('";"', '"}"', False)):
            with self.subTest(old=old):
                self.write(path, before.replace(old, new))
                choice = ci_specs.Choice(ci_specs.Tree(self.root, lambda name: before), [path])
                if changed:
                    self.assertEverything(choice)
                else:
                    self.assertSpecs(choice, CORE)

    def test_row_4_sample_bridge(self):
        self.write("app/tests/wiki.spec.js", FILES["app/tests/wiki.spec.js"] + 'await ipc.fail("searchQuery", 1);\n')
        self.assertSpecs(self.choose("app/src/lib/bridge/sample-search.ts"), CORE, SEARCH, LIVE, WIKI)
        # Màn nạp lại tệp có gọi lệnh cũng chịu ảnh hưởng.
        self.write("app/src/lib/features/search/rows.ts", 'import { searchQuery } from "../../bridge/gen/commands";\nexport const rows = searchQuery;\n')
        self.assertSpecs(self.choose("app/src/lib/bridge/sample-search.ts"), CORE, SEARCH, LIVE, WIKI, QUICK)
        self.assertEverything(self.choose("app/src/lib/bridge/sample-commands.ts"))
        self.assertEverything(self.choose("app/src/lib/bridge/sample-helper.ts"))

    def test_row_5_shared_code_runs_every_file_without_repeats(self):
        for path in ("app/src/app/App.svelte", "app/src/lib/shell/Toast.svelte", "app/src/lib/workspace/layout.ts"):
            with self.subTest(path=path):
                self.assertEverything(self.choose("app/src/lib/features/search/rows.ts", path))

    def test_register_is_shared_by_every_page(self):
        for name in ("register.ts", "register.sample.ts"):
            path = f"app/src/lib/features/quick/{name}"
            self.write(path, "export default [{ order: 40 }];\n")
            self.assertEverything(self.choose(path))

    def test_row_6_look_of_every_screen_keeps_repeats(self):
        for path in ("app/src/lib/ui/Button.svelte", "app/src/lib/ui/token/tokens.css", "app/index.html", "app/package.json", ".github/workflows/kiem.yml", "tools/ci_specs.py", "thu-muc-moi/a.txt"):
            with self.subTest(path=path):
                # Tệp cần ca lặp đứng sau tệp dùng chung vẫn được tính.
                self.assertEverything(self.choose("app/src/app/App.svelte", path), repeats=True)

    def test_row_7_file_without_group_always_runs(self):
        self.write("app/tests/fresh.spec.js", 'import { test } from "@playwright/test";\n')
        self.assertSpecs(self.choose("app/src/lib/features/quick/Quick.svelte"), CORE, QUICK, "fresh.spec.js")
        errors, notes = ci_specs.check(ci_specs.Tree(self.root))
        self.assertEqual(errors, [])
        self.assertEqual(len(notes), 1)
        self.assertIn("fresh.spec.js", notes[0])

    def test_row_8_groups_match_screens(self):
        self.write("app/src/lib/features/calendar/Calendar.svelte", "")
        self.write("app/tests/quick.spec.js", "// nhóm: quik\n")
        errors, _ = ci_specs.check(ci_specs.Tree(self.root))
        self.assertEqual(len(errors), 3, errors)
        for name, error in zip(("«quik»", "«calendar»", "«quick»"), errors):
            self.assertIn(name, error)

    def test_row_8_this_repository(self):
        errors, _ = ci_specs.check(ci_specs.Tree(ROOT))
        self.assertEqual(errors, [])

    def test_row_9_core_and_screen(self):
        # `library.rs` không phải tệp mà `library.spec.js` nhắc tới.
        self.write("app/tests/library.spec.js", FILES["app/tests/library.spec.js"] + 'test("library")\n')
        self.assertSpecs(self.choose("crates/library.rs", "src-tauri/src/main.rs", "Cargo.lock", "app/src/lib/features/quick/Quick.svelte"), CORE, QUICK)

    def test_edited_test_files_run_in_full(self):
        choice = self.choose("app/tests/library.spec.js", "app/src/lib/features/quick/Quick.svelte")
        self.assertSpecs(choice, CORE, QUICK, LIBRARY)
        skip = re.compile(choice.outputs()["skip"])
        # Chuỗi Playwright đem so: dự án, tệp, tên ca, nhãn.
        self.assertTrue(skip.search("chromium quick.spec.js fits at 1440 px @lap"))
        self.assertFalse(skip.search("chromium library.spec.js fits at 1440 px @lap"))
        self.assertFalse(skip.search("chromium quick.spec.js fits at 1100 px"))
        # Kể cả khi phần khác của PR buộc chạy mọi tệp.
        skip = re.compile(self.choose("app/tests/library.spec.js", "app/src/app/App.svelte").outputs()["skip"])
        self.assertFalse(skip.search("chromium library.spec.js fits at 1440 px @lap"))

    def test_support_files_and_fixtures_follow_their_readers(self):
        self.assertSpecs(self.choose("app/tests/support/deep.js"), CORE, WIKI)
        self.assertSpecs(self.choose("app/tests/fixtures/shelf.json"), CORE, LIBRARY)
        self.assertEverything(self.choose("app/tests/support/lonely.js"), repeats=True)
        (self.root / "app/tests/quick.spec.js").unlink()
        self.assertSpecs(self.choose("app/tests/quick.spec.js", "app/src/lib/bridge/sample.test.js"), CORE)

    def test_downloaded_files_and_pictures(self):
        self.write("app/public/licenses.json", "[]")
        self.assertEverything(self.choose("app/public/licenses.json"), repeats=True)
        self.write("app/src/lib/features/quick/licenses.ts", 'fetch("/licenses.json");\n')
        self.assertSpecs(self.choose("app/public/licenses.json", "app/screenshots/P-A01/a.png", "app/README.md"), CORE, QUICK)
        # Bộ thử Node đọc tệp này, không tệp thử Playwright nào đọc.
        self.write("app/tests/fixtures/p-a01/steps.json", "{}")
        self.write("app/src/lib/bridge/sample.test.js", 'new URL("../../../tests/fixtures/p-a01/steps.json", import.meta.url);\n')
        self.assertSpecs(self.choose("app/tests/fixtures/p-a01/steps.json"), CORE)

    def test_filters_do_not_reach_other_files(self):
        filters = [re.compile(item) for item in self.choose("app/src/lib/features/quick/Quick.svelte").outputs()["specs"].split()]
        reached = [name for name in FILES if name.endswith(".spec.js") and any(f.search("/work/" + name) for f in filters)]
        self.assertEqual(sorted(reached), ["app/tests/core.spec.js", "app/tests/quick.spec.js"])
        filters = self.choose("app/tests/search.spec.js").outputs()["specs"].split()
        self.assertFalse(any(re.search(f, "/work/app/tests/live-search.spec.js") for f in filters))

    def test_log_names_groups_counts_and_reasons(self):
        log = "\n".join(self.choose("app/src/lib/features/search/rows.ts").report())
        for part in ("Chạy 4 trên 6 tệp thử, bỏ 2", "nhóm quick: app/src/lib/features/search/rows.ts", "live-search.spec.js: nhóm search"):
            self.assertIn(part, log)
        log = "\n".join(self.choose("app/src/app/App.svelte").report())
        self.assertIn("app/src/app/App.svelte dùng chung", log)

    def run_tool(self, *args, output=None):
        env = {"PATH": "/usr/bin:/bin", **({"GITHUB_OUTPUT": str(output)} if output else {})}
        return subprocess.run([sys.executable, str(ROOT / "tools/ci_specs.py"), *args], cwd=self.root, env=env, capture_output=True, text=True, encoding="utf-8")

    def test_command_reads_the_merge_commit(self):
        def git(*args):
            subprocess.run(["git", "-c", "user.name=T", "-c", "user.email=t@example.invalid", *args], cwd=self.root, check=True, capture_output=True)

        git("init", "-q")
        git("add", "-A")
        git("commit", "-qm", "x")
        self.write(ci_specs.COMMANDS, COMMANDS.replace("aaaa", "bbbb"))
        self.write("app/src/lib/features/quick/Quick.svelte", "<p></p>")
        git("commit", "-qam", "y")
        output = self.root / "output"
        done = self.run_tool("--base", "HEAD^1", output=output)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("Chạy 2 trên 6 tệp thử", done.stderr)
        values = dict(line.split("=", 1) for line in output.read_text(encoding="utf-8").splitlines())
        chosen = {"specs": r"/core\.spec\.js /quick\.spec\.js", "skip": r"@lap\b"}
        self.assertEqual(values, chosen if ci_specs.ENABLED else {"specs": "", "skip": ""})
        # Không đọc được thay đổi: không ghi kết quả nào, CI chạy mọi ca.
        output.write_text("")
        self.assertEqual(self.run_tool("--base", "HEAD^5", output=output).returncode, 0)
        self.assertEqual(output.read_text(), "")

    def test_check_command_fails_on_errors(self):
        self.assertEqual(self.run_tool("--check").returncode, 0)
        self.write("app/tests/quick.spec.js", "// nhóm: quik\n")
        done = self.run_tool("--check")
        self.assertEqual(done.returncode, 1)
        self.assertIn("::error::", done.stdout)


class Workflow(unittest.TestCase):
    """Ca 10 và Bất biến 1: bước chạy Playwright ở kiem.yml."""

    text = (ROOT / ".github/workflows/kiem.yml").read_text(encoding="utf-8")

    def arguments(self, specs, skip):
        """Chạy đúng đoạn bash của bước, với `pnpm` giả in lại tham số."""
        step = self.text.split("- name: Bộ thử Playwright\n", 1)[1]
        script = step.split("run: |\n", 1)[1]
        body = "\n".join(line[10:] for line in script.split("\n") if line.startswith(" " * 10))
        fake = 'pnpm() { printf "%s\\n" "$@"; }\n'
        done = subprocess.run(["bash", "-euo", "pipefail", "-c", fake + body], env={"PATH": "/usr/bin:/bin", "SHARD": "2/2", "SPECS": specs, "SKIP": skip}, capture_output=True, text=True, check=True)
        return done.stdout.splitlines()

    def test_empty_choice_runs_every_case(self):
        self.assertEqual(self.arguments("", ""), ["test", "--browser=chromium", "--shard=2/2"])

    def test_row_10_a_half_without_cases_is_green(self):
        skip = r"^(?!.*(a\.spec\.js)).*@lap\b"
        self.assertEqual(
            self.arguments(r"/a\.spec\.js /b\.spec\.js", skip),
            ["test", "--browser=chromium", "--shard=2/2", "--grep-invert", skip, "--pass-with-no-tests", r"/a\.spec\.js", r"/b\.spec\.js"],
        )
        # Chạy mọi tệp mà không có ca nào thì vẫn phải đỏ.
        self.assertNotIn("--pass-with-no-tests", self.arguments("", r"@lap\b"))

    def test_only_submitted_pull_requests_are_narrowed(self):
        step = self.text.split("- name: Chọn tệp thử giao diện\n", 1)[1].split("- name:", 1)[0]
        condition = re.search(r"if: (.*)", step)[1]
        # Đợt gộp, nhãn `chạy-đủ` và main có giao_dien_windows=true (tools/test_ci_scope.py).
        self.assertIn("github.event_name == 'pull_request'", condition)
        self.assertIn("steps.pv.outputs.giao_dien_windows == 'false'", condition)
        self.assertIn("continue-on-error: true", step)


if __name__ == "__main__":
    unittest.main()
