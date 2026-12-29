'use strict';
/*
 * Dựng lãnh thổ từ các hình: lưới chủ sở hữu, đường biên, trường khoảng cách, trường độ cao.
 *
 * Các lớp đọc lần lượt: hình dáng -> lãnh thổ -> độ cao -> môi trường (họa tiết) -> công trình -> hướng sông.
 * Mỗi đường biên phân cách đúng hai vùng; góc là ngã ba hoặc đầu mút của đường biên.
 */
(function () {
  const GM = window.GM;

  const T = (GM.T = {
    ok: false, dirty: true, wantHigh: false, timer: null, lowRes: true, needCompose: false,
    minX: 0, minY: 0, cell: 2, W: 1, H: 1, owner: null,
    chains: [], nodes: [], stats: new Map(), touching: new Set(),
    dist: null, height: null,
    labels: new Map(),   // id vùng lá -> { dx, dy, area, dmax } tính từ vùng neo, lấy ở lần dựng nét
    poi: new Map(),
    regionSprites: [], borderSprites: [], allSprites: [],
    maxStep: 0, groupIndex: null,
    land: document.createElement('canvas'),
    buildMs: 0
  });

  // Báo cần dựng lại: dựng thô ngay để phản hồi, dựng nét sau khi yên 180 ms
  GM.markDirty = function () {
    T.dirty = true;
    clearTimeout(T.timer);
    T.timer = setTimeout(() => { T.wantHigh = true; }, 180);
  };

  GM.ownerAt = function (wx, wy) {
    if (!T.ok) return -1;
    const gx = Math.floor((wx - T.minX) / T.cell), gy = Math.floor((wy - T.minY) / T.cell);
    if (gx < 0 || gy < 0 || gx >= T.W || gy >= T.H) return -1;
    return T.owner[gy * T.W + gx];
  };

  // Loại mặt của một vùng lá: 'land', 'lake' hoặc 'sea' (0 là biển trống)
  function surfaceOf(id) {
    if (!id) return 'sea';
    const r = GM.get(id);
    if (!r) return 'sea';
    return GM.TERRAINS[r.terrain].water || 'land';
  }
  GM.surfaceOf = surfaceOf;

  // Phần phân khu chứa điểm (x, y). Biên trong có thể bị nắn cục bộ như kéo một sợi dây.
  function sectorPart(p, x, y) {
    const r = p.r, sec = r.sector, R = p.boundR;
    let lx = (x - r.x) / R, ly = (y - r.y) / R;
    for (const w of sec.warps) {
      const ex = lx - (w.ax + w.dx), ey = ly - (w.ay + w.dy);
      const t2 = (ex * ex + ey * ey) / (w.r * w.r);
      if (t2 < 1) {
        const f = (1 - t2) * (1 - t2);
        lx -= w.dx * f; ly -= w.dy * f;
      }
    }
    const c = sec.core;
    if (c > 0.02 && GM.sdf(p.sr, r.x + (lx * R) / c, r.y + (ly * R) / c) <= 0) return sec.slots[0];
    const k = ((Math.round(Math.atan2(lx, -ly) / (Math.PI / 4)) % 8) + 8) % 8;
    return sec.slots[1 + k];
  }

  // ---------- Tách đường biên từ lưới ----------

  function extractChains(owner, W, H, minX, minY, cell) {
    const VW = W + 1, VH = H + 1;
    const hEx = (vx, vy) => vy > 0 && vy < H && vx >= 0 && vx < W && owner[(vy - 1) * W + vx] !== owner[vy * W + vx];
    const vEx = (vx, vy) => vx > 0 && vx < W && vy >= 0 && vy < H && owner[vy * W + vx - 1] !== owner[vy * W + vx];
    const deg = new Uint8Array(VW * VH);
    for (let vy = 1; vy < H; vy++) for (let vx = 0; vx < W; vx++) if (hEx(vx, vy)) { deg[vy * VW + vx]++; deg[vy * VW + vx + 1]++; }
    for (let vy = 0; vy < H; vy++) for (let vx = 1; vx < W; vx++) if (vEx(vx, vy)) { deg[vy * VW + vx]++; deg[(vy + 1) * VW + vx]++; }

    const hVis = new Uint8Array(W * VH), vVis = new Uint8Array(VW * H);
    // Hướng đi từ một đỉnh lưới: 0 phải, 1 xuống, 2 trái, 3 lên
    const exists = (vx, vy, d) => (d === 0 ? hEx(vx, vy) : d === 1 ? vEx(vx, vy) : d === 2 ? hEx(vx - 1, vy) : vEx(vx, vy - 1));
    const slot = (vx, vy, d) => (d === 0 ? vy * W + vx : d === 1 ? vy * VW + vx : d === 2 ? vy * W + vx - 1 : (vy - 1) * VW + vx);
    const visited = (vx, vy, d) => (d === 0 || d === 2 ? hVis : vVis)[slot(vx, vy, d)];
    const mark = (vx, vy, d) => { (d === 0 || d === 2 ? hVis : vVis)[slot(vx, vy, d)] = 1; };
    const pairOf = (vx, vy, d) => {
      if (d === 2) { vx--; d = 0; } else if (d === 3) { vy--; d = 1; }
      return d === 0 ? [owner[(vy - 1) * W + vx], owner[vy * W + vx]] : [owner[vy * W + vx - 1], owner[vy * W + vx]];
    };
    const DX = [1, 0, -1, 0], DY = [0, 1, 0, -1];

    const chains = [], nodes = [], nodeAt = new Map();
    const nodeIndex = (vx, vy) => {
      const k = vy * VW + vx;
      let i = nodeAt.get(k);
      if (i === undefined) {
        i = nodes.length;
        nodes.push({ x: minX + vx * cell, y: minY + vy * cell, vx, vy, ends: [] });
        nodeAt.set(k, i);
      }
      return i;
    };

    const trace = (vx, vy, d) => {
      const pr = pairOf(vx, vy, d);
      const raw = [{ x: minX + vx * cell, y: minY + vy * cell }];
      let cx = vx, cy = vy, cd = d;
      for (;;) {
        mark(cx, cy, cd);
        cx += DX[cd]; cy += DY[cd];
        raw.push({ x: minX + cx * cell, y: minY + cy * cell });
        if (deg[cy * VW + cx] !== 2) break;
        if (cx === vx && cy === vy) break;
        let nd = -1;
        for (let t = 0; t < 4; t++) {
          if (t === ((cd + 2) & 3)) continue;
          if (exists(cx, cy, t)) { nd = t; break; }
        }
        if (nd < 0) break;
        cd = nd;
      }
      return { a: pr[0], b: pr[1], raw, ex: cx, ey: cy };
    };

    const add = (c, fromNode, vx, vy) => {
      const ch = { a: c.a, b: c.b, raw: c.raw, closed: false, n0: -1, n1: -1 };
      if (fromNode) {
        ch.n0 = nodeIndex(vx, vy);
        ch.n1 = nodeIndex(c.ex, c.ey);
        nodes[ch.n0].ends.push(chains.length);
        nodes[ch.n1].ends.push(chains.length);
      } else {
        ch.closed = true;
        ch.raw.pop();
      }
      chains.push(ch);
    };

    for (let vy = 0; vy <= H; vy++) {
      for (let vx = 0; vx <= W; vx++) {
        const dg = deg[vy * VW + vx];
        if (dg === 0 || dg === 2) continue;
        for (let d = 0; d < 4; d++) if (exists(vx, vy, d) && !visited(vx, vy, d)) add(trace(vx, vy, d), true, vx, vy);
      }
    }
    for (let vy = 1; vy < H; vy++) for (let vx = 0; vx < W; vx++) if (hEx(vx, vy) && !hVis[vy * W + vx]) add(trace(vx, vy, 0), false);
    for (let vy = 0; vy < H; vy++) for (let vx = 1; vx < W; vx++) if (vEx(vx, vy) && !vVis[vy * VW + vx]) add(trace(vx, vy, 1), false);
    return { chains, nodes };
  }

  // ---------- Trường khoảng cách tới biên gần nhất ----------

  function distanceField(owner, W, H, cell) {
    const d = new Float32Array(W * H);
    const BIG = 1e9;
    for (let gy = 0; gy < H; gy++) {
      for (let gx = 0; gx < W; gx++) {
        const i = gy * W + gx, id = owner[i];
        // Mép lưới cũng tính là biên để nhãn và họa tiết không dồn ra sát khung
        const edge = gx === 0 || gy === 0 || gx === W - 1 || gy === H - 1 || owner[i - 1] !== id || owner[i + 1] !== id ||
          owner[i - W] !== id || owner[i + W] !== id;
        d[i] = edge ? 0.5 : BIG;
      }
    }
    chamfer(d, W, H);
    for (let i = 0; i < d.length; i++) d[i] *= cell;
    return d;
  }

  function chamfer(d, W, H) {
    const S = 1.4142;
    for (let gy = 0; gy < H; gy++) {
      for (let gx = 0; gx < W; gx++) {
        const i = gy * W + gx;
        let v = d[i];
        if (gx > 0 && d[i - 1] + 1 < v) v = d[i - 1] + 1;
        if (gy > 0) {
          if (d[i - W] + 1 < v) v = d[i - W] + 1;
          if (gx > 0 && d[i - W - 1] + S < v) v = d[i - W - 1] + S;
          if (gx < W - 1 && d[i - W + 1] + S < v) v = d[i - W + 1] + S;
        }
        d[i] = v;
      }
    }
    for (let gy = H - 1; gy >= 0; gy--) {
      for (let gx = W - 1; gx >= 0; gx--) {
        const i = gy * W + gx;
        let v = d[i];
        if (gx < W - 1 && d[i + 1] + 1 < v) v = d[i + 1] + 1;
        if (gy < H - 1) {
          if (d[i + W] + 1 < v) v = d[i + W] + 1;
          if (gx < W - 1 && d[i + W + 1] + S < v) v = d[i + W + 1] + S;
          if (gx > 0 && d[i + W - 1] + S < v) v = d[i + W - 1] + S;
        }
        d[i] = v;
      }
    }
  }
  GM.chamfer = chamfer;

  function boxBlur(src, W, H, rad) {
    const tmp = new Float32Array(W * H);
    const win = rad * 2 + 1;
    for (let gy = 0; gy < H; gy++) {
      let sum = 0;
      const row = gy * W;
      for (let k = -rad; k <= rad; k++) sum += src[row + GM.clamp(k, 0, W - 1)];
      for (let gx = 0; gx < W; gx++) {
        tmp[row + gx] = sum / win;
        sum += src[row + Math.min(W - 1, gx + rad + 1)] - src[row + Math.max(0, gx - rad)];
      }
    }
    for (let gx = 0; gx < W; gx++) {
      let sum = 0;
      for (let k = -rad; k <= rad; k++) sum += tmp[GM.clamp(k, 0, H - 1) * W + gx];
      for (let gy = 0; gy < H; gy++) {
        src[gy * W + gx] = sum / win;
        sum += tmp[Math.min(H - 1, gy + rad + 1) * W + gx] - tmp[Math.max(0, gy - rad) * W + gx];
      }
    }
  }

  /*
   * Lớp độ cao đọc lớp hình dáng: mỗi ô nhận độ cao của vùng chứa nó, làm mịn qua biên,
   * cộng độ gồ ghề theo địa hình, dãy núi đắp thêm sống núi, sông và vực khoét xuống.
   */
  function buildHeight() {
    const { W, H, owner, cell, minX, minY } = T;
    const seed = GM.state.map.seed;
    const h = new Float32Array(W * H);
    const elevOf = [], reliefOf = [], landOf = [];
    for (const r of GM.state.regions) {
      const t = GM.TERRAINS[r.terrain];
      elevOf[r.id] = t.water === 'sea' ? 0 : r.elev;
      reliefOf[r.id] = t.relief + (r.terrain2 ? GM.TERRAINS[r.terrain2].relief * 0.6 : 0);
      landOf[r.id] = t.water ? 0 : 1;
    }
    for (let i = 0; i < h.length; i++) h[i] = owner[i] ? elevOf[owner[i]] || 0 : 0;
    const rad = Math.max(2, Math.round(9 / cell));
    boxBlur(h, W, H, rad);
    boxBlur(h, W, H, rad);

    const ridge = new Float32Array(W * H);
    const stamp = (pts, radius, amount) => {
      const rc = Math.max(1, Math.ceil(radius / cell));
      for (let k = 0; k < pts.length; k++) {
        const gx = Math.round((pts[k].x - minX) / cell), gy = Math.round((pts[k].y - minY) / cell);
        for (let oy = -rc; oy <= rc; oy++) {
          const y = gy + oy;
          if (y < 0 || y >= H) continue;
          for (let ox = -rc; ox <= rc; ox++) {
            const x = gx + ox;
            if (x < 0 || x >= W) continue;
            const t2 = (ox * ox + oy * oy) / (rc * rc);
            if (t2 >= 1) continue;
            const v = amount * (1 - t2) * (1 - t2);
            const i = y * W + x;
            if (amount > 0 ? v > ridge[i] : v < ridge[i]) ridge[i] = v;
          }
        }
      }
    };
    for (const c of T.chains) {
      if (c.tiny) continue;
      if (c.type === 'mountain') stamp(c.pts, [34, 24, 15][c.level - 1], [1100, 750, 420][c.level - 1]);
      else if (c.type === 'chasm') stamp(c.pts, [12, 9, 6][c.level - 1], [-500, -350, -200][c.level - 1]);
      else if (c.type === 'river') stamp(c.pts, [10, 7, 5][c.level - 1], -60);
    }

    for (let gy = 0; gy < H; gy++) {
      for (let gx = 0; gx < W; gx++) {
        const i = gy * W + gx, id = owner[i];
        if (!id || !landOf[id]) { h[i] = id ? elevOf[id] : 0; continue; }
        const wx = minX + gx * cell, wy = minY + gy * cell;
        const rel = reliefOf[id];
        const dome = Math.min(1, T.dist[i] / 45);
        h[i] += GM.fbm(wx * 0.021, wy * 0.021, seed + 900) * rel * 0.8 + rel * 0.5 * dome + ridge[i];
        if (h[i] < 1) h[i] = 1;
      }
    }
    return h;
  }

  // ---------- Nhóm, cấp gộp và kiểu đường biên ----------

  function buildGroupIndex() {
    const depth = new Map();
    const leafGroups = new Map();
    let maxDepth = -1;
    for (const g of GM.state.groups) {
      const d = GM.groupDepth(g);
      depth.set(g.id, d);
      if (d > maxDepth) maxDepth = d;
      for (const leaf of GM.groupLeaves(g.id)) {
        if (!leafGroups.has(leaf)) leafGroups.set(leaf, new Set());
        leafGroups.get(leaf).add(g.id);
      }
    }
    return { depth, leafGroups, maxDepth, subRank: maxDepth + 1 };
  }

  /*
   * Bậc chung sâu nhất của hai vùng lá: cùng một vùng cấp cao nhất thì là bậc vùng con,
   * nếu không thì là độ sâu của nhóm chung sâu nhất, không có nhóm chung thì -1.
   */
  function commonRank(a, b, gi) {
    if (!a || !b) return -1;
    const ra = GM.get(a), rb = GM.get(b);
    if (!ra || !rb) return -1;
    if (GM.topOf(ra) === GM.topOf(rb)) return gi.subRank;
    const ga = gi.leafGroups.get(a), gb = gi.leafGroups.get(b);
    if (!ga || !gb) return -1;
    let best = -1;
    for (const g of ga) if (gb.has(g) && gi.depth.get(g) > best) best = gi.depth.get(g);
    return best;
  }

  /*
   * Cấp mặc định của sông, núi, vực: cấp 1 nằm giữa các nhóm, cấp 2 giữa các vùng,
   * cấp 3 giữa các vùng con trong cùng một vùng. Tác giả đặt cấp riêng thì dùng cấp đó.
   */
  function autoLevel(a, b, rank, gi) {
    if (!a || !b) return 1;
    if (rank === gi.subRank) return 3;
    if (rank >= 0) return 2;
    return gi.leafGroups.has(a) || gi.leafGroups.has(b) ? 1 : 2;
  }

  function styleChains() {
    const gi = (T.groupIndex = buildGroupIndex());
    let maxRank = -1;
    for (const c of T.chains) {
      const sa = surfaceOf(c.a), sb = surfaceOf(c.b);
      const bd = GM.getBorder(c.a, c.b);
      if (sa === 'land' && sb === 'land') { c.kind = 'inner'; c.type = bd.type; }
      else if (sa !== 'land' && sb !== 'land') { c.kind = 'maritime'; c.type = 'maritime'; }
      else if (sa === 'lake' || sb === 'lake') { c.kind = 'shore'; c.type = 'shore'; }
      else { c.kind = 'coast'; c.type = 'coast'; }
      c.rank = commonRank(c.a, c.b, gi);
      c.level = bd.level || autoLevel(c.a, c.b, c.rank, gi);
      if (c.rank > maxRank && (c.kind === 'inner' || c.kind === 'maritime')) maxRank = c.rank;
    }
    T.maxRank = maxRank;
    T.maxStep = maxRank + 1;
    for (const c of T.chains) c.hideStep = c.rank < 0 ? Infinity : maxRank - c.rank + 1;

    // Lớp sông đọc lớp độ cao: nước chảy từ đầu cao xuống đầu thấp
    const rivers = T.chains.filter(c => c.type === 'river' && !c.closed);
    const distTo = new Map();
    const queue = [];
    for (const c of rivers) {
      for (const ni of [c.n0, c.n1]) {
        const n = T.nodes[ni];
        if (n && (n.water || n.edge) && !distTo.has(ni)) { distTo.set(ni, 0); queue.push(ni); }
      }
    }
    while (queue.length) {
      const ni = queue.shift();
      for (const ci of T.nodes[ni].ends) {
        const c = T.chains[ci];
        if (c.type !== 'river') continue;
        const other = c.n0 === ni ? c.n1 : c.n0;
        if (!distTo.has(other)) { distTo.set(other, distTo.get(ni) + 1); queue.push(other); }
      }
    }
    for (const c of T.chains) {
      c.flow = 0;
      if (c.type !== 'river' || c.closed) continue;
      const n0 = T.nodes[c.n0], n1 = T.nodes[c.n1];
      if (n0.h > n1.h + 5) c.flow = 1;
      else if (n1.h > n0.h + 5) c.flow = -1;
      else {
        const d0 = distTo.has(c.n0) ? distTo.get(c.n0) : 99, d1 = distTo.has(c.n1) ? distTo.get(c.n1) : 99;
        c.flow = d0 > d1 ? 1 : d1 > d0 ? -1 : 0;
      }
    }
  }
  GM.styleChains = styleChains;

  // Bậc gộp hiện tại theo mức zoom: 0 là xem chi tiết, mỗi bậc ẩn thêm một tầng biên nội bộ
  GM.lodStep = function () {
    const v = GM.state.view;
    if (v.lodMode !== 'auto') return Math.min(Number(v.lodMode) || 0, T.maxStep);
    let k = 0, thr = v.lodThreshold;
    while (k < T.maxStep && GM.state.camera.zoom <= thr) { k++; thr *= 0.66; }
    return k;
  };

  /*
   * Đơn vị hiển thị của một vùng lá ở bậc gộp `step`: nhóm rộng nhất đã gộp chứa nó,
   * hoặc vùng cấp cao nhất nếu các vùng con đã gộp, hoặc chính nó.
   */
  GM.displayUnit = function (leafId, step) {
    const gi = T.groupIndex;
    if (!gi || step <= 0) return { type: 'region', id: leafId };
    const minRank = T.maxRank - step + 1;
    let bestG = null, bestD = Infinity;
    const gs = gi.leafGroups.get(leafId);
    if (gs) for (const g of gs) {
      const d = gi.depth.get(g);
      if (d >= minRank && d < bestD) { bestD = d; bestG = g; }
    }
    if (bestG != null) return { type: 'group', id: bestG };
    if (gi.subRank >= minRank) {
      const top = GM.topOf(GM.get(leafId));
      if (top && top.id !== leafId) return { type: 'region', id: top.id };
    }
    return { type: 'region', id: leafId };
  };

  // Các vùng lá giáp với lãnh thổ của một vùng (0 là biển trống)
  GM.neighborsOf = function (id) {
    const fam = GM.family(id);
    const out = new Set();
    for (const c of T.chains) {
      if (c.tiny) continue;
      const ina = fam.has(c.a), inb = fam.has(c.b);
      if (ina && !inb) out.add(c.b); else if (inb && !ina) out.add(c.a);
    }
    return out;
  };

  // ---------- Dựng chính ----------

  GM.buildTerritory = function (lowRes) {
    const t0 = performance.now();
    const st = GM.state, map = st.map;
    const shapes = GM.shapes();
    const tops = shapes.filter(r => !r.parentId || !GM.get(r.parentId));
    T.dirty = false;
    if (!tops.length) { T.ok = false; T.chains = []; T.nodes = []; T.allSprites = []; T.stats = new Map(); return; }

    const depthOf = r => { let d = 0, c = r; while (c.parentId && GM.get(c.parentId) && d < 16) { c = GM.get(c.parentId); d++; } return d; };
    const kids = shapes.filter(r => r.parentId && GM.get(r.parentId)).sort((a, b) => depthOf(a) - depthOf(b));

    const gapFill = map.gapFill;
    let maxNoise = 0;
    for (const r of shapes) if (r.noise > maxNoise) maxNoise = r.noise;

    let minX, minY, maxX, maxY;
    if (map.frameOn) {
      const fr = GM.frameRect();
      minX = fr.x; minY = fr.y; maxX = fr.x + fr.w; maxY = fr.y + fr.h;
    } else {
      minX = minY = Infinity; maxX = maxY = -Infinity;
      const pad = gapFill + maxNoise + 40;
      for (const r of tops) {
        const br = GM.metrics(r).boundR + pad;
        minX = Math.min(minX, r.x - br); maxX = Math.max(maxX, r.x + br);
        minY = Math.min(minY, r.y - br); maxY = Math.max(maxY, r.y + br);
      }
    }
    const worldW = Math.max(100, maxX - minX), worldH = Math.max(100, maxY - minY);
    const cell = Math.max(lowRes ? 4.6 : 1.9, Math.max(worldW, worldH) / (lowRes ? 190 : 520));
    const W = Math.ceil(worldW / cell), H = Math.ceil(worldH / cell);

    const prep = r => {
      const sr = GM.prepSDF(r);
      const amp = r.noise || 0;
      const reach = sr.m.boundR + gapFill + amp * 1.3 + cell * 2;
      return {
        r, sr, amp, rigid: amp < 0.5, boundR: sr.m.boundR,
        x0: r.x - reach, x1: r.x + reach, y0: r.y - reach, y1: r.y + reach,
        seaType: GM.TERRAINS[r.terrain].water === 'sea'
      };
    };
    const P = tops.map(prep), Q = kids.map(prep);
    const n = P.length;

    // Tiếp giáp: do tác giả khai báo, hoặc cạnh hình học của hai vùng chạm nhau
    const adj = new Uint8Array(n * n);
    const touching = new Set();
    const hulls = P.map(p => GM.collisionPoly(p.r));
    for (let i = 0; i < n; i++) {
      for (let j = i + 1; j < n; j++) {
        let on = GM.isLinked(P[i].r.id, P[j].r.id);
        if (Math.hypot(P[i].r.x - P[j].r.x, P[i].r.y - P[j].r.y) <= P[i].boundR + P[j].boundR + 4) {
          if (GM.sat(hulls[i], hulls[j]) || GM.gap(hulls[i], hulls[j]).dist <= 3.5) {
            touching.add(GM.key(P[i].r.id, P[j].r.id));
            on = true;
          }
        }
        if (on) adj[i * n + j] = adj[j * n + i] = 1;
      }
    }
    T.touching = touching;

    const hostArr = [];
    for (const r of st.regions) hostArr[r.id] = r.kind === 'part' ? r.hostId : r.id;

    const owner = new Int32Array(W * H);
    const dArr = new Float32Array(n);
    const freq = 0.017, seed = map.seed;
    const baseExpand = gapFill * 0.22, bridge = gapFill * 1.98;
    const seaList = map.frameOn ? P.filter(p => p.seaType) : [];
    const rowAct = [], kidAct = [];

    for (let gy = 0; gy < H; gy++) {
      const wy = minY + (gy + 0.5) * cell;
      rowAct.length = 0; kidAct.length = 0;
      for (let i = 0; i < n; i++) if (wy >= P[i].y0 && wy <= P[i].y1) rowAct.push(i);
      for (const q of Q) if (wy >= q.y0 && wy <= q.y1) kidAct.push(q);
      if (!rowAct.length && !seaList.length) continue;
      const row = gy * W;

      for (let gx = 0; gx < W; gx++) {
        const wx = minX + (gx + 0.5) * cell;
        let nx = 0, ny = 0, hasNoise = false;
        let best = -1, d1 = Infinity, rigid = -1;
        for (let a = 0; a < rowAct.length; a++) {
          const k = rowAct[a], p = P[k];
          if (wx < p.x0 || wx > p.x1) { dArr[k] = Infinity; continue; }
          if (!hasNoise) {
            nx = GM.fbm(wx * freq, wy * freq, seed);
            ny = GM.fbm(wx * freq + 17.3, wy * freq - 11.7, seed + 511);
            hasNoise = true;
          }
          const d = GM.sdf(p.sr, wx + nx * p.amp, wy + ny * p.amp);
          dArr[k] = d;
          if (p.rigid) { if (d <= 0 && rigid < 0) rigid = k; }
          else if (d < d1) { d1 = d; best = k; }
        }

        let own = -1;
        if (rigid >= 0) own = rigid;
        else if (best >= 0) {
          if (d1 <= baseExpand) own = best;
          else if (d1 <= gapFill) {
            // Khe trắng giữa hai vùng đã tiếp giáp được lấp thành biên chung
            for (let a = 0; a < rowAct.length; a++) {
              const k = rowAct[a];
              if (k === best || !adj[best * n + k]) continue;
              const dk = dArr[k];
              if (dk < Infinity && d1 + (dk > 0 ? dk : 0) <= bridge) { own = best; break; }
            }
          }
        }
        if (own < 0 && seaList.length) {
          // Biển trong khung được chia cho vùng biển gần nhất
          if (!hasNoise) {
            nx = GM.fbm(wx * freq, wy * freq, seed);
            ny = GM.fbm(wx * freq + 17.3, wy * freq - 11.7, seed + 511);
            hasNoise = true;
          }
          let bd = Infinity;
          for (let a = 0; a < seaList.length; a++) {
            const p = seaList[a];
            const d = GM.sdf(p.sr, wx + nx * 16, wy + ny * 16);
            if (d < bd) { bd = d; own = P.indexOf(p); }
          }
        }
        if (own < 0) continue;

        const p = P[own];
        let leaf = p.r.sector ? sectorPart(p, wx + nx * p.amp, wy + ny * p.amp) : p.r.id;
        for (let a = 0; a < kidAct.length; a++) {
          const q = kidAct[a];
          if (wx < q.x0 || wx > q.x1 || hostArr[leaf] !== q.r.parentId) continue;
          const qx = wx + nx * q.amp, qy = wy + ny * q.amp;
          if (GM.sdf(q.sr, qx, qy) <= 0) leaf = q.r.sector ? sectorPart(q, qx, qy) : q.r.id;
        }
        owner[row + gx] = leaf;
      }
    }

    T.ok = true; T.lowRes = lowRes;
    T.minX = minX; T.minY = minY; T.cell = cell; T.W = W; T.H = H; T.owner = owner;
    T.worldW = W * cell; T.worldH = H * cell;

    // Thống kê từng vùng lá
    const maxId = st.nextId + 1;
    const cnt = new Int32Array(maxId), x0 = new Int32Array(maxId).fill(W), x1 = new Int32Array(maxId).fill(-1);
    const y0 = new Int32Array(maxId).fill(H), y1 = new Int32Array(maxId).fill(-1);
    const sx = new Float64Array(maxId), sy = new Float64Array(maxId);
    for (let gy = 0; gy < H; gy++) {
      for (let gx = 0; gx < W; gx++) {
        const id = owner[gy * W + gx];
        if (!id) continue;
        cnt[id]++; sx[id] += gx; sy[id] += gy;
        if (gx < x0[id]) x0[id] = gx; if (gx > x1[id]) x1[id] = gx;
        if (gy < y0[id]) y0[id] = gy; if (gy > y1[id]) y1[id] = gy;
      }
    }
    const stats = new Map();
    for (let id = 1; id < maxId; id++) {
      if (!cnt[id]) continue;
      stats.set(id, {
        cells: cnt[id], x0: x0[id], x1: x1[id], y0: y0[id], y1: y1[id],
        cx: minX + (sx[id] / cnt[id] + 0.5) * cell, cy: minY + (sy[id] / cnt[id] + 0.5) * cell,
        area: cnt[id] * cell * cell
      });
    }
    T.stats = stats;

    // Đường biên và nút
    const ex = extractChains(owner, W, H, minX, minY, cell);
    const elevAt = (vx, vy) => {
      let hmin = Infinity, water = false;
      for (let oy = -1; oy <= 0; oy++) for (let ox = -1; ox <= 0; ox++) {
        const x = vx + ox, y = vy + oy;
        if (x < 0 || y < 0 || x >= W || y >= H) continue;
        const id = owner[y * W + x];
        const sf = surfaceOf(id);
        if (sf !== 'land') water = true;
        const e = sf === 'sea' ? 0 : GM.get(id).elev;
        if (e < hmin) hmin = e;
      }
      return { h: hmin === Infinity ? 0 : hmin, water };
    };
    for (const nd of ex.nodes) {
      const e = elevAt(nd.vx, nd.vy);
      nd.h = e.h; nd.water = e.water;
      nd.edge = nd.vx === 0 || nd.vy === 0 || nd.vx === W || nd.vy === H;
    }
    for (const c of ex.chains) {
      c.key = GM.key(c.a, c.b);
      c.tiny = c.closed && c.raw.length < 8;
      c.pts = GM.smoothChain(c.raw, c.closed);
      c.cum = GM.cumLength(c.pts);
      c.len = c.cum[c.cum.length - 1] || 0;
      // Phía của vùng a so với hướng đi của đường
      const m = c.pts.length >> 1;
      const pa = c.pts[Math.max(0, m - 1)], pb = c.pts[Math.min(c.pts.length - 1, m + 1)];
      const tl = Math.hypot(pb.x - pa.x, pb.y - pa.y) || 1;
      const nxm = -(pb.y - pa.y) / tl, nym = (pb.x - pa.x) / tl;
      const mid = c.pts[m];
      const probe = GM.ownerAt(mid.x + nxm * cell * 1.6, mid.y + nym * cell * 1.6);
      c.aSign = probe === c.a ? 1 : probe === c.b ? -1 : GM.ownerAt(mid.x - nxm * cell * 1.6, mid.y - nym * cell * 1.6) === c.a ? -1 : 1;
      delete c.raw;
    }
    T.chains = ex.chains;
    T.nodes = ex.nodes;

    if (!lowRes) {
      T.dist = distanceField(owner, W, H, cell);
      // Điểm sâu nhất trong mỗi vùng làm chỗ đặt nhãn
      const best = new Float32Array(maxId), bi = new Int32Array(maxId).fill(-1);
      for (let i = 0; i < owner.length; i++) {
        const id = owner[i];
        if (id && T.dist[i] > best[id]) { best[id] = T.dist[i]; bi[id] = i; }
      }
      const labels = new Map();
      for (const [id, s] of stats) {
        const r = GM.get(id);
        if (!r) continue;
        const anchor = GM.hostOf(r);
        const i = bi[id];
        const px = i >= 0 ? minX + ((i % W) + 0.5) * cell : s.cx, py = i >= 0 ? minY + (Math.floor(i / W) + 0.5) * cell : s.cy;
        s.px = px; s.py = py; s.dmax = best[id];
        labels.set(id, { dx: px - anchor.x, dy: py - anchor.y, area: s.area, dmax: best[id], cells: s.cells });
      }
      T.labels = labels;
      if (GM.updateAutoGroups()) { if (GM.onStructureChange) GM.onStructureChange(); }
      styleChains();
      T.height = buildHeight();
      GM.placePOIs();
      GM.scatterAll();
    } else {
      T.dist = null;
      T.height = null;
      styleChains();
    }
    GM.buildBorderSprites();
    GM.composeLand();
    T.buildMs = performance.now() - t0;
  };

  /*
   * Hai vùng con cùng loại địa hình chạm nhau qua biên của vùng cha tự vào cùng một nhóm.
   * Nhóm tự động giải tán khi chỉ còn một vùng.
   */
  GM.updateAutoGroups = function () {
    const st = GM.state;
    const parent = new Map();
    const find = x => { while (parent.get(x) !== x) { parent.set(x, parent.get(parent.get(x))); x = parent.get(x); } return x; };
    const isSub = r => r && (r.kind === 'part' || (r.parentId && GM.get(r.parentId)));
    for (const c of T.chains) {
      if (c.tiny || !c.a || !c.b) continue;
      const ra = GM.get(c.a), rb = GM.get(c.b);
      if (!isSub(ra) || !isSub(rb)) continue;
      if (ra.terrain !== rb.terrain || (ra.terrain2 || '') !== (rb.terrain2 || '')) continue;
      if (GM.topOf(ra) === GM.topOf(rb)) continue;
      if (!parent.has(c.a)) parent.set(c.a, c.a);
      if (!parent.has(c.b)) parent.set(c.b, c.b);
      parent.set(find(c.a), find(c.b));
    }
    const comps = new Map();
    for (const id of parent.keys()) {
      const root = find(id);
      if (!comps.has(root)) comps.set(root, []);
      comps.get(root).push(id);
    }
    const wanted = [...comps.values()].map(m => m.sort((a, b) => a - b));
    const autos = st.groups.filter(g => g.auto);
    const before = JSON.stringify(autos.map(g => [g.id, g.members]));
    const used = new Set();
    for (const members of wanted) {
      let pick = null, bestOverlap = 0;
      for (const g of autos) {
        if (used.has(g.id)) continue;
        const ov = g.members.filter(m => members.includes(m)).length;
        if (ov > bestOverlap) { bestOverlap = ov; pick = g; }
      }
      if (!pick) {
        const label = GM.TERRAINS[GM.get(members[0]).terrain].label;
        pick = GM.createGroup('Dải ' + label.toLowerCase() + ' liên vùng', null, true);
      }
      pick.members = members;
      used.add(pick.id);
    }
    for (const g of autos) if (!used.has(g.id)) GM.deleteGroup(g.id);
    const after = JSON.stringify(st.groups.filter(g => g.auto).map(g => [g.id, g.members]));
    return before !== after;
  };

  /*
   * Lớp công trình đọc lớp độ cao và lãnh thổ: cảng bám bờ nước, pháo đài và tháp canh
   * lên chỗ cao nhất, mỏ tìm sườn núi, còn lại nằm ở chỗ rộng rãi nhất của vùng.
   */
  GM.placePOIs = function () {
    const { W, owner, cell, minX, minY } = T;
    const out = new Map();
    for (const r of GM.state.regions) {
      if (r.poi === 'none' || !r.poi) continue;
      let leafId = r.id;
      if (r.kind === 'shape' && r.sector) leafId = r.sector.slots[0];
      const s = T.stats.get(leafId);
      if (!s || s.px === undefined) continue;
      let bx = s.px, by = s.py;
      const want = r.poi === 'port' ? 'coast' : (r.poi === 'fortress' || r.poi === 'tower' || r.poi === 'mine') ? 'high' : '';
      if (want) {
        let bestScore = -Infinity;
        for (let gy = s.y0; gy <= s.y1; gy++) {
          for (let gx = s.x0; gx <= s.x1; gx++) {
            const i = gy * W + gx;
            if (owner[i] !== leafId) continue;
            const d = T.dist[i];
            let score;
            if (want === 'coast') {
              if (d > cell * 4 || d < cell * 1.2) continue;
              const near = [i - 3, i + 3, i - 3 * W, i + 3 * W].some(j => j >= 0 && j < owner.length && surfaceOf(owner[j]) !== 'land');
              if (!near) continue;
              score = -Math.hypot(minX + gx * cell - s.px, minY + gy * cell - s.py);
            } else {
              if (d < cell * 3) continue;
              score = T.height[i] + Math.min(d, 20) * 4;
            }
            if (score > bestScore) { bestScore = score; bx = minX + (gx + 0.5) * cell; by = minY + (gy + 0.5) * cell; }
          }
        }
      }
      const anchor = GM.hostOf(r);
      const gi = Math.floor((by - minY) / cell) * W + Math.floor((bx - minX) / cell);
      out.set(r.id, { dx: bx - anchor.x, dy: by - anchor.y, h: T.height[gi] || r.elev });
    }
    T.poi = out;
  };
})();
