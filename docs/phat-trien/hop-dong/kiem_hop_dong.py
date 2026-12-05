#!/usr/bin/env python3
"""Bộ kiểm hợp đồng giao tiếp v0 của Lilikan.

Dùng:  python3 kiem_hop_dong.py

Ca kiểm
  HD-LOI   loi.toml: mã dạng <nhóm>.<lỗi>, nhóm có khai báo, cách hiện hợp lệ
  HD-LENH  lenh_nen_v0.toml: tên lệnh đúng dạng, tiền tố trỏ phần có trong danh mục, loại và bước hợp lệ
  HD-DOC   doc/*.toml: chủ và sự kiện có trong danh mục; mọi cột nguồn có trong DDL v0; kiểu kết quả có trong schema
  HD-GIA   gia/*.json: tham số khớp định nghĩa, kết quả đạt schema
  HD-SO    json/*.schema.json: mọi trường integer có minimum và maximum trong ±(2^53 - 1); cận nhận, vượt cận bị từ chối;
           kiểu integer chặt: dạng 1.0 bị từ chối, bản giả (HD-GIA) phải viết số nguyên dạng chính tắc (không -0)
  HD-THAM  truy vấn tham chiếu trên dữ liệu mẫu của DDL v0 cho ra đúng bản giả (trừ phương thức cần lõi: narrative order
           theo vị trí chữ, quy đổi lịch)
Bản giả là đầu vào của bên đọc khi bên cung cấp chưa làm xong; lõi thật phải trả đúng các ca này trên dữ liệu mẫu.
"""
import glob, json, os, re, sqlite3, sys, tempfile, tomllib, uuid

GOC = os.path.dirname(os.path.abspath(__file__))
SQL = os.path.join(os.path.dirname(GOC), 'sqlite')
sys.path.insert(0, SQL)
import kiem_tra as kt  # noqa: E402
import bo_dau  # noqa: E402
from jsonschema import Draft202012Validator, validators  # noqa: E402
from referencing import Registry, Resource  # noqa: E402

HIEN = {'toast', 'inline', 'dialog', 'banner'}
SO_TOI_DA = 2 ** 53 - 1  # TypeScript dùng number (Hợp đồng giao tiếp §3, MHT-01)

# MHT-01: số nguyên viết dạng nguyên. JSON Schema coi 1.0 là integer; bộ kiểm thì không.
ChatValidator = validators.extend(
    Draft202012Validator,
    type_checker=Draft202012Validator.TYPE_CHECKER.redefine(
        'integer', lambda _, x: isinstance(x, int) and not isinstance(x, bool)),
)


def doc_gia(duong_dan):
    """Đọc bản giả, trả (dữ liệu, các token số nguyên không chính tắc). JSON cho phép -0; JSON.stringify không tạo ra."""
    la = []

    def so_nguyen(token):
        if token == '-0':
            la.append(token)
        return int(token)

    return json.load(open(duong_dan, encoding='utf-8'), parse_int=so_nguyen), la


def truong_so_nguyen(nut, duong=''):
    """Liệt kê (đường dẫn, nút) của mọi nút schema có type integer."""
    if isinstance(nut, dict):
        if nut.get('type') == 'integer':
            yield duong, nut
        for k, v in nut.items():
            yield from truong_so_nguyen(v, f'{duong}/{k}')
    elif isinstance(nut, list):
        for i, v in enumerate(nut):
            yield from truong_so_nguyen(v, f'{duong}/{i}')


class KQ:
    def __init__(self):
        self.dat, self.loi = 0, []

    def kiem(self, ok, ten, chi_tiet=''):
        if ok:
            self.dat += 1
        else:
            self.loi.append(f'{ten} {chi_tiet}'.strip())


def U(b):
    return str(uuid.UUID(bytes=bytes(b))) if b is not None else None


def B(s):
    return uuid.UUID(s).bytes if s is not None else None


# ---------- truy vấn tham chiếu (đặc tả hành vi; lõi Rust làm tương đương)

def wiki_profile_get(db, ids):
    out, missing = [], []
    for i in ids:
        pid, red = B(i), None
        r = db.execute('SELECT to_profile_id FROM wiki_redirects WHERE from_profile_id = ?', (pid,)).fetchone()
        if r:
            red, pid = i, r[0]
        row = db.execute('SELECT p.title, p.summary, o.lifecycle FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id '
                         'WHERE p.profile_id = ? AND o.lifecycle <> ?', (pid, 'purged_stub')).fetchone()
        if not row:
            missing.append(i)
            continue
        types = [t for (t,) in db.execute('SELECT type_code FROM wiki_profile_types WHERE profile_id = ? ORDER BY type_code', (pid,))]
        names = [{'text': t, 'language_tag': l, 'role': r} for t, l, r in db.execute(
            "SELECT name_text, language_tag, name_role FROM wiki_names WHERE profile_id = ? AND review_code = 'confirmed' "
            'ORDER BY name_role, name_text', (pid,))]
        out.append({'id': U(pid), 'title': row[0], 'summary': row[1], 'types': types, 'names': names,
                    'lifecycle': row[2], 'redirected_from': red})
    return {'profiles': out, 'missing': missing}


def _ten_trong_pham_vi(db, scope_id):
    """Tên ứng viên: tiêu đề hồ sơ (vai primary) và tên đã xác nhận; chỉ hồ sơ đang dùng của phạm vi."""
    q = ("SELECT p.profile_id, p.title, 'primary' FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id "
         "WHERE o.owner_scope_id = ? AND o.lifecycle = 'active' "
         "UNION ALL SELECT n.profile_id, n.name_text, n.name_role FROM wiki_names n JOIN objects o ON o.object_id = n.profile_id "
         "WHERE o.owner_scope_id = ? AND o.lifecycle = 'active' AND n.review_code = 'confirmed'")
    return db.execute(q, (scope_id, scope_id)).fetchall()


def wiki_find_by_name(db, scope_id, text, language_tag, limit):
    k = bo_dau.bo_dau(text)
    hits = []
    for pid, name, role in _ten_trong_pham_vi(db, B(scope_id)):
        if bo_dau.bo_dau(name) == k:
            hits.append({'profile_id': U(pid), 'matched_text': name, 'role': role,
                         'exact': bo_dau.giu_dau(name).lower() == bo_dau.giu_dau(text).lower()})
    hits.sort(key=lambda h: (not h['exact'], bo_dau.bo_dau(h['matched_text']), h['profile_id']))
    return hits[:limit]


def wiki_profiles_list(db, scope_id, types, after, limit):
    rows = db.execute("SELECT p.profile_id, p.title FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id "
                      "WHERE o.owner_scope_id = ? AND o.lifecycle = 'active'", (B(scope_id),)).fetchall()
    items = []
    for pid, title in rows:
        ts = [t for (t,) in db.execute('SELECT type_code FROM wiki_profile_types WHERE profile_id = ? ORDER BY type_code', (pid,))]
        if types and not set(ts) & set(types):
            continue
        items.append({'id': U(pid), 'title': title, 'types': ts})
    items.sort(key=lambda x: (bo_dau.bo_dau(x['title']), x['title'], x['id']))
    if after:
        items = [x for x in items if (bo_dau.bo_dau(x['title']), x['title'], x['id']) > tuple(json.loads(after))]
    nxt = None
    if len(items) > limit:
        last = items[limit - 1]
        nxt = json.dumps([bo_dau.bo_dau(last['title']), last['title'], last['id']], ensure_ascii=False)
    return {'items': items[:limit], 'next': nxt}


def wiki_resolve(db, id):
    r = db.execute('SELECT to_profile_id FROM wiki_redirects WHERE from_profile_id = ?', (B(id),)).fetchone()
    return U(r[0]) if r else id


def _chuong_cua_canh(db, ctx, scene_id):
    r = db.execute('SELECT cd.chapter_id FROM tl_scene_parts sp JOIN anchor_revisions ar ON ar.anchor_id = sp.prose_anchor_id '
                   'AND ar.binding_no = sp.prose_binding_no JOIN chapter_docs cd ON cd.doc_id = ar.doc_id AND cd.context_id = sp.context_id '
                   'WHERE sp.context_id = ? AND sp.scene_id = ? ORDER BY sp.part_order LIMIT 1', (ctx, scene_id)).fetchone()
    return r[0] if r else None


def tl_narrative_units(db, context_id, from_chapter_id, to_chapter_id):
    """Tham chiếu rút gọn: trong Chương, lõi thật xếp cảnh theo vị trí chữ của neo; ở đây theo plan_sort_key rồi ID."""
    ctx = B(context_id)
    chs = [c for (c,) in db.execute('SELECT chapter_id FROM chapter_placements WHERE context_id = ? ORDER BY sort_key, chapter_id', (ctx,))]
    scenes = db.execute("SELECT scene_id, plan_sort_key FROM tl_scenes WHERE context_id = ? AND planning_code <> 'cut'", (ctx,)).fetchall()
    theo_ch, chua = {}, []
    for sid, key in scenes:
        ch = _chuong_cua_canh(db, ctx, sid)
        (theo_ch.setdefault(ch, []) if ch else chua).append((key, sid))
    units = []
    for ch in chs:
        ds = sorted(theo_ch.get(ch, []))
        units += [('scene', ch, s) for _, s in ds] if ds else [('chapter', ch, None)]
    units += [('scene', None, s) for _, s in sorted(chua)]
    return [{'index': i, 'kind': k, 'chapter_id': U(c), 'scene_id': U(s)} for i, (k, c, s) in enumerate(units, 1)]


def tl_scene_get(db, context_id, ids):
    out, missing = [], []
    for i in ids:
        r = db.execute('SELECT title, summary, planning_code, type_code, lane_id FROM tl_scenes WHERE context_id = ? AND scene_id = ?',
                       (B(context_id), B(i))).fetchone()
        if r:
            out.append({'id': i, 'title': r[0], 'summary': r[1], 'planning': r[2], 'type_code': r[3], 'lane_id': U(r[4])})
        else:
            missing.append(i)
    return {'scenes': out, 'missing': missing}


def tl_presence(db, context_id, subject_id):
    ctx = B(context_id)
    out = []
    for code, ch, sc in db.execute("SELECT mention_code, chapter_id, scene_id FROM tl_mentions WHERE context_id = ? AND subject_id = ? "
                                   "AND confirm_code = 'confirmed' ORDER BY mention_id", (ctx, B(subject_id))):
        out.append({'code': code, 'chapter_id': U(ch if ch else _chuong_cua_canh(db, ctx, sc)), 'scene_id': U(sc)})
    return out


def cal_lines(db, context_id):
    return [{'id': U(a), 'kind': b, 'name': c, 'from_line_id': U(d), 'split_world_min': e} for a, b, c, d, e in db.execute(
        "SELECT line_id, line_kind, name, from_line_id, split_world_min FROM cal_world_lines WHERE context_id = ? "
        "ORDER BY line_kind <> 'main', line_id", (B(context_id),))]


def cal_scene_times(db, context_id, scene_ids):
    ctx = B(context_id)
    thu_tu = [u['scene_id'] for u in tl_narrative_units(db, context_id, None, None) if u['kind'] == 'scene']
    def gio(sid):
        return db.execute('SELECT line_id, start_world_min, end_world_min, shown_calendar_id, calendar_link_hidden '
                          'FROM cal_scene_times WHERE context_id = ? AND scene_id = ?', (ctx, B(sid))).fetchone()
    out = []
    for sid in scene_ids:
        r = gio(sid)
        if not r:
            out.append({'scene_id': sid, 'line_id': None, 'start_world_min': None, 'end_world_min': None, 'end_inferred': False, 'calendar_id': None})
            continue
        end, inferred = r[2], False
        if end is None and sid in thu_tu and thu_tu.index(sid) + 1 < len(thu_tu):
            nx = gio(thu_tu[thu_tu.index(sid) + 1])
            if nx and nx[1] is not None and nx[0] == r[0]:
                end, inferred = nx[1], True
        out.append({'scene_id': sid, 'line_id': U(r[0]), 'start_world_min': r[1], 'end_world_min': end, 'end_inferred': inferred,
                    'calendar_id': None if r[4] else U(r[3])})
    return out


def cal_events_in_range(db, context_id, line_id, from_world_min, to_world_min):
    ctx, line = B(context_id), B(line_id)
    out = []
    for ev, title, code, sp, ep in db.execute(
            "SELECT e.event_id, e.title, p.placement_code, p.start_point_id, p.end_point_id FROM cal_event_placements p "
            "JOIN cal_events e ON e.context_id = p.context_id AND e.event_id = p.event_id "
            "WHERE p.context_id = ? AND p.line_id = ? AND p.placement_code <> 'superseded'", (ctx, line)):
        def wm(pt):
            if pt is None:
                return None
            r = db.execute('SELECT world_min FROM cal_world_points WHERE context_id = ? AND line_id = ? AND point_id = ?', (ctx, line, pt)).fetchone()
            return r[0] if r else None
        s, e = wm(sp), wm(ep)
        if from_world_min is not None and (e if e is not None else s) is not None and (e if e is not None else s) < from_world_min:
            continue
        if to_world_min is not None and s is not None and s > to_world_min:
            continue
        told = [U(x) for (x,) in db.execute('SELECT scene_id FROM cal_tellings WHERE context_id = ? AND event_id = ? ORDER BY telling_id', (ctx, ev))]
        out.append({'event_id': U(ev), 'title': title, 'line_id': line_id, 'start_world_min': s, 'end_world_min': e, 'placement': code, 'told_in': told})
    out.sort(key=lambda x: (x['start_world_min'] is None, x['start_world_min'] or 0, x['event_id']))
    return out


THAM_CHIEU = {
    ('wiki', 'profile_get'): wiki_profile_get, ('wiki', 'find_by_name'): wiki_find_by_name,
    ('wiki', 'profiles_list'): wiki_profiles_list, ('wiki', 'resolve'): wiki_resolve,
    ('timeline', 'narrative_units'): tl_narrative_units, ('timeline', 'scene_get'): tl_scene_get, ('timeline', 'presence'): tl_presence,
    ('lich', 'lines'): cal_lines, ('lich', 'scene_times'): cal_scene_times, ('lich', 'events_in_range'): cal_events_in_range,
}


def main():
    kq = KQ()
    dm = tomllib.load(open(os.path.join(SQL, 'danh_muc_ma.toml'), 'rb'))
    phan = set(dm['phan'])

    loi = tomllib.load(open(os.path.join(GOC, 'loi.toml'), 'rb'))
    for ma, v in loi['ma'].items():
        kq.kiem(re.fullmatch(r'[a-z]+\.[a-z_]+', ma) and ma.split('.')[0] in loi['nhom'] and v['hien'] in HIEN
                and isinstance(v['retry'], bool), f'HD-LOI {ma}')

    lenh = tomllib.load(open(os.path.join(GOC, 'lenh_nen_v0.toml'), 'rb'))
    kq.kiem(all(c in phan for c in lenh['tien_to'].values()), 'HD-LENH tiền tố trỏ phần có trong danh mục')
    for ten, v in lenh['lenh'].items():
        kq.kiem(re.fullmatch(r'[a-z]+(_[a-z0-9]+)+', ten) and ten.split('_')[0] in lenh['tien_to']
                and v['loai'] in ('query', 'mutation') and 0 <= v['buoc'] <= 11, f'HD-LENH {ten}')

    # DDL v0 + dữ liệu mẫu
    td = tempfile.mkdtemp()
    db, _ = kt.dung('workspace', os.path.join(td, 'workspace.sqlite3'))
    db.executescript(open(os.path.join(SQL, 'du_lieu_mau', 'workspace.sql'), encoding='utf-8').read())
    cot = {}
    for (b,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'"):
        cot[b] = {r[1] for r in db.execute(f'PRAGMA table_info("{b}")')}

    for tep in sorted(glob.glob(os.path.join(GOC, 'doc', '*.toml'))):
        d = tomllib.load(open(tep, 'rb'))
        hd = d['hop_dong']
        ten_hd = f"{hd['ma']}.v{hd['phien_ban']}"
        kq.kiem(hd['chu'] in phan, f'HD-DOC {ten_hd} chủ')
        tien_to = {'wiki': 'wiki.', 'timeline': 'tl.', 'lich': 'cal.'}[hd['ma']]
        for sk in hd['su_kien']:
            kq.kiem(sk in dm['event_kind'] and sk.startswith(tien_to), f'HD-DOC {ten_hd} sự kiện {sk}')
        sch = json.load(open(os.path.join(GOC, 'json', f'{ten_hd}.schema.json'), encoding='utf-8'))
        Draft202012Validator.check_schema(sch)
        # HD-SO: cận số nguyên khai báo và có hiệu lực
        for duong, nut in truong_so_nguyen(sch):
            cos = 'minimum' in nut and 'maximum' in nut and -SO_TOI_DA <= nut['minimum'] and nut['maximum'] <= SO_TOI_DA
            kq.kiem(cos, f'HD-SO {ten_hd}{duong} khai báo minimum và maximum trong ±(2^53 - 1)')
            if not cos:
                continue
            v_nut = ChatValidator(nut)
            kq.kiem(v_nut.is_valid(nut['minimum']) and v_nut.is_valid(nut['maximum']), f'HD-SO {ten_hd}{duong} nhận giá trị cận')
            kq.kiem(not v_nut.is_valid(nut['maximum'] + 1) and not v_nut.is_valid(nut['minimum'] - 1),
                    f'HD-SO {ten_hd}{duong} từ chối giá trị vượt cận')
            kq.kiem(not v_nut.is_valid(float(nut['maximum'])), f'HD-SO {ten_hd}{duong} từ chối dạng thập phân (MHT-01)')
        reg = Registry().with_resource(sch['$id'], Resource.from_contents(sch))
        for pt, v in d['phuong_thuc'].items():
            kieu = v['ket_qua'].rstrip('[]')
            kq.kiem(kieu in sch['$defs'], f'HD-DOC {ten_hd}.{pt} kiểu {kieu}')
            for n in v['nguon']:
                b, c = n.split('.')
                kq.kiem(c in cot.get(b, set()), f'HD-DOC {ten_hd}.{pt} cột {n} có trong DDL')
        gia, la = doc_gia(os.path.join(GOC, 'gia', f'{ten_hd}.json'))
        kq.kiem(not la, f'HD-GIA {ten_hd} số nguyên viết dạng chính tắc (MHT-01)', ', '.join(la))
        kq.kiem(gia['hop_dong'] == hd['ma'] and gia['phien_ban'] == hd['phien_ban'], f'HD-GIA {ten_hd} khớp phiên bản')
        da_co = set()
        for i, ca in enumerate(gia['ca']):
            pt = ca['phuong_thuc']
            v = d['phuong_thuc'].get(pt)
            kq.kiem(v is not None, f'HD-GIA {ten_hd} ca {i} phương thức {pt}')
            if v is None:
                continue
            da_co.add(pt)
            kq.kiem(set(ca['tham_so']) == set(v['tham_so']), f'HD-GIA {ten_hd}.{pt} ca {i} tham số')
            kieu = v['ket_qua'].rstrip('[]')
            s = {'$ref': f"{sch['$id']}#/$defs/{kieu}"}
            if v['ket_qua'].endswith('[]'):
                s = {'type': 'array', 'items': s}
            loi_s = list(ChatValidator(s, registry=reg).iter_errors(ca['ket_qua']))
            kq.kiem(not loi_s, f'HD-GIA {ten_hd}.{pt} ca {i} đạt schema', str(loi_s[:1]))
            f = THAM_CHIEU.get((hd['ma'], pt))
            if f:
                that = f(db, **ca['tham_so'])
                kq.kiem(that == ca['ket_qua'], f'HD-THAM {ten_hd}.{pt} ca {i} khớp dữ liệu mẫu',
                        json.dumps(that, ensure_ascii=False)[:300])
        kq.kiem(da_co == set(d['phuong_thuc']), f'HD-GIA {ten_hd} mọi phương thức có ít nhất một ca')

    print(f'Đạt {kq.dat} · Lỗi {len(kq.loi)}')
    for l in kq.loi:
        print('  LỖI', l)
    sys.exit(1 if kq.loi else 0)


if __name__ == '__main__':
    main()
