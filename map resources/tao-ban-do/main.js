'use strict';
/*
 * Khởi chạy: vòng lặp vẽ, lưu tự động, nạp bản đồ mẫu, lưu và xuất tệp.
 */
(function () {
  const GM = window.GM;
  const T = GM.T;
  const ui = GM.ui;
  const STORE_KEY = 'lilikan-map-maker-v1';

  const canvas = document.getElementById('map');
  const ctx = canvas.getContext('2d');
  let dpr = 1;

  function resize() {
    dpr = Math.min(2, window.devicePixelRatio || 1);
    const rect = canvas.parentElement.getBoundingClientRect();
    canvas.width = Math.max(1, Math.floor(rect.width * dpr));
    canvas.height = Math.max(1, Math.floor(rect.height * dpr));
  }

  GM.autosave = function () {
    try { localStorage.setItem(STORE_KEY, GM.serialize()); } catch (err) { /* trình duyệt chặn lưu trữ: bỏ qua */ }
  };

  function download(name, href) {
    const a = document.createElement('a');
    a.download = name; a.href = href;
    document.body.append(a);
    a.click();
    a.remove();
  }

  GM.saveFile = function () {
    const url = URL.createObjectURL(new Blob([GM.serialize()], { type: 'application/json' }));
    download('ban-do-lilikan.json', url);
    setTimeout(() => URL.revokeObjectURL(url), 4000);
    ui.toast('Đã lưu bản đồ ra tệp JSON');
  };

  GM.savePNG = function () {
    // Mở trang thẳng từ tệp (file://) thì trình duyệt coi ảnh là khác nguồn và chặn đọc canvas
    const blocked = 'Trình duyệt chặn xuất ảnh khi mở trang thẳng từ tệp. Hãy mở trang qua một máy chủ cục bộ rồi xuất lại.';
    try {
      const cv = GM.exportPNG();
      cv.toBlob(blob => {
        if (!blob) { ui.toast('Không xuất được ảnh'); return; }
        const url = URL.createObjectURL(blob);
        download('ban-do-lilikan.png', url);
        setTimeout(() => URL.revokeObjectURL(url), 4000);
        ui.toast('Đã xuất PNG ' + cv.width + ' × ' + cv.height);
      }, 'image/png');
    } catch (err) {
      ui.toast(blocked);
    }
  };

  GM.loadPreset = function (key) {
    if (GM.state.regions.length) GM.pushUndo();
    GM.presets[key]();
    ui.tool = 'move';
    GM.markDirty();
    T.wantHigh = true;
    ui.fit();
    ui.refresh();
    GM.autosave();
  };

  GM.onStructureChange = function () { /* nhóm tự động vừa đổi: bảng sẽ được vẽ lại sau lần dựng */ };

  // Ảnh tải xong: nền còn thiếu thì ghép lại
  GM.assets.onLoaded = function () {
    if (T.texMissing) T.needCompose = true;
  };

  let frameNo = 0, moving = false, lastHigh = 0;
  function frame() {
    const st = GM.state;
    const drag = ui.drag;
    const editing = drag && drag.type !== 'pan' && drag.type !== 'none';
    if (st.physics.running) {
      const move = GM.stepPhysics(drag && drag.type === 'region' ? drag.id : null);
      const now = performance.now();
      if (move > 0.14) {
        // Đang dịch chuyển: dựng thô liên tục; khi chỉ còn trôi chậm thì thỉnh thoảng dựng nét
        if (++frameNo % 3 === 0) T.dirty = true;
        moving = true;
        if (move < 0.6 && now - lastHigh > 1400) T.wantHigh = true;
      } else if (moving) {
        moving = false;
        T.wantHigh = true;
      }
    }
    if (T.wantHigh && !editing) {
      T.wantHigh = false;
      lastHigh = performance.now();
      GM.buildTerritory(false);
      ui.afterBuild();
    } else if (T.dirty) {
      GM.buildTerritory(true);
    } else if (T.needCompose) {
      GM.composeLand();
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    GM.renderScene(ctx, canvas.clientWidth, canvas.clientHeight, st.camera, { dpr });
    ui.syncStatus();
    requestAnimationFrame(frame);
  }

  window.addEventListener('resize', resize);
  window.addEventListener('load', () => {
    resize();
    ui.init();
    let restored = false;
    try {
      const saved = localStorage.getItem(STORE_KEY);
      if (saved) { GM.load(saved); restored = true; }
    } catch (err) { restored = false; }
    if (!restored || !GM.state.regions.length) GM.presets.continent();
    GM.markDirty();
    T.wantHigh = true;
    if (!restored) ui.fit();
    ui.refresh();
    requestAnimationFrame(frame);
  });
})();
