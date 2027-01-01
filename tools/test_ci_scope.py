"""Bộ thử của tools/ci_scope.sh: chọn đúng job nặng theo loại thay đổi, và chạy đủ khi không chắc."""

import json
import os
import pathlib
import re
import stat
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools/ci_scope.sh"
NONE, RUST, UI, BOTH = (False, False), (True, False), (False, True), (True, True)


class Repo:
    """Kho git tạm có nhánh main; mỗi lần gộp tạo commit gộp như GitHub."""

    def __init__(self, folder):
        self.path = pathlib.Path(folder) / "repo"
        self.path.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.invalid")
        self.git("config", "user.name", "Test")
        self.git("config", "uploadpack.allowAnySHA1InWant", "true")
        self.git("remote", "add", "origin", str(self.path))
        self.write("crates/a.rs", "fn a() {}\n" * 20)
        self.commit()

    def git(self, *args):
        done = subprocess.run(["git", *args], cwd=self.path, check=True, capture_output=True, text=True)
        return done.stdout.strip()

    def write(self, name, text="x\n"):
        target = self.path / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "x")
        return self.git("rev-parse", "HEAD")

    def merge(self, *files, move=None):
        self.git("switch", "-q", "-c", "work")
        for name in files:
            self.write(name, f"{name} {self.git('rev-parse', 'HEAD')}\n")
        if move:
            (self.path / move[1]).parent.mkdir(parents=True, exist_ok=True)
            self.git("mv", *move)
        self.commit()
        self.git("switch", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", "merge", "work")
        self.git("branch", "-q", "-D", "work")
        return self.git("rev-parse", "HEAD")


class CiScope(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.repo = Repo(folder.name)

    def scope(self, event, runs=None):
        """Job nặng nào chạy; runs là JSON mà gh trả về, None là gh báo lỗi."""
        values = self.outputs(event, runs, *(["", self.pull()] if event == "pull_request" else []))
        return values["rust"], values["giao_dien"]

    def pull(self, draft=False, title="P-A01 · x", labels=()):
        """PR mà gh trả về."""
        return json.dumps({"draft": draft, "title": title, "labels": [{"name": name} for name in labels]})

    def windows(self, branch="lam/P-A01-x", pull=""):
        """Lõi Rust, Giao diện có chạy thêm trên Windows không, với một PR."""
        values = self.outputs("pull_request", None, branch, None if pull is None else pull or self.pull())
        return values["rust_windows"], values["giao_dien_windows"]

    def outputs(self, event, runs=None, branch="", pull=None):
        """Chạy tập lệnh; gh trả về runs (push) hoặc PR, None là gh báo lỗi."""
        answer = pull if event == "pull_request" else runs
        output = self.folder / "output"
        output.write_text("")
        env = {**os.environ, "GITHUB_OUTPUT": str(output), "GITHUB_EVENT_NAME": event, "GITHUB_REPOSITORY": "o/r",
               "GITHUB_HEAD_REF": branch, "PR_NUMBER": "7"}
        env.pop("GH_TOKEN", None)
        if event in ("push", "pull_request"):
            tools = self.folder / "bin"
            tools.mkdir(exist_ok=True)
            fake = tools / "gh"
            # gh giả áp đúng bộ lọc --jq của tập lệnh lên dữ liệu của ca.
            (self.folder / "runs.json").write_text(answer or "")
            fake.write_text(
                "#!/usr/bin/env bash\n"
                + ("exit 1\n" if answer is None else f'jq -r "${{@: -1}}" "{self.folder}/runs.json"\n')
            )
            fake.chmod(fake.stat().st_mode | stat.S_IEXEC)
            env.update(GH_TOKEN="t", PATH=f"{tools}{os.pathsep}{env['PATH']}")
        subprocess.run(["bash", str(SCRIPT)], cwd=self.repo.path, env=env, check=True, capture_output=True)
        values = dict(line.split("=") for line in output.read_text().split())
        self.assertEqual(values["ma"] == "true", "true" in (values["rust"], values["giao_dien"]))
        return {name: value == "true" for name, value in values.items()}

    @staticmethod
    def runs(*items):
        rows = ",".join(f'{{"head_sha":"{sha}","conclusion":"{conclusion}"}}' for sha, conclusion in items)
        return f'{{"workflow_runs":[{rows}]}}'

    def test_pull_request_by_kind(self):
        cases = {
            ("docs/phieu/P-A01.md", "AGENTS.md", ".github/pull_request_template.md"): NONE,
            ("docs/ghi chú có dấu.md",): NONE,
            ("bao-cao-dinh-ky/2026-12-23/0900.md", "tong-hop-bao-cao/a/b.md"): NONE,
            ("bao-cao-dinh-ky/2026-12-23/so.json",): BOTH,
            ("app/src/lib/features/ideas/IdeasPage.svelte", "docs/phieu/P-B68.md"): UI,
            ("app/README.md",): UI,
            ("crates/lilikan-core/src/lib.rs", "Cargo.lock"): RUST,
            ("src-tauri/src/main.rs",): RUST,
            ("crates/x.rs", "app/src/x.ts"): BOTH,
            ("app/src/lib/types/gen/Lib.ts",): BOTH,
            ("app/src/lib/bridge/gen/commands.ts",): BOTH,
            ("docs/phat-trien/sqlite/danh_muc_ma.toml",): BOTH,
            ("docs/phat-trien/hop-dong/loi.toml",): BOTH,
            ("tools/gen_ts.py",): BOTH,
            ("app/tests/fixtures/p-z99/steps.json",): BOTH,
            ("tools/ci_scope.sh",): BOTH,
            (".github/workflows/kiem.yml",): BOTH,
            ("vendor/x/src/lib.rs",): BOTH,
            ("rust-toolchain.toml",): BOTH,
            ("thu-muc-moi/a.txt",): BOTH,
        }
        for files, expected in cases.items():
            with self.subTest(files=files):
                self.repo.merge(*files)
                self.assertEqual(self.scope("pull_request"), expected)

    def test_submitted_pull_request_leaves_windows_to_the_batch(self):
        cases = {
            ("app/src/lib/features/ideas/IdeasPage.svelte",): NONE,
            ("crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs", "src-tauri/src/main.rs"): NONE,
            ("docs/phat-trien/sqlite/danh_muc_ma.toml", "app/tests/x.spec.js"): NONE,
            ("crates/lilikan-core/src/foundation/n1_vault/backup/files.rs",): RUST,
            ("crates/lilikan-core/src/foundation/n5_search/query.rs", "app/src/x.ts"): RUST,
            ("crates/lilikan-core/Cargo.toml",): RUST,
            ("app/pnpm-lock.yaml",): UI,
            (".github/workflows/kiem.yml",): BOTH,
            # Phiếu hay thêm một dòng tệp mẫu vào công cụ này: không vì thế mà chạy cả Windows.
            ("tools/ci_scope.sh", "app/tests/fixtures/p-g80/volume-moves.json"): NONE,
        }
        for files, expected in cases.items():
            with self.subTest(files=files):
                self.repo.merge(*files)
                self.assertEqual(self.windows(), expected)

    def test_batch_label_and_doubt_run_windows(self):
        self.repo.merge("crates/x.rs", "app/src/x.ts")
        self.assertEqual(self.windows(pull=self.pull(labels=["giữ-ci"])), NONE)
        self.assertEqual(self.windows(pull=self.pull(labels=["giữ-ci", "chạy-đủ"])), BOTH)
        self.assertEqual(self.windows(pull=None), BOTH)  # không đọc được PR
        self.assertEqual(self.windows(branch="lam/TL-ghep-dot-30-2030"), BOTH)

    def test_draft_pull_request_runs_light_checks_only(self):
        def heavy(pull, branch="lam/P-A01-x"):
            values = self.outputs("pull_request", None, branch, pull)
            return (values["rust"], values["giao_dien"]), (values["rust_windows"], values["giao_dien_windows"]), values["nhap"]

        self.repo.merge("crates/x.rs", "app/src/x.ts")
        self.assertEqual(heavy(self.pull(draft=True)), (NONE, NONE, True))
        self.assertEqual(heavy(self.pull()), (BOTH, NONE, False))  # vừa chuyển sang xin duyệt
        self.assertEqual(heavy(self.pull(draft=True, labels=["giữ-ci"])), (BOTH, NONE, False))
        self.assertEqual(heavy(self.pull(draft=True, labels=["chạy-đủ"])), (BOTH, BOTH, False))
        self.assertEqual(heavy(self.pull(draft=True, title="P-B89 · x [đo Windows]")), (BOTH, NONE, False))
        self.assertEqual(heavy(None), (BOTH, BOTH, False))  # không đọc được PR
        self.assertEqual(heavy(self.pull(draft=True), "lam/TL-ghep-dot-01-1340"), (BOTH, BOTH, False))
        self.repo.merge("docs/a.md")
        self.assertEqual(heavy(self.pull(draft=True)), (NONE, NONE, False))  # không có gì bị bỏ qua

    def test_main_and_manual_runs_cover_windows(self):
        green = self.repo.merge("docs/a.md")
        self.repo.merge("crates/x.rs", "app/src/x.ts")
        for values in (self.outputs("push", self.runs((green, "success"))), self.outputs("workflow_dispatch")):
            self.assertFalse(values.pop("nhap"))
            self.assertTrue(all(values.values()))

    def test_moving_code_into_docs_still_runs_rust(self):
        self.repo.merge(move=("crates/a.rs", "docs/a.md"))
        self.assertEqual(self.scope("pull_request"), RUST)

    def test_unknown_change_runs_everything(self):
        self.assertEqual(self.scope("pull_request"), BOTH)  # commit đầu, không có cha
        self.assertEqual(self.scope("workflow_dispatch"), BOTH)

    def test_main_docs_only_after_green_run(self):
        code = self.repo.merge("crates/b.rs")
        self.repo.merge("docs/a.md")
        self.assertEqual(self.scope("push", self.runs((code, "success"))), NONE)

    def test_main_reruns_code_of_red_runs(self):
        # Lượt đỏ chưa chứng minh mã đạt: lượt sau chạy lại phần mã đó, dù chỉ đổi tài liệu hay giao diện.
        green = self.repo.merge("docs/a.md")
        red = self.repo.merge("crates/b.rs")
        history = self.runs((red, "failure"), (green, "success"))
        self.repo.merge("docs/b.md")
        self.assertEqual(self.scope("push", history), RUST)
        self.repo.merge("app/src/x.ts")
        self.assertEqual(self.scope("push", history), BOTH)
        self.assertEqual(self.scope("push", self.runs((red, "failure"))), BOTH)  # chưa có lượt xanh nào

    def test_main_keeps_code_of_replaced_runs(self):
        # Lượt của commit mã bị thay khi còn xếp hàng: lượt tài liệu theo sau phải chạy phần mã đó.
        tested = self.repo.merge("docs/a.md")
        replaced = self.repo.merge("crates/b.rs")
        self.repo.merge("docs/b.md")
        self.assertEqual(self.scope("push", self.runs((replaced, "cancelled"), (tested, "success"))), RUST)

    def test_main_runs_everything_when_history_is_unknown(self):
        self.repo.merge("docs/a.md")
        self.assertEqual(self.scope("push", None), BOTH)
        self.assertEqual(self.scope("push", self.runs()), BOTH)
        self.assertEqual(self.scope("push", self.runs(("0" * 40, "success"))), BOTH)

    def test_app_files_read_by_rust_are_listed(self):
        found = set()
        for folder in ("crates", "src-tauri"):
            for source in (ROOT / folder).rglob("*.rs"):
                if "target" not in source.parts:
                    found.update(re.findall(r'"(?:/?\.\./)+(app/[^"]+)"', source.read_text(encoding="utf-8")))
        self.assertIn("app/src/lib/i18n/vi.json", found)
        for name in sorted(found):
            with self.subTest(name=name):
                self.repo.merge(name)
                self.assertEqual(self.scope("pull_request"), BOTH, "Thêm tệp này vào tools/ci_scope.sh")

    def test_app_does_not_read_rust_sources(self):
        pattern = re.compile(r"""["'`](?:\.\./)+(?:crates|src-tauri)/""")
        for source in (ROOT / "app").rglob("*"):
            if source.suffix in {".js", ".ts", ".mjs", ".svelte"} and "node_modules" not in source.parts:
                self.assertIsNone(pattern.search(source.read_text(encoding="utf-8")), source)


if __name__ == "__main__":
    unittest.main()
