'use strict';
/*
 * Lớp môi trường: rải họa tiết trong từng vùng theo phân bố mật độ, họa tiết dọc đường biên,
 * và ghép nền đất từ các ô nền trong repo.
 */
(function () {
  const GM = window.GM;
  const T = GM.T;

  // Ngưỡng mật độ tại chỗ để được dùng bậc họa tiết 1..4
  const TIER_MIN = [0, 0.34, 0.58, 0.8];

  // Trường khoảng cách tới biên chung với các vùng đích, tính trong hộp bao của vùng
  function towardField(id, s, targets) {
    const { W, owner } = T;
    const bw = s.x1 - s.x0 + 1, bh = s.y1 - s.y0 + 1;
    const f = new Float32Array(bw * bh).fill(1e9);
    const want = new Set();
    for (const t of targets) { if (t === 0) want.add(0); else GM.family(t, want); }
    let any = false;
    for (let y = 0; y < bh; y++) {
      for (let x = 0; x < bw; x++) {
        const gx = s.x0 + x, gy = s.y0 + y, i = gy * W + gx;
        if (owner[i] !== id) continue;
        const hit = (gx > 0 && want.has(owner[i - 1])) || (gx < W - 1 && want.has(owner[i + 1])) ||
          (gy > 0 && want.has(owner[i - W])) || (gy < T.H - 1 && want.has(owner[i + W]));
        if (hit) { f[y * bw + x] = 0; any = true; }
      }
    }
    if (!any) return null;
    GM.chamfer(f, bw, bh);
    let max = 0;
    for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++) {
      if (owner[(s.y0 + y) * W + s.x0 + x] === id && f[y * bw + x] > max) max = f[y * bw + x];
    }
    return { f, bw, max: max || 1 };
  }

  /*
   * Rải họa tiết cho một vùng lá. Mật độ tại chỗ = mật độ của vùng nhân với hệ số phân bố:
   * tản đều, dồn về trung tâm, dồn ra biên, hoặc dồn về biên chung với các vùng đã chọn.
   * `reach` là tầm phủ, `soft` là miền chuyển tiếp: 0 thì dừng gấp, 100 thì thưa dần đều.
   */
  function scatterRegion(id, s, out) {
    const r = GM.get(id);
    if (!r || s.dmax === undefined) return;
    const anchor = GM.hostOf(r);
    const dist = r.dist;
    const dens = dist.density / 100;
    if (dens < 0.02) return;
    const decor = GM.resolveDecor(r, GM.state.map.snowline).decor;
    const { W, H, owner, cell, minX, minY } = T;

    let toward = null;
    if (dist.mode === 'toward' && dist.targets.length) toward = towardField(id, s, dist.targets);
    const reach = Math.max(0.02, dist.reach / 100), inner = reach * (1 - dist.soft / 100);
    const factor = i => {
      let u;
      if (dist.mode === 'center') u = 1 - T.dist[i] / (s.dmax || 1);
      else if (dist.mode === 'edge') u = T.dist[i] / (s.dmax || 1);
      else if (toward) {
        const gx = i % W, gy = (i - gx) / W;
        u = toward.f[(gy - s.y0) * toward.bw + (gx - s.x0)] / toward.max;
      } else return 1;
      if (u <= inner) return 1;
      if (u >= reach) return 0;
      const t = 1 - (u - inner) / (reach - inner);
      return t * t * (3 - 2 * t);
    };

    const placed = [];
    const wx0 = minX + s.x0 * cell, wx1 = minX + (s.x1 + 1) * cell;
    const wy0 = minY + s.y0 * cell, wy1 = minY + (s.y1 + 1) * cell;
    const maxTier = dist.tier4 ? 4 : 3;
    for (let k = maxTier; k >= 1; k--) {
      const list = decor.tiers[k - 1];
      if (!list || !list.length) continue;
      const size = decor.sizes[k - 1];
      const step = size * 0.92, rowH = step * 0.86;
      const i0 = Math.floor((wx0 - anchor.x) / step) - 1, i1 = Math.ceil((wx1 - anchor.x) / step) + 1;
      const j0 = Math.floor((wy0 - anchor.y) / rowH) - 1, j1 = Math.ceil((wy1 - anchor.y) / rowH) + 1;
      const margin = size * (k === 1 ? 0.3 : 0.4);
      for (let j = j0; j <= j1; j++) {
        for (let i = i0; i <= i1; i++) {
          const salt = id * 31 + k;
          const lx = (i + (j & 1 ? 0.5 : 0)) * step + (GM.rand2(i, j, salt) - 0.5) * step * 0.7;
          const ly = j * rowH + (GM.rand2(i, j, salt + 7) - 0.5) * rowH * 0.7;
          const wx = anchor.x + lx, wy = anchor.y + ly;
          const gx = Math.floor((wx - minX) / cell), gy = Math.floor((wy - minY) / cell);
          if (gx < 0 || gy < 0 || gx >= W || gy >= H) continue;
          const gi = gy * W + gx;
          if (owner[gi] !== id || T.dist[gi] < margin) continue;
          const p = dens * factor(gi);
          if (p < TIER_MIN[k - 1] || p < 0.02) continue;
          const chance = k === 1 ? p : Math.min(1, ((p - TIER_MIN[k - 1]) / (1 - TIER_MIN[k - 1])) * 1.4 + 0.35);
          if (GM.rand2(i, j, salt + 101) > chance) continue;
          let free = true;
          for (let q = 0; q < placed.length; q++) {
            const o = placed[q];
            const need = (size + o.size) * 0.4;
            const ddx = o.lx - lx, ddy = (o.ly - ly) * 1.25;
            if (ddx * ddx + ddy * ddy < need * need) { free = false; break; }
          }
          if (!free) continue;
          const key = list[Math.floor(GM.rand2(i, j, salt + 55) * list.length) % list.length];
          placed.push({ lx, ly, size });
          out.push({ ax: anchor.id, dx: lx, dy: ly, key, size, flip: GM.rand2(i, j, salt + 3) < 0.5, tier: k });
          if (placed.length > 420) return;
        }
      }
    }
  }

  GM.scatterAll = function () {
    const out = [];
    for (const [id, s] of T.stats) scatterRegion(id, s, out);
    T.regionSprites = out;
  };

  // ---------- Họa tiết dọc đường biên ----------

  function mountainSet(c) {
    const ra = GM.get(c.a), rb = GM.get(c.b);
    const snow = GM.state.map.snowline;
    const ts = [ra && ra.terrain, rb && rb.terrain];
    if (Math.max(ra ? ra.elev : 0, rb ? rb.elev : 0) >= snow || ts.includes('tundra')) return GM.DECOR.snowmount;
    if (ts.includes('volcanic')) return GM.DECOR.volcano;
    if (ts.every(t => t === 'desert' || t === 'plateau' || t === 'steppe')) return GM.DECOR.desertmount;
    if (ts.some(t => t === 'forest' || t === 'conifer' || t === 'jungle' || t === 'bamboo')) return GM.DECOR.forestmount;
    return GM.DECOR.mountain;
  }

  const hostId = id => { const r = GM.get(id); return r ? GM.hostOf(r).id : 0; };

  /*
   * Dãy núi là một loại đường biên. Ở cấp cha nó là một hàng đỉnh núi chạy theo đường;
   * ở cấp con (xem chi tiết) nó thành một dải có bề rộng với các hàng núi nhỏ hai bên.
   */
  function mountainRow(c, out) {
    const set = mountainSet(c);
    const lvl = c.level;
    const tier = lvl === 1 ? 3 : lvl === 2 ? 2 : 1;        // chỉ số bậc chính (0..3)
    const anchorId = hostId(c.a || c.b);
    const anchor = GM.get(anchorId);
    if (!anchor) return;
    const salt = c.a * 131 + c.b * 17;
    const row = (tierIdx, lateral, band, phase) => {
      const size = set.sizes[tierIdx];
      const spacing = size * 0.6;
      const count = Math.max(1, Math.floor(c.len / spacing));
      for (let i = 0; i < count; i++) {
        const d = ((i + 0.5 + phase) / count) * c.len;
        if (d > c.len) continue;
        const pt = GM.pointAlong(c.pts, c.cum, d);
        const jitter = (GM.rand2(i, tierIdx, salt + (band ? 9 : 0)) - 0.5) * size * 0.2;
        const off = lateral + jitter;
        const x = pt.x - pt.ty * off, y = pt.y + pt.tx * off + size * 0.16;
        const useBig = tierIdx < 3 && GM.rand2(i, 5, salt) < 0.3;
        const list = set.tiers[useBig ? tierIdx + 1 : tierIdx];
        const key = list[Math.floor(GM.rand2(i, 2, salt + lateral) * list.length) % list.length];
        out.push({ ax: anchorId, dx: x - anchor.x, dy: y - anchor.y, key, size: useBig ? set.sizes[tierIdx + 1] * 0.9 : size, flip: GM.rand2(i, 3, salt) < 0.5, tier: tierIdx + 1, line: true, band });
      }
    };
    row(tier, 0, false, 0);
    const bandW = [26, 18, 11][lvl - 1];
    const side = Math.max(0, tier - 1);
    row(side, bandW, true, 0.33);
    row(side, -bandW, true, 0.66);
  }

  /*
   * Địa hình ven biên đặt riêng cho mỗi phía và phủ 0 đến 100% chiều dài đường biên,
   * tính từ giữa đường ra hai đầu.
   */
  function sideDecor(c, id, cfg, out) {
    const set = GM.DECOR[cfg.decor];
    if (!set || cfg.cover <= 0 || !id) return;
    const anchorId = hostId(id);
    const anchor = GM.get(anchorId);
    if (!anchor) return;
    const sgn = id === c.a ? c.aSign : -c.aSign;
    const covered = (c.len * Math.min(100, cfg.cover)) / 100;
    const start = (c.len - covered) / 2;
    const size = set.sizes[0], spacing = size * 0.72;
    const inset = c.type === 'river' || c.type === 'chasm' ? 6 : c.type === 'mountain' ? 20 : 3;
    const salt = id * 53 + c.a * 7 + c.b;
    for (let d = start + spacing / 2, i = 0; d < start + covered; d += spacing, i++) {
      const pt = GM.pointAlong(c.pts, c.cum, d);
      const big = GM.rand2(i, 1, salt) < 0.28;
      const sz = big ? set.sizes[1] : size;
      const off = (inset + sz * 0.42 + GM.rand2(i, 2, salt) * 3) * sgn;
      const x = pt.x - pt.ty * off, y = pt.y + pt.tx * off;
      if (GM.ownerAt(x, y) !== id) continue;
      const list = set.tiers[big ? 1 : 0];
      const key = list[Math.floor(GM.rand2(i, 4, salt) * list.length) % list.length];
      out.push({ ax: anchorId, dx: x - anchor.x, dy: y - anchor.y + sz * 0.1, key, size: sz, flip: GM.rand2(i, 3, salt) < 0.5, tier: big ? 2 : 1, side: true });
    }
  }

  GM.buildBorderSprites = function () {
    const out = [];
    for (const c of T.chains) {
      if (c.tiny || c.len < 6) continue;
      if (c.type === 'mountain') mountainRow(c, out);
      const bd = GM.state.borders[c.key];
      if (bd && bd.sides) for (const k of Object.keys(bd.sides)) sideDecor(c, Number(k), bd.sides[k], out);
    }
    T.borderSprites = out;
    // Vẽ từ trên xuống dưới để vật ở gần che vật ở xa
    const all = T.regionSprites.concat(out);
    for (const sp of all) { const a = GM.get(sp.ax); sp.sortY = (a ? a.y : 0) + sp.dy; }
    all.sort((p, q) => p.sortY - q.sortY);
    T.allSprites = all;
  };

  // ---------- Ghép nền đất ----------

  const mask = document.createElement('canvas');
  const tmp = document.createElement('canvas');

  const HYPSO = [
    [0, 126, 176, 105], [300, 190, 212, 132], [800, 232, 214, 140], [1500, 206, 164, 106],
    [2500, 160, 122, 88], [3500, 214, 206, 200], [5200, 255, 255, 255]
  ];
  function hypso(h) {
    for (let i = 1; i < HYPSO.length; i++) {
      if (h <= HYPSO[i][0]) {
        const a = HYPSO[i - 1], b = HYPSO[i], t = (h - a[0]) / (b[0] - a[0]);
        return [a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t];
      }
    }
    return [255, 255, 255];
  }
  GM.hypso = hypso;

  /*
   * Mỗi ô nền dùng trên bản đồ được cắt theo mặt nạ của các vùng dùng nó rồi cộng dồn lại.
   * Mép mặt nạ được phóng mịn nên hai nền kề nhau hòa vào nhau thay vì cắt răng cưa.
   */
  GM.composeLand = function () {
    T.needCompose = false;
    T.texMissing = false;
    if (!T.ok) return;
    const { W, H, owner, cell } = T;
    const view = GM.state.view;
    const up = T.lowRes ? 1 : 2;
    const land = T.land;
    land.width = W * up; land.height = H * up;
    mask.width = W; mask.height = H;
    tmp.width = W * up; tmp.height = H * up;
    const lctx = land.getContext('2d'), mctx = mask.getContext('2d'), tctx = tmp.getContext('2d');

    const texOf = [], tintOf = [], waterOf = [];
    for (const r of GM.state.regions) {
      const t = GM.TERRAINS[r.terrain];
      texOf[r.id] = t.tex;
      tintOf[r.id] = r.color ? GM.hexToRgb(r.color) : null;
      waterOf[r.id] = !!t.water;
    }
    const masks = new Map();
    for (let i = 0; i < owner.length; i++) {
      const id = owner[i];
      if (!id) continue;
      const key = texOf[id];
      let img = masks.get(key);
      if (!img) { img = mctx.createImageData(W, H); masks.set(key, img); }
      img.data[i * 4 + 3] = 255;
    }

    lctx.clearRect(0, 0, land.width, land.height);
    const k = (GM.TEX_WORLD / 1024) * (up / cell);
    for (const [key, img] of masks) {
      mctx.putImageData(img, 0, 0);
      tctx.globalCompositeOperation = 'source-over';
      tctx.clearRect(0, 0, tmp.width, tmp.height);
      tctx.imageSmoothingEnabled = true;
      tctx.drawImage(mask, 0, 0, tmp.width, tmp.height);
      tctx.globalCompositeOperation = 'source-in';
      const tex = GM.texture(key);
      if (tex) {
        const pat = tctx.createPattern(tex.canvas, 'repeat');
        // Neo ô nền vào tọa độ bản đồ để nền không trôi khi khung lưới đổi
        pat.setTransform(new DOMMatrix().translateSelf((-T.minX * up) / cell, (-T.minY * up) / cell).scaleSelf(k));
        tctx.fillStyle = pat;
      } else {
        const terr = Object.values(GM.TERRAINS).find(t => t.tex === key);
        tctx.fillStyle = terr ? terr.color : '#b9d796';
        T.texMissing = true;
      }
      tctx.fillRect(0, 0, tmp.width, tmp.height);
      lctx.globalCompositeOperation = 'lighter';
      lctx.drawImage(tmp, 0, 0);
    }

    // Lớp màu: màu riêng của vùng, hoặc màu theo độ cao khi bật chế độ xem độ cao
    const over = mctx.createImageData(W, H);
    const od = over.data;
    let anyOver = false;
    const elevOf = [];
    for (const r of GM.state.regions) elevOf[r.id] = r.elev;
    for (let i = 0; i < owner.length; i++) {
      const id = owner[i];
      if (!id) continue;
      const p = i * 4;
      if (view.elevation && !waterOf[id]) {
        const c = hypso(T.height ? T.height[i] : elevOf[id]);
        od[p] = c[0]; od[p + 1] = c[1]; od[p + 2] = c[2]; od[p + 3] = 205;
        anyOver = true;
      } else if (tintOf[id]) {
        const c = tintOf[id];
        od[p] = c.r; od[p + 1] = c.g; od[p + 2] = c.b; od[p + 3] = 96;
        anyOver = true;
      }
    }
    lctx.globalCompositeOperation = 'source-atop';
    lctx.imageSmoothingEnabled = true;
    if (anyOver) {
      mctx.putImageData(over, 0, 0);
      lctx.drawImage(mask, 0, 0, land.width, land.height);
    }

    // Bóng địa hình từ trường độ cao, nguồn sáng ở tây bắc
    if (view.shade && T.height) {
      const sh = mctx.createImageData(W, H);
      const sd = sh.data, h = T.height;
      const scale = 1 / (cell * 75);
      for (let gy = 1; gy < H - 1; gy++) {
        for (let gx = 1; gx < W - 1; gx++) {
          const i = gy * W + gx, id = owner[i];
          if (!id || waterOf[id]) continue;
          const lit = GM.clamp(((h[i + 1] - h[i - 1]) + (h[i + W] - h[i - W])) * scale, -1, 1);
          const p = i * 4;
          if (lit > 0) { sd[p] = sd[p + 1] = sd[p + 2] = 255; sd[p + 3] = lit * 60; }
          else { sd[p] = 70; sd[p + 1] = 52; sd[p + 2] = 36; sd[p + 3] = -lit * 70; }
        }
      }
      mctx.putImageData(sh, 0, 0);
      lctx.drawImage(mask, 0, 0, land.width, land.height);
    }
    lctx.globalCompositeOperation = 'source-over';
  };
})();
