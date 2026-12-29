'use strict';
/*
 * Mô hình dữ liệu: vùng (hình gốc và phần phân khu), tiếp giáp, đường biên, nhóm nhiều cấp.
 * Không có mã vẽ ở đây.
 */
(function () {
  const GM = window.GM;

  // Tên chín phần khi phân khu: trung tâm rồi tám hướng la bàn theo chiều kim đồng hồ từ Bắc
  GM.SLOT_NAMES = ['Trung tâm', 'Bắc', 'Đông Bắc', 'Đông', 'Đông Nam', 'Nam', 'Tây Nam', 'Tây', 'Tây Bắc'];

  GM.BORDER_TYPES = { normal: 'Ranh giới thường', river: 'Sông', mountain: 'Dãy núi', chasm: 'Vực', none: 'Không vẽ' };

  GM.POIS = {
    none: 'Không có', capital: 'Kinh đô', city: 'Thành phố', village: 'Làng', fortress: 'Pháo đài',
    port: 'Cảng', temple: 'Đền', ruin: 'Phế tích', mine: 'Mỏ', tower: 'Tháp canh'
  };

  GM.defaultState = function () {
    return {
      version: 1,
      regions: [],
      groups: [],
      borders: {},        // "a-b" -> { type, level, sides: { [idVùng]: { decor, cover } } }; 0 là biển trống
      links: new Set(),   // các cặp tác giả khai báo tiếp giáp
      selectedId: null,
      selectedBorder: null,
      selectedGroup: null,
      nextId: 1,
      nextGroupId: 1,
      view: {
        mode: 'natural',        // 'natural' | 'overlay' | 'geometric'
        labels: true, groupLabels: true, stats: true,
        borders: true, lines: true, decor: true, poi: true,
        selection: 'territory', // 'territory' | 'shape' | 'both'
        links: false, elevation: false, shade: true, dots: true, scaleBar: true, flow: false,
        lodMode: 'auto',        // 'auto' hoặc số bậc gộp cố định
        lodThreshold: 0.72
      },
      map: { kmPerUnit: 1, frameOn: true, frameW: 1500, frameH: 1040, gapFill: 28, noise: 14, seed: 4821, snowline: 2600 },
      physics: { running: true, macro: 'freeform', centerPull: 4, repel: 52, stiffness: 62, gap: 2, pinOnDrag: true, spaceToMove: false },
      camera: { x: 0, y: 0, zoom: 0.8 }
    };
  };

  GM.state = GM.defaultState();
  GM.rmap = new Map();

  GM.get = id => GM.rmap.get(id);
  GM.key = (a, b) => (a < b ? a + '-' + b : b + '-' + a);
  GM.shapes = () => GM.state.regions.filter(r => r.kind === 'shape');
  GM.childrenOf = id => GM.state.regions.filter(r => r.kind === 'shape' && r.parentId === id);

  // Vùng hình gốc mang một vùng: phần phân khu thì trả về vùng chứa nó
  GM.hostOf = r => (r && r.kind === 'part' ? GM.get(r.hostId) : r);

  GM.topOf = function (r) {
    let cur = GM.hostOf(r);
    while (cur && cur.parentId && GM.get(cur.parentId)) cur = GM.get(cur.parentId);
    return cur;
  };

  GM.isWater = r => !!(r && GM.TERRAINS[r.terrain].water);

  // Mọi vùng lá nằm trong lãnh thổ của một vùng (chính nó, các phần phân khu, các vùng lồng)
  GM.family = function (id, out) {
    out = out || new Set();
    const r = GM.get(id);
    if (!r) return out;
    if (r.kind === 'part') { out.add(id); return out; }
    if (r.sector) for (const pid of r.sector.slots) out.add(pid); else out.add(id);
    for (const c of GM.childrenOf(id)) GM.family(c.id, out);
    return out;
  };

  function defaultDist(terrain) {
    return { mode: 'even', targets: [], density: GM.TERRAINS[terrain].density, reach: 100, soft: 50, tier4: false };
  }

  GM.createRegion = function (o) {
    const st = GM.state;
    const terrain = o.terrain || 'plains';
    const r = {
      id: st.nextId++, kind: 'shape',
      name: o.name || '', terrain, terrain2: o.terrain2 || '',
      color: o.color || null,
      elev: o.elev ?? GM.TERRAINS[terrain].elev,
      poi: o.poi || 'none',
      dist: Object.assign(defaultDist(terrain), o.dist || {}),
      shape: o.shape || 'polygon', sides: o.sides ?? 6, aspect: o.aspect ?? 1, rotation: o.rotation ?? 0,
      area: o.area ?? 160, verts: o.verts || null,
      noise: o.noise ?? st.map.noise,
      x: o.x ?? (Math.random() - 0.5) * 200, y: o.y ?? (Math.random() - 0.5) * 200,
      vx: 0, vy: 0, pinned: !!o.pinned,
      parentId: o.parentId ?? null,
      sector: null
    };
    if (!r.name) {
      // Tên mặc định: tên địa hình kèm số thứ tự nhỏ nhất chưa dùng
      const label = GM.TERRAINS[terrain].label;
      const used = new Set(st.regions.map(q => q.name));
      let n = 1;
      while (used.has(label + ' ' + n)) n++;
      r.name = label + ' ' + n;
    }
    st.regions.push(r);
    GM.rmap.set(r.id, r);
    return r;
  };

  function purgeRegionRefs(id) {
    const st = GM.state;
    for (const k of Object.keys(st.borders)) {
      const [a, b] = k.split('-').map(Number);
      if (a === id || b === id) delete st.borders[k];
      else if (st.borders[k].sides) delete st.borders[k].sides[id];
    }
    for (const k of [...st.links]) {
      const [a, b] = k.split('-').map(Number);
      if (a === id || b === id) st.links.delete(k);
    }
    for (const g of st.groups) g.members = g.members.filter(m => m !== id);
    for (const r of st.regions) if (r.dist && r.dist.targets) r.dist.targets = r.dist.targets.filter(t => t !== id);
    if (st.selectedBorder) {
      const [a, b] = st.selectedBorder.split('-').map(Number);
      if (a === id || b === id) st.selectedBorder = null;
    }
  }

  function removeRegionObject(id) {
    const st = GM.state;
    st.regions = st.regions.filter(r => r.id !== id);
    GM.rmap.delete(id);
    purgeRegionRefs(id);
  }

  GM.deleteRegion = function (id) {
    const st = GM.state;
    const r = GM.get(id);
    if (!r || r.kind !== 'shape') return false;
    GM.unsectorize(id);
    for (const c of GM.childrenOf(id)) c.parentId = r.parentId;
    removeRegionObject(id);
    if (st.selectedId === id) st.selectedId = null;
    return true;
  };

  // ----- Tiếp giáp do tác giả khai báo -----

  GM.isLinked = (a, b) => GM.state.links.has(GM.key(a, b));
  GM.link = function (a, b) { if (a !== b) GM.state.links.add(GM.key(a, b)); };
  GM.unlink = function (a, b) { GM.state.links.delete(GM.key(a, b)); };
  GM.linkedIds = function (id) {
    const out = [];
    for (const k of GM.state.links) {
      const [a, b] = k.split('-').map(Number);
      if (a === id) out.push(b); else if (b === id) out.push(a);
    }
    return out;
  };

  // ----- Đường biên: mỗi đường phân cách đúng hai vùng -----

  const DEFAULT_BORDER = Object.freeze({ type: 'normal', level: 0, sides: Object.freeze({}) });

  GM.getBorder = (a, b) => GM.state.borders[GM.key(a, b)] || DEFAULT_BORDER;

  GM.editBorder = function (key) {
    const st = GM.state;
    if (!st.borders[key]) st.borders[key] = { type: 'normal', level: 0, sides: {} };
    return st.borders[key];
  };

  GM.setBorderType = function (a, b, type, level) {
    const bd = GM.editBorder(GM.key(a, b));
    bd.type = type;
    if (level !== undefined) bd.level = level;
  };

  GM.sideOf = function (key, id) {
    const bd = GM.state.borders[key];
    return (bd && bd.sides && bd.sides[id]) || { decor: 'none', cover: 100 };
  };

  // ----- Phân khu: trung tâm và tám hướng -----

  GM.sectorize = function (id) {
    const st = GM.state;
    const host = GM.get(id);
    if (!host || host.kind !== 'shape' || host.sector) return false;
    const slots = [];
    for (let i = 0; i < 9; i++) {
      const p = {
        id: st.nextId++, kind: 'part', hostId: id,
        name: host.name + ' · ' + GM.SLOT_NAMES[i],
        terrain: host.terrain, terrain2: host.terrain2, color: null,
        elev: host.elev, poi: 'none',
        dist: JSON.parse(JSON.stringify(host.dist))
      };
      p.dist.targets = [];
      st.regions.push(p);
      GM.rmap.set(p.id, p);
      slots.push(p.id);
    }
    host.sector = { slots, warps: [], core: 0.45 };
    return true;
  };

  GM.unsectorize = function (id) {
    const host = GM.get(id);
    if (!host || !host.sector) return false;
    const ids = new Set(host.sector.slots);
    host.sector = null;
    for (const pid of ids) {
      if (GM.state.selectedId === pid) GM.state.selectedId = id;
      removeRegionObject(pid);
    }
    return true;
  };

  GM.partSlots = function (part) {
    const host = GM.get(part.hostId);
    const out = [];
    if (host && host.sector) host.sector.slots.forEach((pid, i) => { if (pid === part.id) out.push(i); });
    return out;
  };

  // Gộp phần b vào phần a (hai phần cùng một vùng chứa)
  GM.mergeParts = function (aId, bId) {
    const a = GM.get(aId), b = GM.get(bId);
    if (!a || !b || a.kind !== 'part' || b.kind !== 'part' || a.hostId !== b.hostId || aId === bId) return false;
    const host = GM.get(a.hostId);
    host.sector.slots = host.sector.slots.map(pid => (pid === bId ? aId : pid));
    if (GM.state.selectedId === bId) GM.state.selectedId = aId;
    removeRegionObject(bId);
    return true;
  };

  // Tách một phần đã gộp trở lại thành các phần riêng theo từng ô
  GM.splitPart = function (partId) {
    const st = GM.state;
    const part = GM.get(partId);
    if (!part || part.kind !== 'part') return false;
    const host = GM.get(part.hostId);
    const idx = GM.partSlots(part);
    if (idx.length < 2) return false;
    part.name = host.name + ' · ' + GM.SLOT_NAMES[idx[0]];
    for (const i of idx.slice(1)) {
      const p = JSON.parse(JSON.stringify(part));
      p.id = st.nextId++;
      p.name = host.name + ' · ' + GM.SLOT_NAMES[i];
      p.poi = 'none';
      st.regions.push(p);
      GM.rmap.set(p.id, p);
      host.sector.slots[i] = p.id;
    }
    return true;
  };

  // ----- Nhóm vùng nhiều cấp; một vùng có thể thuộc nhiều nhóm -----

  GM.getGroup = id => GM.state.groups.find(g => g.id === id);

  GM.createGroup = function (name, parentId, auto) {
    const st = GM.state;
    const g = { id: st.nextGroupId++, name: name || '', parentId: parentId ?? null, members: [], auto: !!auto };
    if (!g.name) g.name = 'Nhóm ' + g.id;
    st.groups.push(g);
    return g;
  };

  GM.deleteGroup = function (id) {
    const st = GM.state;
    const g = GM.getGroup(id);
    if (!g) return;
    for (const c of st.groups) if (c.parentId === id) c.parentId = g.parentId;
    st.groups = st.groups.filter(x => x.id !== id);
    if (st.selectedGroup === id) st.selectedGroup = null;
  };

  GM.groupDepth = function (g) {
    let d = 0, cur = g, guard = 0;
    while (cur && cur.parentId != null && guard++ < 32) { cur = GM.getGroup(cur.parentId); d++; }
    return d;
  };

  // Nhóm con cháu của một nhóm (dùng để chặn vòng lặp cha con)
  GM.groupDescendants = function (id, out) {
    out = out || new Set();
    for (const g of GM.state.groups) {
      if (g.parentId === id && !out.has(g.id)) { out.add(g.id); GM.groupDescendants(g.id, out); }
    }
    return out;
  };

  GM.toggleMember = function (groupId, regionId) {
    const g = GM.getGroup(groupId);
    if (!g) return;
    if (g.members.includes(regionId)) g.members = g.members.filter(m => m !== regionId);
    else g.members.push(regionId);
  };

  GM.groupsOf = id => GM.state.groups.filter(g => g.members.includes(id));

  // Mọi vùng lá thuộc một nhóm, tính cả nhóm con
  GM.groupLeaves = function (groupId, out) {
    out = out || new Set();
    const g = GM.getGroup(groupId);
    if (!g) return out;
    for (const m of g.members) GM.family(m, out);
    for (const c of GM.state.groups) if (c.parentId === groupId) GM.groupLeaves(c.id, out);
    return out;
  };

  // ----- Lưu, nạp, hoàn tác -----

  GM.serialize = function () {
    const st = GM.state;
    const clean = st.regions.map(r => {
      const c = Object.assign({}, r);
      delete c.vx; delete c.vy; delete c._dragR;
      return c;
    });
    return JSON.stringify(Object.assign({}, st, { regions: clean, links: [...st.links] }));
  };

  GM.load = function (json) {
    const o = typeof json === 'string' ? JSON.parse(json) : json;
    if (!o || !Array.isArray(o.regions)) throw new Error('invalid map file');
    const d = GM.defaultState();
    const st = Object.assign(d, o);
    st.view = Object.assign(GM.defaultState().view, o.view || {});
    st.map = Object.assign(GM.defaultState().map, o.map || {});
    st.physics = Object.assign(GM.defaultState().physics, o.physics || {});
    st.camera = Object.assign(GM.defaultState().camera, o.camera || {});
    st.links = new Set(o.links || []);
    st.borders = o.borders || {};
    GM.rmap = new Map();
    for (const r of st.regions) {
      if (r.kind === 'shape') { r.vx = 0; r.vy = 0; }
      if (!GM.TERRAINS[r.terrain]) r.terrain = 'plains';
      if (r.terrain2 && !GM.TERRAINS[r.terrain2]) r.terrain2 = '';
      GM.rmap.set(r.id, r);
    }
    GM.state = st;
  };

  const undoStack = [];
  GM.pushUndo = function () {
    undoStack.push(GM.serialize());
    if (undoStack.length > 40) undoStack.shift();
  };
  GM.undo = function () {
    const snap = undoStack.pop();
    if (!snap) return false;
    const cam = GM.state.camera;
    GM.load(snap);
    GM.state.camera = cam;
    return true;
  };
})();
