#!/usr/bin/env python3
"""Kiểm biên phụ thuộc và sổ chủ sở hữu (15 §2 Quy tắc phụ thuộc, §9 Biên phụ thuộc).

Dùng: python3 tools/check_boundaries.py · bộ thử: python3 -m unittest tools/test_check_boundaries.py

RG-01  Mô-đun (modules/mXX_*) không dùng mô-đun khác; đọc nhau qua crate::contracts. Đường dẫn `super::`, `self::`
       và `use` gộp được đổi về đường dẫn từ `crate::` rồi mới xét.
RG-02  Phần nền (foundation/) không use crate::modules (LT-03: nền không phụ thuộc mô-đun).
RG-03  lilikan-core không phụ thuộc tauri (quy tắc 2).
RG-04  Mọi thư mục con trực tiếp của foundation/, modules/ có mục trong SO_HUU.toml; mục trong sổ trỏ thư mục có thật.
RG-05  Mã chủ trong SO_HUU.toml khớp danh mục phần ở docs/phat-trien/sqlite/danh_muc_ma.toml; thư mục mô-đun
       mở đầu bằng số mô-đun của mã chủ (vd. modules/m07_facts ↔ m07_moc).
RG-06  Giao diện: app/src/lib/features/<a> không import features/<b> khác. Chỗ còn lại ghi ở FEATURE_EXCEPTIONS.
RG-07  Giao diện: lớp dùng chung (mọi thư mục khác của app/src/lib/) không import ngược lên features/. Chỗ còn lại ghi ở SHARED_EXCEPTIONS.
RG-08  Một chủ ghi: tên bảng viết thẳng sau INSERT, REPLACE, UPDATE, DELETE thuộc phần chứa tệp, theo
       docs/phat-trien/sqlite/so_chu_so_huu.toml. Luật riêng:
         - Bộ thử (thư mục hay tệp tên tests, *_tests; khối #[cfg(test)]) được ghi thẳng bảng phần khác
           để dựng tình huống.
         - Codec phục hồi kho (RESTORE_CODECS) đặt lại nguyên hàng của mọi bảng. Codec gói của mô-đun (package/,
           codec/, exchange/) vẫn theo luật chung: chỉ ghi bảng của mô-đun mình.
         - Tên bảng ghép lúc chạy, như `INSERT INTO {}`, thì không xét được: ngoài miền của P-C43.

RG-01, 02, 06, 07, 08 báo kèm số dòng (`tệp:dòng`). Ngoại lệ ghi theo từng cặp (tệp, đích). Cặp mới là lỗi; cặp đã gỡ khỏi mã mà còn trong danh sách cũng là lỗi.
"""
import os, re, sys, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Tệp trong app/src/lib/features/ và thư mục tính năng nó còn import. Không thêm cặp mới: dời phần dùng chung xuống
# lib/text/, lib/workspace/ hay lib/shell/.
FEATURE_EXCEPTIONS = {
    ('features/archive/VaultArchive.svelte', 'journey'),
    ('features/archive/vault-rows.ts', 'journey'),
    ('features/command-palette/live.ts', 'library'),
    ('features/command-palette/live.ts', 'settings'),
    ('features/command-palette/studio-commands.ts', 'studio-tabs'),
    ('features/idea-capture/LiveIdeaPanel.svelte', 'ideas'),
    ('features/idea-capture/LiveIdeaPanel.svelte', 'tool-rail'),
    ('features/scene-forms/ChapterScenes.svelte', 'timeline'),
    ('features/scene-forms/ChapterScenes.svelte', 'tool-rail'),
    ('features/settings-general/FeatureLibraryView.svelte', 'toolset'),
    ('features/settings-general/FeatureLibraryView.svelte', 'transfer'),
    ('features/settings-general/feature-library.ts', 'toolset'),
    ('features/settings-general/settings.ts', 'library'),
    ('features/settings-writing/LiveWritingSettings.svelte', 'settings-general'),
    ('features/timeline/scene-moves.svelte.ts', 'scene-forms'),
    ('features/writing-checks/LiveWritingChecks.svelte', 'tool-rail'),
}

# Tệp ở lớp dùng chung còn import ngược lên tính năng. Phiếu P-C48 dời nốt (Quyết định TL 1/1/2027 ở P-C43).
SHARED_EXCEPTIONS = {
    ('bridge/sample-commands.ts', 'versions'),
    ('bridge/sample-versions.ts', 'versions'),
    ('workspace/edit-handover.ts', 'studio-tabs'),
    ('workspace/frame-reading.ts', 'studio-tabs'),
    ('workspace/open-layout.ts', 'studio-tabs'),
}

# Tệp Rust và mô-đun nó còn dùng; ghi lý do cạnh từng cặp.
RUST_EXCEPTIONS = set()

# Tệp Rust và bảng của phần khác nó còn ghi; ghi lý do cạnh từng cặp.
SQL_EXCEPTIONS = {
    # Phục hồi kho đưa nhật ký tại máy vào kho mới và đổi mã kho trong cùng một lượt đổi tên (P-G65).
    ('foundation/n1_vault/storage/mod.rs', 'journal_info'),
}

RESTORE_CODECS = ('foundation/n1_vault/rebuild/',)

# Chú thích và chuỗi của Rust; nhóm `text` là nội dung chuỗi.
RUST_LITERAL = re.compile(
    r'//[^\n]*|/\*.*?\*/'
    r'|\bb?r(?P<hash>#*)"(?P<raw>.*?)"(?P=hash)'
    r'|b?"(?P<text>(?:\\.|[^"\\])*)"'
    r"|b?'(?:\\[^\n]{1,10}?|[^\\'\n])'",
    re.S,
)
RUST_TOKEN = re.compile(
    r'(?P<test>#\[cfg\((?:all\(\s*)?test\b[^\]]*\])'
    r'|#\[path\s*=\s*(?P<path>\s*)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?P<path_mod>\w+)\s*;'
    r'|\bmod\s+(?P<mod>\w+)\s*\{'
    r'|(?<![\w:])(?P<root>crate|self|super|lilikan_core)\b(?!\s*:[^:])'
    r'|[{}()\[\];,]'
)
SQL_WRITE = re.compile(
    r'\b(?:INSERT\s+(?:OR\s+\w+\s+)?INTO|REPLACE\s+INTO|UPDATE(?:\s+OR\s+\w+)?|DELETE\s+FROM)\s+'
    r'(?:["`\[]?\w+["`\]]?\s*\.\s*)?["`\[]?(\w+)',
    re.I,
)
# Chú thích của TypeScript, Svelte; giữ chuỗi để không cắt nhầm `//` trong địa chỉ.
TS_COMMENT = re.compile(r'("(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\\n])*\')|//[^\n]*|/\*.*?\*/|<!--.*?-->', re.S)
TS_IMPORT = re.compile(r'(?:\bfrom|\bimport)\s*\(?\s*["\']([^"\']+)["\']')
# Phần của chuỗi Rust thường không có trong giá trị: `\` cuối dòng kèm phần thụt đầu dòng sau, và `\` trước dấu nháy.
RUST_ESCAPE = re.compile(r'\\\r?\n\s*|\\(?=")')
# Vite hiểu đường dẫn bắt đầu bằng `/` là tính từ thư mục app/.
LIB_ROOT = '/src/lib/'


def read(path):
    with open(path, encoding='utf-8') as file:
        return file.read()


def read_toml(path):
    with open(path, 'rb') as file:
        return tomllib.load(file)


def files_under(directory, endings):
    for base, folders, names in os.walk(directory):
        folders.sort()
        for name in sorted(names):
            if name.endswith(endings):
                yield os.path.join(base, name)


def relative(path, start):
    # Windows dùng `\`; danh sách ngoại lệ và báo lỗi luôn viết `/`.
    return os.path.relpath(path, start).replace(os.sep, '/')


def blank(text):
    """Thay bằng khoảng trắng, giữ nguyên độ dài và chỗ xuống dòng để số dòng không lệch."""
    return re.sub(r'[^\n]', ' ', text)


def line_at(text, at):
    return text.count('\n', 0, at) + 1


def use_tree(code, at, prefix):
    """Đọc một đường dẫn hay cây `use` từ `at`; trả mọi (đường dẫn đầy đủ, chỗ kết thúc) trong đó."""
    path = list(prefix)
    while True:
        rest = re.compile(r'\s*(?:(\w+|\*)|(\{))').match(code, at)
        if rest is None:
            return [(path, at)], at
        if rest[2]:
            paths, at = [], rest.end()
            while (end := re.compile(r'[\s,]*\}').match(code, at)) is None:
                found, stop = use_tree(code, re.compile(r'[\s,]*').match(code, at).end(), path)
                paths += found
                if stop == at:
                    return paths, at
                at = re.compile(r'(?:\s+as\s+\w+)?').match(code, stop).end()
            return paths, end.end()
        path.append(rest[1])
        at = rest.end()
        more = re.compile(r'\s*::').match(code, at)
        if more is None:
            return [(path, at)], at
        at = more.end()


def resolve(module, path):
    """Đổi đường dẫn bắt đầu bằng `crate`, `self`, `super` về danh sách tên từ gốc crate."""
    place = [] if path[0] in ('crate', 'lilikan_core') else list(module)
    for name in path[path[0] in ('crate', 'lilikan_core'):]:
        if name == 'super':
            place = place[:-1]
        elif name != 'self':
            place.append(name)
    return place


def scan_rust(source, module):
    """Trả ((đường dẫn từ gốc crate, dòng), (bảng bị ghi, dòng), tệp khai qua #[path]), bỏ câu ghi trong khối thử."""
    literals = []

    def take(match):
        group = 'raw' if match['raw'] is not None else 'text'
        if match[group] is not None:
            literals.append((match.start(group), match[group], group == 'text'))
        return blank(match[0])

    code = RUST_LITERAL.sub(take, source)
    paths, declared, tests = [], [], []
    stack, parens, pending = [], 0, None
    for token in RUST_TOKEN.finditer(code):
        inside = module + [name for name, _ in stack if name]
        sign = token[0]
        if token['test']:
            pending = (parens, token.start())
        elif token['path_mod']:
            target = next(text for start, text, _ in literals if start >= token.start())
            declared.append((target, inside + [token['path_mod']]))
            pending = None
        elif token['root']:
            # `pub(in crate::modules::m07_facts)` nói phạm vi nhìn thấy, không phải phụ thuộc.
            if not re.search(r'\bin\s+$', code[max(0, token.start() - 12):token.start()]):
                found, _ = use_tree(code, token.start(), [])
                paths += [(resolve(inside, path), line_at(code, end)) for path, end in found if len(path) > 1]
        elif sign.endswith('{'):
            stack.append((token['mod'], pending and pending[1]))
            pending = None
        elif sign == '}' and stack:
            _, start = stack.pop()
            if start is not None:
                tests.append((start, token.end()))
        elif sign in '([':
            parens += 1
        elif sign in ')]':
            parens -= 1
        elif sign == ';' or (sign == ',' and pending and pending[0] == parens):
            # Hết mục không có khối, như một trường hay một dòng `use`.
            pending = None

    writes = []
    for start, text, escaped in literals:
        if any(begin <= start < end for begin, end in tests):
            continue
        joined = RUST_ESCAPE.sub('', text) if escaped else text
        for write in SQL_WRITE.finditer(re.sub(r'--[^\n]*', lambda note: blank(note[0]), joined)):
            at = write.start(1)
            for cut in RUST_ESCAPE.finditer(text) if escaped else ():
                if cut.start() > at:
                    break
                at += len(cut[0])
            writes.append((write[1], line_at(source, start + at)))
    return paths, writes, declared


def is_test_file(path):
    parts = path.split('/')
    return any(re.search(r'(^|_)tests(\.rs)?$', part) for part in parts)


def module_of(path):
    parts = path[:-len('.rs')].split('/')
    return parts[:-1] if parts[-1] in ('mod', 'lib') else parts


class Boundaries:
    def __init__(self, root, features=(), shared=(), rust=(), sql=()):
        self.root = root
        self.core = os.path.join(root, 'crates', 'lilikan-core', 'src')
        self.lib = os.path.join(root, 'app', 'src', 'lib')
        self.exceptions = {'RG-06': set(features), 'RG-07': set(shared), 'RG-01': set(rust), 'RG-08': set(sql)}
        self.used = {rule: set() for rule in self.exceptions}
        self.failures = []
        self.passed = 0

    def check(self, ok, name):
        if ok:
            self.passed += 1
        elif name not in self.failures:
            self.failures.append(name)

    def check_pair(self, rule, file, target, name):
        if (file, target) in self.exceptions[rule]:
            self.used[rule].add((file, target))
        self.check((file, target) in self.exceptions[rule], name)

    def run(self):
        self.rust()
        self.owners()
        self.app()
        for rule, pairs in self.exceptions.items():
            for file, target in sorted(pairs - self.used[rule]):
                self.check(False, f'{rule} ngoại lệ thừa, gỡ khỏi danh sách: {file} → {target}')
        return self.failures

    def rust(self):
        table_owners = {}
        ledger = read_toml(os.path.join(self.root, 'docs', 'phat-trien', 'sqlite', 'so_chu_so_huu.toml'))
        for database in ledger.values():
            for table, entry in database.items():
                # Vài bảng, như schema_migrations, có ở nhiều cơ sở dữ liệu với chủ khác nhau.
                table_owners.setdefault(table.lower(), set()).add(entry['chu'])

        sources = {relative(f, self.core): read(f) for f in files_under(self.core, '.rs')}
        modules = {path: module_of(path) for path in sources}
        # #[path] đặt mô-đun ở chỗ khác với đường dẫn tệp. Tệp khai có thể cũng được khai như vậy, nên lặp tới khi yên.
        with_path = [path for path in sources if '#[path' in sources[path]]
        for _ in range(4):
            for path in with_path:
                for target, module in scan_rust(sources[path], modules[path])[2]:
                    file = os.path.normpath(os.path.join(os.path.dirname(path), target)).replace(os.sep, '/')
                    if file in modules:
                        modules[file] = module

        for path, source in sources.items():
            paths, writes, _ = scan_rust(source, modules[path])
            parts = path.split('/')
            own = parts[1] if parts[0] == 'modules' and len(parts) > 2 else None
            for place, line in paths:
                if place[:1] != ['modules']:
                    continue
                used = place[1] if len(place) > 1 else '*'
                if parts[0] == 'foundation':
                    self.check(False, f'RG-02 {path}:{line} dùng mô-đun {used}')
                elif own and used != own:
                    self.check_pair('RG-01', path, used, f'RG-01 {path}:{line} dùng mô-đun {used}')
            self.check(True, path)
            if is_test_file(path) or path.startswith(RESTORE_CODECS):
                continue
            part = parts[1].split('_', 1)[0] if parts[0] in ('foundation', 'modules') and len(parts) > 2 else None
            for table, line in writes:
                owner = table_owners.get(table.lower())
                if owner and part not in {name.split('_', 1)[0] for name in owner}:
                    self.check_pair('RG-08', path, table,
                                    f'RG-08 {path}:{line} ghi bảng {table} của {"/".join(sorted(owner))}')

        cargo = read(os.path.join(self.root, 'crates', 'lilikan-core', 'Cargo.toml'))
        self.check(not re.search(r'^\s*tauri', cargo, re.M), 'RG-03 lilikan-core phụ thuộc tauri')

    def owners(self):
        # SO_HUU.toml và danh mục là tệp dữ liệu của dự án: giữ khóa tiếng Việt (docs/quy-trinh/quy-uoc-ma.md §1).
        owners = read_toml(os.path.join(self.root, 'SO_HUU.toml'))['thu_muc']
        parts = set(read_toml(os.path.join(self.root, 'docs', 'phat-trien', 'sqlite', 'danh_muc_ma.toml'))['phan'])
        for group in ('foundation', 'modules'):
            for child in sorted(os.listdir(os.path.join(self.core, group))):
                if os.path.isdir(os.path.join(self.core, group, child)):
                    self.check(f'crates/lilikan-core/src/{group}/{child}' in owners, f'RG-04 thiếu chủ cho {group}/{child}')
        for path, entry in owners.items():
            self.check(os.path.exists(os.path.join(self.root, path)) or entry.get('sinh_tu_dong'),
                       f'RG-04 sổ trỏ thư mục không có: {path}')
            self.check(entry['chu'] in parts or entry['chu'] == 'TL', f'RG-05 chủ lạ {entry["chu"]} ở {path}')
            if '/modules/' in path:
                folder = path.rsplit('/', 1)[1]
                self.check(folder.split('_', 1)[0] == entry['chu'].split('_', 1)[0],
                           f'RG-05 thư mục {path} khác số mô-đun của {entry["chu"]}')

    def app(self):
        for path in files_under(self.lib, ('.ts', '.svelte', '.js')):
            file = relative(path, self.lib)
            parts = file.split('/')
            own = parts[1] if parts[0] == 'features' and len(parts) > 2 else None
            code = TS_COMMENT.sub(lambda match: match[1] or blank(match[0]), read(path))
            for found in TS_IMPORT.finditer(code):
                target, line = found[1], line_at(code, found.start(1))
                if target.startswith(LIB_ROOT):
                    target = target[len(LIB_ROOT):]
                elif target.startswith('.'):
                    target = os.path.join(os.path.dirname(file), target)
                else:
                    continue
                place = os.path.normpath(target).replace(os.sep, '/').split('/')
                if place[0] != 'features' or len(place) < 2:
                    continue
                if own is None:
                    self.check_pair('RG-07', file, place[1], f'RG-07 {file}:{line} import ngược features/{place[1]}')
                elif place[1] != own:
                    self.check_pair('RG-06', file, place[1], f'RG-06 {file}:{line} import features/{place[1]}')
            self.check(True, file)


def main():
    boundaries = Boundaries(ROOT, FEATURE_EXCEPTIONS, SHARED_EXCEPTIONS, RUST_EXCEPTIONS, SQL_EXCEPTIONS)
    failures = boundaries.run()
    print(f'Đạt {boundaries.passed} · Lỗi {len(failures)}')
    for name in failures:
        print('  LỖI', name)
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
