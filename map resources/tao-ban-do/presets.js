'use strict';
/*
 * Bản đồ mẫu và sinh ngẫu nhiên.
 */
(function () {
  const GM = window.GM;

  function reset() {
    const keepView = GM.state.view;
    GM.state = GM.defaultState();
    GM.state.view = Object.assign(GM.state.view, { mode: keepView.mode });
    GM.rmap = new Map();
  }

  const side = (a, b, id, decor, cover) => {
    const bd = GM.editBorder(GM.key(a, b));
    bd.sides[id] = { decor, cover };
  };

  // Lục địa mẫu: có đủ nhóm lồng nhau, phân khu, vùng lồng, vùng nhân tạo, sông núi vực và vùng biển
  function continent() {
    reset();
    const st = GM.state;
    const R = o => GM.createRegion(o);

    const tundra = R({ name: 'Băng nguyên Hàn Sơn', terrain: 'tundra', shape: 'rect', aspect: 2.3, area: 250, x: -170, y: -395, elev: 700 });
    const peaks = R({ name: 'Thiên Trụ Sơn', terrain: 'mountain', shape: 'polygon', sides: 7, area: 230, x: 170, y: -340, elev: 3100, dist: { density: 70, tier4: true } });
    const pine1 = R({ name: 'Rừng Tùng Bắc', terrain: 'conifer', shape: 'polygon', sides: 6, area: 200, x: -380, y: -235, dist: { tier4: true } });
    const pine2 = R({ name: 'Rừng Sương', terrain: 'conifer', shape: 'ellipse', aspect: 1.4, area: 180, x: -170, y: -220 });
    const oak = R({ name: 'Rừng Cổ Thụ', terrain: 'forest', shape: 'polygon', sides: 5, area: 190, x: 40, y: -175, dist: { mode: 'edge', reach: 80, soft: 70, density: 85 } });

    const plain = R({ name: 'Đồng bằng Lạc Hà', terrain: 'plains', shape: 'rect', aspect: 1.45, area: 330, x: -90, y: 0, elev: 90, poi: 'capital' });
    const steppe = R({ name: 'Thảo nguyên Phong Vân', terrain: 'steppe', shape: 'ellipse', aspect: 1.6, area: 250, x: 235, y: -40, elev: 450, dist: { mode: 'center', density: 55, reach: 85, soft: 80 } });
    const city = R({ name: 'Thành bang Kim Đô', terrain: 'plains', shape: 'polygon', sides: 8, area: 70, x: -345, y: -20, noise: 0, color: '#d8b46a', poi: 'fortress', dist: { density: 12 } });
    const lake = R({ name: 'Hồ Gương', terrain: 'lake', shape: 'ellipse', aspect: 1.5, area: 34, x: 250, y: -45, parentId: steppe.id, noise: 5, elev: 430 });

    const desert = R({ name: 'Sa mạc Xích Sa', terrain: 'desert', shape: 'polygon', sides: 6, area: 280, x: 150, y: 215, elev: 350, dist: { tier4: true, density: 55 } });
    const plateau = R({ name: 'Cao nguyên Thạch Bàn', terrain: 'plateau', shape: 'rect', aspect: 1.3, area: 210, x: -120, y: 235, elev: 1300 });
    const volcano = R({ name: 'Hỏa Diệm Sơn', terrain: 'volcanic', terrain2: 'mountain', shape: 'circle', area: 120, x: 395, y: 215, elev: 1900, dist: { mode: 'center', density: 80, reach: 90, soft: 60, tier4: true } });

    const swamp = R({ name: 'Đầm Mộ Vũ', terrain: 'swamp', shape: 'ellipse', aspect: 1.2, area: 140, x: -370, y: 150, elev: 12, poi: 'ruin' });
    const jungle = R({ name: 'Rừng Nam Hải', terrain: 'jungle', shape: 'polygon', sides: 6, area: 210, x: -330, y: 330, elev: 140, poi: 'port', dist: { tier4: true } });
    const isle = R({ name: 'Đảo Lưu Ly', terrain: 'magic', shape: 'circle', area: 62, x: 470, y: -190, elev: 500, pinned: true, poi: 'temple', dist: { density: 55 } });
    const isle2 = R({ name: 'Đảo Trúc', terrain: 'bamboo', shape: 'ellipse', aspect: 1.5, area: 40, x: 500, y: 60, elev: 120, pinned: true });

    const seaN = R({ name: 'Biển Bắc Hàn', terrain: 'deepsea', shape: 'ellipse', aspect: 2.2, area: 36, x: 330, y: -350, pinned: true, noise: 10 });
    const seaE = R({ name: 'Biển Đông Lưu', terrain: 'sea', shape: 'ellipse', aspect: 0.6, area: 36, x: 500, y: 300, pinned: true, noise: 10 });
    const seaS = R({ name: 'Vịnh Nam Hải', terrain: 'sea', shape: 'ellipse', aspect: 2, area: 36, x: -470, y: 350, pinned: true, noise: 10, color: '#6fb0c4' });
    const seaW = R({ name: 'Biển Tây Vụ', terrain: 'deepsea', shape: 'ellipse', aspect: 0.6, area: 36, x: -510, y: -260, pinned: true, noise: 10 });

    const L = (a, b, type) => { GM.link(a.id, b.id); if (type) GM.setBorderType(a.id, b.id, type); };
    L(tundra, pine1); L(tundra, pine2, 'river'); L(tundra, peaks, 'mountain');
    L(peaks, oak, 'mountain'); L(peaks, steppe, 'mountain');
    L(pine1, pine2); L(pine2, oak); L(pine1, city);
    L(pine2, plain, 'river'); L(oak, plain, 'river'); L(oak, steppe);
    L(plain, steppe, 'river'); L(plain, city); L(plain, plateau, 'mountain'); L(plain, swamp); L(plain, desert);
    L(steppe, desert, 'chasm'); L(desert, plateau); L(desert, volcano, 'chasm');
    L(plateau, swamp, 'river'); L(plateau, jungle, 'mountain'); L(swamp, jungle, 'river'); L(city, swamp);

    // Phân khu: sông và núi nằm giữa một vùng khi vùng đó gồm nhiều vùng con
    GM.sectorize(plain.id);
    const ps = plain.sector.slots;
    const part = i => GM.get(plain.sector.slots[i]);
    GM.mergeParts(ps[1], ps[2]);                 // Bắc + Đông Bắc
    GM.mergeParts(ps[5], ps[6]);                 // Nam + Tây Nam
    Object.assign(part(1), { name: 'Rừng thưa Lạc Bắc', terrain2: 'forest' });
    part(1).dist.density = 70;
    Object.assign(part(5), { name: 'Chân núi Thạch Bàn', terrain: 'plateau', elev: 900 });
    Object.assign(part(7), { name: 'Đồng lúa Tây Hà', poi: 'village' });
    Object.assign(part(3), { name: 'Bãi Đông Hà', poi: 'city' });
    part(0).name = 'Kinh kỳ Lạc Hà';
    part(0).poi = 'none';
    GM.setBorderType(part(0).id, part(3).id, 'river');
    GM.setBorderType(part(0).id, part(7).id, 'river');
    GM.setBorderType(part(0).id, part(1).id, 'river');
    GM.setBorderType(part(4).id, part(3).id, 'river');
    plain.sector.warps.push({ ax: 0.42, ay: 0.02, dx: 0.1, dy: -0.12, r: 0.34 });

    GM.sectorize(plateau.id);
    const pl = i => GM.get(plateau.sector.slots[i]);
    GM.mergeParts(pl(1).id, pl(2).id);
    GM.mergeParts(pl(1).id, pl(8).id);
    Object.assign(pl(1), { name: 'Sườn bắc Thạch Bàn', elev: 900 });
    GM.mergeParts(pl(4).id, pl(5).id);
    GM.mergeParts(pl(4).id, pl(6).id);
    Object.assign(pl(4), { name: 'Rừng dốc Thạch Nam', terrain2: 'forest', elev: 1100 });
    pl(4).dist.density = 75;
    GM.setBorderType(pl(0).id, pl(4).id, 'chasm');

    // Họa tiết dồn về biên chung với một vùng đang tiếp giáp
    desert.dist = { mode: 'toward', targets: [volcano.id, steppe.id], density: 70, reach: 75, soft: 85, tier4: true };

    // Nhóm nhiều cấp, một vùng có thể thuộc nhiều nhóm
    const north = GM.createGroup('Liên minh Bắc Địa');
    north.members = [tundra.id, peaks.id];
    const woods = GM.createGroup('Rừng Đại Ngàn', north.id);
    woods.members = [pine1.id, pine2.id, oak.id];
    const realm = GM.createGroup('Vương quốc Trung Nguyên');
    realm.members = [plain.id, steppe.id, city.id];
    const south = GM.createGroup('Nam Hoang');
    south.members = [desert.id, plateau.id, volcano.id];
    const basin = GM.createGroup('Lưu vực Lạc Hà');
    basin.members = [oak.id, swamp.id, jungle.id];

    // Địa hình ven biên, đặt riêng từng phía
    // (bờ biển là biên giữa vùng đất và vùng biển gần nhất, nên đặt cho mọi vùng biển)
    for (const sea of [seaN, seaE, seaS, seaW]) {
      side(jungle.id, sea.id, jungle.id, 'mangrove', 85);
      side(tundra.id, sea.id, tundra.id, 'icewall', 70);
      side(desert.id, sea.id, desert.id, 'cliffs', 60);
    }
    side(plain.id, steppe.id, steppe.id, 'reeds', 60);

    st.map.kmPerUnit = 2; st.map.frameW = 2300; st.map.frameH = 1640;
    st.selectedId = plain.id;
    GM.settle(1200);
  }

  // Quần đảo: các đảo rời, không khai báo tiếp giáp, không khung
  function archipelago() {
    reset();
    const st = GM.state;
    st.physics.macro = 'archipelago';
    st.map.frameOn = false;
    const defs = [
      ['Đảo Rồng', 'jungle', 220, 'polygon', -120, -60, 'port'], ['Đảo Hỏa', 'volcanic', 120, 'circle', 180, -150, 'none'],
      ['Đảo San Hô', 'plains', 90, 'ellipse', 250, 90, 'village'], ['Đảo Sương', 'conifer', 140, 'polygon', -300, 140, 'tower'],
      ['Đảo Cát', 'desert', 70, 'ellipse', 20, 210, 'none'], ['Đảo Băng', 'tundra', 110, 'rect', -260, -240, 'ruin'],
      ['Đảo Đá', 'mountain', 60, 'polygon', 380, -30, 'none'], ['Bãi Lau', 'swamp', 55, 'ellipse', 60, -260, 'none']
    ];
    const made = defs.map(([name, terrain, area, shape, x, y, poi], i) =>
      GM.createRegion({ name, terrain, area, shape, x, y, poi, aspect: 1 + (i % 3) * 0.35, sides: 5 + (i % 4), rotation: i * 37 }));
    GM.link(made[0].id, made[4].id);
    GM.setBorderType(made[0].id, made[4].id, 'river');
    const g = GM.createGroup('Quần đảo Phong Ba');
    g.members = made.slice(0, 5).map(r => r.id);
    side(made[0].id, 0, made[0].id, 'mangrove', 60);
    GM.settle(300);
  }

  function blank() {
    reset();
    GM.createRegion({ name: 'Vùng đầu tiên', terrain: 'plains', area: 180, x: 0, y: 0 });
  }

  // Sinh ngẫu nhiên: một chuỗi vùng nối nhau, thêm vài nhánh, rải loại biên và nhóm
  function random() {
    reset();
    const st = GM.state;
    st.map.seed = Math.floor(Math.random() * 99999);
    const land = ['plains', 'steppe', 'forest', 'conifer', 'jungle', 'mountain', 'plateau', 'desert', 'swamp', 'tundra', 'volcanic', 'bamboo'];
    const shapes = ['rect', 'ellipse', 'polygon', 'polygon', 'circle'];
    const first = ['Bắc', 'Hoàng', 'Lục', 'Tây', 'Nam', 'Đông', 'Trường', 'Vân', 'Cửu', 'Thanh', 'Hắc', 'Bạch'];
    const second = ['Hải', 'Sơn', 'Giang', 'Đô', 'Vịnh', 'Lĩnh', 'Nguyên', 'Đồn', 'Long', 'Khê', 'Lâm', 'Châu'];
    const count = 9 + Math.floor(Math.random() * 5);
    const made = [];
    for (let i = 0; i < count; i++) {
      const t = i / (count - 1);
      const terrain = land[Math.floor(Math.random() * land.length)];
      made.push(GM.createRegion({
        name: first[Math.floor(Math.random() * first.length)] + ' ' + second[Math.floor(Math.random() * second.length)],
        terrain, shape: shapes[Math.floor(Math.random() * shapes.length)],
        sides: 4 + Math.floor(Math.random() * 5), aspect: 0.6 + Math.random() * 1.4, rotation: Math.floor(Math.random() * 180),
        area: 110 + Math.floor(Math.random() * 190),
        x: (t - 0.5) * 520 + (Math.random() - 0.5) * 120, y: Math.sin(t * Math.PI * 2) * 160 + (Math.random() - 0.5) * 140,
        elev: Math.round((GM.TERRAINS[terrain].elev * (0.6 + Math.random() * 0.9)) / 50) * 50
      }));
    }
    const types = ['normal', 'normal', 'river', 'mountain', 'normal', 'chasm', 'river'];
    for (let i = 1; i < made.length; i++) {
      const j = Math.random() < 0.7 ? i - 1 : Math.floor(Math.random() * i);
      GM.link(made[i].id, made[j].id);
      GM.setBorderType(made[i].id, made[j].id, types[Math.floor(Math.random() * types.length)]);
    }
    const g1 = GM.createGroup('Liên bang phía Tây'), g2 = GM.createGroup('Vương quốc phía Đông');
    const half = Math.floor(made.length / 2);
    g1.members = made.slice(0, half).map(r => r.id);
    g2.members = made.slice(half).map(r => r.id);
    const lakeHost = made[Math.floor(Math.random() * made.length)];
    GM.createRegion({ name: 'Hồ ' + second[Math.floor(Math.random() * second.length)], terrain: 'lake', shape: 'ellipse', aspect: 1.4, area: 26, x: lakeHost.x, y: lakeHost.y, parentId: lakeHost.id, noise: 5 });
    GM.settle(420);
  }

  GM.presets = { continent, archipelago, blank, random };
})();
