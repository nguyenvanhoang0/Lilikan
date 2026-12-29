'use strict';
/*
 * Vẽ bản đồ lên canvas: biển và lưới chấm, nền đất, đường biên, sông núi vực, họa tiết,
 * hình gốc, vùng đang chọn, nhãn, khung và thước tỉ lệ.
 */
(function () {
  const GM = window.GM;
  const T = GM.T;

  const INK = '#2b241d';
  const RIVER_W = [7, 4.4, 2.6], RIVER_MIN = [3.2, 2.3, 1.5];
  const CHASM_W = [6.5, 4.4, 2.8], CHASM_MIN = [2.8, 2, 1.4];

  let dotTile = null;
  function dotPattern(c, coarse) {
    if (!dotTile) {
      dotTile = document.createElement('canvas');
      dotTile.width = dotTile.height = 48;
      const d = dotTile.getContext('2d');
      d.fillStyle = 'rgba(255,255,255,0.62)';
      d.beginPath(); d.arc(24, 24, 2.3, 0, Math.PI * 2); d.fill();
    }
    const p = c.createPattern(dotTile, 'repeat');
    p.setTransform(new DOMMatrix().scaleSelf(coarse ? 1 : 0.5));
    return p;
  }

  function tracePts(c, pts, closed, i0, i1) {
    const a = i0 || 0, b = i1 === undefined ? pts.length - 1 : i1;
    c.moveTo(pts[a].x, pts[a].y);
    for (let i = a + 1; i <= b; i++) c.lineTo(pts[i].x, pts[i].y);
    if (closed) c.closePath();
  }

  function traceShape(c, r) {
    const pts = GM.worldPoly(r, 40);
    c.beginPath();
    tracePts(c, pts, true);
  }

  // Bề rộng của sông và vực: xem chi tiết thì là dải có bề rộng thật, đã gộp thì chỉ còn một nét
  function lineWidth(level, step, zoom, world, minPx) {
    const thin = minPx[level - 1] / zoom;
    return step === 0 ? Math.max(world[level - 1], thin) : thin;
  }

  // Vẽ một đường có bề rộng tăng dần theo hướng chảy
  function strokeTapered(c, ch, w, extra) {
    const n = ch.pts.length;
    const parts = Math.min(8, n - 1);
    for (let s = 0; s < parts; s++) {
      const i0 = Math.floor((s * (n - 1)) / parts), i1 = Math.floor(((s + 1) * (n - 1)) / parts);
      const t = (s + 0.5) / parts;
      const ft = ch.flow === 1 ? t : ch.flow === -1 ? 1 - t : 0.5;
      c.lineWidth = w * (0.62 + 0.62 * ft) + extra;
      c.beginPath();
      tracePts(c, ch.pts, false, i0, i1);
      c.stroke();
    }
  }

  function borderVisible(ch, step, v) {
    if (ch.tiny) return false;
    if (ch.kind === 'coast' || ch.kind === 'shore') return true;
    if (ch.kind === 'maritime') return v.borders && ch.hideStep > step;
    if (ch.type === 'none') return false;
    if (ch.type === 'normal') return v.borders && ch.hideStep > step;
    return v.lines;
  }
  GM.borderVisible = borderVisible;

  function drawSprites(c, cam, step, rect, dpr) {
    const v = GM.state.view, zoom = cam.zoom;
    for (const sp of T.allSprites) {
      if (sp.band && step > 0) continue;
      if (sp.line ? !v.lines : !v.decor) continue;
      if (sp.size * zoom < 5.5) continue;
      const a = GM.get(sp.ax);
      if (!a) continue;
      const x = a.x + sp.dx, y = a.y + sp.dy;
      if (x < rect.x0 - 70 || x > rect.x1 + 70 || y < rect.y0 - 20 || y > rect.y1 + 90) continue;
      const e = GM.sprite(sp.key);
      if (!e) continue;
      const k = sp.size / Math.max(e.h, e.w * 0.75);
      const dw = e.w * k, dh = e.h * k;
      const src = dh * zoom * dpr > 150 ? e.img : e.small;
      if (sp.flip) c.drawImage(src, x + dw / 2, y - dh * 0.84, -dw, dh);
      else c.drawImage(src, x - dw / 2, y - dh * 0.84, dw, dh);
    }
  }

  // Biểu tượng công trình, vẽ quanh gốc (0, 0) với cỡ 1 đơn vị = 1 điểm ảnh màn hình
  function drawPOI(c, poi) {
    c.lineWidth = 1.4; c.strokeStyle = INK; c.fillStyle = '#fdf6e3'; c.lineJoin = 'round';
    const box = (x, y, w, h) => { c.beginPath(); c.rect(x, y, w, h); c.fill(); c.stroke(); };
    if (poi === 'capital') {
      c.beginPath(); c.arc(0, 0, 8, 0, Math.PI * 2); c.fill(); c.stroke();
      c.fillStyle = '#b91c1c'; c.beginPath();
      for (let i = 0; i < 10; i++) {
        const a = -Math.PI / 2 + (i * Math.PI) / 5, r = i % 2 ? 2.6 : 6;
        c.lineTo(Math.cos(a) * r, Math.sin(a) * r);
      }
      c.closePath(); c.fill();
    } else if (poi === 'city') {
      c.beginPath(); c.arc(0, 0, 6, 0, Math.PI * 2); c.fill(); c.stroke();
      c.fillStyle = INK; c.beginPath(); c.arc(0, 0, 2.6, 0, Math.PI * 2); c.fill();
    } else if (poi === 'village') {
      c.beginPath(); c.arc(0, 0, 4, 0, Math.PI * 2); c.fill(); c.stroke();
    } else if (poi === 'fortress') {
      box(-7, -3, 14, 9);
      c.beginPath();
      for (const x of [-7, -2, 3]) c.rect(x, -7, 4, 4);
      c.fill(); c.stroke();
    } else if (poi === 'port') {
      c.beginPath(); c.arc(0, 0, 8, 0, Math.PI * 2); c.fill(); c.stroke();
      c.beginPath(); c.arc(0, -4, 1.6, 0, Math.PI * 2); c.moveTo(0, -2.4); c.lineTo(0, 5);
      c.moveTo(-3, -1); c.lineTo(3, -1); c.moveTo(-4.5, 1.5); c.quadraticCurveTo(-4, 5, 0, 5); c.quadraticCurveTo(4, 5, 4.5, 1.5);
      c.stroke();
    } else if (poi === 'temple') {
      c.beginPath(); c.moveTo(-8, -2); c.lineTo(0, -8); c.lineTo(8, -2); c.closePath(); c.fill(); c.stroke();
      box(-6, -2, 12, 8);
      c.beginPath(); c.moveTo(-2, -2); c.lineTo(-2, 6); c.moveTo(2, -2); c.lineTo(2, 6); c.stroke();
    } else if (poi === 'ruin') {
      box(-7, -1, 4, 7); box(-1.5, -6, 4, 12); box(4, 1, 3.5, 5);
    } else if (poi === 'mine') {
      c.beginPath(); c.moveTo(-8, 6); c.lineTo(0, -7); c.lineTo(8, 6); c.closePath(); c.fill(); c.stroke();
      c.fillStyle = INK; c.beginPath(); c.arc(0, 6, 3.4, Math.PI, 0); c.fill();
    } else if (poi === 'tower') {
      c.beginPath(); c.moveTo(-3.5, 7); c.lineTo(-2.5, -5); c.lineTo(2.5, -5); c.lineTo(3.5, 7); c.closePath(); c.fill(); c.stroke();
      box(-4.5, -8.5, 9, 3.5);
    }
  }

  const fmtInt = n => Math.round(n).toLocaleString('vi-VN');
  GM.fmtArea = function (worldArea) {
    const km2 = worldArea * GM.state.map.kmPerUnit * GM.state.map.kmPerUnit;
    if (km2 >= 1e6) return (km2 / 1e6).toLocaleString('vi-VN', { maximumFractionDigits: 2 }) + ' triệu km²';
    if (km2 >= 100) return fmtInt(km2) + ' km²';
    return km2.toLocaleString('vi-VN', { maximumFractionDigits: 1 }) + ' km²';
  };

  /*
   * Gom nhãn theo đơn vị hiển thị của bậc gộp hiện tại. Nhãn của một nhóm đặt tại điểm sâu nhất
   * của vùng thành viên nằm gần trọng tâm nhóm, nên nhãn luôn nằm trên đất của nhóm.
   */
  function collectLabels(step) {
    const units = new Map();
    for (const [leafId, lab] of T.labels) {
      const r = GM.get(leafId);
      if (!r || !T.stats.has(leafId)) continue;
      const anchor = GM.hostOf(r);
      const x = anchor.x + lab.dx, y = anchor.y + lab.dy;
      const u = GM.displayUnit(leafId, step);
      const key = u.type + u.id;
      let e = units.get(key);
      if (!e) { e = { type: u.type, id: u.id, cells: 0, sx: 0, sy: 0, area: 0, pts: [] }; units.set(key, e); }
      e.cells += lab.cells; e.sx += x * lab.cells; e.sy += y * lab.cells; e.area += lab.area;
      e.pts.push({ x, y, dmax: lab.dmax, leafId });
    }
    const out = [];
    for (const e of units.values()) {
      const cx = e.sx / e.cells, cy = e.sy / e.cells;
      let best = e.pts[0], bestScore = Infinity;
      for (const p of e.pts) {
        const sc = Math.hypot(p.x - cx, p.y - cy) - p.dmax * 0.6;
        if (sc < bestScore) { bestScore = sc; best = p; }
      }
      const item = { x: best.x, y: best.y, area: e.area, type: e.type, id: e.id, room: best.dmax };
      if (e.type === 'group') {
        const g = GM.getGroup(e.id);
        if (!g) continue;
        item.text = g.name.toUpperCase(); item.group = true;
      } else {
        const r = GM.get(e.id);
        if (!r) continue;
        item.text = (r.pinned ? '📌 ' : '') + r.name;
        item.elev = r.elev; item.water = GM.isWater(r); item.part = r.kind === 'part';
        item.poi = r.poi && r.poi !== 'none';
      }
      out.push(item);
    }
    out.sort((a, b) => (b.group ? 1e12 : 0) + b.area - ((a.group ? 1e12 : 0) + a.area));
    return out;
  }

  function drawLabels(c, cam, step, toScreen) {
    const v = GM.state.view, zoom = cam.zoom;
    const taken = [];
    const zf = Math.pow(zoom, 0.35);
    for (const it of collectLabels(step)) {
      if (it.group ? !v.groupLabels : !v.labels) continue;
      const span = Math.sqrt(it.area) * zoom;
      const selected = !it.group && it.id === GM.state.selectedId;
      if (span < 30 && !selected) continue;
      const fs = (it.group ? 15 : it.part ? 10.5 : 12) * zf;
      const font = `${it.group ? '800' : '700'} ${it.water ? 'italic ' : ''}${fs}px Georgia, 'Times New Roman', serif`;
      const p = toScreen(it.x, it.y);
      c.font = font;
      const tw = c.measureText(it.text).width + (it.group ? it.text.length * 1.5 : 0);
      const showStats = v.stats && !it.group && span > 62;
      const sub = showStats ? GM.fmtArea(it.area) + (it.water ? '' : ' · ▲ ' + fmtInt(it.elev) + ' m') : it.group && v.stats ? GM.fmtArea(it.area) : '';
      const top = p.y + (it.poi && v.poi ? 12 : -fs * 0.5);
      const rect = { x0: p.x - tw / 2 - 4, x1: p.x + tw / 2 + 4, y0: top - 2, y1: top + fs + (sub ? fs * 0.85 : 0) + 3 };
      if (!selected && taken.some(t => rect.x0 < t.x1 && rect.x1 > t.x0 && rect.y0 < t.y1 && rect.y1 > t.y0)) continue;
      taken.push(rect);

      c.textAlign = 'center'; c.textBaseline = 'top'; c.lineJoin = 'round';
      if (it.group && 'letterSpacing' in c) c.letterSpacing = '1.5px';
      c.lineWidth = 3.2;
      c.strokeStyle = it.water ? 'rgba(232,246,252,0.75)' : 'rgba(253,248,236,0.88)';
      c.fillStyle = it.water ? '#0d3b5c' : it.group ? '#3b1d0e' : INK;
      c.strokeText(it.text, p.x, top);
      c.fillText(it.text, p.x, top);
      if ('letterSpacing' in c) c.letterSpacing = '0px';
      if (sub) {
        c.font = `600 ${fs * 0.74}px system-ui, sans-serif`;
        c.lineWidth = 2.6;
        c.strokeText(sub, p.x, top + fs * 1.12);
        c.fillStyle = it.water ? '#14506f' : '#5b4a3a';
        c.fillText(sub, p.x, top + fs * 1.12);
      }
    }
  }

  function niceStep(raw) {
    const pow = Math.pow(10, Math.floor(Math.log10(raw)));
    const f = raw / pow;
    return (f >= 5 ? 5 : f >= 2 ? 2 : 1) * pow;
  }

  // Thước tỉ lệ ở góc dưới trái
  function drawScaleBar(c, w, h, zoom) {
    const km = GM.state.map.kmPerUnit;
    const len = niceStep((130 / zoom) * km);
    const px = (len / km) * zoom;
    const x = 18, y = h - 26;
    c.save();
    c.fillStyle = 'rgba(253,248,236,0.9)';
    c.strokeStyle = 'rgba(43,36,29,0.25)';
    c.lineWidth = 1;
    c.beginPath(); c.roundRect(x - 8, y - 22, px + 78, 38, 8); c.fill(); c.stroke();
    for (let i = 0; i < 4; i++) {
      c.fillStyle = i % 2 ? '#fdf6e3' : INK;
      c.fillRect(x + (px * i) / 4, y, px / 4, 5);
    }
    c.strokeStyle = INK; c.strokeRect(x, y, px, 5);
    c.fillStyle = INK; c.font = '600 11px system-ui, sans-serif'; c.textBaseline = 'alphabetic'; c.textAlign = 'left';
    c.fillText('0', x - 2, y - 5);
    c.textAlign = 'right';
    c.fillText(fmtInt(len) + ' km', x + px + 4, y - 5);
    // Mũi tên chỉ hướng Bắc
    const nx = x + px + 46, ny = y - 2;
    c.beginPath(); c.moveTo(nx, ny - 15); c.lineTo(nx + 6, ny + 6); c.lineTo(nx, ny + 2); c.lineTo(nx - 6, ny + 6); c.closePath();
    c.fillStyle = INK; c.fill();
    c.font = '700 9px system-ui, sans-serif'; c.textAlign = 'center'; c.fillStyle = '#fdf6e3';
    c.fillText('B', nx, ny + 2);
    c.restore();
  }

  function drawFrame(c, fr, rect, zoom) {
    // Che phần ngoài khung bằng màu giấy
    c.fillStyle = '#e9e1cf';
    c.fillRect(rect.x0, rect.y0, rect.x1 - rect.x0, fr.y - rect.y0);
    c.fillRect(rect.x0, fr.y + fr.h, rect.x1 - rect.x0, rect.y1 - fr.y - fr.h);
    c.fillRect(rect.x0, fr.y, fr.x - rect.x0, fr.h);
    c.fillRect(fr.x + fr.w, fr.y, rect.x1 - fr.x - fr.w, fr.h);
    c.strokeStyle = INK;
    c.lineWidth = 2.4 / zoom;
    c.strokeRect(fr.x, fr.y, fr.w, fr.h);
    const off = 7 / zoom;
    c.lineWidth = 1 / zoom;
    c.strokeRect(fr.x - off, fr.y - off, fr.w + off * 2, fr.h + off * 2);
    // Vạch chia theo tỉ lệ
    const km = GM.state.map.kmPerUnit;
    const stepKm = niceStep((90 / zoom) * km), stepW = stepKm / km;
    c.font = `600 ${10 / zoom}px system-ui, sans-serif`;
    c.fillStyle = '#5b4a3a'; c.textAlign = 'center'; c.textBaseline = 'top';
    c.beginPath();
    for (let i = 1; i * stepW < fr.w - stepW * 0.3; i++) {
      const x = fr.x + i * stepW;
      c.moveTo(x, fr.y + fr.h); c.lineTo(x, fr.y + fr.h + off);
      c.fillText(fmtInt(i * stepKm), x, fr.y + fr.h + off * 1.4);
    }
    c.textAlign = 'right'; c.textBaseline = 'middle';
    for (let i = 1; i * stepW < fr.h - stepW * 0.3; i++) {
      const y = fr.y + i * stepW;
      c.moveTo(fr.x, y); c.lineTo(fr.x - off, y);
      c.fillText(fmtInt(i * stepKm), fr.x - off * 1.5, y);
    }
    c.stroke();
  }

  /*
   * Vẽ toàn cảnh. `cam` là tâm và mức zoom; `opt.export` tắt các phần chỉ dùng khi soạn thảo.
   */
  GM.renderScene = function (c, w, h, cam, opt) {
    opt = opt || {};
    const st = GM.state, v = st.view, zoom = cam.zoom;
    const dpr = opt.dpr || 1;
    const step = GM.lodStep();
    const geom = v.mode === 'geometric';
    const rect = { x0: cam.x - w / 2 / zoom, x1: cam.x + w / 2 / zoom, y0: cam.y - h / 2 / zoom, y1: cam.y + h / 2 / zoom };
    const fr = st.map.frameOn ? GM.frameRect() : null;
    const toScreen = (x, y) => ({ x: (x - cam.x) * zoom + w / 2, y: (y - cam.y) * zoom + h / 2 });

    c.save();
    c.fillStyle = '#e9e1cf';
    c.fillRect(0, 0, w, h);
    c.translate(w / 2, h / 2);
    c.scale(zoom, zoom);
    c.translate(-cam.x, -cam.y);
    c.lineJoin = 'round'; c.lineCap = 'round';

    // Biển: phần không có đất tô nền nước, vẫn thấy lưới chấm của vùng vẽ
    const sx0 = fr ? Math.max(fr.x, rect.x0) : rect.x0, sy0 = fr ? Math.max(fr.y, rect.y0) : rect.y0;
    const sx1 = fr ? Math.min(fr.x + fr.w, rect.x1) : rect.x1, sy1 = fr ? Math.min(fr.y + fr.h, rect.y1) : rect.y1;
    if (sx1 > sx0 && sy1 > sy0) {
      const seaTex = GM.texture(GM.SEA_TEX);
      if (seaTex) {
        const pat = c.createPattern(seaTex.canvas, 'repeat');
        pat.setTransform(new DOMMatrix().scaleSelf(GM.TEX_WORLD / 1024));
        c.fillStyle = pat;
      } else c.fillStyle = '#5b93b4';
      c.fillRect(sx0, sy0, sx1 - sx0, sy1 - sy0);
      if (v.dots && zoom > 0.22) {
        c.fillStyle = dotPattern(c, zoom < 0.5);
        c.fillRect(sx0, sy0, sx1 - sx0, sy1 - sy0);
      }
    }

    const shapes = GM.shapes();
    const depth = r => { let d = 0, cur = r; while (cur.parentId && GM.get(cur.parentId) && d < 16) { cur = GM.get(cur.parentId); d++; } return d; };
    const ordered = shapes.slice().sort((a, b) => depth(a) - depth(b));

    if (!geom && T.ok) {
      // Quầng nước nông quanh bờ
      c.strokeStyle = 'rgba(205,236,244,0.30)';
      for (const lw of [16, 8]) {
        c.lineWidth = lw;
        c.beginPath();
        for (const ch of T.chains) if (ch.kind === 'coast' && !ch.tiny) tracePts(c, ch.pts, ch.closed);
        c.stroke();
      }
      c.imageSmoothingEnabled = true;
      c.imageSmoothingQuality = 'high';
      c.globalAlpha = v.mode === 'overlay' ? 0.9 : 1;
      c.drawImage(T.land, T.minX, T.minY, T.worldW, T.worldH);
      c.globalAlpha = 1;

      // Đường bờ và ranh giới thường
      const pass = (filter, width, color, dash) => {
        c.lineWidth = width / zoom; c.strokeStyle = color;
        c.setLineDash(dash ? dash.map(d => d / zoom) : []);
        c.beginPath();
        for (const ch of T.chains) if (borderVisible(ch, step, v) && filter(ch)) tracePts(c, ch.pts, ch.closed);
        c.stroke();
      };
      pass(ch => ch.kind === 'coast', 1.8, '#33414d');
      pass(ch => ch.kind === 'shore', 1.4, '#2c6a8e');
      pass(ch => ch.kind === 'maritime', 1.1, 'rgba(255,255,255,0.6)', [6, 5]);
      pass(ch => ch.type === 'normal' && ch.level === 1, 2.1, 'rgba(58,40,28,0.82)', [9, 4, 2, 4]);
      pass(ch => ch.type === 'normal' && ch.level === 2, 1.5, 'rgba(58,40,28,0.7)', [6, 4]);
      pass(ch => ch.type === 'normal' && ch.level === 3, 1.1, 'rgba(58,40,28,0.6)', [2, 3.5]);
      c.setLineDash([]);

      if (v.lines) {
        // Sống núi mờ dưới hàng đỉnh núi
        c.strokeStyle = 'rgba(94,72,52,0.28)';
        for (const ch of T.chains) {
          if (ch.type !== 'mountain' || ch.tiny) continue;
          c.lineWidth = [9, 6, 4][ch.level - 1];
          c.beginPath(); tracePts(c, ch.pts, ch.closed); c.stroke();
        }
        // Vực: nét tối có gạch vách hai bên
        const chasms = T.chains.filter(ch => ch.type === 'chasm' && !ch.tiny);
        for (const ch of chasms) {
          const wd = lineWidth(ch.level, step, zoom, CHASM_W, CHASM_MIN);
          c.strokeStyle = '#6d5646'; c.lineWidth = wd + 2.6 / zoom;
          c.beginPath(); tracePts(c, ch.pts, ch.closed); c.stroke();
        }
        for (const ch of chasms) {
          const wd = lineWidth(ch.level, step, zoom, CHASM_W, CHASM_MIN);
          c.strokeStyle = '#1d1512'; c.lineWidth = wd * 0.62;
          c.beginPath(); tracePts(c, ch.pts, ch.closed); c.stroke();
          if (wd * zoom > 3.2) {
            c.strokeStyle = 'rgba(40,28,22,0.75)'; c.lineWidth = 0.9 / zoom;
            c.beginPath();
            const gapT = Math.max(4, 5 / zoom);
            for (let d = gapT / 2; d < ch.len; d += gapT) {
              const pt = GM.pointAlong(ch.pts, ch.cum, d);
              const nx = -pt.ty, ny = pt.tx, a = wd * 0.3, b = wd * 0.95;
              c.moveTo(pt.x + nx * a, pt.y + ny * a); c.lineTo(pt.x + nx * b, pt.y + ny * b);
              c.moveTo(pt.x - nx * a, pt.y - ny * a); c.lineTo(pt.x - nx * b, pt.y - ny * b);
            }
            c.stroke();
          }
        }
        // Sông vẽ ba lượt cho mọi nhánh: bờ, lòng, ánh nước. Vẽ theo lượt nên ngã ba liền mạch.
        const rivers = T.chains.filter(ch => ch.type === 'river' && !ch.tiny && ch.pts.length > 1);
        for (let p = 0; p < 3; p++) {
          c.strokeStyle = p === 0 ? '#2d5d7b' : p === 1 ? '#74bbdf' : 'rgba(255,255,255,0.42)';
          for (const ch of rivers) {
            const wd = lineWidth(ch.level, step, zoom, RIVER_W, RIVER_MIN);
            if (p === 2 && wd * zoom < 3.4) continue;
            if (ch.closed) {
              c.lineWidth = p === 0 ? wd + 2.4 / zoom : p === 1 ? wd : wd * 0.28;
              c.beginPath(); tracePts(c, ch.pts, true); c.stroke();
            } else strokeTapered(c, p === 2 ? { pts: ch.pts, flow: ch.flow } : ch, p === 2 ? wd * 0.28 : wd, p === 0 ? 2.4 / zoom : 0);
          }
        }
        if (v.flow) {
          c.fillStyle = '#ffffff'; c.strokeStyle = '#1e4a66'; c.lineWidth = 1 / zoom;
          for (const ch of rivers) {
            if (!ch.flow || ch.len < 30) continue;
            const pt = GM.pointAlong(ch.pts, ch.cum, ch.len / 2);
            const s = (ch.flow * 7) / zoom, tx = pt.tx * s, ty = pt.ty * s;
            c.beginPath();
            c.moveTo(pt.x + tx, pt.y + ty);
            c.lineTo(pt.x - tx * 0.6 - ty * 0.7, pt.y - ty * 0.6 + tx * 0.7);
            c.lineTo(pt.x - tx * 0.6 + ty * 0.7, pt.y - ty * 0.6 - tx * 0.7);
            c.closePath(); c.fill(); c.stroke();
          }
        }
      }
      drawSprites(c, cam, step, rect, dpr);
    } else if (geom) {
      for (const r of ordered) {
        traceShape(c, r);
        c.fillStyle = r.color || GM.TERRAINS[r.terrain].color;
        c.fill();
        if (v.borders) {
          c.lineWidth = 1.4 / zoom;
          c.strokeStyle = GM.isWater(r) ? '#0f6a9a' : 'rgba(43,36,29,0.55)';
          c.stroke();
        }
      }
    }

    // Hình gốc phủ lên ở chế độ kết hợp
    if (v.mode === 'overlay') {
      c.setLineDash([5 / zoom, 4 / zoom]);
      c.lineWidth = 1.2 / zoom; c.strokeStyle = 'rgba(15,23,42,0.6)'; c.fillStyle = 'rgba(255,255,255,0.10)';
      for (const r of ordered) { traceShape(c, r); c.fill(); c.stroke(); }
      c.setLineDash([]);
    }

    if (!opt.export) drawEditing(c, cam, ordered, geom);
    if (fr) drawFrame(c, fr, rect, zoom);
    c.restore();

    // Phần vẽ theo tọa độ màn hình
    c.save();
    if (!geom && T.ok && v.poi) {
      for (const [id, pos] of T.poi) {
        const r = GM.get(id);
        if (!r) continue;
        const major = r.poi === 'capital' || r.poi === 'city';
        if (step > 0 && !major) continue;
        const a = GM.hostOf(r);
        const p = toScreen(a.x + pos.dx, a.y + pos.dy);
        const k = GM.clamp(Math.pow(zoom, 0.45), 0.7, 1.7) * (major ? 1.1 : 0.95);
        c.save(); c.translate(p.x, p.y); c.scale(k, k); drawPOI(c, r.poi); c.restore();
      }
    }
    if (T.ok) drawLabels(c, cam, geom ? 0 : step, toScreen);
    if (v.scaleBar) drawScaleBar(c, w, h, zoom);
    c.restore();
  };

  // Các phần chỉ hiện khi soạn thảo: vùng đang chọn, nhóm đang chọn, đường biên đang chọn, tay nắm
  function drawEditing(c, cam, ordered, geom) {
    const st = GM.state, v = st.view, zoom = cam.zoom;
    const outline = (leaves, color, width) => {
      c.beginPath();
      for (const ch of T.chains) {
        if (ch.tiny) continue;
        if (leaves.has(ch.a) !== leaves.has(ch.b)) tracePts(c, ch.pts, ch.closed);
      }
      c.lineWidth = (width + 2.4) / zoom; c.strokeStyle = 'rgba(255,255,255,0.9)'; c.stroke();
      c.lineWidth = width / zoom; c.strokeStyle = color; c.stroke();
    };

    if (v.links) {
      const drawLink = (key, dashed) => {
        const [a, b] = key.split('-').map(Number);
        const ra = GM.get(a), rb = GM.get(b);
        if (!ra || !rb) return;
        c.setLineDash(dashed ? [4 / zoom, 4 / zoom] : []);
        c.beginPath(); c.moveTo(ra.x, ra.y); c.lineTo(rb.x, rb.y); c.stroke();
      };
      c.lineWidth = 2 / zoom; c.strokeStyle = 'rgba(13,116,110,0.85)';
      for (const k of st.links) drawLink(k, false);
      c.strokeStyle = 'rgba(13,116,110,0.55)';
      for (const k of T.touching) if (!st.links.has(k)) drawLink(k, true);
      c.setLineDash([]);
      c.fillStyle = '#0d746e';
      for (const r of ordered) { c.beginPath(); c.arc(r.x, r.y, 3.2 / zoom, 0, Math.PI * 2); c.fill(); }
    }

    if (st.selectedGroup != null && !geom && T.ok) outline(GM.groupLeaves(st.selectedGroup), '#7c3aed', 2.6);

    if (st.selectedBorder && !geom && T.ok) {
      c.beginPath();
      for (const ch of T.chains) if (ch.key === st.selectedBorder && !ch.tiny) tracePts(c, ch.pts, ch.closed);
      c.lineWidth = 7 / zoom; c.strokeStyle = 'rgba(250,204,21,0.55)'; c.stroke();
      c.lineWidth = 1.6 / zoom; c.strokeStyle = '#a16207'; c.stroke();
    }

    const sel = GM.get(st.selectedId);
    if (!sel) return;
    const host = GM.hostOf(sel);
    const tool = GM.ui ? GM.ui.tool : 'move';
    if (v.selection !== 'shape' && !geom && T.ok) outline(GM.family(sel.id), '#0f172a', 1.8);
    if (v.selection !== 'territory' || geom || tool === 'verts') {
      traceShape(c, host);
      c.fillStyle = 'rgba(13,148,136,0.10)'; c.fill();
      c.setLineDash([6 / zoom, 4 / zoom]);
      c.lineWidth = 2 / zoom; c.strokeStyle = '#0d9488'; c.stroke();
      c.setLineDash([]);
    }

    // Tay nắm đỉnh đa giác
    if (tool === 'verts' && host.shape === 'polygon') {
      const pts = GM.worldPoly(host);
      const s = 5 / zoom;
      c.lineWidth = 1.5 / zoom; c.strokeStyle = '#0f172a'; c.fillStyle = '#ffffff';
      pts.forEach((p, i) => {
        c.beginPath(); c.rect(p.x - s, p.y - s, s * 2, s * 2); c.fill(); c.stroke();
        const q = pts[(i + 1) % pts.length];
        const lenKm = Math.hypot(q.x - p.x, q.y - p.y) * st.map.kmPerUnit;
        c.font = `600 ${10 / zoom}px system-ui, sans-serif`;
        c.fillStyle = '#0f172a'; c.textAlign = 'center'; c.textBaseline = 'middle';
        c.fillText(fmtInt(lenKm) + ' km', (p.x + q.x) / 2, (p.y + q.y) / 2);
        c.fillStyle = '#ffffff';
      });
    }

    // Các chỗ đã nắn biên trong
    if (tool === 'string' && host.sector) {
      const R = GM.metrics(host).boundR;
      c.lineWidth = 1.6 / zoom; c.strokeStyle = '#be185d'; c.fillStyle = '#be185d';
      for (const wp of host.sector.warps) {
        const ax = host.x + wp.ax * R, ay = host.y + wp.ay * R;
        const bx = ax + wp.dx * R, by = ay + wp.dy * R;
        c.beginPath(); c.moveTo(ax, ay); c.lineTo(bx, by); c.stroke();
        c.beginPath(); c.arc(bx, by, 3.5 / zoom, 0, Math.PI * 2); c.fill();
        c.setLineDash([3 / zoom, 3 / zoom]);
        c.beginPath(); c.arc(bx, by, wp.r * R, 0, Math.PI * 2); c.stroke();
        c.setLineDash([]);
      }
    }
  }

  // Xuất toàn bộ bản đồ (theo khung, hoặc theo lãnh thổ nếu tắt khung) ra PNG
  GM.exportPNG = function () {
    const st = GM.state;
    if (T.lowRes || T.dirty) GM.buildTerritory(false);
    let x, y, w, h;
    if (st.map.frameOn) {
      const fr = GM.frameRect();
      const m = 34; x = fr.x - m; y = fr.y - m; w = fr.w + m * 2; h = fr.h + m * 2;
    } else { x = T.minX; y = T.minY; w = T.worldW; h = T.worldH; }
    const scale = Math.min(3, 3600 / Math.max(w, h));
    const cv = document.createElement('canvas');
    cv.width = Math.round(w * scale); cv.height = Math.round(h * scale);
    const cx = cv.getContext('2d');
    const keep = st.camera;
    st.camera = { x: x + w / 2, y: y + h / 2, zoom: scale };
    const keepMode = st.view.lodMode;
    if (keepMode === 'auto') st.view.lodMode = 0;
    GM.renderScene(cx, cv.width, cv.height, st.camera, { export: true, dpr: 1 });
    st.camera = keep;
    st.view.lodMode = keepMode;
    return cv;
  };
})();
