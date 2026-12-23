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
      assert.equal(m.effectiveLayout(layout, two, gap), layout);
      assert.equal(m.effectiveLayout(layout, two - 1, gap), "one");
    }
    assert.equal(m.effectiveLayout("col3", three, gap), "col3");
    assert.equal(m.effectiveLayout("col3", three - 1, gap), "col2");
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

test("stacked_rows_keep_one_fifth_of_divisible_height", () => {
  // 500 px chia được: vùng cao 548 px trừ hai lề và một khe 16 px.
  const area = { width: 1344, height: 548 };
  for (const [change, expected] of [
    [{ delta: -900 }, 100],
    [{ delta: 900 }, 400],
    [{ share: -0.9 }, 100],
  ]) {
    const ratios = m.moveGrip(
      "main2",
      {},
      area,
      "gap",
      { axis: "rows", index: 0 },
      change,
    );
    assert.deepEqual(ratios.rows, [expected, 500 - expected]);
    const placed = m.placeFrames("main2", { main2: ratios }, area, "gap");
    assert.equal(placed.cells[1].height, expected);
  }
});
