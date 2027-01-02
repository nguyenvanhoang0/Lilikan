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
           theo vị trí chữ, quy đổi lịch, ai giữ điều gì của Mệnh đề)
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


def wiki_attribute_definitions(db, scope_id, codes):
    items, missing = [], []
    for code in codes:
        row = db.execute('SELECT name, value_kind, unit, hidden FROM wiki_attribute_defs WHERE scope_id = ? AND attribute_code = ?',
                         (B(scope_id), code)).fetchone()
        if not row:
            missing.append(code)
            continue
        options = [{'option_id': U(o), 'label': n, 'hidden': bool(h)} for o, n, h in db.execute(
            'SELECT option_id, name, hidden FROM wiki_attribute_options WHERE scope_id = ? AND attribute_code = ? '
            'ORDER BY sort, option_id', (B(scope_id), code))] if row[1] == 'option' else []
        items.append({'code': code, 'label': row[0], 'kind': row[1], 'unit': row[2], 'options': options, 'hidden': bool(row[3])})
    return {'items': items, 'missing': missing}


def wiki_many_value_codes(db, scope_id, codes):
    return sorted({c for c in codes if db.execute('SELECT 1 FROM wiki_attribute_defs WHERE scope_id = ? AND attribute_code = ? AND many = 1',
                                                  (B(scope_id), c)).fetchone()})


def wiki_base_values(db, profile_ids, codes):
    out = []
    for profile in sorted(set(profile_ids)):
        for code in sorted(set(codes)):
            row = db.execute('SELECT value FROM wiki_attributes WHERE profile_id = ? AND attribute_code = ? '
                             'ORDER BY section_code, position, attribute_id', (B(profile), code)).fetchone()
            if row:
                out.append({'profile_id': profile, 'attribute_code': code, 'value': json.loads(row[0])})
    return out


def _chuong_cua_canh(db, ctx, scene_id):
    r = db.execute('SELECT cd.chapter_id FROM tl_scene_parts sp JOIN anchor_revisions ar ON ar.anchor_id = sp.prose_anchor_id '
                   'AND ar.binding_no = sp.prose_binding_no JOIN chapter_docs cd ON cd.doc_id = ar.doc_id AND cd.context_id = sp.context_id '
                   'WHERE sp.context_id = ? AND sp.scene_id = ? ORDER BY sp.part_order LIMIT 1', (ctx, scene_id)).fetchone()
    return r[0] if r else None


def tl_unit_places(db, context_id):
    """Tham chiếu rút gọn: trong Chương, lõi thật xếp cảnh theo vị trí chữ của neo; ở đây theo plan_sort_key rồi ID."""
    ctx = B(context_id)
    con_cho = "o.presence = 'present' AND o.lifecycle IN ('active', 'archived')"
    chs = db.execute("SELECT p.chapter_id, o.lifecycle = 'archived' OR coalesce(vo.lifecycle = 'archived', 0) FROM chapter_placements p "
                     'JOIN chapters c ON c.chapter_id = p.chapter_id JOIN objects o ON o.object_id = p.chapter_id '
                     'LEFT JOIN volumes v ON v.volume_id = p.volume_id LEFT JOIN objects vo ON vo.object_id = p.volume_id '
                     f'WHERE p.context_id = ? AND c.detached = 0 AND {con_cho} AND (p.volume_id IS NULL OR (v.detached = 0 AND '
                     f"{con_cho.replace('o.', 'vo.')})) ORDER BY p.sort_key, p.chapter_id", (ctx,)).fetchall()
    scenes = db.execute("SELECT s.scene_id, s.plan_sort_key, o.lifecycle = 'archived' FROM tl_scenes s JOIN objects o ON o.object_id = s.scene_id "
                        f"WHERE s.context_id = ? AND s.planning_code <> 'cut' AND {con_cho}", (ctx,)).fetchall()
    theo_ch, chua = {}, []
    for sid, key, cat in scenes:
        ch = _chuong_cua_canh(db, ctx, sid)
        if ch:
            theo_ch.setdefault(ch, []).append((key, sid, cat))
        elif not cat:
            chua.append((key, sid))
    places = []
    for ch, cat_ch in chs:
        ds = sorted(theo_ch.get(ch, []))
        places += [('scene', ch, s, bool(cat or cat_ch)) for _, s, cat in ds]
        if not ds or (not cat_ch and all(cat for *_, cat in ds)):
            places.append(('chapter', ch, None, bool(cat_ch)))
    places += [('scene', None, s, False) for _, s in sorted(chua)]
    out, i = [], 1
    for k, c, s, cat in places:
        out.append({'index': i, 'kind': k, 'chapter_id': U(c), 'scene_id': U(s), 'archived': cat})
        i += not cat
    return out


def tl_narrative_units(db, context_id, from_chapter_id, to_chapter_id):
    return [{k: v for k, v in p.items() if k != 'archived'} for p in tl_unit_places(db, context_id) if not p['archived']]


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
    # Cảnh chưa có bản văn (không có Chương) chưa có vị trí để tìm cảnh liền sau.
    thu_tu = [u['scene_id'] for u in tl_narrative_units(db, context_id, None, None) if u['kind'] == 'scene' and u['chapter_id']]
    gap = db.execute('SELECT o.gap_threshold_min FROM cal_story_origins o JOIN contexts c ON c.scope_id = o.story_id '
                     'WHERE c.context_id = ?', (ctx,)).fetchone()
    gap = gap[0] if gap else None

    def gio(sid):
        # line_id trống nghĩa là dòng chính; hợp đồng trả ID đã giải (Kế hoạch đợt 4, hàng 8B-2 mục c).
        return db.execute("SELECT coalesce(t.line_id, (SELECT w.line_id FROM cal_world_lines w WHERE w.context_id = t.context_id "
                          "AND w.line_kind = 'main')), start_world_min, end_world_min, shown_calendar_id, calendar_link_hidden, "
                          'start_length_min, end_length_min '
                          'FROM cal_scene_times t WHERE context_id = ? AND scene_id = ?', (ctx, B(sid))).fetchone()

    def is_before(a, a_length, b):
        # Mốc là khoảng: bắt đầu trước và kết thúc không muộn hơn lúc bên kia bắt đầu.
        return a < b and a + (a_length or 0) <= b

    # Điểm xếp trên trục: mốc chưa đủ bậc đứng cùng điểm với cảnh gần nhất đã kể trước nằm trong khoảng của nó.
    axis = {}
    for sid in thu_tu:
        r = gio(sid)
        if r and r[1] is not None:
            within = [p for p in axis.values() if r[5] is not None and r[1] <= p < r[1] + r[5]]
            axis[sid] = within[-1] if within else r[1]
    out = []
    for sid in scene_ids:
        r = gio(sid)
        if not r:
            out.append({'scene_id': sid, 'line_id': None, 'start_world_min': None, 'end_world_min': None,
                        'start_length_min': None, 'end_length_min': None, 'axis_world_min': None, 'end_inferred': False,
                        'calendar_id': None, 'calendar_link_hidden': False})
            continue
        end, end_length, inferred = r[2], r[6], False
        if end is None and r[1] is not None and sid in thu_tu and thu_tu.index(sid) + 1 < len(thu_tu):
            nx = gio(thu_tu[thu_tu.index(sid) + 1])
            if nx and nx[1] is not None and nx[0] == r[0]:
                clear = is_before(r[1], r[5], nx[1]) or (r[5] is None and nx[5] is None and nx[1] == r[1])
                if clear and (gap is None or nx[1] - (r[1] + (r[5] or 0)) <= gap):
                    end, end_length, inferred = nx[1], nx[5], True
        out.append({'scene_id': sid, 'line_id': U(r[0]), 'start_world_min': r[1], 'end_world_min': end,
                    'start_length_min': r[5], 'end_length_min': end_length, 'axis_world_min': axis.get(sid, r[1]), 'end_inferred': inferred,
                    'calendar_id': None if r[4] else U(r[3]), 'calendar_link_hidden': bool(r[4])})
    return out


CAL_PLACEMENT = ("cal_event_placements p ON p.context_id = e.context_id AND p.event_id = e.event_id AND p.line_id = l.line_id "
                 "AND p.placement_code = 'confirmed' "
                 'LEFT JOIN cal_world_points s ON s.context_id = p.context_id AND s.line_id = p.line_id AND s.point_id = p.start_point_id '
                 'LEFT JOIN cal_world_points f ON f.context_id = p.context_id AND f.line_id = p.line_id AND f.point_id = p.end_point_id')


def cal_events_in_range(db, context_id, line_id, from_world_min, to_world_min):
    ctx, line = B(context_id), B(line_id)
    out = []
    for ev, title, s, e, s_length, e_length in db.execute(
            "SELECT e.event_id, e.title, s.world_min, f.world_min, s.length_min, f.length_min FROM cal_events e "
            "JOIN objects o ON o.object_id = e.event_id AND o.lifecycle = 'active' AND o.presence = 'present' "
            f'JOIN cal_world_lines l ON l.context_id = e.context_id AND l.line_id = ? JOIN {CAL_PLACEMENT} '
            'WHERE e.context_id = ? AND s.world_min IS NOT NULL ORDER BY s.world_min, s.length_min IS NOT NULL, e.event_id', (line, ctx)):
        # Khoảng có độ dài kéo tới hết bậc đã nhập và không tính điểm cuối.
        last, length = (s, s_length) if e is None else (e, e_length)
        if from_world_min is not None and (last < from_world_min if length is None else last + length <= from_world_min):
            continue
        if to_world_min is not None and s > to_world_min:
            continue
        told = [U(x) for (x,) in db.execute(
            "SELECT c.scene_id FROM cal_tellings c JOIN objects o ON o.object_id = c.scene_id AND o.lifecycle = 'active' "
            "AND o.presence = 'present' WHERE c.context_id = ? AND c.event_id = ? ORDER BY c.rowid", (ctx, ev))]
        out.append({'event_id': U(ev), 'title': title, 'line_id': line_id, 'start_world_min': s, 'end_world_min': e,
                    'start_length_min': s_length, 'end_length_min': e_length, 'placement': 'confirmed', 'told_in': told})
    return out


def cal_events_get(db, context_id, event_ids):
    events, missing = [], []
    for eid in dict.fromkeys(event_ids):
        r = db.execute(
            'SELECT o.lifecycle, s.world_min, f.world_min, s.length_min, f.length_min FROM cal_events e '
            "JOIN objects o ON o.object_id = e.event_id AND o.lifecycle IN ('active', 'archived') AND o.presence = 'present' "
            "LEFT JOIN cal_world_lines l ON l.context_id = e.context_id AND l.line_kind = 'main' "
            f'LEFT JOIN {CAL_PLACEMENT} WHERE e.context_id = ? AND e.event_id = ?', (B(context_id), B(eid))).fetchone()
        if r:
            events.append({'event_id': eid, 'lifecycle': r[0], 'start_world_min': r[1], 'end_world_min': r[2],
                           'start_length_min': r[3], 'end_length_min': r[4]})
        else:
            missing.append(eid)
    return {'events': events, 'missing': missing}


REL_BIEN = '{0}_mode, {0}_chapter_id, {0}_scene_id, {0}_world_min'


def _rel_khoang(db, ctx, rid):
    def bien(m, c, s, w):
        return {'mode': m, 'chapter_id': U(c), 'scene_id': U(s), 'world_min': w}
    return [{'id': U(r[0]), 'start': bien(*r[1:5]), 'end': bien(*r[5:9]), 'note': r[9], 'before_story': bool(r[10])} for r in db.execute(
        f"SELECT span_id, {REL_BIEN.format('start')}, {REL_BIEN.format('end')}, note, before_story FROM rel_spans "
        'WHERE context_id = ? AND relation_id = ? ORDER BY rowid', (ctx, rid))]


def rel_relations_of(db, context_id, profile_id):
    ctx, pid = B(context_id), B(wiki_resolve(db, profile_id))
    out = []
    for r in db.execute(
            'SELECT r.relation_id, r.type_id, t.builtin_code, t.family_no, t.name, t.inverse_name, t.directed, t.half_edge, '
            'coalesce(r.important, t.important), r.source_id, r.target_id, r.variant, r.scope_note FROM rel_relations r '
            'JOIN rel_types t ON t.type_id = r.type_id JOIN objects o ON o.object_id = r.relation_id '
            'JOIN objects a ON a.object_id = r.source_id JOIN objects b ON b.object_id = r.target_id '
            "WHERE r.context_id = ? AND ? IN (r.source_id, r.target_id) AND o.lifecycle = 'active' AND a.lifecycle = 'active' "
            "AND b.lifecycle = 'active' ORDER BY r.created_utc_ms, r.relation_id", (ctx, pid)).fetchall():
        vao = r[10] == pid
        out.append({'relation_id': U(r[0]), 'type_id': U(r[1]), 'type_code': r[2], 'family_no': r[3],
                    'label': (r[5] or r[4]) if vao else r[4], 'direction': 'both' if not r[6] else 'in' if vao else 'out',
                    'other_id': U(r[9] if vao else r[10]), 'half_edge': bool(r[7]), 'important': bool(r[8]),
                    'variant': r[11], 'note': r[12], 'spans': _rel_khoang(db, ctx, r[0])})
    return out


def rel_relation_get(db, context_id, ids):
    ctx, out, missing = B(context_id), [], []
    for i in dict.fromkeys(ids):  # ID trùng trả một lần, giữ thứ tự gặp đầu
        r = db.execute('SELECT r.type_id, t.builtin_code, r.source_id, r.target_id, t.directed, r.variant, o.lifecycle '
                       'FROM rel_relations r JOIN rel_types t ON t.type_id = r.type_id JOIN objects o ON o.object_id = r.relation_id '
                       "WHERE r.context_id = ? AND r.relation_id = ? AND o.lifecycle <> 'purged_stub'", (ctx, B(i))).fetchone()
        if r:
            out.append({'id': i, 'type_id': U(r[0]), 'type_code': r[1], 'source_id': U(r[2]), 'target_id': U(r[3]),
                        'directed': bool(r[4]), 'variant': r[5], 'lifecycle': r[6], 'spans': _rel_khoang(db, ctx, B(i))})
        else:
            missing.append(i)
    return {'relations': out, 'missing': missing}


def rel_types_list(db, scope_id):
    return [{'id': U(r[0]), 'code': r[1], 'family_no': r[2], 'name': r[3], 'inverse_name': r[4], 'directed': bool(r[5]),
             'half_edge': bool(r[6]), 'max_count': r[7], 'max_side': r[8]} for r in db.execute(
        'SELECT t.type_id, t.builtin_code, t.family_no, t.name, t.inverse_name, t.directed, t.half_edge, t.max_count, t.max_side '
        "FROM rel_types t JOIN objects o ON o.object_id = t.type_id WHERE t.scope_id = ? AND o.lifecycle = 'active' "
        "AND o.presence = 'present' ORDER BY t.family_no, t.name, t.type_id", (B(scope_id),))]


# Dữ kiện theo mốc: quy tắc phủ của P-M47 (Bất biến 1–5)
def _moc_chi_so(units, mode, ch, sc):
    for u in units:
        if (mode == 'chapter' and u['chapter_id'] == ch) or (mode == 'scene' and u['chapter_id'] and u['scene_id'] == sc):
            return u['index']
    return None


def _moc_chi_so_cuoi(units, mode, ch, sc):
    """Đầu cuối của khoảng: Chương lấy đơn vị cuối của nó (P-M59, 24/12)."""
    if mode == 'chapter':
        return max((u['index'] for u in units if u['chapter_id'] == ch), default=None)
    return _moc_chi_so(units, mode, ch, sc)


def _moc_bang(x, y):
    """So giá trị JSON có phân biệt kiểu như serde_json: 1, 1.0 và true khác nhau (P-M47)."""
    return json.dumps(x, sort_keys=True) == json.dumps(y, sort_keys=True)


def _moc_tron_chuong(f):
    """«Chỉ trong Chương này»: hai biên cùng một Chương (P-G14)."""
    return f['start']['mode'] == f['end']['mode'] == 'chapter' and f['start']['chapter_id'] == f['end']['chapter_id']


def _moc_nhieu_dieu(db, context_id, attribute_code):
    return db.execute('SELECT 1 FROM wiki_attribute_defs d JOIN contexts c ON c.scope_id = d.scope_id WHERE c.context_id = ? '
                      'AND d.attribute_code = ? AND d.many = 1', (B(context_id), attribute_code)).fetchone() is not None


def _moc_cho_cu(places):
    """Chỗ của Chương, cảnh ở Lưu trữ: chỉ số đơn vị có Chương còn lại kế tiếp, không còn thì vô cực (P-G71)."""
    con = {p['chapter_id'] for p in places if not p['archived']}
    cho, ke = {}, float('inf')
    for p in reversed(places):
        if not p['chapter_id']:
            continue
        if not p['archived']:
            ke = p['index']
            continue
        cho[p['scene_id']] = ke
        if p['chapter_id'] not in con:
            cho[p['chapter_id']] = ke
    cho.pop(None, None)
    return cho


def _moc_dau(f):
    return f['start_index'] or f.get('dau_cu')


def _moc_cuoi(f):
    return f['end_index'] or f.get('cuoi_cu')


def _moc_ban_ghi(db, units, context_id, profile_id=None, attribute_code=None, go=False):
    """Bản ghi đang dùng, hoặc bản ghi tác giả đã gỡ khi `go`."""
    out, cho = [], _moc_cho_cu(tl_unit_places(db, context_id))
    loc = "removed_utc_ms IS NOT NULL AND removed_reason_code = 'author'" if go else 'removed_utc_ms IS NULL'
    for f, p, a, v, sm, sc, ss, em, ec, es in db.execute(
            'SELECT fact_id, profile_id, attribute_code, value, start_mode, start_chapter_id, start_scene_id, end_mode, end_chapter_id, '
            'end_scene_id FROM moc_fact_states WHERE context_id = ? AND (? IS NULL OR profile_id = ?) AND (? IS NULL OR attribute_code = ?) '
            f"AND line_id IS NULL AND {loc} AND start_mode IN ('chapter', 'scene', 'unknown') AND end_mode IN ('chapter', 'scene', 'unknown', 'ongoing') "
            'ORDER BY fact_id', (B(context_id), B(profile_id), B(profile_id), attribute_code, attribute_code)):
        out.append({'fact_id': U(f), 'profile_id': U(p), 'attribute_code': a, 'value': json.loads(v),
                    'start': {'mode': sm, 'chapter_id': U(sc), 'scene_id': U(ss)}, 'end': {'mode': em, 'chapter_id': U(ec), 'scene_id': U(es)},
                    'start_index': _moc_chi_so(units, sm, U(sc), U(ss)), 'end_index': _moc_chi_so(units, em, U(ec), U(es))})
        if _moc_tron_chuong(out[-1]) and out[-1]['start_index']:
            out[-1]['end_index'] = _moc_chi_so_cuoi(units, em, U(ec), None) + 1
        elif not _moc_tron_chuong(out[-1]):
            # Chưa rõ đến đâu thì chắc chắn tới hết Chương của biên đầu, hoặc đúng cảnh của nó (P-G79 ca 12c).
            out[-1]['chac_den'] = _moc_chi_so_cuoi(units, sm, U(sc), U(ss)) or cho.get(U(sc) or U(ss))
            out[-1] |= {'dau_cu': cho.get(U(sc) or U(ss)), 'cuoi_cu': cho.get(U(ec) or U(es))}
    return out


def _moc_tai(units, facts, i):
    # Bản ghi trọn Chương thắng khoảng đang phủ; Chương của nó mất thì nó không phủ đâu cả.
    facts = [f for f in facts if not _moc_tron_chuong(f) or f['start_index']]
    facts = [f for f in facts if _moc_tron_chuong(f) and f['start_index'] <= i < f['end_index']] or [f for f in facts if not _moc_tron_chuong(f)]
    ids, gia_tri, ly_do, xung_dot = [], [], None, False
    for f in facts:
        s, e, sm, em = _moc_dau(f), _moc_cuoi(f), f['start']['mode'], f['end']['mode']
        if (em not in ('unknown', 'ongoing') and units and i > units[-1]['index']) or (s and s > i) or (e and i >= e):
            continue
        ids.append(f['fact_id'])
        if (s is None and sm != 'unknown') or (e is None and em not in ('unknown', 'ongoing')):
            ly_do = ly_do or 'boundary_missing'
        elif s is None or (em == 'unknown' and i > f['chac_den']):
            ly_do = ly_do or 'uncertain_boundary'
        elif f['value'] is None:
            ly_do = ly_do or 'author_undecided'
        else:
            xung_dot = xung_dot or any(not _moc_bang(v, f['value']) for v in gia_tri)
            gia_tri.append(f['value'])
    status = 'conflict' if xung_dot else 'undetermined' if ly_do else 'value' if gia_tri else 'empty'
    return {'status': status, 'value': gia_tri[0] if status == 'value' else None,
            'reason': ly_do if status == 'undetermined' else None, 'fact_ids': ids}


def _moc_theo_dieu(facts):
    nhom = {}
    for f in facts:
        nhom.setdefault(json.dumps(f['value'], sort_keys=True), []).append(f)
    return list(nhom.values())


def _moc_dieu(units, facts, i):
    """Từng điều của trường nhiều điều tại một đơn vị: chắc chắn trước, rồi chưa rõ, mỗi nhóm theo mốc đầu."""
    out = []
    for nhom in _moc_theo_dieu(facts):
        tung = [(f, _moc_tai(units, [f], i)) for f in nhom]
        tung = [(f, t) for f, t in tung if t['status'] != 'empty']
        if tung:
            thu_tu, t = min((((t['status'] != 'value', f['start_index'] or 0), t) for f, t in tung), key=lambda x: x[0])
            ids = [f['fact_id'] for f, _ in tung]
            out.append((thu_tu, ids[0], {'status': t['status'], 'value': nhom[0]['value'], 'reason': t['reason'], 'fact_ids': ids}))
    return [d for *_, d in sorted(out, key=lambda x: x[:2])]


def _moc_phu_chac(units, f, i):
    s, e, em = _moc_dau(f), _moc_cuoi(f), f['end']['mode']
    if s is None or s > i or i > units[-1]['index'] or (e and i >= e) or f['value'] is None:
        return False
    return e is not None or em == 'ongoing' or (em == 'unknown' and i <= f['chac_den'])


def _moc_trong_do_go(dang_dung, da_go, units, i):
    """Ở chỗ trống: có bản ghi tác giả đã gỡ phủ chắc chắn, và trước đó còn một khoảng đang dùng (P-G71)."""
    truoc = any(not _moc_tron_chuong(f) and (_moc_dau(f) or 0) <= i and not (_moc_dau(f) and _moc_cuoi(f) and _moc_dau(f) >= _moc_cuoi(f))
                for f in dang_dung)
    chac = [f for f in da_go if not f.get('dau_cu') and _moc_tai(units, [f], i)['status'] in ('value', 'undetermined')
            and _moc_tai(units, [f], i)['reason'] in (None, 'author_undecided')]
    return truoc and bool(chac)


def moc_state_at(db, context_id, profile_id, attribute_code, chapter_id, scene_id, phase):
    units = tl_narrative_units(db, context_id, None, None)
    # Hỏi theo Chương là hỏi trọn Chương (P-G79): tại Chương là đơn vị cuối, trước và sau là hai đơn vị kề nó.
    mode = 'scene' if scene_id else 'chapter'
    first, last = (f(units, mode, chapter_id, scene_id) for f in (_moc_chi_so, _moc_chi_so_cuoi))
    i = {'before': first - 1, 'during': last, 'after': last + 1}[phase]
    ho_so = wiki_resolve(db, profile_id)
    facts = _moc_ban_ghi(db, units, context_id, ho_so, attribute_code)
    if _moc_nhieu_dieu(db, context_id, attribute_code):
        dieu = _moc_dieu(units, facts, i)
        dau = dieu[0] if dieu else {'status': 'empty', 'value': None, 'reason': None}
        kq = {'status': dau['status'], 'value': dau['value'] if dau['status'] == 'value' else None, 'reason': dau['reason'],
              'fact_ids': sorted(f for d in dieu for f in d['fact_ids']), 'items': dieu}
    else:
        kq = _moc_tai(units, facts, i)
    nen = db.execute('SELECT value FROM wiki_attributes WHERE profile_id = ? AND attribute_code = ? '
                     'ORDER BY section_code, position, attribute_id', (B(ho_so), attribute_code)).fetchone()
    khong_chac = sorted(f['fact_id'] for f in facts if f.get('dau_cu') and f['fact_id'] in kq['fact_ids'])
    if khong_chac:
        kq['uncertain_fact_ids'] = khong_chac
    if kq['status'] == 'empty' and _moc_trong_do_go(facts, _moc_ban_ghi(db, units, context_id, ho_so, attribute_code, go=True), units, i):
        kq['empty_after_remove'] = True
    # Trường nhiều điều luôn kèm giá trị chung (P-G79).
    if nen and ('items' in kq or (kq['status'] == 'empty' and 'empty_after_remove' not in kq)):
        kq['base'] = json.loads(nen[0])
    return kq


def moc_fact_history(db, context_id, profile_id, attribute_code):
    units = tl_narrative_units(db, context_id, None, None)
    ds = _moc_ban_ghi(db, units, context_id, wiki_resolve(db, profile_id), attribute_code)
    ds.sort(key=lambda f: (f['attribute_code'], 0 if f['start']['mode'] == 'unknown' else 1 if f['start_index'] else 2, f['start_index'] or 0, f['fact_id']))
    xung_dot = set()
    for u in units:
        for ma in {f['attribute_code'] for f in ds if not _moc_nhieu_dieu(db, context_id, f['attribute_code'])}:
            chac = [f for f in ds if f['attribute_code'] == ma and _moc_phu_chac(units, f, u['index'])]
            tron = [f for f in ds if f['attribute_code'] == ma and _moc_tron_chuong(f) and (f['start_index'] or 0) <= u['index'] < (f['end_index'] or 0)]
            chac = [f for f in chac if f in tron] if tron else chac
            if any(not _moc_bang(f['value'], chac[0]['value']) for f in chac):
                xung_dot.update(f['fact_id'] for f in chac)
    return [{k: v for k, v in f.items() if k not in ('profile_id', 'dau_cu', 'cuoi_cu', 'chac_den')} | {'conflicting': f['fact_id'] in xung_dot} for f in ds]


def moc_states_query(db, context_id, attribute_code, value, from_chapter_id, from_scene_id, to_chapter_id, to_scene_id, mode):
    units = tl_narrative_units(db, context_id, None, None)
    a = _moc_chi_so(units, 'scene' if from_scene_id else 'chapter', from_chapter_id, from_scene_id)
    b = _moc_chi_so_cuoi(units, 'scene' if to_scene_id else 'chapter', to_chapter_id, to_scene_id)
    theo_ho_so = {}
    for f in _moc_ban_ghi(db, units, context_id, None, attribute_code):
        if db.execute("SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle = 'active' AND NOT EXISTS "
                      '(SELECT 1 FROM wiki_redirects WHERE from_profile_id = ?1)', (B(f['profile_id']),)).fetchone():
            theo_ho_so.setdefault(f['profile_id'], []).append(f)
    hits, unresolved = [], []
    nhieu = _moc_nhieu_dieu(db, context_id, attribute_code)
    # Trường nhiều điều: mỗi điều là một chuỗi riêng.
    for pid, facts in [(p, n) for p, fs in sorted(theo_ho_so.items()) for n in (_moc_theo_dieu(fs) if nhieu else [fs])]:
        if nhieu:
            tt = {i: (_moc_dieu(units, facts, i) or [{'status': 'empty', 'value': None, 'fact_ids': []}])[0] for i in range(a, b + 1)}
        else:
            tt = {i: _moc_tai(units, facts, i) for i in range(a, b + 1)}
        if any(t['status'] in ('undetermined', 'conflict') for t in tt.values()):
            if pid not in unresolved:
                unresolved.append(pid)
        def hop(t):
            return t['status'] == 'value' and (value is None or _moc_bang(t['value'], value))
        def them(x, y):
            hits.append({'profile_id': pid, 'value': tt[y]['value'], 'from_index': x, 'to_index': y,
                         'fact_ids': sorted({f for k in range(x, y + 1) for f in tt[k]['fact_ids']})})
        if mode == 'changed':
            for i in range(a + 1, b + 1):
                truoc = tt[i - 1]
                if hop(tt[i]) and truoc['status'] in ('value', 'empty') and (truoc['status'] == 'empty' or not _moc_bang(truoc['value'], tt[i]['value'])):
                    them(i, i)
            continue
        i = a
        while i <= b:
            j = i
            while hop(tt[i]) and j < b and tt[j + 1]['status'] == 'value' and _moc_bang(tt[j + 1]['value'], tt[i]['value']):
                j += 1
            if hop(tt[i]) and (mode == 'sometime' or (i, j) == (a, b)):
                them(i, j)
            i = j + 1
    hits.sort(key=lambda h: (h['from_index'], h['profile_id']))
    return {'hits': hits, 'unresolved': unresolved}


# Mệnh đề (P-M92). answers_at là cả bộ luật của P-M67 nên không tính lại ở đây; bộ thử Rust so với bên thật.
def _prop_chapter(db, ctx, chapter, scene):
    """Chương hiện hành: Chương đang chứa cảnh, không có thì Chương đã lưu (P-M64)."""
    return (_chuong_cua_canh(db, ctx, scene) if scene else None) or chapter


def _prop_answers(db, ctx, pid):
    return db.execute('SELECT answer_id, answer_text, is_final, answer_profile_id FROM prop_answers a WHERE context_id = ?1 AND proposition_id = ?2 '
                      'AND answer_version = (SELECT max(answer_version) FROM prop_answers WHERE context_id = ?1 AND proposition_id = ?2 '
                      'AND answer_id = a.answer_id) ORDER BY created_utc_ms, answer_id', (ctx, pid)).fetchall()


def _prop_turns(db, ctx, pid):
    return db.execute("SELECT turn_id, chapter_id, scene_id, before_story FROM prop_turns WHERE context_id = ? AND proposition_id = ? AND hidden = 0 "
                      "AND orphan_code = 'none'", (ctx, pid)).fetchall()


def prop_propositions_get(db, context_id, ids):
    ctx, out, missing = B(context_id), [], []
    for i in dict.fromkeys(ids):
        pid = B(i)
        r = db.execute('SELECT p.question, p.status, p.start_chapter_id, p.start_scene_id, o.lifecycle, p.start_before_story FROM prop_propositions p '
                       'JOIN objects o ON o.object_id = p.proposition_id WHERE p.context_id = ? AND p.proposition_id = ? '
                       "AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'", (ctx, pid)).fetchone()
        if not r:
            missing.append(i)
            continue
        start_kind = 'before_story' if r[5] else 'chapter' if r[3] is None else 'scene' if _chuong_cua_canh(db, ctx, r[3]) else 'unplaced'
        out.append({'id': i, 'question': r[0], 'status': r[1], 'start_kind': start_kind,
                    'start': {'chapter_id': U(_prop_chapter(db, ctx, r[2], r[3])), 'scene_id': U(r[3])},
                    'answers': [{'answer_id': U(a), 'text': t, 'is_final': bool(f), 'profile_id': U(p)} for a, t, f, p in _prop_answers(db, ctx, pid)],
                    'participants': [{'profile_id': U(s), 'role': v} for s, v in db.execute(
                        'SELECT subject_id, role_code FROM prop_participants WHERE context_id = ? AND proposition_id = ? '
                        'ORDER BY subject_id, role_code', (ctx, pid))],
                    'turn_count': len(_prop_turns(db, ctx, pid)), 'lifecycle': r[4]})
    return {'propositions': out, 'missing': missing}


def prop_propositions_query(db, context_id, text, profile_id, status, from_chapter_id, to_chapter_id, after, limit):
    ctx, subject = B(context_id), B(wiki_resolve(db, profile_id)) if profile_id else None
    order = [c for (c,) in db.execute('SELECT chapter_id FROM chapter_placements WHERE context_id = ? ORDER BY sort_key, chapter_id', (ctx,))]
    first = order.index(B(from_chapter_id)) if from_chapter_id else 0
    last = order.index(B(to_chapter_id)) if to_chapter_id else len(order) - 1
    keep = lambda s: bo_dau.giu_dau(s).lower()  # noqa: E731
    hits = []
    for pid, question, created in db.execute(
            'SELECT p.proposition_id, p.question, p.created_utc_ms FROM prop_propositions p JOIN objects o ON o.object_id = p.proposition_id '
            "WHERE p.context_id = ?1 AND o.lifecycle = 'active' AND o.presence = 'present' AND (?2 IS NULL OR p.status = ?2) "
            'ORDER BY p.created_utc_ms, p.proposition_id', (ctx, status)).fetchall():
        if after and [created, U(pid)] <= json.loads(after):
            continue
        answers, turns = _prop_answers(db, ctx, pid), _prop_turns(db, ctx, pid)
        if subject:
            people = {s for (s,) in db.execute('SELECT subject_id FROM prop_participants WHERE context_id = ? AND proposition_id = ?', (ctx, pid))}
            people |= {a[3] for a in answers} | {s for turn in turns for (s,) in db.execute('SELECT subject_id FROM prop_turn_people WHERE turn_id = ?', (turn[0],))}
            if subject not in people:
                continue
        # Lượt ở Nền đứng trước mọi Chương: chỉ thuộc khoảng không có đầu dưới.
        if (from_chapter_id or to_chapter_id) and not any(
                not from_chapter_id if before else _prop_chapter(db, ctx, c, s) in order[first:last + 1] for _, c, s, before in turns):
            continue
        matches = []
        if text is not None:
            needle = text.strip()
            matches = [{'field': f, 'answer_id': a, 'text': t, 'exact': keep(needle) in keep(t)}
                    for f, a, t in [('question', None, question)] + [('answer', U(a[0]), a[1]) for a in answers] if bo_dau.bo_dau(needle) in bo_dau.bo_dau(t)]
            if not matches:
                continue
        hits.append((created, {'id': U(pid), 'question': question, 'matches': matches}))
    page = hits[:limit]
    next_cursor = json.dumps([page[-1][0], page[-1][1]['id']], separators=(',', ':')) if len(hits) > limit else None
    return {'hits': [h for _, h in page], 'next': next_cursor}


THAM_CHIEU = {
    ('prop', 'propositions_get'): prop_propositions_get, ('prop', 'propositions_query'): prop_propositions_query,
    ('rel', 'relations_of'): rel_relations_of, ('rel', 'relation_get'): rel_relation_get, ('rel', 'types_list'): rel_types_list,
    ('moc', 'state_at'): moc_state_at, ('moc', 'fact_history'): moc_fact_history, ('moc', 'states_query'): moc_states_query,
    ('wiki', 'profile_get'): wiki_profile_get, ('wiki', 'find_by_name'): wiki_find_by_name,
    ('wiki', 'profiles_list'): wiki_profiles_list, ('wiki', 'resolve'): wiki_resolve,
    ('wiki', 'attribute_definitions'): wiki_attribute_definitions,
    ('wiki', 'many_value_codes'): wiki_many_value_codes, ('wiki', 'base_values'): wiki_base_values,
    ('timeline', 'narrative_units'): tl_narrative_units, ('timeline', 'unit_places'): tl_unit_places, ('timeline', 'scene_get'): tl_scene_get, ('timeline', 'presence'): tl_presence,
    ('lich', 'lines'): cal_lines, ('lich', 'scene_times'): cal_scene_times, ('lich', 'events_in_range'): cal_events_in_range,
    ('lich', 'events_get'): cal_events_get,
}


def kiem_moc(kq, db):
    """Ca của states_query mà dữ liệu mẫu (một đơn vị kể) không thử được; kết quả theo bảng Nghiệm thu của P-M59."""
    ngu_canh, cha, me, ong = (f'00000000-0000-0000-0000-0000000000{x}' for x in ('11', '21', '22', '23'))
    ch = {n: f'00000000-0000-0000-0000-0000000001{n:02d}' for n in range(1, 6)}
    canh = {n: f'00000000-0000-0000-0000-0000000002{n:02d}' for n in (21, 22)}
    units = [{'index': i, 'chapter_id': c, 'scene_id': s} for i, (c, s) in enumerate(
        [(ch[1], None), (ch[2], canh[21]), (ch[2], canh[22]), (ch[3], None), (ch[4], None), (ch[5], None)], 1)]

    def ban_ghi(n, pid, value, start, end, em='chapter'):
        # ID Chương dựng khác nhau ở hai biên, trừ ca «chỉ trong Chương này» đặt lại bên dưới.
        return {'fact_id': f'f{n}', 'profile_id': pid, 'attribute_code': 'nghe', 'value': value, 'start_index': start, 'end_index': end,
                'start': {'mode': 'chapter' if start else 'unknown', 'chapter_id': 'dau'}, 'end': {'mode': em, 'chapter_id': 'cuoi'}}
    ds = [ban_ghi(1, cha, 'chài lưới', 1, 3, 'scene'), ban_ghi(2, cha, 'buôn ghe', 3, None, 'ongoing'),
          ban_ghi(3, me, 'chài lưới', 4, None, 'ongoing'), ban_ghi(4, ong, 'chài lưới', None, 4)]
    goc = globals()['tl_narrative_units'], globals()['_moc_ban_ghi']
    globals()['tl_narrative_units'] = lambda *_: units
    globals()['_moc_ban_ghi'] = lambda *_: ds

    def hoi(value, dau, cuoi, mode='sometime'):
        r = moc_states_query(db, ngu_canh, 'nghe', value, ch[dau], None, ch[cuoi], None, mode)
        return [(h['profile_id'][-2:], h['value'], h['from_index'], h['to_index']) for h in r['hits']], [p[-2:] for p in r['unresolved']]
    try:
        db.execute('SAVEPOINT moc')
        # Hàm đọc thật, vì các ca dưới thay nó bằng dữ liệu dựng sẵn (P-M63).
        live = goc[1](db, units, ngu_canh)
        db.execute('INSERT INTO moc_fact_states (fact_id, context_id, profile_id, profile_kind, attribute_code, value, start_mode, end_mode, '
                   "basis_code, created_utc_ms, removed_utc_ms) SELECT randomblob(16), context_id, profile_id, profile_kind, attribute_code, value, "
                   "'unknown', 'ongoing', basis_code, created_utc_ms, created_utc_ms FROM moc_fact_states WHERE context_id = ?", (B(ngu_canh),))
        kq.kiem(live and goc[1](db, units, ngu_canh) == live, 'HD-MOC bản ghi đã gỡ không trả')
        db.execute('DELETE FROM wiki_redirects WHERE from_profile_id IN (?, ?, ?)', (B(cha), B(me), B(ong)))
        kq.kiem(hoi('chài lưới', 1, 5) == ([('21', 'chài lưới', 1, 2), ('22', 'chài lưới', 4, 6)], ['23']), 'HD-MOC sometime theo giá trị', str(hoi('chài lưới', 1, 5)))
        kq.kiem(hoi('buôn ghe', 1, 2)[0] == [('21', 'buôn ghe', 3, 3)], 'HD-MOC Chương cuối của khoảng tính tới cảnh cuối')
        kq.kiem(hoi(None, 1, 5, 'changed') == ([('21', 'buôn ghe', 3, 3), ('22', 'chài lưới', 4, 4)], ['23']), 'HD-MOC changed')
        kq.kiem(hoi(None, 3, 5, 'throughout') == ([('21', 'buôn ghe', 4, 6), ('22', 'chài lưới', 4, 6)], []), 'HD-MOC throughout')
        db.execute('PRAGMA defer_foreign_keys = ON')  # Không dựng lượt gộp thật: hàng này bị quay lui ở finally.
        db.execute('INSERT INTO wiki_redirects VALUES (?, ?, randomblob(16))', (B(ong), B(cha)))
        kq.kiem(hoi('chài lưới', 1, 5)[1] == [], 'HD-MOC hồ sơ đã gộp không trả')
        ds[:] = [ban_ghi(5, me, 1, 1, 2), ban_ghi(6, me, True, 2, 3, 'scene'), ban_ghi(7, me, 1.0, 3, None, 'ongoing')]
        kq.kiem([h[2:] for h in hoi(None, 1, 5)[0]] == [(1, 1), (2, 2), (3, 6)], 'HD-MOC so giá trị có phân biệt kiểu')
        # P-G14: trọn Chương 2 (hai cảnh) thắng khoảng dài và không đổi Chương khác.
        tron = ban_ghi(9, cha, 'còn sống', 2, 4)
        tron['end']['chapter_id'] = 'dau'
        ds[:] = [ban_ghi(8, cha, 'đã chết', 1, None, 'ongoing'), tron]
        kq.kiem(hoi(None, 1, 5) == ([('21', 'đã chết', 1, 1), ('21', 'còn sống', 2, 3), ('21', 'đã chết', 4, 6)], []), 'HD-MOC chỉ trong Chương này', str(hoi(None, 1, 5)))
        # P-G71: cất Chương 3 (chỗ cũ là đơn vị 4) thì hai bản ghi kề nó vẫn chắc ở phía của mình.
        ds[:] = [ban_ghi(10, cha, 'khỏe', 1, None) | {'cuoi_cu': 4}, ban_ghi(11, cha, 'gãy tay', None, None, 'ongoing') | {'dau_cu': 4}]
        ds[1]['start']['mode'] = 'chapter'
        kq.kiem(hoi(None, 1, 5) == ([('21', 'khỏe', 1, 3), ('21', 'gãy tay', 4, 6)], []), 'HD-MOC Chương ở Lưu trữ', str(hoi(None, 1, 5)))
        kq.kiem(_moc_cho_cu([{'index': 4, 'chapter_id': 'c3', 'scene_id': None, 'archived': True}, {'index': 4, 'chapter_id': 'c4', 'scene_id': None, 'archived': False},
                             {'index': 5, 'chapter_id': 'c5', 'scene_id': None, 'archived': True}]) == {'c3': 4, 'c5': float('inf')}, 'HD-MOC chỗ cũ của Chương ở Lưu trữ')
        truoc, da_go = [ban_ghi(12, cha, 'gãy tay', 1, 4)], [ban_ghi(13, cha, 'lành', 4, None, 'ongoing')]
        kq.kiem([_moc_trong_do_go(truoc, da_go, units, i) for i in (3, 4)] == [False, True] and not _moc_trong_do_go([], da_go, units, 4), 'HD-MOC trống do gỡ')
        db.execute("INSERT INTO wiki_attribute_defs (scope_id, attribute_code, name, value_kind, created_utc_ms, many) "
                   "SELECT scope_id, 'nghe', 'Nghề', 'text', 1, 1 FROM contexts WHERE context_id = ?", (B(ngu_canh),))
        ds[:] = [ban_ghi(1, cha, 'gãy tay', 1, None, 'ongoing'), ban_ghi(2, cha, 'sốt', 4, 6), ban_ghi(3, cha, 'mất ngủ', None, 5)]
        kq.kiem(hoi(None, 3, 5) == ([('21', 'gãy tay', 4, 6), ('21', 'sốt', 4, 5)], ['21']), 'HD-MOC nhiều điều cùng lúc', str(hoi(None, 3, 5)))
        dieu = [(d['value'], d['reason']) for d in _moc_dieu(units, ds, 4)]
        kq.kiem(dieu == [('gãy tay', None), ('sốt', None), ('mất ngủ', 'uncertain_boundary')], 'HD-MOC thứ tự các điều', str(dieu))
    finally:
        db.execute('ROLLBACK TO moc')
        db.execute('RELEASE moc')
        globals()['tl_narrative_units'], globals()['_moc_ban_ghi'] = goc


def check_prop(kq, db):
    """Ca của propositions_get, propositions_query mà dữ liệu mẫu (một mệnh đề, một phiên bản đáp án) không thử được (P-M92)."""
    context, chapter, merged, hanh, letter = (f'00000000-0000-0000-0000-0000000000{x}' for x in ('11', '13', '22', '21', '2a'))
    ferry, answer = (f'00000000-0000-0000-0000-0000000003{x}' for x in ('01', '02'))

    def query(**k):
        r = prop_propositions_query(db, context, **({'text': None, 'profile_id': None, 'status': None, 'from_chapter_id': None,
                                                      'to_chapter_id': None, 'after': None, 'limit': 24} | k))
        return [h['id'] for h in r['hits']], r['next']
    try:
        db.execute('SAVEPOINT prop')
        db.execute('PRAGMA defer_foreign_keys = ON')
        db.execute("INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms) "
                   "SELECT ?, kind, owner_part, owner_scope_id, 2, 2 FROM objects WHERE object_id = ?", (B(ferry), B(letter)))
        db.execute("INSERT INTO prop_propositions (context_id, proposition_id, question, start_chapter_id, created_utc_ms) "
                   "VALUES (?, ?, 'Ai chèo đò?', ?, 2)", (B(context), B(ferry), B(chapter)))
        for version, text in ((1, 'Người đưa lá thư'), (2, 'Hạnh')):
            db.execute("INSERT INTO prop_answers (context_id, proposition_id, answer_id, answer_version, answer_text, created_utc_ms, answer_profile_id, "
                       "answer_profile_kind) VALUES (?, ?, ?, ?, ?, 2, ?, 'wiki_profile')", (B(context), B(ferry), B(answer), version, text, B(hanh)))
        kq.kiem(query(text='la thu')[0] == [letter], 'HD-PROP chữ của phiên bản đáp án cũ không khớp')
        kq.kiem([a['text'] for a in prop_propositions_get(db, context, [ferry])['propositions'][0]['answers']] == ['Hạnh'], 'HD-PROP thẻ chỉ có phiên bản hiện hành')
        page, cursor = query(limit=1)
        kq.kiem((page, query(limit=1, after=cursor)) == ([letter], ([ferry], None)), 'HD-PROP cùng giờ tạo thì con trỏ phân biệt theo ID')
        kq.kiem(query(from_chapter_id=chapter)[0] == [letter], 'HD-PROP khoảng Chương cần có lượt')
        db.execute('DELETE FROM wiki_redirects WHERE from_profile_id = ?', (B(merged),))
        db.execute('INSERT INTO wiki_redirects VALUES (?, ?, randomblob(16))', (B(merged), B(hanh)))
        kq.kiem(query(profile_id=merged)[0] == query(profile_id=hanh)[0] == [ferry], 'HD-PROP ID đã gộp đi theo chuyển hướng')
        db.execute("UPDATE prop_turns SET hidden = 1")
        kq.kiem(query(from_chapter_id=chapter)[0] == [] and prop_propositions_get(db, context, [letter])['propositions'][0]['turn_count'] == 0,
                'HD-PROP lượt ẩn không tính')
        db.execute('UPDATE prop_propositions SET start_before_story = 1, start_chapter_id = NULL, start_scene_id = NULL, start_scene_kind = NULL '
                   'WHERE proposition_id = ?', (B(letter),))
        db.execute('UPDATE prop_turns SET hidden = 0, before_story = 1, chapter_id = NULL, scene_id = NULL, scene_kind = NULL')
        card = prop_propositions_get(db, context, [letter])['propositions'][0]
        kq.kiem((card['start_kind'], card['start'], card['turn_count']) == ('before_story', {'chapter_id': None, 'scene_id': None}, 1),
                'HD-PROP thẻ của mệnh đề ở Nền')
        kq.kiem((query(to_chapter_id=chapter)[0], query(from_chapter_id=chapter)[0]) == ([letter], []),
                'HD-PROP lượt ở Nền chỉ khớp khoảng không có đầu dưới')
    finally:
        db.execute('ROLLBACK TO prop')
        db.execute('RELEASE prop')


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
    for tep in ('workspace.sql', 'wiki_truong.sql', 'moc_nhieu_canh.sql'):
        db.executescript(open(os.path.join(SQL, 'du_lieu_mau', tep), encoding='utf-8').read())
    cot = {}
    for (b,) in db.execute("SELECT name FROM sqlite_master WHERE type = 'table'"):
        cot[b] = {r[1] for r in db.execute(f'PRAGMA table_info("{b}")')}

    for tep in sorted(glob.glob(os.path.join(GOC, 'doc', '*.toml'))):
        d = tomllib.load(open(tep, 'rb'))
        hd = d['hop_dong']
        ten_hd = f"{hd['ma']}.v{hd['phien_ban']}"
        kq.kiem(hd['chu'] in phan, f'HD-DOC {ten_hd} chủ')
        tien_to = {'wiki': 'wiki.', 'timeline': 'tl.', 'lich': 'cal.', 'rel': 'rel.', 'moc': 'moc.', 'prop': 'prop.'}[hd['ma']]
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

    kiem_moc(kq, db)
    check_prop(kq, db)

    print(f'Đạt {kq.dat} · Lỗi {len(kq.loi)}')
    for l in kq.loi:
        print('  LỖI', l)
    sys.exit(1 if kq.loi else 0)


if __name__ == '__main__':
    main()
