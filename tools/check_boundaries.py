#!/usr/bin/env python3
"""Kiểm biên phụ thuộc và sổ chủ sở hữu (15 §2 Quy tắc phụ thuộc, §9 Biên phụ thuộc).

Dùng: python3 tools/check_boundaries.py

RG-01  Mô-đun (modules/mXX_*) không `use crate::modules::<mô-đun khác>`; đọc nhau qua crate::contracts.
RG-02  Phần nền (foundation/) không use crate::modules (LT-03: nền không phụ thuộc mô-đun).
RG-03  lilikan-core không phụ thuộc tauri (quy tắc 2).
RG-04  Mọi thư mục con trực tiếp của foundation/, modules/ có mục trong SO_HUU.toml; mục trong sổ trỏ thư mục có thật.
RG-05  Mã chủ trong SO_HUU.toml khớp danh mục phần ở docs/phat-trien/sqlite/danh_muc_ma.toml; thư mục mô-đun
       mở đầu bằng số mô-đun của mã chủ (vd. modules/m07_facts ↔ m07_moc).
RG-06  Giao diện: app/src/lib/features/<a> không import features/<b> khác (khi thư mục đã có).
"""
import os, re, sys, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORE = os.path.join(ROOT, 'crates', 'lilikan-core', 'src')
failures = []
passed = 0


def check(ok, name):
    global passed
    if ok:
        passed += 1
    else:
        failures.append(name)


def rust_files(directory):
    for base, _, files in os.walk(directory):
        for f in files:
            if f.endswith('.rs'):
                yield os.path.join(base, f)


def main():
    # SO_HUU.toml và danh mục là tệp dữ liệu của dự án: giữ khóa tiếng Việt (docs/quy-trinh/quy-uoc-ma.md §1).
    owners = tomllib.load(open(os.path.join(ROOT, 'SO_HUU.toml'), 'rb'))['thu_muc']
    catalog = tomllib.load(open(os.path.join(ROOT, 'docs', 'phat-trien', 'sqlite', 'danh_muc_ma.toml'), 'rb'))
    parts = set(catalog['phan'])

    modules_dir = os.path.join(CORE, 'modules')
    for m in sorted(os.listdir(modules_dir)):
        if not os.path.isdir(os.path.join(modules_dir, m)):
            continue
        for f in rust_files(os.path.join(modules_dir, m)):
            for used in re.findall(r'crate::modules::(\w+)', open(f, encoding='utf-8').read()):
                check(used == m, f'RG-01 {os.path.relpath(f, ROOT)} dùng mô-đun {used}')
        check(True, f'RG-01 {m}')
    for f in rust_files(os.path.join(CORE, 'foundation')):
        check('crate::modules' not in open(f, encoding='utf-8').read(), f'RG-02 {os.path.relpath(f, ROOT)} dùng mô-đun')
    cargo = open(os.path.join(ROOT, 'crates', 'lilikan-core', 'Cargo.toml'), encoding='utf-8').read()
    check(not re.search(r'^\s*tauri', cargo, re.M), 'RG-03 lilikan-core phụ thuộc tauri')

    for group in ('foundation', 'modules'):
        for child in sorted(os.listdir(os.path.join(CORE, group))):
            if os.path.isdir(os.path.join(CORE, group, child)):
                check(f'crates/lilikan-core/src/{group}/{child}' in owners, f'RG-04 thiếu chủ cho {group}/{child}')
    for path, entry in owners.items():
        check(os.path.exists(os.path.join(ROOT, path)) or entry.get('sinh_tu_dong'), f'RG-04 sổ trỏ thư mục không có: {path}')
        check(entry['chu'] in parts or entry['chu'] == 'TL', f'RG-05 chủ lạ {entry["chu"]} ở {path}')
        if '/modules/' in path:
            folder = path.rsplit('/', 1)[1]
            check(folder.split('_', 1)[0] == entry['chu'].split('_', 1)[0], f'RG-05 thư mục {path} khác số mô-đun của {entry["chu"]}')

    features = os.path.join(ROOT, 'app', 'src', 'lib', 'features')
    if os.path.isdir(features):
        for a in os.listdir(features):
            for base, _, files in os.walk(os.path.join(features, a)):
                for f in files:
                    if f.endswith(('.ts', '.svelte')):
                        src = open(os.path.join(base, f), encoding='utf-8').read()
                        for b in re.findall(r"from\s+['\"][^'\"]*features/(\w+)", src):
                            check(b == a, f'RG-06 features/{a}/{f} import features/{b}')

    print(f'Đạt {passed} · Lỗi {len(failures)}')
    for name in failures:
        print('  LỖI', name)
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
