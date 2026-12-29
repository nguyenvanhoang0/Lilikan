'use strict';
/*
 * Hình học: số đo hình bảo toàn diện tích, khoảng cách có dấu (SDF), va chạm SAT, nhiễu, làm mượt.
 */
(function () {
  const GM = window.GM;

  // Một đơn vị diện tích trên thanh trượt ứng với bấy nhiêu đơn vị bản đồ vuông
  GM.AREA_SCALE = 90;

  GM.clamp = (v, a, b) => (v < a ? a : v > b ? b : v);

  // Băm số nguyên thành số thực 0..1, dùng cho mọi chỗ cần ngẫu nhiên lặp lại được
  GM.rand = function (n) {
    let x = Math.imul(n ^ 0x9e3779b9, 0x85ebca6b);
    x = Math.imul(x ^ (x >>> 13), 0xc2b2ae35);
    return ((x ^ (x >>> 16)) >>> 0) / 4294967296;
  };
  GM.rand2 = (a, b, c) => GM.rand(Math.imul(a | 0, 374761393) ^ Math.imul(b | 0, 668265263) ^ Math.imul((c | 0) + 1, 1442695041));

  function hash2D(ix, iy, seed) {
    let n = Math.imul(ix, 374761393) + Math.imul(iy, 668265263) + Math.imul(seed, 1442695041);
    n = Math.imul(n ^ (n >>> 13), 1274126177);
    return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
  }

  function valueNoise(x, y, seed) {
    const ix = Math.floor(x), iy = Math.floor(y);
    const fx = x - ix, fy = y - iy;
    const ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy);
    const a = hash2D(ix, iy, seed), b = hash2D(ix + 1, iy, seed);
    const c = hash2D(ix, iy + 1, seed), d = hash2D(ix + 1, iy + 1, seed);
    const top = a + (b - a) * ux;
    return top + (c + (d - c) * ux - top) * uy;
  }

  // Nhiễu phân dạng trong khoảng xấp xỉ -1..1
  GM.fbm = function (x, y, seed) {
    let val = 0, amp = 0.55, freq = 1;
    for (let i = 0; i < 3; i++) {
      val += amp * (valueNoise(x * freq, y * freq, seed + i * 97) * 2 - 1);
      freq *= 2.05;
      amp *= 0.48;
    }
    return val;
  };

  GM.polyArea = function (pts) {
    let a = 0;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i, i++) a += pts[j].x * pts[i].y - pts[i].x * pts[j].y;
    return Math.abs(a) / 2;
  };

  GM.polyLength = function (pts, closed) {
    let len = 0;
    for (let i = 1; i < pts.length; i++) len += Math.hypot(pts[i].x - pts[i - 1].x, pts[i].y - pts[i - 1].y);
    if (closed && pts.length > 2) len += Math.hypot(pts[0].x - pts[pts.length - 1].x, pts[0].y - pts[pts.length - 1].y);
    return len;
  };

  // Đỉnh đa giác đều trên đường tròn đơn vị
  GM.regularVerts = function (n) {
    const out = [];
    const start = -Math.PI / 2 + (n % 2 === 0 ? Math.PI / n : 0);
    for (let i = 0; i < n; i++) {
      const a = start + (i * 2 * Math.PI) / n;
      out.push({ x: Math.cos(a), y: Math.sin(a) });
    }
    return out;
  };

  // Đỉnh đơn vị của vùng đa giác: tác giả đã kéo đỉnh thì dùng bộ đỉnh riêng
  GM.unitVerts = function (r) {
    const n = GM.clamp(r.sides || 6, 3, 12);
    if (r.verts && r.verts.length === n) return r.verts;
    return GM.regularVerts(n);
  };

  /*
   * Số đo của hình. Diện tích luôn bằng `area`, đổi dạng hay tỉ lệ dẹt không làm vùng to nhỏ đi.
   * Khi đang kéo đỉnh, `_dragR` giữ nguyên bán kính để các đỉnh khác không trượt theo.
   */
  GM.metrics = function (r) {
    const A = Math.max(10, r.area) * GM.AREA_SCALE;
    const k = r.shape === 'circle' ? 1 : GM.clamp(r.aspect || 1, 0.25, 4);
    if (r.shape === 'circle') {
      const radius = Math.sqrt(A / Math.PI);
      return { rx: radius, ry: radius, boundR: radius };
    }
    if (r.shape === 'ellipse') {
      const ry = Math.sqrt(A / (Math.PI * k));
      return { rx: ry * k, ry, boundR: Math.max(ry * k, ry) };
    }
    if (r.shape === 'rect') {
      const hgt = Math.sqrt(A / k), w = hgt * k;
      return { hx: w / 2, hy: hgt / 2, boundR: Math.hypot(w / 2, hgt / 2) };
    }
    const uv = GM.unitVerts(r);
    const R = r._dragR || Math.sqrt(A / Math.max(1e-6, GM.polyArea(uv)));
    const sx = Math.sqrt(k), sy = 1 / sx;
    const verts = uv.map(p => ({ x: p.x * R * sx, y: p.y * R * sy }));
    let boundR = 0;
    for (const v of verts) boundR = Math.max(boundR, Math.hypot(v.x, v.y));
    return { R, sx, sy, verts, boundR };
  };

  // Đường bao của hình trong tọa độ bản đồ
  GM.worldPoly = function (r, segs) {
    const m = GM.metrics(r);
    const rad = ((r.rotation || 0) * Math.PI) / 180;
    const cos = Math.cos(rad), sin = Math.sin(rad);
    const pts = [];
    const push = (lx, ly) => pts.push({ x: r.x + lx * cos - ly * sin, y: r.y + lx * sin + ly * cos });
    if (r.shape === 'rect') {
      push(-m.hx, -m.hy); push(m.hx, -m.hy); push(m.hx, m.hy); push(-m.hx, m.hy);
    } else if (r.shape === 'polygon') {
      for (const v of m.verts) push(v.x, v.y);
    } else {
      const n = segs || 20;
      for (let i = 0; i < n; i++) {
        const a = (i * 2 * Math.PI) / n;
        push(Math.cos(a) * m.rx, Math.sin(a) * m.ry);
      }
    }
    return pts;
  };

  // Bao lồi (đa giác đã kéo đỉnh có thể lõm; va chạm SAT cần hình lồi)
  GM.hull = function (points) {
    if (points.length < 4) return points;
    const p = points.slice().sort((a, b) => a.x - b.x || a.y - b.y);
    const cross = (o, a, b) => (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    const lower = [];
    for (const q of p) {
      while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], q) <= 0) lower.pop();
      lower.push(q);
    }
    const upper = [];
    for (let i = p.length - 1; i >= 0; i--) {
      const q = p[i];
      while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], q) <= 0) upper.pop();
      upper.push(q);
    }
    lower.pop(); upper.pop();
    return lower.concat(upper);
  };

  GM.collisionPoly = r => (r.shape === 'polygon' && r.verts ? GM.hull(GM.worldPoly(r)) : GM.worldPoly(r, 14));

  // Chuẩn bị dữ liệu tính khoảng cách có dấu cho một vùng
  GM.prepSDF = function (r) {
    const m = GM.metrics(r);
    const rad = ((r.rotation || 0) * Math.PI) / 180;
    return { x: r.x, y: r.y, shape: r.shape, cos: Math.cos(-rad), sin: Math.sin(-rad), m, verts: m.verts || null };
  };

  // Khoảng cách có dấu từ điểm tới biên hình: âm là ở trong
  GM.sdf = function (sr, wx, wy) {
    const dx = wx - sr.x, dy = wy - sr.y;
    const lx = dx * sr.cos - dy * sr.sin;
    const ly = dx * sr.sin + dy * sr.cos;
    const m = sr.m;
    if (sr.shape === 'circle') return Math.hypot(dx, dy) - m.rx;
    if (sr.shape === 'ellipse') {
      const k0 = Math.hypot(lx / m.rx, ly / m.ry);
      if (k0 < 1e-6) return -Math.min(m.rx, m.ry);
      const k1 = Math.hypot(lx / (m.rx * m.rx), ly / (m.ry * m.ry));
      return (k0 * (k0 - 1)) / k1;
    }
    if (sr.shape === 'rect') {
      const qx = Math.abs(lx) - m.hx, qy = Math.abs(ly) - m.hy;
      return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0);
    }
    const v = sr.verts, n = v.length;
    let dSq = (lx - v[0].x) ** 2 + (ly - v[0].y) ** 2;
    let sgn = 1;
    for (let i = 0, j = n - 1; i < n; j = i, i++) {
      const ex = v[j].x - v[i].x, ey = v[j].y - v[i].y;
      const px = lx - v[i].x, py = ly - v[i].y;
      const t = GM.clamp((px * ex + py * ey) / (ex * ex + ey * ey || 1e-9), 0, 1);
      const bx = px - ex * t, by = py - ey * t;
      const cur = bx * bx + by * by;
      if (cur < dSq) dSq = cur;
      const c1 = ly >= v[i].y, c2 = ly < v[j].y, c3 = ex * py > ey * px;
      if ((c1 && c2 && c3) || (!c1 && !c2 && !c3)) sgn = -sgn;
    }
    return sgn * Math.sqrt(dSq);
  };

  // Va chạm hai đa giác lồi theo trục phân cách; trả về hướng và độ lún nhỏ nhất
  GM.sat = function (polyA, polyB) {
    let minOverlap = Infinity, axisX = 0, axisY = 0;
    const test = poly => {
      for (let i = 0; i < poly.length; i++) {
        const p1 = poly[i], p2 = poly[(i + 1) % poly.length];
        let nx = -(p2.y - p1.y), ny = p2.x - p1.x;
        const d = Math.hypot(nx, ny);
        if (d < 1e-6) continue;
        nx /= d; ny /= d;
        let minA = Infinity, maxA = -Infinity, minB = Infinity, maxB = -Infinity;
        for (const q of polyA) { const pr = q.x * nx + q.y * ny; if (pr < minA) minA = pr; if (pr > maxA) maxA = pr; }
        for (const q of polyB) { const pr = q.x * nx + q.y * ny; if (pr < minB) minB = pr; if (pr > maxB) maxB = pr; }
        const overlap = Math.min(maxA, maxB) - Math.max(minA, minB);
        if (overlap <= 0) return false;
        if (overlap < minOverlap) { minOverlap = overlap; axisX = nx; axisY = ny; }
      }
      return true;
    };
    if (!test(polyA) || !test(polyB)) return null;
    let cxA = 0, cyA = 0, cxB = 0, cyB = 0;
    for (const p of polyA) { cxA += p.x; cyA += p.y; }
    for (const p of polyB) { cxB += p.x; cyB += p.y; }
    if ((cxA / polyA.length - cxB / polyB.length) * axisX + (cyA / polyA.length - cyB / polyB.length) * axisY < 0) {
      axisX = -axisX; axisY = -axisY;
    }
    return { x: axisX, y: axisY, overlap: minOverlap };
  };

  function closestOnSeg(px, py, ax, ay, bx, by) {
    const abx = bx - ax, aby = by - ay;
    const l2 = abx * abx + aby * aby;
    const t = l2 > 1e-8 ? GM.clamp(((px - ax) * abx + (py - ay) * aby) / l2, 0, 1) : 0;
    const cx = ax + t * abx, cy = ay + t * aby;
    return { x: cx, y: cy, d2: (px - cx) ** 2 + (py - cy) ** 2, t };
  }
  GM.closestOnSeg = closestOnSeg;

  // Khe hở giữa hai đa giác không chồng nhau: khoảng cách và hướng từ A sang B
  GM.gap = function (polyA, polyB) {
    let best = Infinity, ax = 0, ay = 0, bx = 0, by = 0;
    for (const p of polyA) {
      for (let j = 0; j < polyB.length; j++) {
        const b1 = polyB[j], b2 = polyB[(j + 1) % polyB.length];
        const c = closestOnSeg(p.x, p.y, b1.x, b1.y, b2.x, b2.y);
        if (c.d2 < best) { best = c.d2; ax = p.x; ay = p.y; bx = c.x; by = c.y; }
      }
    }
    for (const p of polyB) {
      for (let j = 0; j < polyA.length; j++) {
        const a1 = polyA[j], a2 = polyA[(j + 1) % polyA.length];
        const c = closestOnSeg(p.x, p.y, a1.x, a1.y, a2.x, a2.y);
        if (c.d2 < best) { best = c.d2; ax = c.x; ay = c.y; bx = p.x; by = p.y; }
      }
    }
    const dist = Math.sqrt(best);
    if (dist < 1e-5) return { dist: 0, dx: 0, dy: 0 };
    return { dist, dx: (bx - ax) / dist, dy: (by - ay) / dist };
  };

  GM.pointInPoly = function (px, py, poly) {
    let inside = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i, i++) {
      const a = poly[i], b = poly[j];
      if ((a.y > py) !== (b.y > py) && px < ((b.x - a.x) * (py - a.y)) / (b.y - a.y) + a.x) inside = !inside;
    }
    return inside;
  };

  // Khoảng cách từ điểm tới đường gấp khúc
  GM.distToPolyline = function (px, py, pts, closed) {
    let best = Infinity;
    const n = pts.length;
    for (let i = 0; i < (closed ? n : n - 1); i++) {
      const a = pts[i], b = pts[(i + 1) % n];
      const c = closestOnSeg(px, py, a.x, a.y, b.x, b.y);
      if (c.d2 < best) best = c.d2;
    }
    return Math.sqrt(best);
  };

  /*
   * Làm mượt đường biên lấy từ lưới: trung bình lân cận để xóa bậc thang, bỏ bớt điểm,
   * rồi cắt góc Chaikin. Hai đầu mút đứng yên để các đường gặp nhau đúng một điểm ở ngã ba.
   */
  GM.smoothChain = function (pts, closed) {
    const n = pts.length;
    if (n < 4) return pts;
    let cur = pts;
    for (let it = 0; it < 3; it++) {
      const next = new Array(n);
      for (let i = 0; i < n; i++) {
        if (!closed && (i === 0 || i === n - 1)) { next[i] = cur[i]; continue; }
        const a = cur[(i - 1 + n) % n], b = cur[i], c = cur[(i + 1) % n];
        next[i] = { x: (a.x + b.x * 2 + c.x) / 4, y: (a.y + b.y * 2 + c.y) / 4 };
      }
      cur = next;
    }
    const thin = [];
    const stride = n > 40 ? 3 : 2;
    for (let i = 0; i < n; i++) if (i % stride === 0 || (!closed && i === n - 1)) thin.push(cur[i]);
    if (thin.length < 3) return thin;
    const out = [];
    const m = thin.length;
    if (!closed) out.push(thin[0]);
    for (let i = 0; i < (closed ? m : m - 1); i++) {
      const p0 = thin[i], p1 = thin[(i + 1) % m];
      out.push({ x: p0.x * 0.75 + p1.x * 0.25, y: p0.y * 0.75 + p1.y * 0.25 });
      out.push({ x: p0.x * 0.25 + p1.x * 0.75, y: p0.y * 0.25 + p1.y * 0.75 });
    }
    if (!closed) out.push(thin[m - 1]);
    return out;
  };

  // Điểm và hướng tại quãng đường `dist` tính từ đầu đường gấp khúc
  GM.pointAlong = function (pts, cum, dist) {
    let lo = 0, hi = cum.length - 1;
    while (lo < hi - 1) {
      const mid = (lo + hi) >> 1;
      if (cum[mid] <= dist) lo = mid; else hi = mid;
    }
    const a = pts[lo], b = pts[Math.min(lo + 1, pts.length - 1)];
    const seg = cum[lo + 1] - cum[lo] || 1;
    const t = GM.clamp((dist - cum[lo]) / seg, 0, 1);
    const tx = b.x - a.x, ty = b.y - a.y;
    const l = Math.hypot(tx, ty) || 1;
    return { x: a.x + tx * t, y: a.y + ty * t, tx: tx / l, ty: ty / l };
  };

  GM.cumLength = function (pts) {
    const cum = new Float32Array(pts.length);
    for (let i = 1; i < pts.length; i++) cum[i] = cum[i - 1] + Math.hypot(pts[i].x - pts[i - 1].x, pts[i].y - pts[i - 1].y);
    return cum;
  };

  GM.hexToRgb = function (hex) {
    const c = (hex || '#94a3b8').replace('#', '');
    const n = parseInt(c.length === 3 ? c.split('').map(ch => ch + ch).join('') : c, 16);
    return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  };
})();
