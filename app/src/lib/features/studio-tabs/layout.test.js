// Bộ thử hình học năm bố cục (phiếu P-B63; L3 mục 7). Số đo là px của vùng khung.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

let server;
let m;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../../../..", import.meta.url)),
    logLevel: "silent",
    server: { middlewareMode: true },
    // Thư mục đệm riêng và không gom phụ thuộc: các bộ thử chạy song song tranh nhau đổi tên `deps_ssr` trên Windows.
    cacheDir: "node_modules/.cache/vite-studio-layout-test",
    optimizeDeps: { noDiscovery: true, include: [] },
    ssr: { optimizeDeps: { noDiscovery: true, include: [] } },
  });
  m = await server.ssrLoadModule("/src/lib/features/studio-tabs/layout.ts");
});

after(() => server.close());

const HEIGHT = 700;
const place = (layout, width, gap = "gap", ratios = {}) =>
  m.placeFrames(layout, ratios, { width, height: HEIGHT }, gap);
const widths = (placement) => placement.cells.map((cell) => cell.width);

test("three_columns_shrink_to_two_then_one_at_exact_widths", () => {
  const expected = [
    [1344, "col3", [640, 320, 320]],
    [1264, "col3", [560, 320, 320]],
    [1263, "col2", [729, 486]],
    [928, "col2", [560, 320]],
    [927, "one", [927]],
    [1344, "col3", [640, 320, 320]],
  ];
  for (const [width, layout, cells] of expected) {
    const placement = place("col3", width);
    assert.equal(placement.layout, layout, `width ${width}`);
    assert.deepEqual(widths(placement), cells, `width ${width}`);
  }
});

test("minimum_frame_area_matches_contract_table", () => {
  for (const [gap, two, three] of [
    ["gap", 928, 1264],
    ["line", 881, 1202],
  ]) {
    for (const layout of ["col2", "main2", "top2"]) {
      assert.equal(m.effectiveLayout(layout, size(two), gap), layout);
      assert.equal(m.effectiveLayout(layout, size(two - 1), gap), "one");
    }
    assert.equal(m.effectiveLayout("col3", size(three), gap), "col3");
    assert.equal(m.effectiveLayout("col3", size(three - 1), gap), "col2");
  }
});

test("two_columns_are_60_40_from_982_and_pinned_below", () => {
  const [large, small] = widths(place("col2", 982));
  assert.ok(Math.abs(large - 0.6 * 934) <= 1);
  assert.equal(large + small, 934);
  assert.deepEqual(widths(place("col2", 960)), [560, 352]);
});

test("cells_fill_area_with_exact_gaps_at_every_width", () => {
  for (const gap of ["gap", "line"]) {
    const space = gap === "gap" ? 16 : 1;
    const pad = gap === "gap" ? 16 : 0;
    for (const layout of m.LAYOUT_IDS) {
      for (let width = 700; width <= 1920; width += 1) {
        const { cells, layout: shown } = place(layout, width, gap);
        if (shown === "one") {
          assert.deepEqual(cells, [{ left: 0, top: 0, width, height: HEIGHT }]);
          continue;
        }
        const [first, second] = cells;
        assert.equal(first.left, pad);
        assert.equal(second.left - first.left - first.width, space);
        const right = Math.max(...cells.map((c) => c.left + c.width));
        const bottom = Math.max(...cells.map((c) => c.top + c.height));
        assert.equal(right, width - pad);
        assert.equal(bottom, HEIGHT - pad);
        assert.ok(first.width >= 560 && second.width >= 320);
        assert.ok(cells.every((c) => c.width >= 320));
      }
    }
  }
});

test("stacked_layouts_place_third_cell", () => {
  const main2 = place("main2", 1344);
  const [, upper, lower] = main2.cells;
  assert.equal(upper.left, lower.left);
  assert.equal(lower.top - upper.top - upper.height, 16);
  assert.ok(Math.abs(upper.height - lower.height) <= 1);
  const top2 = place("top2", 1344);
  const [left, , bottom] = top2.cells;
  assert.equal(bottom.width, 1344 - 32);
  assert.ok(
    Math.abs(bottom.height / (left.height + bottom.height) - 0.4) < 0.01,
  );
  assert.deepEqual(
    top2.grips.map((grip) => grip.axis),
    ["columns", "rows"],
  );
});

const size = (width) => ({ width, height: HEIGHT });
const move = (layout, width, change, ratios = {}, index = 0) =>
  m.moveGrip(
    layout,
    ratios,
    size(width),
    "gap",
    { axis: "columns", index },
    change,
  );

test("arrow_step_is_five_percent_and_result_is_stable", () => {
  const ratios = move("col2", 1344, { share: m.GRIP_STEP });
  const cells = widths(place("col2", 1344, "gap", { col2: ratios }));
  // 1.296 px chia: 777 + 65.
  assert.deepEqual(cells, [842, 454]);
});

test("grip_stops_at_minimum_widths_and_keeps_chosen_ratio", () => {
  // Hẹp nhất: không dời được bên nào, nên không ghi tỷ lệ mới.
  assert.equal(move("col2", 928, { delta: 200 }), null);
  assert.equal(move("col2", 928, { delta: -200 }), null);
  // 1.000 px, chia 952: ô lớn dừng ở 560 và 632.
  const cells = (ratios) =>
    widths(place("col2", 1000, "gap", { col2: ratios }));
  assert.deepEqual(cells(move("col2", 1000, { delta: -500 })), [560, 392]);
  assert.deepEqual(cells(move("col2", 1000, { delta: 500 })), [632, 320]);
  // Đủ rộng thì ô sau có thể thành ô lớn.
  const wide = move("col2", 1344, { delta: -2000 });
  assert.deepEqual(
    widths(place("col2", 1344, "gap", { col2: wide })),
    [320, 976],
  );
});

test("every_grip_position_still_fits_minimums", () => {
  for (let width = 1264; width <= 1920; width += 41) {
    for (const index of [0, 1]) {
      let ratios = {};
      for (let delta = -1500; delta <= 1500; delta += 37) {
        const next = move("col3", width, { delta }, ratios, index);
        if (next) ratios = { col3: next };
        const cells = widths(place("col3", width, "gap", ratios));
        assert.ok(Math.max(...cells) >= 560, `${width} ${cells}`);
        assert.ok(Math.min(...cells) >= 320, `${width} ${cells}`);
        // Đặt lại đúng chỗ vừa thả, không giật.
        if (next) assert.deepEqual(cells, next.columns);
      }
    }
  }
});

test("chosen_ratio_returns_when_area_widens_again", () => {
  const chosen = { col3: { columns: [700, 500, 400], rows: [1] } };
  const before = widths(place("col3", 1900, "gap", chosen));
  for (const width of [1264, 1000, 700]) place("col3", width, "gap", chosen);
  assert.deepEqual(widths(place("col3", 1900, "gap", chosen)), before);
  assert.deepEqual(chosen.col3.columns, [700, 500, 400]);
});

test("grip_reports_percent_and_limits", () => {
  const [grip] = place("col2", 1000).grips;
  assert.deepEqual([grip.value, grip.min, grip.max], [60, 59, 66]);
  assert.equal(grip.rect.width, 16);
});

// P-B99: hàng thấp nhất 240 px; mức 20 % chỉ còn tác dụng khi phần chia được cao hơn 1.200 px.
test("stacked_rows_keep_240_px_or_one_fifth_when_higher", () => {
  for (const [height, least] of [
    [548, 240],
    [528, 240],
    [1248, 240],
    [1548, 300],
  ]) {
    const total = height - 48;
    const area = { width: 1344, height };
    for (const [change, upper] of [
      [{ delta: -2000 }, least],
      [{ delta: 2000 }, total - least],
      [{ share: -0.9 }, least],
    ]) {
      const ratios = m.moveGrip(
        "main2",
        {},
        area,
        "gap",
        { axis: "rows", index: 0 },
        change,
      );
      // Cao đúng 528 px thì hai hàng đã ở mức thấp nhất, khe không dời được.
      if (total === 2 * least) {
        assert.equal(ratios, null);
        continue;
      }
      assert.deepEqual(ratios.rows, [upper, total - upper]);
      const placed = m.placeFrames("main2", { main2: ratios }, area, "gap");
      assert.equal(placed.cells[1].height, upper);
    }
  }
});

test("layout_fits_at_exact_width_and_height", () => {
  for (const [gap, layout, width, height] of [
    ["gap", "col2", 928, 1],
    ["gap", "main2", 928, 528],
    ["gap", "top2", 928, 528],
    ["gap", "col3", 1264, 1],
    ["line", "col2", 881, 1],
    ["line", "main2", 881, 481],
    ["line", "top2", 881, 481],
    ["line", "col3", 1202, 1],
  ]) {
    const name = `${layout} ${gap}`;
    assert.equal(m.layoutFits(layout, { width, height }, gap), true, name);
    assert.equal(
      m.layoutFits(layout, { width: width - 1, height }, gap),
      false,
      name,
    );
    if (height > 1) {
      assert.equal(
        m.layoutFits(layout, { width, height: height - 1 }, gap),
        false,
        name,
      );
    }
  }
  assert.equal(m.layoutFits("one", { width: 1, height: 1 }, "gap"), true);
});

test("stacked_layouts_fall_to_two_columns_when_too_low", () => {
  const cellsAt = (layout, height) =>
    m.placeFrames(layout, {}, { width: 1344, height }, "gap");
  for (const layout of ["main2", "top2"]) {
    assert.equal(cellsAt(layout, 527).layout, "col2");
    const placed = cellsAt(layout, 528);
    assert.equal(placed.layout, layout);
    assert.ok(placed.cells.every((cell) => cell.height >= 240));
  }
  // Kéo lệch hàng ở cửa sổ cao rồi hạ thấp: hàng nhỏ vẫn giữ 240 px.
  const ratios = { main2: { columns: [3, 2], rows: [1, 4] } };
  const low = m.placeFrames(
    "main2",
    ratios,
    { width: 1344, height: 548 },
    "gap",
  );
  assert.deepEqual(
    low.cells.slice(1).map((cell) => cell.height),
    [240, 260],
  );
  // Cột không có hàng chồng thì chiều cao không ảnh hưởng.
  assert.equal(cellsAt("col3", 200).layout, "col3");
});

test("shortage_names_the_missing_direction", () => {
  const at = (layout, width, height, gap = "gap") =>
    m.layoutShortage(layout, { width, height }, gap);
  assert.equal(at("one", 100, 100), null);
  assert.equal(at("col2", 900, 200), "width");
  assert.equal(at("main2", 1400, 400), "height");
  assert.equal(at("main2", 700, 400), "both");
  // Liền khung bỏ khe và lề nên cùng bề rộng lại vừa.
  assert.equal(at("col2", 900, 700, "line"), null);
});
