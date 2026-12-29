'use strict';
/*
 * Giao diện: bảng điều khiển bên trái, thanh công cụ nổi và thao tác trên vùng vẽ.
 * Nhóm lựa chọn đơn có trên ba mục dùng dropdown. Chữ do tác giả nhập luôn đi qua textContent.
 */
(function () {
  const GM = window.GM;
  const T = GM.T;

  const ui = (GM.ui = {
    tab: 'regions', tool: 'move', drag: null, space: false,
    addTerrain: 'plains', addShape: 'polygon', warpR: 0.34, borderFilter: 'selected',
    newGroupName: '', newGroupParent: ''
  });

  const $ = id => document.getElementById(id);
  let canvas;

  // ---------- Dựng phần tử ----------

  function h(tag, attrs, ...kids) {
    const el = document.createElement(tag);
    if (attrs) {
      for (const k of Object.keys(attrs)) {
        const v = attrs[k];
        if (v === undefined || v === null || v === false) continue;
        if (k === 'class') el.className = v;
        else if (k === 'text') el.textContent = v;
        else if (k === 'style') el.style.cssText = v;
        else if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
        else if (k in el) el[k] = v;
        else el.setAttribute(k, v);
      }
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      el.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    }
    return el;
  }

  // Mọi thay đổi dữ liệu đi qua đây: dựng lại bản đồ và hẹn lưu tự động
  let saveTimer = null;
  function changed() {
    GM.markDirty();
    clearTimeout(saveTimer);
    saveTimer = setTimeout(GM.autosave, 900);
  }
  ui.changed = changed;

  function viewChanged(recompose) {
    if (recompose) T.needCompose = true;
    syncTopbar();
    clearTimeout(saveTimer);
    saveTimer = setTimeout(GM.autosave, 900);
  }

  function card(title, ...kids) {
    return h('section', { class: 'card' }, typeof title === 'string' ? h('h2', { text: title }) : title, ...kids);
  }
  const note = text => h('p', { class: 'note', text });

  function slider(o) {
    const fmt = o.fmt || (v => String(v));
    const val = h('span', { class: 'val', text: fmt(o.get()) });
    const inp = h('input', {
      type: 'range', min: o.min, max: o.max, step: o.step || 1, value: o.get(),
      oninput: () => {
        const v = Number(inp.value);
        o.set(v);
        val.textContent = fmt(v);
        if (o.view) viewChanged(o.recompose); else changed();
      },
      onpointerdown: () => { if (!o.view) GM.pushUndo(); }
    });
    return h('div', { class: 'field' }, h('div', { class: 'lab' }, h('span', { text: o.label }), val), inp);
  }

  function select(o) {
    const sel = h('select', {
      onchange: () => {
        if (!o.view) GM.pushUndo();
        o.set(sel.value);
        if (o.view) viewChanged(o.recompose); else changed();
        if (o.refresh !== false) ui.refresh();
      }
    });
    for (const [v, label] of o.options) sel.append(h('option', { value: String(v), text: label }));
    sel.value = String(o.get());
    if (!o.label) return sel;
    return h('div', { class: 'field' }, h('div', { class: 'lab' }, h('span', { text: o.label })), sel);
  }

  function check(o) {
    const inp = h('input', {
      type: 'checkbox', checked: !!o.get(),
      onchange: () => {
        if (!o.view) GM.pushUndo();
        o.set(inp.checked);
        if (o.view) viewChanged(o.recompose); else changed();
        if (o.refresh) ui.refresh();
      }
    });
    return h('label', { class: 'check', title: o.title }, inp, h('span', { text: o.label }));
  }

  function textInput(o) {
    const inp = h('input', {
      type: o.number ? 'number' : 'text', value: o.get(), placeholder: o.placeholder, min: o.min, max: o.max, step: o.step,
      oninput: () => {
        if (o.number) {
          const v = Number(inp.value);
          if (!isFinite(v) || (o.min !== undefined && v < o.min)) return;
          o.set(v);
        } else o.set(inp.value);
        if (o.local) return;
        changed();
      },
      onchange: () => { if (o.refresh) ui.refresh(); }
    });
    if (!o.label) return inp;
    return h('div', { class: 'field' }, h('div', { class: 'lab' }, h('span', { text: o.label })), inp);
  }

  const button = (text, fn, cls, title) => h('button', { class: 'btn ' + (cls || ''), text, title, onclick: fn });

  let toastTimer = null;
  function toast(msg) {
    const el = $('toast');
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 2600);
  }
  ui.toast = toast;

  const terrainOptions = () => Object.entries(GM.TERRAINS).map(([k, t]) => [k, t.label]);
  const regionName = id => (id === 0 ? 'Biển' : (GM.get(id) || {}).name || '?');
  const swatch = r => r.color || GM.TERRAINS[r.terrain].color;

  function act(fn) {
    return () => { GM.pushUndo(); fn(); changed(); ui.refresh(); };
  }

  function selectRegion(id) {
    const st = GM.state;
    st.selectedId = id;
    st.selectedGroup = null;
    const r = GM.get(id);
    const host = GM.hostOf(r);
    if (ui.tool === 'verts' && (!host || host.shape !== 'polygon')) ui.tool = 'move';
    if (ui.tool === 'string' && (!host || !host.sector)) ui.tool = 'move';
    ui.refresh();
  }

  // ---------- Tab Vùng ----------

  function regionsTab() {
    const st = GM.state;
    const out = [];
    const sel = GM.get(st.selectedId);
    const selHost = GM.hostOf(sel);

    out.push(card('Thêm vùng',
      h('div', { class: 'grid2' },
        select({ options: terrainOptions(), get: () => ui.addTerrain, set: v => { ui.addTerrain = v; }, view: true, refresh: false }),
        select({ options: [['polygon', 'Đa giác'], ['rect', 'Chữ nhật'], ['ellipse', 'Bầu dục'], ['circle', 'Tròn']], get: () => ui.addShape, set: v => { ui.addShape = v; }, view: true, refresh: false })),
      h('div', { class: 'row' },
        button('＋ Thêm vùng', () => addRegion(null), 'primary grow'),
        selHost ? button('＋ Vùng con', () => addRegion(selHost), 'grow', 'Thêm một vùng lồng bên trong vùng đang chọn') : null)));

    // Danh sách dạng cây: vùng, các phần phân khu, các vùng lồng
    const list = h('div', { class: 'list' });
    const addRow = (r, level) => {
      const s = T.stats.get(r.id);
      const row = h('div', {
        class: 'item' + (level ? (level > 1 ? ' child2' : ' child') : '') + (r.id === st.selectedId ? ' on' : ''),
        onclick: () => selectRegion(r.id)
      },
        h('span', { class: 'dot', style: 'background:' + swatch(r) }),
        h('span', { class: 'name', text: (r.pinned ? '📌 ' : '') + r.name }),
        h('span', { class: 'sub', text: GM.TERRAINS[r.terrain].label + (r.kind === 'part' && !s ? ' · trống' : '') }));
      list.append(row);
      if (r.kind !== 'shape') return;
      if (r.sector) for (const pid of new Set(r.sector.slots)) addRow(GM.get(pid), level + 1);
      for (const c of GM.childrenOf(r.id)) addRow(c, level + 1);
    };
    for (const r of GM.shapes()) if (!r.parentId || !GM.get(r.parentId)) addRow(r, 0);
    out.push(card(h('h2', null, 'Danh sách vùng', h('span', { class: 'badge', text: String(GM.shapes().length) })), list));

    if (!sel) {
      out.push(card('Chưa chọn vùng', note('Bấm vào một vùng trên bản đồ hoặc trong danh sách để sửa. Bấm lần nữa vào vùng đã phân khu để chọn từng phần.')));
      return out;
    }

    // Thông tin chung
    const s = T.labels.get(sel.id);
    let areaWorld = 0;
    for (const leaf of GM.family(sel.id)) { const l = T.labels.get(leaf); if (l) areaWorld += l.area; }
    const resolved = GM.resolveDecor(sel, st.map.snowline);
    const info = card(
      h('h2', null, sel.kind === 'part' ? 'Vùng con (phần phân khu)' : sel.parentId ? 'Vùng con (lồng trong cha)' : 'Vùng',
        h('span', { class: 'badge teal', id: 'selArea', text: areaWorld ? GM.fmtArea(areaWorld) : '…' })),
      textInput({ label: 'Tên', get: () => sel.name, set: v => { sel.name = v; }, refresh: true }),
      h('div', { class: 'grid2' },
        select({ label: 'Địa hình', options: terrainOptions(), get: () => sel.terrain, set: v => { sel.terrain = v; sel.dist.density = GM.TERRAINS[v].density; } }),
        select({ label: 'Kết hợp với', options: [['', '— Không —'], ...terrainOptions().filter(o => o[0] !== sel.terrain)], get: () => sel.terrain2 || '', set: v => { sel.terrain2 = v; } })),
      h('p', { class: 'note' }, 'Hình minh họa: ', h('b', { text: resolved.label }), resolved.combo ? ' (địa hình kết hợp)' : ''),
      slider({ label: GM.isWater(sel) ? 'Độ cao mặt nước' : 'Độ cao', min: 0, max: 6000, step: 50, get: () => sel.elev, set: v => { sel.elev = v; }, fmt: v => v.toLocaleString('vi-VN') + ' m' }),
      h('div', { class: 'grid2' },
        select({ label: 'Công trình', options: Object.entries(GM.POIS), get: () => sel.poi || 'none', set: v => { sel.poi = v; }, refresh: false }),
        h('div', { class: 'field' }, h('div', { class: 'lab' }, h('span', { text: 'Màu riêng' })),
          h('div', { class: 'row' },
            h('input', { type: 'color', value: sel.color || GM.TERRAINS[sel.terrain].color, oninput: e => { sel.color = e.target.value; changed(); } }),
            sel.color ? button('Bỏ màu', act(() => { sel.color = null; }), 'small') : h('span', { class: 'note', text: 'theo nền' })))));
    const actions = h('div', { class: 'row' });
    if (sel.kind === 'shape') {
      actions.append(
        button(sel.pinned ? '📌 Bỏ ghim' : '📌 Ghim vị trí', act(() => { sel.pinned = !sel.pinned; }), 'grow' + (sel.pinned ? ' on' : '')),
        button('Xóa vùng', () => deleteSelected(), 'danger'));
    } else {
      actions.append(button('Chọn vùng chứa', () => selectRegion(sel.hostId), 'grow'));
      if (GM.partSlots(sel).length > 1) actions.append(button('Tách phần đã gộp', act(() => GM.splitPart(sel.id)), 'grow'));
    }
    info.append(actions);
    out.push(info);
    void s;

    if (sel.kind === 'shape') out.push(shapeCard(sel), hierarchyCard(sel));
    else out.push(card('Phân khu', sectorTools(GM.get(sel.hostId))));

    out.push(decorCard(sel), groupChips(sel), neighborCard(sel));
    return out;
  }

  function shapeCard(r) {
    const c = card('Hình gốc',
      h('div', { class: 'grid2' },
        select({ label: 'Dạng hình', options: [['polygon', 'Đa giác'], ['rect', 'Chữ nhật'], ['ellipse', 'Bầu dục'], ['circle', 'Tròn']], get: () => r.shape, set: v => { r.shape = v; } }),
        r.shape === 'polygon'
          ? select({ label: 'Số cạnh', options: [3, 4, 5, 6, 7, 8, 9, 10, 12].map(n => [n, n + ' cạnh']), get: () => r.sides, set: v => { r.sides = Number(v); r.verts = null; } })
          : h('div')),
      slider({ label: 'Diện tích', min: 15, max: 700, step: 5, get: () => Math.round(r.area), set: v => { r.area = v; }, fmt: v => v + ' đv' }),
      r.shape !== 'circle' ? slider({ label: 'Tỉ lệ dài / dẹt', min: 0.25, max: 4, step: 0.05, get: () => r.aspect, set: v => { r.aspect = v; }, fmt: v => v.toFixed(2) + (v > 1.6 ? ' · dài ngang' : v < 0.62 ? ' · dài dọc' : '') }) : null,
      r.shape !== 'circle' ? slider({ label: 'Góc xoay', min: 0, max: 360, step: 1, get: () => r.rotation, set: v => { r.rotation = v; }, fmt: v => v + '°' }) : null,
      slider({ label: 'Độ nhiễu biên của vùng này', min: 0, max: 40, step: 1, get: () => r.noise, set: v => { r.noise = v; }, fmt: v => (v === 0 ? '0 · giữ hình học' : String(v)) }),
      button(r.noise === 0 ? 'Đang là vùng nhân tạo (nhiễu 0)' : 'Đặt làm vùng nhân tạo (nhiễu 0)', act(() => { r.noise = r.noise === 0 ? GM.state.map.noise : 0; }), 'block' + (r.noise === 0 ? ' on' : '')));
    if (r.shape === 'polygon') {
      c.append(h('div', { class: 'row' },
        button(ui.tool === 'verts' ? '✓ Đang sửa đỉnh' : 'Kéo đỉnh trên bản đồ', () => { ui.tool = ui.tool === 'verts' ? 'move' : 'verts'; ui.refresh(); }, 'grow' + (ui.tool === 'verts' ? ' on' : '')),
        r.verts ? button('Đặt lại', act(() => { r.verts = null; }), '') : null));
      // Chỉnh kích thước từng cạnh qua khoảng cách của từng đỉnh tới tâm
      const uv = GM.unitVerts(r);
      const det = h('details', null, h('summary', { text: 'Chỉnh từng đỉnh (đổi độ dài cạnh)' }));
      uv.forEach((p, i) => {
        det.append(slider({
          label: 'Đỉnh ' + (i + 1), min: 35, max: 220, step: 1,
          get: () => Math.round(Math.hypot(GM.unitVerts(r)[i].x, GM.unitVerts(r)[i].y) * 100),
          set: v => {
            const cur = GM.unitVerts(r).map(q => ({ x: q.x, y: q.y }));
            const len = Math.hypot(cur[i].x, cur[i].y) || 1;
            cur[i] = { x: (cur[i].x / len) * (v / 100), y: (cur[i].y / len) * (v / 100) };
            r.verts = cur;
          },
          fmt: v => v + '%'
        }));
      });
      c.append(det);
    }
    return c;
  }

  function sectorTools(host) {
    const box = h('div', { style: 'display:flex;flex-direction:column;gap:8px' });
    if (!host.sector) {
      box.append(
        note('Chỉ phân khu khi bạn chọn. Vùng được chia thành trung tâm và tám hướng la bàn; mỗi phần là một vùng con thật, có địa hình, độ cao và đường biên riêng.'),
        button('Phân khu: trung tâm + 8 hướng', act(() => { GM.sectorize(host.id); }), 'block primary'));
      return box;
    }
    box.append(
      slider({ label: 'Cỡ phần trung tâm', min: 0, max: 80, step: 1, get: () => Math.round(host.sector.core * 100), set: v => { host.sector.core = v / 100; }, fmt: v => v + '%' }),
      h('div', { class: 'row' },
        button(ui.tool === 'string' ? '✓ Đang kéo biên trong' : 'Kéo biên trong như sợi dây', () => { ui.tool = ui.tool === 'string' ? 'move' : 'string'; ui.refresh(); }, 'grow' + (ui.tool === 'string' ? ' on' : '')),
        host.sector.warps.length ? button('Xóa nắn (' + host.sector.warps.length + ')', act(() => { host.sector.warps = []; }), '') : null),
      slider({ label: 'Tầm ảnh hưởng mỗi lần kéo', min: 10, max: 80, step: 1, get: () => Math.round(ui.warpR * 100), set: v => { ui.warpR = v / 100; }, fmt: v => v + '%', view: true }),
      note('Giữ Shift rồi bấm vào phần kề bên để gộp hai phần. Chỉnh ở đây chỉ tác động trong vùng cha; cha đổi hình thì các phần tự tính lại.'),
      button('Bỏ phân khu', act(() => { GM.unsectorize(host.id); }), 'block danger'));
    return box;
  }

  function hierarchyCard(r) {
    const blocked = new Set([r.id]);
    const collect = id => { for (const c of GM.childrenOf(id)) { blocked.add(c.id); collect(c.id); } };
    collect(r.id);
    const parents = GM.shapes().filter(o => !blocked.has(o.id)).map(o => [o.id, o.name]);
    return card('Vùng con và phân khu',
      select({
        label: 'Nằm trong vùng cha', options: [['', '— Không, là vùng độc lập —'], ...parents], get: () => r.parentId || '',
        set: v => {
          r.parentId = v ? Number(v) : null;
          const p = GM.get(r.parentId);
          if (p) { r.x = p.x; r.y = p.y; for (const k of [...GM.state.links]) { const ids = k.split('-').map(Number); if (ids.includes(r.id)) GM.state.links.delete(k); } }
        }
      }),
      note('Vùng con được nằm đè trên cha nhưng không ra ngoài biên cứng của cha.'),
      sectorTools(r));
  }

  function decorCard(r) {
    const d = r.dist;
    const kids = [
      select({ label: 'Phân bố', options: [['even', 'Tản đều'], ['center', 'Tập trung ở trung tâm'], ['edge', 'Dồn ra mọi phía biên'], ['toward', 'Dồn về biên với vùng tiếp giáp…']], get: () => d.mode, set: v => { d.mode = v; } }),
      slider({ label: 'Mật độ', min: 0, max: 100, step: 1, get: () => d.density, set: v => { d.density = v; }, fmt: v => v + '% · ' + (v < 25 ? 'thưa' : v < 60 ? 'vừa' : 'dày') })
    ];
    if (d.mode === 'toward') {
      const chips = h('div', { class: 'chips' });
      const nb = [...GM.neighborsOf(r.id)];
      if (!nb.length) chips.append(note('Vùng này chưa giáp vùng nào.'));
      for (const id of nb) {
        // Phần phân khu của vùng khác được gom về vùng chứa để chọn cho gọn
        const other = id === 0 ? null : GM.get(id);
        const target = other && other.kind === 'part' && other.hostId !== (r.hostId || -1) ? other.hostId : id;
        if ([...chips.children].some(ch => ch.dataset.id === String(target))) continue;
        const on = d.targets.includes(target);
        const chip = h('button', { class: 'chip' + (on ? ' on' : ''), text: regionName(target), onclick: act(() => { d.targets = on ? d.targets.filter(t => t !== target) : [...d.targets, target]; }) });
        chip.dataset.id = String(target);
        chips.append(chip);
      }
      kids.push(h('div', { class: 'field' }, h('div', { class: 'lab' }, h('span', { text: 'Dồn về biên với' })), chips));
    }
    if (d.mode !== 'even') {
      kids.push(
        slider({ label: 'Tầm phủ', min: 5, max: 100, step: 1, get: () => d.reach, set: v => { d.reach = v; }, fmt: v => v + '%' }),
        slider({ label: 'Miền chuyển tiếp', min: 0, max: 100, step: 1, get: () => d.soft, set: v => { d.soft = v; }, fmt: v => (v < 15 ? 'dừng gấp' : v < 60 ? 'thưa dần' : 'thưa dần mượt') + ' · ' + v + '%' }));
    }
    kids.push(
      check({ label: 'Bật bậc 4 (hình lớn nhất, chứa nhiều vật nhất)', get: () => d.tier4, set: v => { d.tier4 = v; } }),
      note('Họa tiết có 3 bậc. Chỗ mật độ cao dùng hình bậc lớn (một khóm gồm nhiều vật), chỗ thưa dùng vật đơn.'));
    return card('Họa tiết và mật độ', ...kids);
  }

  function groupChips(r) {
    const st = GM.state;
    const chips = h('div', { class: 'chips' });
    for (const g of st.groups) {
      const on = g.members.includes(r.id);
      chips.append(h('button', {
        class: 'chip' + (on ? ' on' : ''), text: (g.auto ? '⚙ ' : '') + g.name, title: g.auto ? 'Nhóm tự động theo địa hình' : '',
        onclick: act(() => GM.toggleMember(g.id, r.id))
      }));
    }
    if (!st.groups.length) chips.append(note('Chưa có nhóm. Tạo nhóm ở tab Nhóm.'));
    return card('Thuộc nhóm (chọn nhiều được)', chips);
  }

  const levelOptions = auto => [[0, 'Cấp tự động' + (auto ? ' (' + auto + ')' : '')], [1, 'Cấp 1 · lớn'], [2, 'Cấp 2 · vừa'], [3, 'Cấp 3 · nhỏ']];

  function borderControls(a, b, compact) {
    const key = GM.key(a, b);
    const bd = GM.getBorder(a, b);
    const chain = T.chains.find(c => c.key === key && !c.tiny);
    const inner = !chain || chain.kind === 'inner';
    const row = h('div', { class: 'grid2' });
    if (inner) {
      row.append(
        select({ options: Object.entries(GM.BORDER_TYPES), get: () => bd.type, set: v => { GM.editBorder(key).type = v; } }),
        select({ options: levelOptions(chain && !bd.level ? chain.level : 0), get: () => bd.level || 0, set: v => { GM.editBorder(key).level = Number(v); } }));
    } else {
      row.append(h('span', { class: 'badge blue', text: chain.kind === 'coast' ? 'Bờ biển' : chain.kind === 'shore' ? 'Bờ hồ' : 'Ranh giới trên nước' }));
    }
    if (compact) return row;
    return row;
  }

  function neighborCard(r) {
    const st = GM.state;
    const c = card('Tiếp giáp và đường biên');
    const nb = [...GM.neighborsOf(r.id)].sort((x, y) => x - y);
    const fam = GM.family(r.id);
    const mine = id => { for (const ch of T.chains) { if (ch.tiny) continue; if (ch.a === id && fam.has(ch.b)) return ch.b; if (ch.b === id && fam.has(ch.a)) return ch.a; } return r.id; };
    if (!nb.length) c.append(note('Vùng này chưa giáp vùng nào. Hai vùng tiếp giáp khi cạnh hình của chúng chạm nhau, hoặc khi bạn nối chúng bằng Shift + bấm.'));
    for (const other of nb) {
      const self = mine(other);
      const key = GM.key(self, other);
      const top = other ? GM.topOf(GM.get(other)) : null;
      const myTop = GM.topOf(r);
      const linked = top && myTop && top !== myTop && GM.isLinked(top.id, myTop.id);
      const touch = top && myTop && T.touching.has(GM.key(top.id, myTop.id));
      const box = h('div', { class: 'border-row' },
        h('div', { class: 'title' },
          h('span', { class: 'grow', text: (fam.size > 1 ? regionName(self) + ' ↔ ' : '↔ ') + regionName(other) }),
          linked ? h('span', { class: 'badge teal', text: 'đã nối' }) : touch ? h('span', { class: 'badge', text: 'chạm cạnh' }) : null,
          button('Chi tiết', () => { st.selectedBorder = key; ui.tab = 'borders'; ui.refresh(); }, 'small')),
        borderControls(self, other, true));
      c.append(box);
    }
    if (r.kind === 'shape' && !r.parentId) {
      const others = GM.shapes().filter(o => o.id !== r.id && !o.parentId);
      const linkedIds = GM.linkedIds(r.id);
      const sel = h('select', {
        onchange: () => {
          const id = Number(sel.value);
          if (!id) return;
          GM.pushUndo();
          if (GM.isLinked(r.id, id)) GM.unlink(r.id, id); else GM.link(r.id, id);
          changed(); ui.refresh();
        }
      }, h('option', { value: '', text: 'Nối hoặc ngắt tiếp giáp với…' }),
        ...others.map(o => h('option', { value: String(o.id), text: (linkedIds.includes(o.id) ? '✕ Ngắt: ' : '＋ Nối: ') + o.name })));
      c.append(sel, note('Vùng đã nối sẽ tự kéo về sát nhau; khe trắng giữa hai vùng được lấp thành biên chung.'));
    }
    return c;
  }

  function addRegion(parent) {
    GM.pushUndo();
    const st = GM.state;
    const sel = GM.get(st.selectedId);
    const base = parent || GM.topOf(sel);
    const o = { terrain: ui.addTerrain, shape: ui.addShape, sides: 5 + Math.floor(Math.random() * 4), rotation: Math.floor(Math.random() * 120) };
    if (parent) {
      o.parentId = parent.id; o.x = parent.x + (Math.random() - 0.5) * 20; o.y = parent.y + (Math.random() - 0.5) * 20;
      o.area = Math.max(15, Math.round(parent.area * 0.16)); o.noise = Math.min(st.map.noise, 6);
    } else if (base) {
      const ang = Math.random() * Math.PI * 2, d = GM.metrics(base).boundR + 90;
      o.x = base.x + Math.cos(ang) * d; o.y = base.y + Math.sin(ang) * d; o.area = 150;
    } else { o.x = st.camera.x; o.y = st.camera.y; o.area = 160; }
    const r = GM.createRegion(o);
    if (!parent && base && !GM.isWater(r)) GM.link(r.id, base.id);
    changed();
    selectRegion(r.id);
    toast(parent ? 'Đã thêm vùng con trong ' + parent.name : 'Đã thêm ' + r.name + (base && !parent ? ', nối với ' + base.name : ''));
  }

  function deleteSelected() {
    const st = GM.state;
    const r = GM.get(st.selectedId);
    if (!r || r.kind !== 'shape') return;
    GM.pushUndo();
    GM.deleteRegion(r.id);
    changed();
    ui.refresh();
    toast('Đã xóa ' + r.name);
  }
  ui.deleteSelected = deleteSelected;

  // ---------- Tab Nhóm ----------

  function groupsTab() {
    const st = GM.state, v = st.view;
    const out = [];
    const step = GM.lodStep();
    const lodOptions = [['auto', 'Tự động theo mức zoom'], ['0', 'Luôn xem chi tiết']];
    for (let k = 1; k <= Math.max(1, T.maxStep); k++) lodOptions.push([String(k), 'Luôn gộp ' + k + ' bậc']);
    out.push(card(h('h2', null, 'Gộp nhóm khi thu nhỏ', h('span', { class: 'badge teal', id: 'lodBadge', text: 'bậc ' + step + ' / ' + T.maxStep })),
      select({ label: 'Cách gộp', options: lodOptions, get: () => String(v.lodMode), set: val => { v.lodMode = val === 'auto' ? 'auto' : Number(val); }, view: true }),
      slider({ label: 'Ngưỡng zoom bắt đầu gộp', min: 0.3, max: 1.4, step: 0.02, get: () => v.lodThreshold, set: val => { v.lodThreshold = val; }, fmt: val => Math.round(val * 100) + '%', view: true }),
      note('Khi thu nhỏ qua ngưỡng, ranh giới nội bộ biến mất theo từng bậc: trước tiên giữa các vùng con, rồi tới nhóm sâu nhất, rồi nhóm cha. Sông, núi và vực vẫn hiện.')));

    const parentOpts = [['', '— Nhóm cấp cao nhất —'], ...st.groups.filter(g => !g.auto).map(g => [g.id, g.name])];
    out.push(card('Tạo nhóm',
      textInput({ get: () => ui.newGroupName, set: val => { ui.newGroupName = val; }, placeholder: 'Ví dụ: Rừng Đại Nhiệt Đới', local: true }),
      select({ label: 'Nằm trong nhóm', options: parentOpts, get: () => ui.newGroupParent, set: val => { ui.newGroupParent = val; }, view: true, refresh: false }),
      button('＋ Tạo nhóm', () => {
        GM.pushUndo();
        const g = GM.createGroup(ui.newGroupName.trim(), ui.newGroupParent ? Number(ui.newGroupParent) : null);
        const sel = GM.get(st.selectedId);
        if (sel) g.members.push(sel.id);
        ui.newGroupName = '';
        st.selectedGroup = g.id;
        changed(); ui.refresh();
        toast('Đã tạo ' + g.name + (sel ? ' và thêm ' + sel.name : ''));
      }, 'primary block')));

    const listCard = card(h('h2', null, 'Các nhóm', h('span', { class: 'badge', text: String(st.groups.length) })));
    if (!st.groups.length) listCard.append(note('Chưa có nhóm nào.'));
    const sel = GM.get(st.selectedId);
    const draw = (g, depth) => {
      const leaves = GM.groupLeaves(g.id);
      let area = 0;
      for (const leaf of leaves) { const l = T.labels.get(leaf); if (l) area += l.area; }
      const blocked = GM.groupDescendants(g.id);
      blocked.add(g.id);
      const box = h('div', { class: 'border-row', style: 'margin-left:' + depth * 14 + 'px;' + (st.selectedGroup === g.id ? 'border-color:#7c3aed;background:#faf7ff' : '') });
      box.append(h('div', { class: 'title' },
        h('span', { class: 'badge ' + (g.auto ? 'violet' : 'dark'), text: g.auto ? 'tự động' : 'cấp ' + (depth + 1) }),
        h('input', { type: 'text', value: g.name, class: 'grow', oninput: e => { g.name = e.target.value; changed(); } }),
        button('◎', () => { st.selectedGroup = st.selectedGroup === g.id ? null : g.id; ui.refresh(); }, 'small' + (st.selectedGroup === g.id ? ' on' : ''), 'Tô viền nhóm trên bản đồ'),
        button('✕', act(() => GM.deleteGroup(g.id)), 'small danger', 'Xóa nhóm')));
      if (!g.auto) {
        box.append(select({
          options: [['', '— Cấp cao nhất —'], ...st.groups.filter(o => !o.auto && !blocked.has(o.id)).map(o => [o.id, 'Trong: ' + o.name])],
          get: () => (g.parentId == null ? '' : g.parentId), set: val => { g.parentId = val ? Number(val) : null; }
        }));
      }
      const chips = h('div', { class: 'chips' });
      for (const m of g.members) {
        const r = GM.get(m);
        if (!r) continue;
        chips.append(h('button', { class: 'chip on', text: r.name + ' ✕', title: 'Bỏ khỏi nhóm', onclick: act(() => GM.toggleMember(g.id, m)) }));
      }
      if (sel && !g.members.includes(sel.id)) chips.append(h('button', { class: 'chip', text: '＋ ' + sel.name, onclick: act(() => GM.toggleMember(g.id, sel.id)) }));
      box.append(chips, h('p', { class: 'note', text: leaves.size + ' vùng lá' + (area ? ' · ' + GM.fmtArea(area) : '') + (g.auto ? ' · cùng địa hình, chạm nhau qua biên cha' : '') }));
      listCard.append(box);
      for (const c of st.groups) if (c.parentId === g.id) draw(c, depth + 1);
    };
    for (const g of st.groups) if (g.parentId == null || !GM.getGroup(g.parentId)) draw(g, 0);
    out.push(listCard);
    return out;
  }

  // ---------- Tab Biên ----------

  function bordersTab() {
    const st = GM.state;
    const out = [];
    const sel = GM.get(st.selectedId);
    const fam = sel ? GM.family(sel.id) : null;
    const seen = new Map();
    for (const c of T.chains) {
      if (c.tiny) continue;
      if (!seen.has(c.key)) seen.set(c.key, { key: c.key, a: Math.min(c.a, c.b), b: Math.max(c.a, c.b), kind: c.kind, type: c.type, level: c.level, len: 0 });
      seen.get(c.key).len += c.len;
    }
    let items = [...seen.values()];
    if (ui.borderFilter === 'selected' && fam) items = items.filter(i => fam.has(i.a) || fam.has(i.b));
    else if (ui.borderFilter === 'lines') items = items.filter(i => ['river', 'mountain', 'chasm'].includes(i.type));
    items.sort((p, q) => q.len - p.len);

    const cur = st.selectedBorder && seen.get(st.selectedBorder);
    if (cur) {
      const [a, b] = [cur.a, cur.b];
      const bd = GM.getBorder(a, b);
      const ed = card(h('h2', null, 'Đường biên đang chọn', h('span', { class: 'badge', text: Math.round(cur.len * st.map.kmPerUnit).toLocaleString('vi-VN') + ' km' })),
        h('p', { class: 'note' }, h('b', { text: regionName(a) }), ' ↔ ', h('b', { text: regionName(b) })),
        borderControls(a, b));
      if (cur.kind === 'inner' && bd.type !== 'normal' && bd.type !== 'none') {
        ed.append(note('Cấp 1 dành cho đường lớn giữa các nhóm, cấp 2 giữa các vùng, cấp 3 trong một vùng. Khi xem chi tiết, đường trở thành dải có bề rộng.'));
      }
      for (const id of [a, b]) {
        if (!id || GM.surfaceOf(id) === 'sea') continue;
        const sd = GM.sideOf(cur.key, id);
        const write = patch => { const e = GM.editBorder(cur.key); e.sides[id] = Object.assign({ decor: 'none', cover: 100 }, e.sides[id], patch); };
        ed.append(h('div', { class: 'border-row' },
          h('div', { class: 'title' }, h('span', { class: 'grow', text: 'Phía ' + regionName(id) })),
          select({ options: Object.entries(GM.SIDE_DECOR), get: () => sd.decor, set: val => write({ decor: val }) }),
          sd.decor !== 'none' ? slider({ label: 'Phủ chiều dài biên', min: 0, max: 100, step: 5, get: () => sd.cover, set: val => write({ cover: val }), fmt: val => val + '%' }) : null));
      }
      out.push(ed);
    } else {
      out.push(card('Đường biên', note('Mở tab này rồi bấm vào một đường biên trên bản đồ, hoặc chọn trong danh sách dưới đây. Mỗi đường biên phân cách đúng hai vùng.')));
    }

    const list = h('div', { class: 'list', style: 'max-height:340px' });
    const typeBadge = i => {
      if (i.kind === 'coast') return ['Bờ biển', 'blue'];
      if (i.kind === 'shore') return ['Bờ hồ', 'blue'];
      if (i.kind === 'maritime') return ['Trên nước', 'blue'];
      const cls = i.type === 'river' ? 'blue' : i.type === 'mountain' ? 'brown' : i.type === 'chasm' ? 'dark' : '';
      return [GM.BORDER_TYPES[i.type] + (i.type !== 'normal' && i.type !== 'none' ? ' · c' + i.level : ''), cls];
    };
    for (const i of items) {
      const [txt, cls] = typeBadge(i);
      list.append(h('div', { class: 'item' + (i.key === st.selectedBorder ? ' on' : ''), onclick: () => { st.selectedBorder = i.key; ui.refresh(); } },
        h('span', { class: 'name', text: regionName(i.a) + ' ↔ ' + regionName(i.b) }),
        h('span', { class: 'badge ' + cls, text: txt })));
    }
    if (!items.length) list.append(note('Không có đường biên nào khớp bộ lọc.'));
    out.push(card(h('h2', null, 'Danh sách', h('span', { class: 'badge', text: String(items.length) })),
      select({ options: [['selected', 'Của vùng đang chọn'], ['lines', 'Sông, núi và vực'], ['all', 'Tất cả đường biên']], get: () => ui.borderFilter, set: val => { ui.borderFilter = val; }, view: true }),
      list));
    return out;
  }

  // ---------- Tab Bản đồ ----------

  function mapTab() {
    const st = GM.state, m = st.map, ph = st.physics;
    const out = [];
    out.push(card('Tỉ lệ và khung bản đồ',
      textInput({ label: 'Một đơn vị bản đồ bằng bao nhiêu km', number: true, min: 0.01, step: 0.1, get: () => m.kmPerUnit, set: val => { const k = val / m.kmPerUnit; m.kmPerUnit = val; m.frameW *= k; m.frameH *= k; }, refresh: true }),
      h('p', { class: 'note', text: 'Một ô chấm trên biển = ' + (24 * m.kmPerUnit).toLocaleString('vi-VN') + ' km. Thước tỉ lệ nằm ở góc dưới trái.' }),
      check({ label: 'Bật khung bản đồ (biển có giới hạn)', get: () => m.frameOn, set: val => { m.frameOn = val; }, refresh: true }),
      m.frameOn ? h('div', { class: 'grid2' },
        textInput({ label: 'Rộng (km)', number: true, min: 100 * m.kmPerUnit, step: 10, get: () => Math.round(m.frameW), set: val => { m.frameW = val; } }),
        textInput({ label: 'Cao (km)', number: true, min: 100 * m.kmPerUnit, step: 10, get: () => Math.round(m.frameH), set: val => { m.frameH = val; } })) : null,
      note('Khi bật khung, thêm vùng loại «Vùng biển» hoặc «Biển sâu» để chia biển: mỗi phần biển thuộc về vùng biển gần nhất.')));

    out.push(card('Tự xếp chỗ theo tiếp giáp',
      select({ label: 'Hình dáng tổng thể', options: [['freeform', 'Tự do'], ['horizontal', 'Trải ngang'], ['vertical', 'Trải dọc'], ['crescent', 'Vòng cung, vịnh biển'], ['archipelago', 'Quần đảo phân tán'], ['compact', 'Gom gọn']], get: () => ph.macro, set: val => { ph.macro = val; }, refresh: false }),
      slider({ label: 'Đẩy xa vùng không tiếp giáp', min: 0, max: 100, get: () => ph.repel, set: val => { ph.repel = val; } }),
      slider({ label: 'Hút về tâm', min: 0, max: 100, get: () => ph.centerPull, set: val => { ph.centerPull = val; } }),
      slider({ label: 'Độ cứng của tiếp giáp', min: 15, max: 100, step: 5, get: () => ph.stiffness, set: val => { ph.stiffness = val; } }),
      slider({ label: 'Khe giữa hai vùng tiếp giáp', min: 0, max: 22, get: () => ph.gap, set: val => { ph.gap = val; }, fmt: val => val + ' đv' }),
      check({ label: 'Ghim vùng tại chỗ sau khi kéo', get: () => ph.pinOnDrag, set: val => { ph.pinOnDrag = val; } }),
      check({ label: 'Chỉ dời vùng khi giữ phím Cách (Space)', get: () => ph.spaceToMove, set: val => { ph.spaceToMove = val; }, title: 'Tránh dời nhầm: bấm vào vùng chỉ để chọn, giữ phím Cách rồi kéo mới dời' }),
      button('Bỏ ghim tất cả', act(() => { for (const r of GM.shapes()) r.pinned = false; }), 'block')));

    out.push(card('Biên tự nhiên',
      slider({ label: 'Lấp khe giữa hai vùng tiếp giáp', min: 6, max: 70, get: () => m.gapFill, set: val => { m.gapFill = val; } }),
      slider({ label: 'Độ nhiễu mặc định cho vùng mới', min: 0, max: 40, get: () => m.noise, set: val => { m.noise = val; } }),
      h('div', { class: 'row' },
        button('Áp độ nhiễu này cho mọi vùng', act(() => { for (const r of GM.shapes()) if (r.noise !== 0) r.noise = m.noise; }), 'grow', 'Vùng nhân tạo (nhiễu 0) được giữ nguyên'),
        button('Gieo lại', act(() => { m.seed = Math.floor(Math.random() * 99999); }), '', 'Đổi hạt ngẫu nhiên của đường biên')),
      slider({ label: 'Đường tuyết', min: 1000, max: 6000, step: 100, get: () => m.snowline, set: val => { m.snowline = val; }, fmt: val => val.toLocaleString('vi-VN') + ' m' }),
      note('Các lớp đọc lần lượt: hình dáng → độ cao → môi trường → công trình → hướng sông. Vùng núi và rừng cao hơn đường tuyết tự phủ tuyết; sông chảy từ đầu cao xuống đầu thấp.')));

    out.push(card('Tệp',
      h('div', { class: 'grid2' },
        button('Lưu ra tệp JSON', GM.saveFile, ''),
        button('Mở tệp JSON', () => $('fileInput').click(), ''),
        button('Xuất PNG', GM.savePNG, 'primary'),
        button('Hoàn tác', () => ui.undo(), '')),
      note('Bản đồ tự lưu trong trình duyệt này sau mỗi thay đổi.')));
    return out;
  }

  // ---------- Tab Hiển thị ----------

  function displayTab() {
    const v = GM.state.view;
    const vc = (label, key, recompose) => check({ label, get: () => v[key], set: val => { v[key] = val; }, view: true, recompose });
    return [
      card('Kiểu xem',
        select({ label: 'Chế độ', options: [['natural', 'Tự nhiên'], ['overlay', 'Kết hợp (phủ hình gốc)'], ['geometric', 'Hình học']], get: () => v.mode, set: val => { v.mode = val; }, view: true, refresh: false }),
        select({ label: 'Vùng đang chọn hiện bằng', options: [['territory', 'Cả lãnh thổ của vùng'], ['shape', 'Hình gốc của vùng'], ['both', 'Cả hai']], get: () => v.selection, set: val => { v.selection = val; }, view: true, refresh: false })),
      card('Các lớp',
        vc('Tên vùng', 'labels'), vc('Tên nhóm khi đã gộp', 'groupLabels'), vc('Diện tích và độ cao dưới tên', 'stats'),
        vc('Ranh giới thường', 'borders'), vc('Sông, dãy núi và vực', 'lines'), vc('Họa tiết địa hình', 'decor'),
        vc('Công trình', 'poi'), vc('Tô màu theo độ cao', 'elevation', true), vc('Bóng địa hình', 'shade', true),
        vc('Mũi tên hướng chảy của sông', 'flow'), vc('Lưới chấm trên biển', 'dots'), vc('Thước tỉ lệ', 'scaleBar'),
        vc('Đồ thị tiếp giáp', 'links'))
    ];
  }

  // ---------- Vẽ lại bảng ----------

  ui.refresh = function () {
    const panel = $('panel');
    const keep = panel.scrollTop;
    const tabs = { regions: regionsTab, groups: groupsTab, borders: bordersTab, map: mapTab, display: displayTab };
    panel.replaceChildren(...tabs[ui.tab]());
    panel.scrollTop = keep;
    for (const b of $('tabs').children) b.classList.toggle('on', b.dataset.tab === ui.tab);
    canvas.classList.toggle('tool', ui.tool !== 'move');
    syncTopbar();
    ui.signature = signature();
  };

  function signature() {
    const st = GM.state;
    return [st.selectedId, st.selectedBorder, st.regions.length, st.groups.length, T.maxStep,
      st.selectedId ? [...GM.neighborsOf(st.selectedId)].join(',') : '', st.groups.filter(g => g.auto).map(g => g.members.join('.')).join('|')].join('/');
  }

  // Sau mỗi lần dựng nét: cập nhật số liệu, và vẽ lại bảng nếu cấu trúc đã đổi mà tác giả không đang gõ
  ui.afterBuild = function () {
    const st = GM.state;
    const areaEl = $('selArea');
    if (areaEl && st.selectedId) {
      let a = 0;
      for (const leaf of GM.family(st.selectedId)) { const l = T.labels.get(leaf); if (l) a += l.area; }
      areaEl.textContent = a ? GM.fmtArea(a) : '…';
    }
    const active = document.activeElement;
    const busy = active && $('panel').contains(active) && /INPUT|SELECT/.test(active.tagName);
    if (!busy && signature() !== ui.signature) ui.refresh();
  };

  function syncTopbar() {
    const st = GM.state, v = st.view;
    for (const b of $('modeSeg').children) b.classList.toggle('on', b.dataset.mode === v.mode);
    $('tgLabels').classList.toggle('on', v.labels);
    $('tgBorders').classList.toggle('on', v.borders);
    $('tgDecor').classList.toggle('on', v.decor);
    $('tgElev').classList.toggle('on', v.elevation);
    const btn = $('btnPhysics');
    btn.textContent = st.physics.running ? '● Tự xếp chỗ: bật' : '○ Tự xếp chỗ: tắt';
    btn.classList.toggle('live', st.physics.running);
  }

  ui.syncStatus = function () {
    const st = GM.state;
    const step = GM.lodStep();
    $('zoomPct').textContent = Math.round(st.camera.zoom * 100) + '%';
    const text = step === 0 ? 'Xem chi tiết' : 'Đã gộp ' + step + ' / ' + T.maxStep + ' bậc';
    const tool = ui.tool === 'verts' ? ' · Đang sửa đỉnh' : ui.tool === 'string' ? ' · Đang kéo biên trong' : '';
    const s = $('status');
    const next = text + tool;
    if (s.textContent !== next) s.textContent = next;
    const badge = $('lodBadge');
    if (badge) badge.textContent = 'bậc ' + step + ' / ' + T.maxStep;
  };

  ui.undo = function () {
    if (GM.undo()) { GM.markDirty(); ui.refresh(); toast('Đã hoàn tác'); }
    else toast('Không còn gì để hoàn tác');
  };

  // ---------- Thao tác trên vùng vẽ ----------

  function toWorld(p) {
    const cam = GM.state.camera;
    return { x: (p.x - canvas.clientWidth / 2) / cam.zoom + cam.x, y: (p.y - canvas.clientHeight / 2) / cam.zoom + cam.y };
  }
  ui.toWorld = toWorld;

  function hitRegion(w) {
    if (GM.state.view.mode !== 'geometric' && T.ok) {
      const id = GM.ownerAt(w.x, w.y);
      if (id > 0 && GM.get(id)) return GM.get(id);
    }
    const shapes = GM.shapes();
    const depth = r => { let d = 0, c = r; while (c.parentId && GM.get(c.parentId) && d < 16) { c = GM.get(c.parentId); d++; } return d; };
    shapes.sort((a, b) => depth(b) - depth(a));
    for (const r of shapes) if (GM.pointInPoly(w.x, w.y, GM.worldPoly(r, 28))) return r;
    return null;
  }

  function hitBorder(w) {
    const st = GM.state;
    const step = GM.lodStep();
    let best = null, bd = 8 / st.camera.zoom;
    for (const c of T.chains) {
      if (c.tiny || (c.kind === 'inner' && c.hideStep <= step && c.type === 'normal')) continue;
      const d = GM.distToPolyline(w.x, w.y, c.pts, c.closed);
      if (d < bd) { bd = d; best = c.key; }
    }
    return best;
  }

  function shiftAction(sel, hit) {
    if (sel.kind === 'part' && hit.kind === 'part' && sel.hostId === hit.hostId) {
      const key = GM.key(sel.id, hit.id);
      if (!T.chains.some(c => c.key === key && !c.tiny)) { toast('Hai phần này không kề nhau nên không gộp được'); return true; }
      GM.pushUndo();
      const name = hit.name;
      GM.mergeParts(sel.id, hit.id);
      changed(); ui.refresh();
      toast('Đã gộp ' + name + ' vào ' + sel.name);
      return true;
    }
    const a = GM.topOf(sel), b = GM.topOf(hit);
    if (!a || !b || a === b) return false;
    GM.pushUndo();
    if (GM.isLinked(a.id, b.id)) { GM.unlink(a.id, b.id); toast('Đã ngắt tiếp giáp: ' + a.name + ' ✕ ' + b.name); }
    else { GM.link(a.id, b.id); toast('Đã nối tiếp giáp: ' + a.name + ' ↔ ' + b.name); }
    changed(); ui.refresh();
    return true;
  }

  const pointers = new Map();
  let pinch = null;

  function pos(e) {
    const rect = canvas.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  }

  function onDown(e) {
    const st = GM.state;
    const p = pos(e);
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, p);
    if (pointers.size === 2) {
      const [a, b] = [...pointers.values()];
      pinch = { dist: Math.hypot(a.x - b.x, a.y - b.y), zoom: st.camera.zoom };
      ui.drag = null;
      return;
    }
    const drag = (ui.drag = { type: 'pan', sx: p.x, sy: p.y, lx: p.x, ly: p.y, moved: false });
    canvas.classList.add('dragging');
    if (e.button === 1 || e.button === 2) return;
    const w = toWorld(p);
    const sel = GM.get(st.selectedId), host = GM.hostOf(sel);

    if (ui.tool === 'verts' && host && host.shape === 'polygon') {
      const pts = GM.worldPoly(host);
      let bi = -1, bd = 11 / st.camera.zoom;
      pts.forEach((q, i) => { const d = Math.hypot(q.x - w.x, q.y - w.y); if (d < bd) { bd = d; bi = i; } });
      if (bi >= 0) {
        GM.pushUndo();
        const m = GM.metrics(host);
        host.verts = GM.unitVerts(host).map(q => ({ x: q.x, y: q.y }));
        host._dragR = m.R;
        Object.assign(drag, { type: 'vertex', host, index: bi, R: m.R, sx: m.sx, sy: m.sy });
        return;
      }
    }
    if (ui.tool === 'string' && host && host.sector && !ui.space) {
      const leaf = GM.get(GM.ownerAt(w.x, w.y));
      if (leaf && GM.hostOf(leaf) === host) {
        GM.pushUndo();
        const R = GM.metrics(host).boundR;
        const warp = { ax: (w.x - host.x) / R, ay: (w.y - host.y) / R, dx: 0, dy: 0, r: ui.warpR };
        host.sector.warps.push(warp);
        Object.assign(drag, { type: 'string', host, warp, R });
        return;
      }
    }
    if (ui.tab === 'borders' && !e.shiftKey && !ui.space && st.view.mode !== 'geometric') {
      const key = hitBorder(w);
      if (key) { st.selectedBorder = key; drag.type = 'none'; ui.refresh(); return; }
    }

    const hit = hitRegion(w);
    if (!hit) { drag.deselect = true; return; }
    if (e.shiftKey && sel && sel.id !== hit.id && shiftAction(sel, hit)) { drag.type = 'none'; return; }

    const hitHost = GM.hostOf(hit);
    if (hit.kind === 'part') {
      if (host === hitHost) drag.drill = hit.id;      // bấm lần nữa vào vùng đã chọn thì đi vào phần bên trong
      else selectRegion(hitHost.id);
    } else if (st.selectedId !== hit.id) selectRegion(hit.id);

    if (!st.physics.spaceToMove || ui.space) {
      Object.assign(drag, { type: 'region', id: hitHost.id, ox: hitHost.x - w.x, oy: hitHost.y - w.y, undo: false });
    } else drag.type = 'none';
  }

  function onMove(e) {
    const st = GM.state;
    if (!pointers.has(e.pointerId)) return;
    const p = pos(e);
    pointers.set(e.pointerId, p);
    if (pinch && pointers.size === 2) {
      const [a, b] = [...pointers.values()];
      st.camera.zoom = GM.clamp((pinch.zoom * Math.hypot(a.x - b.x, a.y - b.y)) / pinch.dist, 0.15, 5);
      return;
    }
    const drag = ui.drag;
    if (!drag) return;
    const dx = p.x - drag.lx, dy = p.y - drag.ly;
    drag.lx = p.x; drag.ly = p.y;
    if (Math.hypot(p.x - drag.sx, p.y - drag.sy) > 3) drag.moved = true;
    if (!drag.moved) return;
    const w = toWorld(p);

    if (drag.type === 'pan') {
      st.camera.x -= dx / st.camera.zoom;
      st.camera.y -= dy / st.camera.zoom;
    } else if (drag.type === 'region') {
      const r = GM.get(drag.id);
      if (!r) return;
      if (!drag.undo) { GM.pushUndo(); drag.undo = true; }
      const mx = w.x + drag.ox - r.x, my = w.y + drag.oy - r.y;
      const moveAll = (q, ddx, ddy) => { q.x += ddx; q.y += ddy; q.vx = 0; q.vy = 0; for (const c of GM.childrenOf(q.id)) moveAll(c, ddx, ddy); };
      moveAll(r, mx, my);
      GM.markDirty();
    } else if (drag.type === 'vertex') {
      const host = drag.host;
      const rad = (-(host.rotation || 0) * Math.PI) / 180;
      const lx = w.x - host.x, ly = w.y - host.y;
      const ux = (lx * Math.cos(rad) - ly * Math.sin(rad)) / (drag.R * drag.sx);
      const uy = (lx * Math.sin(rad) + ly * Math.cos(rad)) / (drag.R * drag.sy);
      host.verts[drag.index] = { x: ux, y: uy };
      GM.markDirty();
    } else if (drag.type === 'string') {
      drag.warp.dx = (w.x - drag.host.x) / drag.R - drag.warp.ax;
      drag.warp.dy = (w.y - drag.host.y) / drag.R - drag.warp.ay;
      GM.markDirty();
    }
  }

  function onUp(e) {
    const st = GM.state;
    pointers.delete(e.pointerId);
    if (pointers.size < 2) pinch = null;
    const drag = ui.drag;
    ui.drag = null;
    canvas.classList.remove('dragging');
    if (!drag) return;
    if (drag.type === 'region') {
      const r = GM.get(drag.id);
      if (drag.moved && r) {
        if (st.physics.pinOnDrag && st.physics.running) r.pinned = true;
        changed(); ui.refresh();
      } else if (drag.drill && st.selectedId !== drag.drill) selectRegion(drag.drill);
    } else if (drag.type === 'vertex') {
      const host = drag.host;
      const m = GM.metrics(host);
      host.area = GM.polyArea(m.verts) / GM.AREA_SCALE;
      delete host._dragR;
      changed(); ui.refresh();
    } else if (drag.type === 'string') {
      if (Math.hypot(drag.warp.dx, drag.warp.dy) < 0.02) {
        drag.host.sector.warps = drag.host.sector.warps.filter(wp => wp !== drag.warp);
      }
      changed(); ui.refresh();
    } else if (drag.type === 'pan' && !drag.moved && drag.deselect) {
      st.selectedId = null; st.selectedBorder = null; st.selectedGroup = null;
      ui.tool = 'move';
      ui.refresh();
    }
  }

  function zoomAt(p, factor) {
    const cam = GM.state.camera;
    const before = toWorld(p);
    cam.zoom = GM.clamp(cam.zoom * factor, 0.15, 5);
    const after = toWorld(p);
    cam.x += before.x - after.x;
    cam.y += before.y - after.y;
  }

  // Đưa toàn bộ bản đồ vào giữa khung nhìn
  ui.fit = function () {
    const st = GM.state;
    let x0, y0, x1, y1;
    if (st.map.frameOn) {
      const fr = GM.frameRect();
      x0 = fr.x - 60; y0 = fr.y - 30; x1 = fr.x + fr.w + 30; y1 = fr.y + fr.h + 50;
    } else {
      x0 = y0 = Infinity; x1 = y1 = -Infinity;
      for (const r of GM.shapes()) {
        const br = GM.metrics(r).boundR + 50;
        x0 = Math.min(x0, r.x - br); x1 = Math.max(x1, r.x + br);
        y0 = Math.min(y0, r.y - br); y1 = Math.max(y1, r.y + br);
      }
      if (!isFinite(x0)) { x0 = y0 = -300; x1 = y1 = 300; }
    }
    st.camera.x = (x0 + x1) / 2;
    st.camera.y = (y0 + y1) / 2;
    st.camera.zoom = GM.clamp(Math.min(canvas.clientWidth / (x1 - x0), (canvas.clientHeight - 70) / (y1 - y0)), 0.15, 2.5);
  };

  ui.init = function () {
    canvas = $('map');
    canvas.addEventListener('pointerdown', onDown);
    canvas.addEventListener('pointermove', onMove);
    canvas.addEventListener('pointerup', onUp);
    canvas.addEventListener('pointercancel', onUp);
    canvas.addEventListener('contextmenu', e => e.preventDefault());
    canvas.addEventListener('wheel', e => { e.preventDefault(); zoomAt(pos(e), e.deltaY < 0 ? 1.12 : 0.89); }, { passive: false });

    window.addEventListener('keydown', e => {
      const typing = /INPUT|SELECT|TEXTAREA/.test((document.activeElement || {}).tagName || '') && document.activeElement.type !== 'range' && document.activeElement.type !== 'checkbox';
      if (e.code === 'Space' && !typing) { ui.space = true; e.preventDefault(); }
      if (typing) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') { e.preventDefault(); ui.undo(); }
      else if (e.key === 'Delete') deleteSelected();
      else if (e.key === 'Escape') { ui.tool = 'move'; ui.refresh(); }
    });
    window.addEventListener('keyup', e => { if (e.code === 'Space') ui.space = false; });
    window.addEventListener('blur', () => { ui.space = false; });

    for (const b of $('tabs').children) b.addEventListener('click', () => { ui.tab = b.dataset.tab; ui.refresh(); });
    for (const b of $('modeSeg').children) b.addEventListener('click', () => { GM.state.view.mode = b.dataset.mode; viewChanged(); ui.refresh(); });
    const toggle = (id, key, recompose) => $(id).addEventListener('click', () => { GM.state.view[key] = !GM.state.view[key]; viewChanged(recompose); if (ui.tab === 'display') ui.refresh(); });
    toggle('tgLabels', 'labels'); toggle('tgBorders', 'borders'); toggle('tgDecor', 'decor'); toggle('tgElev', 'elevation', true);
    $('btnPhysics').addEventListener('click', () => { GM.state.physics.running = !GM.state.physics.running; changed(); syncTopbar(); });
    $('selPreset').addEventListener('change', e => { const k = e.target.value; e.target.value = ''; if (k) GM.loadPreset(k); });
    $('btnUndo').addEventListener('click', () => ui.undo());
    $('btnExport').addEventListener('click', GM.savePNG);
    $('btnZoomIn').addEventListener('click', () => zoomAt({ x: canvas.clientWidth / 2, y: canvas.clientHeight / 2 }, 1.2));
    $('btnZoomOut').addEventListener('click', () => zoomAt({ x: canvas.clientWidth / 2, y: canvas.clientHeight / 2 }, 1 / 1.2));
    $('btnFit').addEventListener('click', ui.fit);
    $('btnOpenSidebar').addEventListener('click', () => $('sidebar').classList.add('open'));
    $('btnCloseSidebar').addEventListener('click', () => $('sidebar').classList.remove('open'));
    $('fileInput').addEventListener('change', e => {
      const f = e.target.files[0];
      e.target.value = '';
      if (!f) return;
      f.text().then(txt => {
        try { GM.pushUndo(); GM.load(txt); GM.markDirty(); ui.fit(); ui.refresh(); toast('Đã mở ' + f.name); }
        catch (err) { toast('Tệp không phải bản đồ hợp lệ'); }
      });
    });
  };
})();
