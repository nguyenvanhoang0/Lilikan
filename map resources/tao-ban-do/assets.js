'use strict';
/*
 * Danh mục tài nguyên ảnh: nền (Lilikan-Nen-Map) và họa tiết (Lilikan-Sprites).
 * Mọi đường dẫn tính từ thư mục chứa trang, không tải gì từ mạng.
 * Ảnh chỉ được tải khi có vùng cần tới (tải lười), tải xong thì báo vẽ lại.
 */
const GM = (window.GM = {});

GM.SPRITE_DIR = 'Lilikan-Sprites/';
GM.TEX_DIR = 'Lilikan-Nen-Map/';

// Tên ngắn cho các thư mục họa tiết
const K = {
  dead: '01-Cay/Cay-kho/cay-kho-',
  pine: '01-Cay/La-kim/la-kim-',
  leaf: '01-Cay/La-rong/la-rong-',
  mang: '01-Cay/Ngap-man/ngap-man-',
  trop: '01-Cay/Nhiet-doi/nhiet-doi-',
  bamb: '01-Cay/Tre/tre-',
  bush: '02-Co-Bui-Hoa/co-bui-hoa-',
  wood: '03-Rung/rung-',
  rock: '04-Nui/Nui-da/nui-da-',
  volc: '04-Nui/Nui-lua/nui-lua-',
  hill: '04-Nui/Nui-rung-Doi/nui-rung-doi-',
  snowm: '04-Nui/Nui-tuyet/nui-tuyet-',
  mesa: '04-Nui/Sa-mac/sa-mac-',
  ice: '05-Mat-dat/Bang/bang-',
  sand: '05-Mat-dat/Cat/cat-',
  stone: '05-Mat-dat/Da/da-',
  snow: '05-Mat-dat/Tuyet/tuyet-',
  cliff: '06-Vach-da/vach-da-',
  frost: '07-Bang-tuyet/bang-tuyet-',
  bog: '08-Dam-lay/dam-lay-',
  sea: '09-Bien/bien-',
  magic: '10-Ky-ao/ky-ao-'
};

// Hậu tố tên tệp theo số thứ tự (đúng tên trong repo)
const SUFFIX = {
  dead: { 1: '' },
  pine: { 1: '-thong', 2: '-thong', 3: '-thong', 4: '-thong', 5: '-tung', 6: '-tung', 7: '-tung', 8: '-tung', 9: '-thong-phu-tuyet' },
  leaf: { 1: '-cay-co-thu', 2: '-cay-da', 3: '-cay-lieu', 4: '-cay-la-thu', 5: '-cay-bach-duong', 6: '-cay-tan-o', 7: '', 8: '', 9: '', 10: '', 11: '-cay-non', 12: '-cay-tan-nho', 13: '-cay-tan-tang', 14: '-cay-tan-o', 15: '-cay-co-thu' },
  mang: { 1: '', 2: '-re-chong-non', 3: '-re-chong-nho', 4: '-re-chong-mat-nuoc', 5: '-re-chong-than-nghieng', 6: '-re-chong-tan-lon' },
  trop: { 1: '-cay-co', 2: '-cay-dua', 3: '-cay-chuoi', 4: '', 5: '', 6: '', 7: '', 8: '-co-nho', 9: '-co-co-qua', 10: '-co-than-cong', 11: '-co-than-thang' },
  bamb: { 1: '-bui-tre', 2: '-tre-non', 3: '-bui-tre', 4: '-bui-tre-tan-manh', 5: '-bui-tre-ram' },
  bush: { 1: '-bui-co', 2: '-bui-qua-do', 3: '-bui-hoa', 4: '-duong-xi', 5: '-bui-gai', 6: '-cum-nam', 7: '-hoa-sung', 8: '-co-bong-lau', 9: '-co-kho', 10: '-xuong-rong-cot', 11: '-xuong-rong-tai-tho', 12: '-goc-cay', 13: '-co-va-bui-thap', 14: '-co-va-bui-thap', 15: '-co-va-bui-thap', 16: '-co-va-bui-thap', 17: '-lau-say', 18: '-lau-say', 19: '-lau-say', 20: '-lau-say', 21: '-bui-co-kho' },
  wood: { 1: '-rung-la-rong-cum-nho', 2: '-rung-la-rong-cum-cong', 3: '-dai-rung-la-rong', 4: '-rung-la-rong-cum-lon', 5: '-rung-sam-cum-nho', 6: '-rung-la-kim-cum-cong', 7: '-dai-rung-la-kim', 8: '-rung-la-kim-cum-lon', 9: '-rung-nhiet-doi', 10: '-rung-tan-day', 11: '-rung-la-thu', 12: '-rung-xanh-tham' },
  rock: { 1: '', 2: '', 3: '', 4: '', 5: '-nui-da-hai-dinh', 6: '-nui-da-phan-tang' },
  volc: { 1: '-mieng-nui-lua', 2: '-nui-lua-boc-khoi', 3: '-cum-dinh-da-den', 4: '-nui-lua-chay-tran' },
  hill: { 1: '-mom-da-phu-xanh', 2: '-nui-rung-mot-dinh', 3: '-cum-nui-rung', 4: '-khoi-nui-rung', 5: '-tru-da-phu-xanh', 6: '-doi-rung', 7: '-day-nui-rung', 8: '-nui-rung-dinh-tuyet' },
  snowm: { 1: '', 2: '', 3: '', 4: '', 5: '-nui-tuyet-mot-dinh', 6: '-nui-tuyet-nhieu-dinh' },
  mesa: { 1: '-thap-da-sa-mac', 2: '-cao-nguyen-sa-mac', 3: '-nui-cat-hai-dinh', 4: '-cum-nui-da-sa-mac' },
  ice: { 1: '', 2: '', 3: '', 4: '' },
  sand: { 1: '', 2: '', 3: '', 4: '' },
  stone: { 1: '', 2: '', 3: '', 4: '' },
  snow: { 1: '', 2: '', 3: '', 4: '' },
  cliff: { 1: '-vach-thap', 2: '-vach-cong', 3: '-vach-chu-v', 4: '-vach-hai-tang', 5: '-vach-cong-cao', 6: '-khe-re-nhanh', 7: '-da-vun', 8: '-mo-da-det' },
  frost: { 1: '-con-tuyet', 2: '-day-con-tuyet', 3: '-vach-bang', 4: '-bang-vun', 5: '-khe-bang', 6: '-ho-dong-bang', 7: '-tinh-the-nhon', 8: '-cum-tinh-the' },
  bog: { 1: '-cay-kho-don', 2: '-cum-cay-kho-nho', 3: '-cum-cay-kho-vua', 4: '-rung-cay-kho', 5: '-lau-say-sui-bot', 6: '-goc-cay-trong-dam', 7: '-dam-sui-khoi', 8: '-dam-lay-cay-kho' },
  sea: { 1: '-cot-da-bien', 2: '-dao-da-thap', 3: '-dao-mot-dinh', 4: '-cum-dao-da', 5: '-cum-song', 6: '-song-lon', 7: '-xoay-nuoc-nho', 8: '-xoay-nuoc-sau', 9: '-dan-ca-thua', 10: '-dan-ca-dong', 11: '-ca-heo', 12: '-ca-voi' },
  magic: { 1: '-hoa-thach-bo-xuong', 2: '-hoa-thach-bo-xuong-duoi-dai', 3: '-cong-dich-chuyen', 4: '-cum-tinh-the', 5: '-vet-nut-sau', 6: '-song-dung-nham', 7: '-ho-xoay-sau', 8: '-cum-nam-nau', 9: '-cum-nam-rung', 10: '-nam-phat-sang', 11: '-dam-sui-bot', 12: '-cum-tinh-the-da-sac', 13: '-xoay-nuoc-da-sac', 14: '-bo-xuong', 15: '-khe-vuc', 16: '-dong-dung-nham' }
};

// s('pine', 1, 5) -> ['01-Cay/La-kim/la-kim-01-thong', '01-Cay/La-kim/la-kim-05-tung']
function s(fam, ...nums) {
  return nums.map(n => K[fam] + String(n).padStart(2, '0') + SUFFIX[fam][n]);
}

/*
 * Bộ họa tiết. Mỗi bộ có 4 bậc: bậc 1 là một vật đơn, bậc càng lớn thì dùng hình riêng
 * chứa nhiều vật hơn (ví dụ một khóm rừng). `sizes` là cỡ vẽ của từng bậc theo đơn vị bản đồ.
 */
GM.DECOR = {
  grass:      { sizes: [11, 16, 24, 32], tiers: [s('bush', 1, 13), s('bush', 14, 3), s('bush', 15), s('bush', 16)] },
  drygrass:   { sizes: [11, 16, 22, 30], tiers: [s('bush', 9, 21), s('bush', 8), s('bush', 14), s('bush', 16)] },
  broadleaf:  { sizes: [20, 27, 36, 50], tiers: [s('leaf', 7, 12, 5), s('leaf', 8, 13), [...s('leaf', 9), ...s('wood', 1)], s('wood', 4, 2, 10)] },
  conifer:    { sizes: [20, 27, 36, 50], tiers: [s('pine', 1, 5), s('pine', 2, 6), [...s('pine', 3, 7), ...s('wood', 5)], [...s('pine', 4, 8), ...s('wood', 8)]] },
  jungle:     { sizes: [21, 28, 37, 50], tiers: [s('trop', 2, 4, 3), s('trop', 5), s('trop', 6), [...s('trop', 7), ...s('wood', 9)]] },
  bamboo:     { sizes: [18, 24, 32, 42], tiers: [s('bamb', 2), s('bamb', 1, 3), s('bamb', 4), s('bamb', 5)] },
  mountain:   { sizes: [14, 32, 44, 60], tiers: [s('stone', 1, 2), s('rock', 1, 6), s('rock', 2, 5), s('rock', 3, 4)] },
  snowmount:  { sizes: [16, 32, 44, 60], tiers: [[...s('snow', 1), ...s('frost', 1)], s('snowm', 1, 5), s('snowm', 2, 6), s('snowm', 3, 4)] },
  forestmount:{ sizes: [22, 32, 44, 58], tiers: [s('hill', 1, 6), s('hill', 2, 5), s('hill', 3, 7), s('hill', 4, 8)] },
  foresthill: { sizes: [22, 28, 38, 50], tiers: [s('hill', 6), s('hill', 1, 6), s('hill', 3), s('hill', 7)] },
  desertmount:{ sizes: [16, 30, 42, 56], tiers: [s('sand', 2), s('mesa', 1, 3), s('mesa', 2, 4), s('mesa', 4, 2)] },
  volcano:    { sizes: [18, 32, 44, 58], tiers: [[...s('magic', 5), ...s('volc', 3)], s('volc', 1), [...s('volc', 2), ...s('magic', 6)], [...s('volc', 4), ...s('magic', 16)]] },
  plateau:    { sizes: [13, 24, 36, 50], tiers: [[...s('cliff', 7), ...s('stone', 2)], [...s('cliff', 8), ...s('stone', 4)], [...s('stone', 3), ...s('cliff', 4)], s('mesa', 2)] },
  desert:     { sizes: [15, 22, 32, 44], tiers: [[...s('sand', 1), ...s('bush', 10, 11)], s('sand', 2), s('sand', 3), [...s('sand', 4), ...s('mesa', 3)]] },
  swamp:      { sizes: [14, 22, 30, 40], tiers: [[...s('bush', 17, 7), ...s('bog', 5)], [...s('bush', 18), ...s('bog', 6)], [...s('bush', 19), ...s('bog', 7)], [...s('bush', 20), ...s('bog', 8)]] },
  deadswamp:  { sizes: [18, 26, 34, 44], tiers: [[...s('bog', 1), ...s('dead', 1)], s('bog', 2), s('bog', 3), s('bog', 4, 8)] },
  mangrove:   { sizes: [18, 26, 34, 44], tiers: [s('mang', 2, 3), s('mang', 1, 5), s('mang', 4), s('mang', 6)] },
  tundra:     { sizes: [15, 22, 32, 44], tiers: [[...s('snow', 1), ...s('frost', 4)], [...s('snow', 2), ...s('frost', 1)], [...s('snow', 3), ...s('frost', 2), ...s('ice', 1)], [...s('snow', 4), ...s('ice', 4)]] },
  snowforest: { sizes: [20, 27, 36, 50], tiers: [s('pine', 9), [...s('pine', 9), ...s('pine', 2)], [...s('pine', 3), ...s('frost', 2)], s('pine', 4)] },
  lake:       { sizes: [12, 16, 20, 24], tiers: [s('bush', 7), s('bush', 7), s('bush', 7), s('bush', 7)] },
  frozenlake: { sizes: [14, 22, 30, 38], tiers: [s('frost', 4), s('frost', 6), s('ice', 3), s('ice', 1)] },
  sea:        { sizes: [20, 28, 36, 46], tiers: [s('sea', 5, 9), s('sea', 6, 10, 1), s('sea', 2, 11, 7), s('sea', 4, 12, 8, 3)] },
  magic:      { sizes: [16, 24, 34, 44], tiers: [s('magic', 8, 4), s('magic', 9, 12), s('magic', 10, 3), s('magic', 13, 7)] },
  waste:      { sizes: [15, 24, 34, 44], tiers: [[...s('bush', 5, 12), ...s('dead', 1)], [...s('magic', 14), ...s('cliff', 6)], s('magic', 1), s('magic', 15, 2)] },
  savanna:    { sizes: [14, 24, 32, 42], tiers: [[...s('bush', 9), ...s('leaf', 11)], [...s('leaf', 6), ...s('bush', 8)], s('leaf', 14), s('leaf', 15)] },
  parkland:   { sizes: [13, 22, 30, 40], tiers: [[...s('bush', 1, 3), ...s('leaf', 11)], [...s('leaf', 12), ...s('bush', 2)], s('leaf', 13, 8), s('wood', 1)] },
  // Các bộ chỉ dùng cho ven biên
  cliffs:     { sizes: [20, 26, 32, 38], tiers: [s('cliff', 1, 2), s('cliff', 3, 5), s('cliff', 4), s('cliff', 4)] },
  reeds:      { sizes: [14, 20, 28, 36], tiers: [s('bush', 17), s('bush', 18), s('bush', 19), s('bush', 20)] },
  icewall:    { sizes: [20, 26, 32, 38], tiers: [s('frost', 3), s('frost', 3, 7), s('frost', 8), s('ice', 4)] }
};

/*
 * Loại địa hình của vùng. `tex` là nền, `decor` là bộ họa tiết, `relief` là độ gồ ghề (m)
 * cộng thêm vào trường độ cao, `elev` là độ cao mặc định (m), `density` là mật độ mặc định (%).
 */
GM.TERRAINS = {
  plains:   { label: 'Đồng bằng',        color: '#b9d796', tex: '01-Dat-xanh/nen-dat-xanh-01-dong-co-nhat',       decor: 'grass',     relief: 30,  elev: 80,   density: 30 },
  steppe:   { label: 'Thảo nguyên',      color: '#d4d27e', tex: '01-Dat-xanh/nen-dat-xanh-02-dong-co-nhat-xanh',  decor: 'drygrass',  relief: 60,  elev: 400,  density: 35 },
  forest:   { label: 'Rừng lá rộng',     color: '#5da063', tex: '01-Dat-xanh/nen-dat-xanh-04-dong-co-ram',        decor: 'broadleaf', relief: 80,  elev: 250,  density: 75 },
  conifer:  { label: 'Rừng lá kim',      color: '#4f8a6a', tex: '01-Dat-xanh/nen-dat-xanh-03-dong-co-am',         decor: 'conifer',   relief: 120, elev: 700,  density: 75 },
  jungle:   { label: 'Rừng nhiệt đới',   color: '#3f8f52', tex: '01-Dat-xanh/nen-dat-xanh-04-dong-co-ram',        decor: 'jungle',    relief: 80,  elev: 150,  density: 80 },
  bamboo:   { label: 'Rừng tre',         color: '#8fbf6a', tex: '01-Dat-xanh/nen-dat-xanh-02-dong-co-nhat-xanh',  decor: 'bamboo',    relief: 60,  elev: 200,  density: 65 },
  mountain: { label: 'Vùng núi',         color: '#a8a79c', tex: '03-Da-Dat-kho/nen-dat-kho-01-dat-da-xam',        decor: 'mountain',  relief: 700, elev: 1800, density: 60 },
  plateau:  { label: 'Cao nguyên',       color: '#cfa67c', tex: '03-Da-Dat-kho/nen-dat-kho-02-dat-nut-xam',       decor: 'plateau',   relief: 150, elev: 1200, density: 35 },
  desert:   { label: 'Sa mạc',           color: '#ebd197', tex: '02-Cat-Sa-mac/nen-cat-02-sa-mac-cam',            decor: 'desert',    relief: 70,  elev: 300,  density: 40 },
  swamp:    { label: 'Đầm lầy',          color: '#6e8c74', tex: '01-Dat-xanh/nen-dat-xanh-03-dong-co-am',         decor: 'swamp',     relief: 10,  elev: 10,   density: 55 },
  tundra:   { label: 'Băng nguyên',      color: '#e6f0f7', tex: '04-Tuyet/nen-tuyet-01-tuyet-trang',              decor: 'tundra',    relief: 80,  elev: 500,  density: 40 },
  volcanic: { label: 'Đất núi lửa',      color: '#5b4a4a', tex: '06-Ky-ao-Nui-lua/nen-ky-ao-03-nham-thach-den',   decor: 'volcano',   relief: 500, elev: 1400, density: 45 },
  waste:    { label: 'Đất hoang',        color: '#c9bfc9', tex: '06-Ky-ao-Nui-lua/nen-ky-ao-01-dat-nut-tim-nhat', decor: 'waste',     relief: 60,  elev: 350,  density: 30 },
  magic:    { label: 'Vùng kỳ ảo',       color: '#6b4c7a', tex: '06-Ky-ao-Nui-lua/nen-ky-ao-02-vung-tim-dam',     decor: 'magic',     relief: 90,  elev: 450,  density: 40 },
  lake:     { label: 'Hồ nước',          color: '#8fcfe6', tex: '05-Nuoc-Bien/nen-nuoc-03-ho-xanh-nhat',          decor: 'lake',      relief: 0,   elev: 60,   density: 8,  water: 'lake' },
  sea:      { label: 'Vùng biển',        color: '#5b93b4', tex: '05-Nuoc-Bien/nen-nuoc-04-bien',                  decor: 'sea',       relief: 0,   elev: 0,    density: 4,  water: 'sea' },
  deepsea:  { label: 'Biển sâu',         color: '#2f5670', tex: '05-Nuoc-Bien/nen-nuoc-06-bien-sau',              decor: 'sea',       relief: 0,   elev: 0,    density: 3,  water: 'sea' }
};

// Nền của biển trống (phần không có đất)
GM.SEA_TEX = '05-Nuoc-Bien/nen-nuoc-04-bien';

/*
 * Địa hình kết hợp: hai loại địa hình trên cùng một vùng cho ra một hình minh họa mới.
 * Khóa là hai mã xếp theo thứ tự chữ cái, nối bằng dấu cộng.
 */
GM.COMBOS = {
  'forest+mountain':  { label: 'Núi rừng',            decor: 'forestmount' },
  'jungle+mountain':  { label: 'Núi rừng nhiệt đới',  decor: 'forestmount' },
  'conifer+mountain': { label: 'Núi rừng lá kim',     decor: 'forestmount' },
  'mountain+tundra':  { label: 'Núi tuyết',           decor: 'snowmount' },
  'desert+mountain':  { label: 'Núi sa mạc',          decor: 'desertmount' },
  'mountain+volcanic':{ label: 'Núi lửa',             decor: 'volcano' },
  'desert+plateau':   { label: 'Cao nguyên sa mạc',   decor: 'desertmount' },
  'forest+plateau':   { label: 'Đồi rừng',            decor: 'foresthill' },
  'conifer+plateau':  { label: 'Đồi rừng',            decor: 'foresthill' },
  'forest+swamp':     { label: 'Rừng ngập mặn',       decor: 'mangrove' },
  'jungle+swamp':     { label: 'Rừng ngập mặn',       decor: 'mangrove' },
  'conifer+tundra':   { label: 'Rừng tuyết',          decor: 'snowforest' },
  'forest+tundra':    { label: 'Rừng tuyết',          decor: 'snowforest' },
  'forest+plains':    { label: 'Đồng cỏ cây bụi',     decor: 'parkland' },
  'forest+steppe':    { label: 'Xavan',               decor: 'savanna' },
  'jungle+steppe':    { label: 'Xavan',               decor: 'savanna' },
  'desert+steppe':    { label: 'Bán hoang mạc',       decor: 'drygrass' },
  'swamp+waste':      { label: 'Đầm cây khô',         decor: 'deadswamp' },
  'lake+tundra':      { label: 'Hồ đóng băng',        decor: 'frozenlake' },
  'lake+swamp':       { label: 'Hồ lau sậy',          decor: 'reeds' },
  'plateau+tundra':   { label: 'Cao nguyên tuyết',    decor: 'tundra' },
  'tundra+waste':     { label: 'Hoang mạc băng',      decor: 'icewall' }
};

// Họa tiết ven biên, đặt riêng cho từng phía của một đường biên
GM.SIDE_DECOR = {
  none: 'Không có', broadleaf: 'Dải rừng lá rộng', conifer: 'Dải rừng lá kim', jungle: 'Dải cọ dừa',
  reeds: 'Lau sậy', mangrove: 'Rừng ngập mặn', cliffs: 'Vách đá', mountain: 'Đá núi',
  desert: 'Cồn cát', icewall: 'Vách băng', grass: 'Bụi cỏ'
};

/*
 * Trả về bộ họa tiết thực dùng cho một vùng. Lớp họa tiết đọc lớp độ cao: vùng núi và rừng
 * nằm trên đường tuyết tự phủ tuyết khi tác giả chưa chọn địa hình kết hợp.
 */
GM.resolveDecor = function (region, snowline) {
  const t1 = region.terrain;
  let t2 = region.terrain2 || '';
  if (!t2 && region.elev >= snowline && (t1 === 'mountain' || t1 === 'conifer' || t1 === 'forest' || t1 === 'plateau')) t2 = 'tundra';
  if (!t2 || t2 === t1) return { label: GM.TERRAINS[t1].label, decor: GM.DECOR[GM.TERRAINS[t1].decor], combo: false };
  const key = [t1, t2].sort().join('+');
  const c = GM.COMBOS[key];
  if (c) return { label: c.label, decor: GM.DECOR[c.decor], combo: true };
  // Cặp chưa có hình riêng: trộn xen kẽ hai bộ
  const a = GM.DECOR[GM.TERRAINS[t1].decor], b = GM.DECOR[GM.TERRAINS[t2].decor];
  return {
    label: GM.TERRAINS[t1].label + ' · ' + GM.TERRAINS[t2].label,
    decor: { sizes: a.sizes.map((v, i) => (v + b.sizes[i]) / 2), tiers: a.tiers.map((t, i) => [...t, ...b.tiers[i]]) },
    combo: true
  };
};

// ---------- Tải ảnh ----------

GM.assets = { sprites: new Map(), textures: new Map(), pending: 0, onLoaded: null };

function notifyLoaded() {
  if (GM.assets.onLoaded) GM.assets.onLoaded();
}

/*
 * Lấy họa tiết. Trả về null khi ảnh chưa tải xong. Ảnh gốc lớn (300 đến 600 px) nên giữ thêm
 * một bản thu nhỏ để vẽ nhanh và đỡ răng cưa khi họa tiết chỉ cao vài chục điểm ảnh.
 */
GM.sprite = function (key) {
  let e = GM.assets.sprites.get(key);
  if (e) return e.ready ? e : null;
  e = { ready: false, img: new Image(), small: null, w: 1, h: 1 };
  GM.assets.sprites.set(key, e);
  GM.assets.pending++;
  e.img.onload = () => {
    e.w = e.img.naturalWidth;
    e.h = e.img.naturalHeight;
    const k = Math.min(1, 160 / Math.max(e.w, e.h));
    const c = document.createElement('canvas');
    c.width = Math.max(1, Math.round(e.w * k));
    c.height = Math.max(1, Math.round(e.h * k));
    const cx = c.getContext('2d');
    cx.imageSmoothingQuality = 'high';
    cx.drawImage(e.img, 0, 0, c.width, c.height);
    e.small = c;
    e.ready = true;
    GM.assets.pending--;
    notifyLoaded();
  };
  e.img.onerror = () => { e.failed = true; GM.assets.pending--; };
  e.img.src = GM.SPRITE_DIR + key + '.png';
  return null;
};

/*
 * Lấy nền. Ô nền được ghép gương 2x2 để chắc chắn liền mạch khi lặp.
 */
GM.texture = function (key) {
  let e = GM.assets.textures.get(key);
  if (e) return e.ready ? e : null;
  e = { ready: false, canvas: null };
  GM.assets.textures.set(key, e);
  GM.assets.pending++;
  const img = new Image();
  img.onload = () => {
    const half = 512;
    const c = document.createElement('canvas');
    c.width = c.height = half * 2;
    const cx = c.getContext('2d');
    cx.imageSmoothingQuality = 'high';
    for (let i = 0; i < 4; i++) {
      const fx = i % 2, fy = i >> 1;
      cx.save();
      cx.translate(fx ? half * 2 : 0, fy ? half * 2 : 0);
      cx.scale(fx ? -1 : 1, fy ? -1 : 1);
      cx.drawImage(img, 0, 0, half, half);
      cx.restore();
    }
    e.canvas = c;
    e.ready = true;
    GM.assets.pending--;
    notifyLoaded();
  };
  img.onerror = () => { e.failed = true; GM.assets.pending--; };
  img.src = GM.TEX_DIR + key + '.png';
  return null;
};

// Kích thước thế giới của một ô nền đã ghép gương (2 ô gốc)
GM.TEX_WORLD = 620;
