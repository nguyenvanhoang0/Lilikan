"""Bộ thử của check_boundaries.py: cài sẵn vi phạm vào một cây mã nhỏ rồi đòi bộ kiểm báo đúng tệp (phiếu P-C43).

Chạy: python3 -m unittest tools/test_check_boundaries.py
"""
import os, sys, tempfile, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from check_boundaries import Boundaries, module_of, scan_rust
from check_commands import compare, registered_commands
from check_deadlines import EXEMPT, compare as compare_calls, direct_calls

WIKI = 'crates/lilikan-core/src/modules/m02_wiki/'
VAULT = 'crates/lilikan-core/src/foundation/n1_vault/'
IDEAS = 'app/src/lib/features/ideas/'

CLEAN = {
    'SO_HUU.toml': '''[thu_muc]
"crates/lilikan-core/src/foundation/n1_vault" = { chu = "n1" }
"crates/lilikan-core/src/modules/m02_wiki" = { chu = "m02_wiki" }
"crates/lilikan-core/src/modules/m04_tl" = { chu = "m04_tl" }
''',
    'docs/phat-trien/sqlite/danh_muc_ma.toml': '[phan]\nn1 = "Kho"\nm02_wiki = "Wiki"\nm04_tl = "Timeline"\n',
    'docs/phat-trien/sqlite/so_chu_so_huu.toml': '''[workspace.objects]
chu = "n1"
[workspace.wiki_pages]
chu = "m02_wiki"
[workspace.tl_scenes]
chu = "m04_tl"
[workspace.schema_migrations]
chu = "n1"
[index.schema_migrations]
chu = "m02_wiki"
''',
    'crates/lilikan-core/Cargo.toml': '[dependencies]\nserde = "1"\n',
    'crates/lilikan-core/src/lib.rs': 'pub mod foundation;\npub mod modules;\n',
    VAULT + 'mod.rs': 'pub fn put() { run("INSERT INTO objects (id) VALUES (?1)"); }\n',
    WIKI + 'mod.rs': 'mod pages;\npub mod read;\n',
    WIKI + 'read.rs': 'pub fn page() {}\n',
    WIKI + 'pages.rs': 'use super::read::{self, page};\npub fn save() { run("UPDATE wiki_pages SET title = ?1"); }\n',
    'crates/lilikan-core/src/modules/m04_tl/mod.rs': 'pub struct Scene;\n',
    IDEAS + 'list.ts': 'import { label } from "./labels";\nimport { fold } from "../../text/fold";\n',
    IDEAS + 'labels.ts': 'export const label = "";\n',
    'app/src/lib/features/timeline/labels.ts': 'export const scene = "";\n',
    'app/src/lib/text/fold.ts': 'export const fold = "";\n',
    'app/src/lib/bridge/sample.ts': 'import { fold } from "../text/fold";\n',
}


class BoundariesTest(unittest.TestCase):
    def failures(self, files=None, **exceptions):
        with tempfile.TemporaryDirectory() as root:
            for path, text in {**CLEAN, **(files or {})}.items():
                target = os.path.join(root, *path.split('/'))
                os.makedirs(os.path.dirname(target), exist_ok=True)
                with open(target, 'w', encoding='utf-8') as file:
                    file.write(text)
            return Boundaries(root, **exceptions).run()

    def assert_only(self, expected, files, **exceptions):
        self.assertEqual(self.failures(files, **exceptions), [expected])

    def test_clean_tree_passes(self):
        self.assertEqual(self.failures(), [])

    # Hàng 1: import chéo giữa hai thư mục tính năng.
    def test_feature_import_by_any_relative_spelling(self):
        for text, line in (
            ('import { scene } from "../timeline/labels";', 1),
            ('import { scene } from "../../features/timeline/labels";', 1),
            ('import { scene } from "/src/lib/features/timeline/labels";', 1),
            ('import type {\n  Scene,\n} from "../timeline/labels";', 3),
            ('export { scene } from "../timeline/labels";', 1),
            ('import "../timeline/labels";', 1),
            ('/* một\n   hai */ // ba\nconst later = () => import("../timeline/labels");', 3),
        ):
            with self.subTest(text):
                self.assert_only(
                    f'RG-06 features/ideas/list.ts:{line} import features/timeline', {IDEAS + 'list.ts': text}
                )

    def test_import_from_the_app_root_resolves_like_a_relative_one(self):
        self.assertEqual(self.failures({IDEAS + 'list.ts': 'import { label } from "/src/lib/features/ideas/labels";'}), [])
        self.assertEqual(self.failures({IDEAS + 'list.ts': 'import { fold } from "/src/lib/text/fold";'}), [])
        self.assert_only(
            'RG-07 bridge/up.ts:1 import ngược features/ideas',
            {'app/src/lib/bridge/up.ts': 'import { label } from "/src/lib/features/ideas/labels";'},
        )

    def test_every_line_of_the_same_import_is_reported(self):
        line = 'import { scene } from "../timeline/labels";\n'
        self.assertEqual(self.failures({IDEAS + 'list.ts': line + line}), [
            'RG-06 features/ideas/list.ts:1 import features/timeline',
            'RG-06 features/ideas/list.ts:2 import features/timeline',
        ])

    def test_feature_import_in_svelte_and_nested_folder(self):
        self.assert_only(
            'RG-06 features/ideas/parts/Row.svelte:2 import features/timeline',
            {IDEAS + 'parts/Row.svelte': '<script lang="ts">\n  import { scene } from "../../timeline/labels";\n</script>'},
        )
        self.assertEqual(self.failures({IDEAS + 'parts/row.ts': 'import { label } from "../labels";'}), [])

    def test_commented_import_is_ignored(self):
        text = '// import { scene } from "../timeline/labels";\n/* from "../timeline/labels" */\nconst u = "https://a";'
        self.assertEqual(self.failures({IDEAS + 'list.ts': text}), [])

    def test_exception_covers_one_pair_only(self):
        files = {IDEAS + 'list.ts': 'import { scene } from "../timeline/labels";'}
        pair = {('features/ideas/list.ts', 'timeline')}
        self.assertEqual(self.failures(files, features=pair), [])
        files[IDEAS + 'labels.ts'] = 'import { scene } from "../timeline/labels";'
        self.assert_only('RG-06 features/ideas/labels.ts:1 import features/timeline', files, features=pair)

    def test_stale_exception_fails(self):
        self.assert_only(
            'RG-06 ngoại lệ thừa, gỡ khỏi danh sách: features/ideas/list.ts → timeline',
            {}, features={('features/ideas/list.ts', 'timeline')},
        )

    # Hàng 4: lớp dùng chung import ngược.
    def test_shared_layer_must_not_import_features(self):
        for layer in ('bridge', 'workspace', 'text', 'shell'):
            with self.subTest(layer):
                self.assert_only(
                    f'RG-07 {layer}/up.ts:1 import ngược features/ideas',
                    {f'app/src/lib/{layer}/up.ts': 'import { label } from "../features/ideas/labels";'},
                )

    def test_shared_exception_needs_a_real_import(self):
        pair = {('bridge/up.ts', 'ideas')}
        files = {'app/src/lib/bridge/up.ts': 'import { label } from "../features/ideas/labels";'}
        self.assertEqual(self.failures(files, shared=pair), [])
        self.assertEqual(len(self.failures({}, shared=pair)), 1)

    # Hàng 2: mô-đun Rust gọi nhau.
    def test_module_use_by_any_path(self):
        for text, line in (
            ('use crate::modules::m04_tl::Scene;', 1),
            ('use super::super::m04_tl::Scene;', 1),
            ('use super::{\n    read::page,\n    super::{\n        m04_tl::{self, Scene},\n    },\n};', 4),
            ('use crate::{\n    foundation::n1_vault,\n    modules::m04_tl::Scene,\n};', 3),
            ('fn f() -> super::super::m04_tl::Scene { todo() }', 1),
            ('/* một\n   hai */\nfn f() { self::super::super::m04_tl::go() }', 3),
            ('mod inner { use super::super::super::m04_tl::Scene; }', 1),
        ):
            with self.subTest(text):
                self.assert_only(
                    f'RG-01 modules/m02_wiki/pages.rs:{line} dùng mô-đun m04_tl', {WIKI + 'pages.rs': text}
                )

    def test_whole_modules_folder_cannot_be_aliased(self):
        for line in ('use super::super as all;', 'use crate::modules;', 'use super::super::*;'):
            with self.subTest(line):
                self.assert_only('RG-01 modules/m02_wiki/pages.rs:1 dùng mô-đun *', {WIKI + 'pages.rs': line})

    def test_super_inside_own_module_passes(self):
        text = '''// use super::super::m04_tl::Scene;
pub(in crate::modules::m02_wiki) fn a() {}
mod deep { use super::super::read::page; mod more { use super::super::super::read::page; } }
const TEXT: &str = "super::super::m04_tl { // ";
'''
        self.assertEqual(self.failures({WIKI + 'pages.rs': text}), [])

    def test_path_attribute_changes_the_parent_module(self):
        files = {
            WIKI + 'tests.rs': '#[path = "goal_tests.rs"]\nmod goals;\n',
            WIKI + 'goal_tests.rs': 'use super::super::read::page;\n',
        }
        self.assertEqual(self.failures(files), [])

    def test_foundation_must_not_use_modules(self):
        for line in ('use crate::modules::m04_tl::Scene;', 'use super::super::modules::{m04_tl::Scene};'):
            with self.subTest(line):
                self.assert_only('RG-02 foundation/n1_vault/mod.rs:1 dùng mô-đun m04_tl', {VAULT + 'mod.rs': line})

    def test_rust_exception_needs_a_real_use(self):
        pair = {('modules/m02_wiki/pages.rs', 'm04_tl')}
        self.assertEqual(self.failures({WIKI + 'pages.rs': 'use super::super::m04_tl::Scene;'}, rust=pair), [])
        self.assertEqual(len(self.failures({}, rust=pair)), 1)

    # Hàng 3: một chủ ghi.
    def test_writes_to_a_table_of_another_part(self):
        for sql, line in (
            ('"INSERT INTO objects (id) VALUES (?1)"', 1),
            ('"INSERT OR IGNORE INTO objects (id) VALUES (?1)"', 1),
            ('"REPLACE INTO objects (id) VALUES (?1)"', 1),
            ('"UPDATE objects SET kind = 1"', 1),
            ('"UPDATE OR IGNORE main.objects SET kind = 1"', 1),
            ('"DELETE FROM \\"objects\\" WHERE id = ?1"', 1),
            ('"INSERT INTO \\\n                objects (id) VALUES (?1)"', 2),
            ('"WITH old AS (SELECT 1)\n            DELETE\n            FROM objects"', 3),
            ('"SELECT \\"a\\", \\\n  1;\n DELETE FROM objects"', 3),
            ('r#"DELETE FROM objects"#', 1),
        ):
            with self.subTest(sql):
                self.assert_only(
                    f'RG-08 modules/m02_wiki/pages.rs:{line} ghi bảng objects của n1',
                    {WIKI + 'pages.rs': f'fn f(c: &C) {{ c.run({sql}); }}'},
                )

    def test_own_reads_and_comments_are_not_writes(self):
        text = '''// DELETE FROM objects
fn f<'a>(c: &'a C) {
    c.run("SELECT id FROM objects"); // UPDATE objects
    c.run("INSERT INTO wiki_pages (id) VALUES (1) -- DELETE FROM objects
           ON CONFLICT(id) DO UPDATE SET title = 1");
    c.run("INSERT INTO schema_migrations (seq) VALUES (1)");
    c.split('"'); c.run("DELETE FROM wiki_pages");
}
'''
        self.assertEqual(self.failures({WIKI + 'pages.rs': text}), [])

    def test_shared_rust_folder_owns_no_table(self):
        self.assert_only(
            'RG-08 common/rows.rs:1 ghi bảng objects của n1',
            {'crates/lilikan-core/src/common/rows.rs': 'fn f() { run("DELETE FROM objects"); }'},
        )

    def test_test_code_may_seed_any_table(self):
        seed = 'fn f() { run("DELETE FROM objects"); }'
        self.assertEqual(self.failures({
            WIKI + 'tests.rs': seed,
            WIKI + 'tests/seed.rs': seed,
            WIKI + 'package_tests/seed.rs': seed,
            WIKI + 'pages.rs': f'#[cfg(test)]\nmod tests {{ {seed} }}',
        }), [])

    def test_code_next_to_test_items_is_still_checked(self):
        for text in (
            '#[cfg(test)]\nuse a::b;\nfn f() { run("DELETE FROM objects"); }',
            '#[cfg(test)]\nmod tests;\nfn f() { run("DELETE FROM objects"); }',
            '#[cfg(test)]\nmod tests { fn g() {} }\nfn f() { run("DELETE FROM objects"); }',
            'struct S { #[cfg(test)] a: A, b: B }\nfn f() { run("DELETE FROM objects"); }',
            '#[cfg(not(test))]\nfn f() { run("DELETE FROM objects"); }',
        ):
            with self.subTest(text):
                line = text.count('\n') + 1
                self.assert_only(
                    f'RG-08 modules/m02_wiki/pages.rs:{line} ghi bảng objects của n1', {WIKI + 'pages.rs': text}
                )

    def test_restore_codec_may_write_any_table_but_module_codec_may_not(self):
        row = 'fn f() { run("INSERT INTO tl_scenes (id) VALUES (1)"); }'
        self.assertEqual(self.failures({VAULT + 'rebuild/rows.rs': row}), [])
        self.assert_only(
            'RG-08 modules/m02_wiki/package/load.rs:1 ghi bảng tl_scenes của m04_tl', {WIKI + 'package/load.rs': row}
        )

    def test_sql_exception_needs_a_real_write(self):
        pair = {('modules/m02_wiki/pages.rs', 'objects')}
        self.assertEqual(self.failures({WIKI + 'pages.rs': 'fn f() { run("DELETE FROM objects"); }'}, sql=pair), [])
        self.assertEqual(len(self.failures({}, sql=pair)), 1)

    # Luật có từ trước.
    def test_owner_ledger_and_tauri(self):
        self.assert_only('RG-03 lilikan-core phụ thuộc tauri', {'crates/lilikan-core/Cargo.toml': 'tauri = "2"\n'})
        self.assert_only(
            'RG-04 thiếu chủ cho modules/m05_cal', {'crates/lilikan-core/src/modules/m05_cal/mod.rs': ''}
        )

    def test_module_path_of_a_file(self):
        self.assertEqual(module_of('modules/m02_wiki/mod.rs'), ['modules', 'm02_wiki'])
        self.assertEqual(module_of('modules/m02_wiki/pages.rs'), ['modules', 'm02_wiki', 'pages'])
        self.assertEqual(scan_rust('use super::a;', ['m', 'n'])[0], [(['m', 'a'], 1)])


class CommandsTest(unittest.TestCase):
    """Hàng 5: main.rs và hợp đồng lệnh khớp cả hai chiều."""

    SOURCE = """tauri::generate_handler![
        vault::vault_open, // vault::old_name,
        /* vault::vault_gone, */
        vault::desktop::vault_folder_show,
    ]"""

    def test_reads_the_registered_names(self):
        self.assertEqual(registered_commands(self.SOURCE), ['vault_open', 'vault_folder_show'])

    def test_both_directions(self):
        self.assertEqual(compare(['a', 'b'], ['a', 'b'], {}), [])
        self.assertEqual(compare(['a', 'b'], ['a'], {'b': 'P-X01'}), [])
        self.assertIn('LD-01 b', compare(['a'], ['a', 'b'], {})[0])
        self.assertIn('LD-02 b', compare(['a', 'b'], ['a'], {})[0])

    def test_waiting_list_stays_honest(self):
        self.assertIn('LD-03 b đã đăng ký', compare(['a', 'b'], ['a', 'b'], {'b': 'P-X01'})[0])
        self.assertIn('LD-03 c không còn', compare(['a'], ['a'], {'c': 'P-X01'})[0])


# check_deadlines.py (phiếu P-F77, hàng 8c3).
WRITES = {'ideaShare', 'libChapterMove'}


class DirectCalls(unittest.TestCase):
    def found(self, text, senders=frozenset()):
        return direct_calls(text, WRITES, senders)

    def test_a_bare_write_is_reported_with_its_line(self):
        self.assertEqual(self.found('const a = 1;\nawait api.ideaShare({ op_id });\n'), [(2, 'ideaShare')])

    def test_a_write_inside_a_deadline_is_fine(self):
        self.assertEqual(self.found('await answered(\n  "ideaShare",\n  api.ideaShare({ op_id, at: [1, (2)] }),\n);'), [])
        self.assertEqual(self.found('withDeadline<Res>(api.ideaShare(req))'), [])

    def test_a_deadline_that_already_closed_does_not_count(self):
        self.assertEqual(self.found('answered("x", read()); api.ideaShare(req);'), [(1, 'ideaShare')])

    def test_choosing_between_two_writes_is_still_a_direct_call(self):
        self.assertEqual(self.found('(on ? api.ideaShare : api.libChapterMove)({ op_id })'),
                         [(1, 'ideaShare'), (1, 'libChapterMove')])

    def test_shared_senders_are_known_per_file(self):
        text = 'pending.run(key, (op_id) => api.ideaShare({ op_id }))'
        self.assertEqual(self.found(text), [(1, 'ideaShare')])
        self.assertEqual(self.found(text, {'run'}), [])
        self.assertEqual(self.found('this.#write(ops, () => api.ideaShare(req))', {'#write'}), [])

    def test_comments_and_strings_are_not_calls(self):
        self.assertEqual(self.found('// api.ideaShare(req)\n/* x.ideaShare */ const a = "b.ideaShare (";\n'), [])


class Exemptions(unittest.TestCase):
    def test_a_direct_call_needs_an_exemption_and_a_stale_one_is_reported(self):
        calls = {'a.ts': [(3, 'ideaShare')]}
        self.assertTrue(compare_calls(calls, {})[0].startswith('HC-01 a.ts:3 ideaShare'))
        self.assertEqual(compare_calls(calls, {('a.ts', 'ideaShare'): 'vì sao'}), [])
        self.assertTrue(compare_calls({}, {('a.ts', 'ideaShare'): 'vì sao'})[0].startswith('HC-02 a.ts ideaShare'))

    def test_every_exemption_has_a_reason(self):
        self.assertTrue(all(EXEMPT.values()))


if __name__ == '__main__':
    unittest.main()
