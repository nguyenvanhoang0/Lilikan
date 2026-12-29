'use strict';
/*
 * Xếp chỗ: vị trí mỗi vùng được tính từ các tiếp giáp đã khai báo.
 * Hình của hai vùng cùng cấp không được đè lên nhau. Vùng lồng được nằm trên vùng cha
 * nhưng không được ra ngoài cha.
 */
(function () {
  const GM = window.GM;

  GM.frameRect = function () {
    const m = GM.state.map;
    const w = m.frameW / m.kmPerUnit, h = m.frameH / m.kmPerUnit;
    return { x: -w / 2, y: -h / 2, w, h };
  };

  // Một bước mô phỏng. Trả về quãng dịch chuyển lớn nhất của một vùng trong bước này.
  GM.stepPhysics = function (dragId) {
    const st = GM.state, ph = st.physics;
    const shapes = GM.shapes();
    if (!shapes.length) return 0;

    const polys = new Map(), forces = new Map();
    for (const r of shapes) {
      polys.set(r.id, GM.collisionPoly(r));
      forces.set(r.id, { fx: 0, fy: 0 });
    }
    const tops = shapes.filter(r => !r.parentId || !GM.get(r.parentId));
    const kids = shapes.filter(r => r.parentId && GM.get(r.parentId));

    let comX = 0, comY = 0, hasPinned = false;
    for (const r of tops) { comX += r.x; comY += r.y; if (r.pinned) hasPinned = true; }
    comX /= tops.length || 1; comY /= tops.length || 1;

    // Lực bố cục tổng thể
    const macro = ph.macro;
    const center = (ph.centerPull / 100) * 0.03;
    for (const r of tops) {
      const f = forces.get(r.id);
      const rx = r.x - comX, ry = r.y - comY;
      if (macro === 'compact') {
        const k = Math.max(0.015, center * 1.45);
        f.fx -= rx * k; f.fy -= ry * k;
      } else if (center > 0.0001) {
        f.fx -= rx * center; f.fy -= ry * center;
      }
      if (macro === 'horizontal') {
        if (Math.abs(rx) < 420) f.fx += (rx >= 0 ? 1 : -1) * 0.45;
        f.fy -= ry * 0.012;
      } else if (macro === 'vertical') {
        if (Math.abs(ry) < 420) f.fy += (ry >= 0 ? 1 : -1) * 0.45;
        f.fx -= rx * 0.012;
      } else if (macro === 'crescent') {
        const bx = r.x - comX, by = r.y - (comY + 150);
        const bd = Math.hypot(bx, by) || 1;
        if (bd < 230) {
          const push = ((230 - bd) / 230) * 2.4;
          f.fx += (bx / bd) * push; f.fy += (by / bd) * push;
        } else if (bd > 400) {
          f.fx -= (bx / bd) * 0.4; f.fy -= (by / bd) * 0.4;
        }
      } else if (macro === 'archipelago') {
        const d = Math.hypot(rx, ry);
        if (d > 420) { f.fx -= (rx / d) * 0.35; f.fy -= (ry / d) * 0.35; }
      }
    }

    // Lực giữa từng cặp vùng cùng cấp cao nhất
    const gapTarget = ph.gap;
    const pullGain = 0.04 + (ph.stiffness / 100) * 0.13;
    const repelScale = macro === 'archipelago' ? 1.55 : macro === 'compact' ? 0.35 : 1;
    const clearance = (14 + ph.repel * 1.15) * repelScale;
    const repelStrength = (0.04 + (ph.repel / 100) * 0.14) * repelScale;

    for (let i = 0; i < tops.length; i++) {
      const A = tops[i], pa = polys.get(A.id), fa = forces.get(A.id);
      for (let j = i + 1; j < tops.length; j++) {
        const B = tops[j], pb = polys.get(B.id), fb = forces.get(B.id);
        const hit = GM.sat(pa, pb);
        if (hit) {
          const push = (hit.overlap + Math.max(1.2, gapTarget * 0.4)) * 0.44;
          fa.fx += hit.x * push; fa.fy += hit.y * push;
          fb.fx -= hit.x * push; fb.fy -= hit.y * push;
          continue;
        }
        const linked = GM.isLinked(A.id, B.id);
        const farApart = Math.hypot(A.x - B.x, A.y - B.y);
        if (!linked && farApart > clearance + 400) continue;
        const g = GM.gap(pa, pb);
        if (linked) {
          if (g.dist > gapTarget + 0.5) {
            const pull = Math.min((g.dist - gapTarget) * pullGain, 9.5);
            fa.fx += g.dx * pull; fa.fy += g.dy * pull;
            fb.fx -= g.dx * pull; fb.fy -= g.dy * pull;
          } else if (g.dist < gapTarget - 0.5) {
            const push = (gapTarget - g.dist) * 0.25;
            fa.fx -= g.dx * push; fa.fy -= g.dy * push;
            fb.fx += g.dx * push; fb.fy += g.dy * push;
          }
        } else if (clearance > 0 && g.dist < clearance) {
          const ratio = (clearance - g.dist) / clearance;
          const repel = Math.min((clearance - g.dist) * repelStrength * (0.5 + ratio), 8.5);
          fa.fx -= g.dx * repel; fa.fy -= g.dy * repel;
          fb.fx += g.dx * repel; fb.fy += g.dy * repel;
        }
      }
    }

    // Vùng lồng: bị giữ trong cha, và các vùng lồng cùng cha đẩy nhau ra
    for (const c of kids) {
      const parent = GM.get(c.parentId);
      const pp = polys.get(parent.id), pc = polys.get(c.id), fc = forces.get(c.id);
      fc.fx += (parent.x - c.x) * 0.012;
      fc.fy += (parent.y - c.y) * 0.012;
      const margin = 6;
      for (let e = 0; e < pp.length; e++) {
        const p1 = pp[e], p2 = pp[(e + 1) % pp.length];
        const ex = p2.x - p1.x, ey = p2.y - p1.y;
        const len = Math.hypot(ex, ey);
        if (len < 1e-6) continue;
        let nx = -ey / len, ny = ex / len;
        if ((parent.x - p1.x) * nx + (parent.y - p1.y) * ny < 0) { nx = -nx; ny = -ny; }
        let worst = 0;
        for (const v of pc) {
          const inside = (v.x - p1.x) * nx + (v.y - p1.y) * ny;
          if (inside < margin) worst = Math.max(worst, margin - inside);
        }
        if (worst > 0) { fc.fx += nx * worst * 0.5; fc.fy += ny * worst * 0.5; }
      }
    }
    for (let i = 0; i < kids.length; i++) {
      for (let j = i + 1; j < kids.length; j++) {
        const A = kids[i], B = kids[j];
        if (A.parentId !== B.parentId) continue;
        const hit = GM.sat(polys.get(A.id), polys.get(B.id));
        if (!hit) continue;
        const push = (hit.overlap + 1.5) * 0.4;
        const fa = forces.get(A.id), fb = forces.get(B.id);
        fa.fx += hit.x * push; fa.fy += hit.y * push;
        fb.fx -= hit.x * push; fb.fy -= hit.y * push;
      }
    }

    // Khung bản đồ giữ các vùng cấp cao nhất ở trong
    if (st.map.frameOn) {
      const fr = GM.frameRect();
      const pad = 26;
      for (const r of tops) {
        const f = forces.get(r.id);
        let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
        for (const p of polys.get(r.id)) {
          if (p.x < minX) minX = p.x; if (p.x > maxX) maxX = p.x;
          if (p.y < minY) minY = p.y; if (p.y > maxY) maxY = p.y;
        }
        if (minX < fr.x + pad) f.fx += (fr.x + pad - minX) * 0.3;
        if (maxX > fr.x + fr.w - pad) f.fx -= (maxX - (fr.x + fr.w - pad)) * 0.3;
        if (minY < fr.y + pad) f.fy += (fr.y + pad - minY) * 0.3;
        if (maxY > fr.y + fr.h - pad) f.fy -= (maxY - (fr.y + fr.h - pad)) * 0.3;
      }
    }

    // Tích phân có giảm chấn
    let maxMove = 0;
    for (const r of shapes) {
      if (r.id === dragId || r.pinned) { r.vx = 0; r.vy = 0; continue; }
      const f = forces.get(r.id);
      const mag = Math.hypot(f.fx, f.fy);
      let dx = f.fx, dy = f.fy;
      if (mag > 10) { dx = (dx / mag) * 10; dy = (dy / mag) * 10; }
      r.vx = (r.vx || 0) * 0.52 + dx * 0.48;
      r.vy = (r.vy || 0) * 0.52 + dy * 0.48;
      const step = Math.hypot(r.vx, r.vy);
      if (step > 0.08) {
        GM.moveShape(r, r.vx, r.vy, dragId);
        if (step > maxMove) maxMove = step;
      }
    }

    // Chống đè cứng: lực chỉ đẩy dần, nên sau mỗi bước tách hẳn những cặp hình còn chồng nhau
    const fixed = r => r.id === dragId || r.pinned;
    const separate = list => {
      const ps = list.map(r => GM.collisionPoly(r));
      const shift = (r, poly, dx, dy) => { GM.moveShape(r, dx, dy, dragId); for (const p of poly) { p.x += dx; p.y += dy; } };
      for (let pass = 0; pass < 6; pass++) {
        let any = false;
        for (let i = 0; i < list.length; i++) {
          for (let j = i + 1; j < list.length; j++) {
            const A = list[i], B = list[j];
            if (A.parentId !== B.parentId && (A.parentId || B.parentId) && list !== tops) continue;
            const hit = GM.sat(ps[i], ps[j]);
            if (!hit || hit.overlap < 0.05) continue;
            const fa = fixed(A), fb = fixed(B);
            if (fa && fb) continue;
            const wa = fa ? 0 : fb ? 1 : 0.5, wb = fb ? 0 : fa ? 1 : 0.5;
            const d = hit.overlap + 0.2;
            if (wa) shift(A, ps[i], hit.x * d * wa, hit.y * d * wa);
            if (wb) shift(B, ps[j], -hit.x * d * wb, -hit.y * d * wb);
            any = true;
          }
        }
        if (!any) break;
      }
    };
    separate(tops);
    if (kids.length > 1) separate(kids);

    // Không có khung và không có vùng ghim thì kéo cả bản đồ về gốc tọa độ
    if (!st.map.frameOn && !hasPinned && dragId == null) {
      const sx = -comX * 0.03, sy = -comY * 0.03;
      if (Math.hypot(sx, sy) > 0.05) for (const r of shapes) { r.x += sx; r.y += sy; }
    }
    return maxMove;
  };

  // Dời một vùng kèm mọi vùng lồng bên trong nó
  GM.moveShape = function (r, dx, dy, skipId) {
    r.x += dx; r.y += dy;
    for (const c of GM.childrenOf(r.id)) {
      if (c.id === skipId || c.pinned) continue;
      GM.moveShape(c, dx, dy, skipId);
    }
  };

  // Chạy mô phỏng nhiều bước liền để bản đồ mẫu ổn định trước khi vẽ
  GM.settle = function (steps) {
    for (let i = 0; i < steps; i++) if (GM.stepPhysics(null) < 0.1 && i > 20) break;
  };
})();
