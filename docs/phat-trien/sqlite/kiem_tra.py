#!/usr/bin/env python3
"""Bộ kiểm thiết kế SQLite của Lilikan.

Dùng:
  python3 kiem_tra.py            dựng mọi tệp trong thư mục tạm, chạy các ca kiểm, in kết quả
  python3 kiem_tra.py --tao-so   sinh lại so_chu_so_huu.toml từ các tệp migration
  python3 kiem_tra.py --giu DIR  dựng và giữ các tệp .sqlite3 ở DIR để xem

Ca kiểm (tài liệu Chia nhóm lưu trữ §10):
  KT-09  sổ chủ sở hữu khớp DB; tiền tố mô-đun; FK chỉ hướng về nền; migration mô-đun chỉ chạm bảng của mình
  FK     dữ liệu mẫu qua foreign_key_check; mọi cột FK có chỉ mục
  KT-01  chuỗi bật tắt ngẫu nhiên không đổi schema, tập ID, số dòng (trừ bảng cấu hình và sự kiện)
  LT-05  lưu trữ rồi khôi phục một Quyển không đổi số dòng của bảng nào ngoài objects, archive_*, core_events
  LT-12  objects không xóa được, không đổi loại
  JSON   mọi cột JSON có hợp đồng ở cot_json.toml; schema hợp lệ; ví dụ và dữ liệu mẫu đạt schema
  MÃ     mã ở danh_muc_ma.toml đạt CHECK của cột; mã sai dạng bị chặn; mã dự trữ ghi được; kind và mã mở trong dữ liệu mẫu có ở danh mục
"""
import glob, hashlib, json, os, random, re, sqlite3, sys, tempfile, tomllib

try:
    import jsonschema, referencing
except ImportError:  # pip install jsonschema
    jsonschema = None

GOC = os.path.dirname(os.path.abspath(__file__))

# Tệp → danh sách dãy migration theo thứ tự chạy. Dãy 'nen' chạy trước; mô-đun sau, thứ tự giữa mô-đun không quan trọng.
TEP = {
    'workspace':   ['workspace/nen'] + sorted(p for p in glob.glob(os.path.join(GOC, 'workspace', 'm*')) if os.path.isdir(p)),
    'journal':     ['journal/nen', 'journal/m08_journey'],
    'index':       ['index'],
    'usage':       ['usage'],
    'diagnostics': ['diagnostics'],
}
TIEN_TO = {'m01_idea': 'idea', 'm02_wiki': 'wiki_', 'm03_rel': 'rel_', 'm04_tl': 'tl_', 'm05_cal': 'cal_',
           'm06_prop': 'prop_', 'm07_moc': 'moc_', 'm08_journey': 'journey_', 'm09_pub': 'pub_', 'm10_tr': 'tr_'}
VAN_HANH = {'vault_info', 'schema_migrations', 'core_events', 'event_consumers', 'op_jobs', 'op_attempts', 'op_item_results',
            'backup_publications', 'scope_heads', 'import_receipts', 'journal_info', 'search_meta'}


def duong(p):
    return p if os.path.isabs(p) else os.path.join(GOC, p)


def chu_cua_tep(tep_sql):
    """Chủ của một tệp migration: phần nền lấy từ tên tệp (0001_n1_…), mô-đun lấy từ thư mục."""
    thu_muc = os.path.basename(os.path.dirname(tep_sql))
    if thu_muc in TIEN_TO:
        return thu_muc
    m = re.match(r'\d{4}_(n\d)_', os.path.basename(tep_sql))
    if not m:
        raise SystemExit(f'Không đọc được chủ của {tep_sql}')
    return m.group(1)


def dung(tep, noi_luu):
    """Dựng một tệp SQLite từ các dãy migration; trả kết nối và ánh xạ đối tượng → (chủ, tệp sql)."""
    con = sqlite3.connect(noi_luu)
    con.execute('PRAGMA foreign_keys = ON')
    tao_boi = {}
    for day in TEP[tep]:
        for f in sorted(glob.glob(os.path.join(duong(day), '*.sql'))):
            truoc = {(r[0], r[1]) for r in con.execute('SELECT type, name FROM sqlite_master')}
            noi_dung = open(f, encoding='utf-8').read()
            con.executescript(noi_dung)
            chu = chu_cua_tep(f)
            con.execute('CREATE TABLE IF NOT EXISTS schema_migrations (owner TEXT, seq INTEGER, name TEXT, checksum TEXT, app_version TEXT, applied_utc_ms INTEGER, PRIMARY KEY (owner, seq)) STRICT')
            con.execute('INSERT INTO schema_migrations VALUES (?, ?, ?, ?, ?, 0)',
                        ('nen' if chu.startswith('n') else chu, int(os.path.basename(f)[:4]) + (0 if not chu.startswith('n') else 0),
                         os.path.basename(f), hashlib.sha256(noi_dung.encode()).hexdigest(), 'thiet-ke'))
            sau = {(r[0], r[1], r[2]) for r in con.execute('SELECT type, name, tbl_name FROM sqlite_master')}
            for loai, ten, bang in sau:
                if (loai, ten) not in truoc:
                    tao_boi[(loai, ten)] = (chu, os.path.relpath(f, GOC), bang)
    con.commit()
    return con, tao_boi


def bang_cua(con):
    return [r[0] for r in con.execute(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' "
        "AND sql NOT LIKE 'CREATE VIRTUAL%' AND name NOT LIKE 'search_postings_%' ORDER BY name")]


def dong_goi(tep, chu, bang):
    if tep == 'journal':
        return 'tep_nhat_ky'
    if tep == 'index':
        return 'dung_lai'
    if tep in ('usage', 'diagnostics'):
        return 'khong'
    if bang.startswith('local_'):
        return 'may'
    if bang in VAN_HANH:
        return 'van_hanh'
    return 'pham_vi'


def tao_so():
    dong = ['# Sổ chủ sở hữu bảng của Lilikan. Sinh bằng: python3 kiem_tra.py --tao-so',
            '# chu: n1–n6 (phần nền) hoặc m01_idea…m10_tr (mô-đun).',
            '# dong_goi: pham_vi (vào gói theo phạm vi, sao lưu và chia sẻ) · may (theo máy, không gói)',
            '#           van_hanh (vận hành của kho, không gói) · tep_nhat_ky (tệp riêng trong bản sao lưu kho)',
            '#           dung_lai (dựng lại được, không sao lưu) · khong (theo máy, không sao lưu)', '']
    for tep in TEP:
        with tempfile.TemporaryDirectory() as td:
            con, tao_boi = dung(tep, os.path.join(td, 'x.sqlite3'))
            for b in bang_cua(con):
                chu, tep_sql, _ = tao_boi[('table', b)]
                dong += [f'[{tep}.{b}]', f'chu = "{chu}"', f'dong_goi = "{dong_goi(tep, chu, b)}"', f'migration = "{tep_sql}"', '']
            con.close()
    open(os.path.join(GOC, 'so_chu_so_huu.toml'), 'w', encoding='utf-8').write('\n'.join(dong))
    print('Đã ghi so_chu_so_huu.toml')


class KetQua:
    def __init__(self):
        self.loi, self.dat = [], []

    def kiem(self, dieu_kien, ten, chi_tiet=''):
        (self.dat if dieu_kien else self.loi).append((ten, chi_tiet))


def kiem_so_va_fk(kq, so, tep, con, tao_boi):
    bangs = bang_cua(con)
    trong_so = set(so)
    kq.kiem(set(bangs) == trong_so, f'KT-09 {tep}: sổ khớp DB',
            f'thiếu trong sổ {sorted(set(bangs) - trong_so)}; thừa {sorted(trong_so - set(bangs))}')
    for b in bangs:
        chu = so[b]['chu']
        if chu in TIEN_TO:
            kq.kiem(b.startswith(TIEN_TO[chu]), f'KT-09 tiền tố {b}', f'{chu} cần tiền tố {TIEN_TO[chu]}')
        else:
            kq.kiem(not any(b.startswith(t) for t in TIEN_TO.values()), f'KT-09 bảng nền không mang tiền tố mô-đun {b}')
        for fk in con.execute(f"PRAGMA foreign_key_list('{b}')"):
            cha = fk[2]
            chu_cha = so.get(cha, {}).get('chu')
            if chu.startswith('n'):
                ok = chu_cha is not None and chu_cha.startswith('n')
            else:
                ok = chu_cha is not None and (chu_cha.startswith('n') or chu_cha == chu)
            kq.kiem(ok, f'KT-09 FK {b} → {cha}', f'{chu} → {chu_cha}')
    # Migration mô-đun chỉ tạo đối tượng trên bảng của mình
    for (loai, ten), (chu, tep_sql, bang) in tao_boi.items():
        if chu in TIEN_TO and not ten.startswith('sqlite_'):
            kq.kiem(so.get(bang, {}).get('chu') == chu, f'KT-09 {tep_sql} chỉ chạm bảng của {chu}', f'{loai} {ten} trên {bang}')
    # Mọi cột FK có chỉ mục mở đầu bằng các cột đó
    for b in bangs:
        dau = []
        pk = [r[1] for r in sorted(con.execute(f"PRAGMA table_info('{b}')"), key=lambda r: r[5]) if r[5] > 0]
        if pk:
            dau.append(pk)
        for il in con.execute(f"PRAGMA index_list('{b}')"):
            dau.append([r[2] for r in con.execute(f"PRAGMA index_xinfo('{il[1]}')") if r[5] == 1 and r[2] is not None])
        nhom = {}
        for fk in con.execute(f"PRAGMA foreign_key_list('{b}')"):
            nhom.setdefault(fk[0], []).append(fk[3])
        for cot in nhom.values():
            kq.kiem(any(d[:len(cot)] == cot for d in dau), f'Chỉ mục FK {b}({",".join(cot)})')


def kiem_json(kq, cons):
    """Hợp đồng JSON: cột nào cũng có mục; schema hợp lệ; ví dụ và dữ liệu mẫu đạt."""
    hop_dong = tomllib.load(open(os.path.join(GOC, 'cot_json.toml'), 'rb'))
    for tep, con in cons.items():
        for bang, sql in con.execute("SELECT name, sql FROM sqlite_master WHERE type = 'table'"):
            for cot in re.findall(r'json_valid\((\w+)\)', sql or ''):
                kq.kiem(cot in hop_dong.get(tep, {}).get(bang, {}), f'JSON {tep}.{bang}.{cot} có hợp đồng')
    if jsonschema is None:
        kq.kiem(False, 'JSON: cần gói jsonschema để kiểm schema')
        return
    tai_nguyen = []
    for f in sorted(glob.glob(os.path.join(GOC, 'json', '*.schema.json'))):
        sch = json.load(open(f, encoding='utf-8'))
        jsonschema.Draft202012Validator.check_schema(sch)
        tai_nguyen.append((sch['$id'], referencing.Resource.from_contents(sch)))
    reg = referencing.Registry().with_resources(tai_nguyen)
    goc = 'https://lilikan.app/schema/'

    def bo_kiem(ref):
        tep_sch, _, con_tro = ref.partition('#')
        return jsonschema.Draft202012Validator({'$ref': goc + tep_sch + ('#' + con_tro if con_tro else '')}, registry=reg)

    for uri, res in tai_nguyen:
        v = jsonschema.Draft202012Validator({'$ref': uri}, registry=reg)
        for vd in res.contents.get('examples', []):
            if vd != {} or 'type' in res.contents:
                loi = list(v.iter_errors(vd))
                kq.kiem(not loi, f'JSON ví dụ {uri.rsplit("/", 1)[1]}', str(loi[:1]))
    so_mau = 0
    for tep, bangs in hop_dong.items():
        con = cons.get(tep)
        for bang, cots in bangs.items():
            for cot, ref in cots.items():
                if ref.startswith('tu_do'):
                    continue
                v = bo_kiem(ref)
                for (gia_tri,) in con.execute(f'SELECT "{cot}" FROM "{bang}" WHERE "{cot}" IS NOT NULL'):
                    loi = list(v.iter_errors(json.loads(gia_tri)))
                    kq.kiem(not loi, f'JSON mẫu {tep}.{bang}.{cot}', str(loi[:1]))
                    so_mau += 1
    kq.kiem(so_mau > 0, 'JSON: có dữ liệu mẫu để đối chiếu schema')


def kiem_ma(kq, ws, so_ws):
    dm = tomllib.load(open(os.path.join(GOC, 'danh_muc_ma.toml'), 'rb'))
    def dat(bang, cot, gia_tri):
        """Giá trị có qua được CHECK của cột không: thử ghi vào bảng tạm có đúng biểu thức CHECK."""
        sql = ws.execute("SELECT sql FROM sqlite_master WHERE name = ?", (bang,)).fetchone()[0]
        m = re.search(r'\b' + cot + r'\s+TEXT[^\n]*?(CHECK \((?:[^()]|\([^()]*\))*\))', sql)
        if not m:
            return None
        tam = sqlite3.connect(':memory:')
        tam.execute(f'CREATE TABLE t ({cot} TEXT {m.group(1)})')
        try:
            tam.execute('INSERT INTO t VALUES (?)', (gia_tri,)); return True
        except sqlite3.IntegrityError:
            return False
    for k in dm['phan']:
        if k.startswith('m'):
            kq.kiem(dat('module_preferences', 'module_code', k), f'MÃ module_code {k} đạt mẫu')
    for k in dm['du_tru']:
        if k.startswith('m'):
            kq.kiem(dat('module_preferences', 'module_code', k), f'MÃ dự trữ {k} ghi được không cần dựng lại bảng')
    for bad in ('Wiki', 'm1_idea', 'm02-wiki', ''):
        kq.kiem(dat('module_preferences', 'module_code', bad) is False, f'MÃ module_code sai dạng bị chặn: {bad!r}')
    for k in dm['event_kind']:
        kq.kiem(dat('core_events', 'event_kind', k), f'MÃ event_kind {k} đạt mẫu')
    kq.kiem(dat('core_events', 'event_kind', 'm11_ai.suggested') and dat('core_events', 'event_kind', 'saved') is False,
            'MÃ event_kind mới đạt mẫu, mã thiếu nhóm bị chặn')
    for ten, v in dm['ma_mo'].items():
        for ma in v['ma']:
            kq.kiem(dat(v['bang'], v['cot'], ma), f'MÃ mở {ten}: {ma}')
        kq.kiem(dat(v['bang'], v['cot'], 'Sai Dang') is False, f'MÃ mở {ten}: chặn mã sai dạng')
        for (gt,) in ws.execute(f'SELECT DISTINCT "{v["cot"]}" FROM "{v["bang"]}"'):
            kq.kiem(gt in v['ma'], f'MÃ mở {ten}: dữ liệu mẫu {gt} có trong danh mục')
    for k, v in dm['du_tru'].items():
        kq.kiem(not any(b.startswith(v['tien_to']) for b in so_ws), f'MÃ tiền tố dự trữ {v["tien_to"]} chưa bị bảng nào dùng')
    for k, v in dm['kind'].items():
        kq.kiem(so_ws.get(v['bang'], {}).get('chu') == v['chu'], f'MÃ kind {k}: bảng {v["bang"]} thuộc {v["chu"]}')
    for kind, chu in ws.execute('SELECT DISTINCT kind, owner_part FROM objects'):
        kq.kiem(kind in dm['kind'] and dm['kind'][kind]['chu'] == chu, f'MÃ objects mẫu kind {kind} / {chu}')
    for bang, sql in ws.execute("SELECT name, sql FROM sqlite_master WHERE type = 'table'"):
        for gt in re.findall(r"CHECK \(\w+_kind = '(\w+)'\)", sql or ''):
            kq.kiem(gt in dm['kind'], f'MÃ kind cố định {bang}: {gt}')
    for mod, can in dm['mo_dun_can'].items():
        kq.kiem(mod in dm['phan'] and all(c in dm['phan'] for c in can), f'MÃ mô-đun cần {mod}')


def dem(con):
    return {b: con.execute(f'SELECT count(*) FROM "{b}"').fetchone()[0] for b in bang_cua(con)}


def ma_schema(con):
    return hashlib.sha256('\n'.join(r[0] or '' for r in con.execute('SELECT sql FROM sqlite_master ORDER BY name')).encode()).hexdigest()


def bat_tat(con, rng, lan):
    """Mô phỏng lệnh bật tắt của N6: chỉ ghi module_preferences và một sự kiện (LT-02)."""
    dich = [(X(0x01), 'library'), (X(0x10), 'story'), (X(0x12), 'volume')]
    for _ in range(lan):
        tid, kind = rng.choice(dich)
        mod = rng.choice(list(TIEN_TO))
        muc = rng.choice(['off', 'basic', 'adv'])
        con.execute('INSERT INTO module_preferences VALUES (?, ?, ?, ?, 0, 1) '
                    'ON CONFLICT (target_id, module_code) DO UPDATE SET level = excluded.level', (tid, kind, mod, muc))
        con.execute("INSERT INTO core_events (event_kind, scope_id, object_id, object_kind, payload, committed_utc_ms) "
                    "VALUES ('scope.level_changed', ?, ?, ?, ?, 1)", (tid, tid, kind, json.dumps({'module': mod, 'level': muc})))
    con.commit()


def X(n):
    return n.to_bytes(16, 'big')


def tap_id(con):
    out = {}
    for b in bang_cua(con):
        out[b] = hashlib.sha256(b''.join(sorted(
            repr(r).encode() for r in con.execute(f'SELECT * FROM "{b}"')))).hexdigest()
    return out


def main():
    if '--tao-so' in sys.argv:
        tao_so()
        return
    giu = sys.argv[sys.argv.index('--giu') + 1] if '--giu' in sys.argv else None
    so_tep = tomllib.load(open(os.path.join(GOC, 'so_chu_so_huu.toml'), 'rb'))
    kq = KetQua()
    td = giu or tempfile.mkdtemp()
    os.makedirs(td, exist_ok=True)
    cons = {}
    for tep in TEP:
        p = os.path.join(td, f'{tep}.sqlite3')
        if os.path.exists(p):
            os.remove(p)
        con, tao_boi = dung(tep, p)
        cons[tep] = con
        kiem_so_va_fk(kq, so_tep.get(tep, {}), tep, con, tao_boi)

    # Dữ liệu mẫu
    ws, jr = cons['workspace'], cons['journal']
    ws.executescript(open(os.path.join(GOC, 'du_lieu_mau', 'workspace.sql'), encoding='utf-8').read())
    jr.executescript(open(os.path.join(GOC, 'du_lieu_mau', 'journal.sql'), encoding='utf-8').read())
    for ten, con in (('workspace', ws), ('journal', jr)):
        vi_pham = con.execute('PRAGMA foreign_key_check').fetchall()
        kq.kiem(not vi_pham, f'FK dữ liệu mẫu {ten}', str(vi_pham[:5]))
    kiem_json(kq, cons)
    kiem_ma(kq, ws, so_tep['workspace'])
    co_du_lieu = {b for b, n in dem(ws).items() if n}
    for chu in [c for c in TIEN_TO if c != 'm08_journey']:
        kq.kiem(any(b.startswith(TIEN_TO[chu]) for b in co_du_lieu), f'Dữ liệu mẫu có ở {chu}')

    # KT-01: 500 lệnh bật tắt ngẫu nhiên
    truoc_schema, truoc_dem, truoc_id = ma_schema(ws), dem(ws), tap_id(ws)
    bat_tat(ws, random.Random(7), 500)
    sau_dem, sau_id = dem(ws), tap_id(ws)
    kq.kiem(ma_schema(ws) == truoc_schema, 'KT-01 schema không đổi sau 500 lệnh bật tắt')
    cho_phep = {'module_preferences', 'core_events', 'sqlite_sequence'}
    doi = [b for b in truoc_dem if b not in cho_phep and (truoc_dem[b] != sau_dem[b] or truoc_id[b] != sau_id[b])]
    kq.kiem(not doi, 'KT-01 chỉ module_preferences và core_events đổi', str(doi))

    # LT-05: lưu trữ rồi khôi phục Quyển 2 cùng Chương bên trong
    truoc_dem = dem(ws)
    op1, op2 = X(0xA1), X(0xA2)
    ws.execute("INSERT INTO archive_ops VALUES (?, 'archive', ?, NULL, NULL, 5, 5)", (op1, X(0x12)))
    for oid, vai in ((X(0x12), 'root'), (X(0x13), 'child')):
        ws.execute("INSERT INTO archive_op_items VALUES (?, ?, ?, 'active')", (op1, oid, vai))
        ws.execute("UPDATE objects SET lifecycle = 'archived', archive_op_id = ? WHERE object_id = ?", (op1, oid))
    ws.execute("INSERT INTO core_events (event_kind, object_id, object_kind, committed_utc_ms) VALUES ('object.archived', ?, 'volume', 5)", (X(0x12),))
    ws.execute("INSERT INTO archive_ops VALUES (?, 'restore', ?, ?, NULL, 6, 6)", (op2, X(0x12), op1))
    for oid, vai in ((X(0x12), 'root'), (X(0x13), 'child')):
        ws.execute("INSERT INTO archive_op_items VALUES (?, ?, ?, 'archived')", (op2, oid, vai))
        ws.execute("UPDATE objects SET lifecycle = 'active', archive_op_id = NULL WHERE object_id = ?", (oid,))
    ws.execute("INSERT INTO core_events (event_kind, object_id, object_kind, committed_utc_ms) VALUES ('object.restored', ?, 'volume', 6)", (X(0x12),))
    ws.commit()
    sau_dem = dem(ws)
    cho_phep = {'objects', 'archive_ops', 'archive_op_items', 'core_events', 'sqlite_sequence'}
    doi = [b for b in truoc_dem if b not in cho_phep and truoc_dem[b] != sau_dem[b]]
    kq.kiem(not doi, 'LT-05 lưu trữ, khôi phục không đổi dòng của nền khác và mô-đun', str(doi))

    # LT-12: objects không xóa, không đổi loại
    for cau, ten in (("DELETE FROM objects WHERE object_id = X'00000000000000000000000000000020'", 'không xóa'),
                     ("UPDATE objects SET kind = 'doc' WHERE object_id = X'00000000000000000000000000000020'", 'không đổi loại')):
        try:
            ws.execute(cau)
            kq.kiem(False, f'LT-12 objects {ten}')
        except sqlite3.DatabaseError:
            kq.kiem(True, f'LT-12 objects {ten}')
    ws.rollback()

    # Bất biến mẫu: Doc không vừa đặt trực tiếp vừa là nội dung Chương
    try:
        ws.execute("INSERT INTO doc_placements VALUES (X'00000000000000000000000000000011', X'00000000000000000000000000000014', X'00000000000000000000000000000010', NULL, 'a')")
        kq.kiem(False, 'Bất biến một vị trí chính của Doc')
    except sqlite3.DatabaseError:
        kq.kiem(True, 'Bất biến một vị trí chính của Doc')
    ws.rollback()

    # Thứ tự giữa các dãy mô-đun không quan trọng: dựng lại workspace với mô-đun theo thứ tự ngược
    goc_ws = TEP['workspace']
    TEP['workspace'] = [goc_ws[0]] + list(reversed(goc_ws[1:]))
    try:
        con_nguoc, _ = dung('workspace', ':memory:')
        kq.kiem(ma_schema(con_nguoc) == ma_schema(sqlite3.connect(os.path.join(td, 'workspace.sqlite3'))), 'Dãy mô-đun chạy được theo thứ tự ngược, schema giống')
        kq.kiem(not con_nguoc.execute('PRAGMA foreign_key_check').fetchall(), 'Dựng ngược không lỗi FK')
    except sqlite3.DatabaseError as e:
        kq.kiem(False, 'Dãy mô-đun chạy được theo thứ tự ngược', str(e))
    TEP['workspace'] = goc_ws

    tong = {t: len(so_tep.get(t, {})) for t in TEP}
    print('Số bảng theo tệp:', tong, '· tổng', sum(tong.values()))
    print(f'Đạt {len(kq.dat)} · Lỗi {len(kq.loi)}')
    for ten, ct in kq.loi:
        print('  LỖI', ten, ct)
    if giu:
        print('Đã giữ các tệp ở', td)
    sys.exit(1 if kq.loi else 0)


if __name__ == '__main__':
    main()
