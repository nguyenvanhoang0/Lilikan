#!/usr/bin/env python3
"""Kiểm biên phụ thuộc và sổ chủ sở hữu (15 §2 Quy tắc phụ thuộc, §9 Biên phụ thuộc).

Dùng: python3 tools/kiem_ranh_gioi.py

RG-01  Mô-đun (mo_dun/mXX) không `use crate::mo_dun::<mô-đun khác>`; đọc nhau qua crate::hop_dong.
RG-02  Phần nền (nen/) không use crate::mo_dun (LT-03: nền không phụ thuộc mô-đun).
RG-03  lilikan-core không phụ thuộc tauri (quy tắc 2).
RG-04  Mọi thư mục con trực tiếp của nen/, mo_dun/ có mục trong SO_HUU.toml; mục trong sổ trỏ thư mục có thật.
RG-05  Mã mô-đun trong SO_HUU.toml khớp danh mục phần ở docs/phat-trien/sqlite/danh_muc_ma.toml.
RG-06  Giao diện: app/src/lib/features/<a> không import features/<b> khác (khi thư mục đã có).
"""
import os, re, sys, tomllib

GOC = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CORE = os.path.join(GOC, 'crates', 'lilikan-core', 'src')
loi = []
dat = 0


def kiem(ok, ten):
    global dat
    if ok:
        dat += 1
    else:
        loi.append(ten)


def tep_rs(thu_muc):
    for g, _, fs in os.walk(thu_muc):
        for f in fs:
            if f.endswith('.rs'):
                yield os.path.join(g, f)


def main():
    so = tomllib.load(open(os.path.join(GOC, 'SO_HUU.toml'), 'rb'))['thu_muc']
    dm = tomllib.load(open(os.path.join(GOC, 'docs', 'phat-trien', 'sqlite', 'danh_muc_ma.toml'), 'rb'))
    phan = set(dm['phan'])

    md = os.path.join(CORE, 'mo_dun')
    for m in sorted(os.listdir(md)):
        if not os.path.isdir(os.path.join(md, m)):
            continue
        for f in tep_rs(os.path.join(md, m)):
            for k in re.findall(r'crate::mo_dun::(\w+)', open(f, encoding='utf-8').read()):
                kiem(k == m, f'RG-01 {os.path.relpath(f, GOC)} dùng mô-đun {k}')
        kiem(True, f'RG-01 {m}')
    for f in tep_rs(os.path.join(CORE, 'nen')):
        kiem('crate::mo_dun' not in open(f, encoding='utf-8').read(), f'RG-02 {os.path.relpath(f, GOC)} dùng mô-đun')
    cargo = open(os.path.join(GOC, 'crates', 'lilikan-core', 'Cargo.toml'), encoding='utf-8').read()
    kiem(not re.search(r'^\s*tauri', cargo, re.M), 'RG-03 lilikan-core phụ thuộc tauri')

    for nhom in ('nen', 'mo_dun'):
        for c in sorted(os.listdir(os.path.join(CORE, nhom))):
            if os.path.isdir(os.path.join(CORE, nhom, c)):
                kiem(f'crates/lilikan-core/src/{nhom}/{c}' in so, f'RG-04 thiếu chủ cho {nhom}/{c}')
    for p, v in so.items():
        kiem(os.path.exists(os.path.join(GOC, p)) or v.get('sinh_tu_dong'), f'RG-04 sổ trỏ thư mục không có: {p}')
        kiem(v['chu'] in phan or v['chu'] == 'TL', f'RG-05 chủ lạ {v["chu"]} ở {p}')
        if '/mo_dun/' in p:
            kiem(p.rsplit('/', 1)[1] == v['chu'], f'RG-05 thư mục {p} khác mã chủ {v["chu"]}')

    feat = os.path.join(GOC, 'app', 'src', 'lib', 'features')
    if os.path.isdir(feat):
        for a in os.listdir(feat):
            for g, _, fs in os.walk(os.path.join(feat, a)):
                for f in fs:
                    if f.endswith(('.ts', '.svelte')):
                        s = open(os.path.join(g, f), encoding='utf-8').read()
                        for b in re.findall(r"from\s+['\"][^'\"]*features/(\w+)", s):
                            kiem(b == a, f'RG-06 features/{a}/{f} import features/{b}')

    print(f'Đạt {dat} · Lỗi {len(loi)}')
    for l in loi:
        print('  LỖI', l)
    sys.exit(1 if loi else 0)


if __name__ == '__main__':
    main()
