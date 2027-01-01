// nhóm: relations
import { expect, test } from "@playwright/test";

// Tab Quan hệ của hồ sơ trên dữ liệu mẫu (phiếu P-E37).

const HANH = "00000000-0000-0000-0000-000000000021";
const SAU = "00000000-0000-0000-0000-000000000022";
const LAMP = "6555a091-c9f6-5541-bbf7-19b165bbb147";
const PLACE = "00000000-0000-0000-0000-000000000023";
const AUNT = "sample-profile-aunt";
const UNCLE_WIFE = "sample-profile-uncle-wife";
const GUEST = "sample-profile-guest";
const BRIDGE = "Chương 1 · Cầu Bến Gió";
const FLOOD = "Bên kia mùa nước lớn";

const tab = (page) => page.locator("[data-relations]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const radio = (scope, name) => scope.getByRole("radio", { name, exact: true });
const showView = (page, name) => choose(page, tab(page), "Cách xem", name);
const showMap = (page) => showView(page, "Mạng quan hệ");
const rows = (page) => tab(page).locator("[data-relation]");
const row = (page, text) => rows(page).filter({ hasText: text });
const removed = (page) => page.locator("[data-removed]");
const dialog = (page) => page.getByRole("dialog", { name: /^(Thêm|Sửa|Gỡ)/ });
const toast = (page) => page.locator("[data-toast]");
const map = (page) => page.locator("[data-relation-map]");
const mapNode = (page, id) => map(page).locator(`[data-node="${id}"]`);

const treeNode = (page, id) => map(page).locator(`[data-tree-node="${id}"]`);
const kin = (page, id) => page.locator(`[data-kin="${id}"]`);
const skill = (page, name) => page.locator(`[data-skill="${name}"]`);
const centerNode = (page) => map(page).locator("[data-center]");
const middleOf = ({ x, y, width, height }) => ({
  x: x + width / 2,
  y: y + height / 2,
});

async function open(page, id = HANH, query = "") {
  await page.goto(`/#/p/relations?id=${id}${query}`);
  await expect(tab(page)).toBeVisible();
}

async function choose(page, scope, name, option) {
  await scope.getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

const chooseMoment = (page, option) => choose(page, tab(page), "Mốc", option);

async function openAdd(page) {
  await button(tab(page), "Thêm quan hệ").click();
  await expect(dialog(page)).toBeVisible();
}

async function pickOther(page, name) {
  await dialog(page)
    .getByRole("button", { name: /^Đầu kia/ })
    .click();
  await page.getByRole("option", { name: new RegExp(`^${name}`) }).click();
}

async function startAdding(page, type, other) {
  await openAdd(page);
  await choose(page, dialog(page), "Loại quan hệ", type);
  await pickOther(page, other);
}

const save = (page) => button(dialog(page), "Thêm").click();

// Tới đích chỉ bằng phím, như tác giả không dùng chuột.
async function tabTo(page, target, key = "Tab") {
  for (let step = 0; step < 40; step += 1) {
    if (await target.evaluate((item) => item === document.activeElement))
      return;
    await page.keyboard.press(key);
  }
  await expect(target).toBeFocused();
}

async function noSidewaysScroll(page) {
  expect(
    await page.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    ),
  ).toBeLessThanOrEqual(0);
}

// `down` là chiều dọc của lượt kéo: 1 xem phần dưới, -1 xem phần trên.
async function expectSmoothDrag(page, down = 1) {
  const box = await map(page).boundingBox();
  const position = () =>
    map(page).evaluate(({ scrollLeft, scrollTop }) => [scrollLeft, scrollTop]);
  const from = await position();
  const x = box.x + box.width / 2 + 90;
  const y = box.y + box.height / 2 + 90;
  await page.mouse.move(x, y);
  await page.mouse.down();
  const frames = page.evaluate(
    () =>
      new Promise((resolve) => {
        const gaps = [];
        let last = performance.now();
        const step = (now) => {
          gaps.push(now - last);
          last = now;
          if (gaps.length < 40) requestAnimationFrame(step);
          else resolve(gaps.sort((a, b) => a - b)[20]);
        };
        requestAnimationFrame(step);
      }),
  );
  await page.mouse.move(x - 160, y - 120 * down, { steps: 30 });
  await page.mouse.up();
  // Khung giữa của lượt kéo; rộng hơn 16 ms vì máy CI dùng chung.
  expect(await frames).toBeLessThan(50);
  const to = await position();
  expect(Math.round(to[0] - from[0])).toBe(160);
  expect(Math.round(to[1] - from[1])).toBe(120 * down);
}

test("all time shows five relations, each with its span", async ({ page }) => {
  await open(page);
  await expect(rows(page)).toHaveCount(5);
  await expect(rows(page).locator("[data-span]")).toHaveText([
    "Luôn có",
    "Luôn có",
    "Chưa rõ → Bên kia mùa nước lớn",
    `${BRIDGE} → Còn tiếp diễn`,
    "Bên kia mùa nước lớn → Còn tiếp diễn",
  ]);
});

test("the list groups relations by tier and family", async ({ page }) => {
  await open(page);
  await expect(tab(page).locator("[data-tier]")).toHaveText([
    "Cấu trúc",
    "Nội tâm",
  ]);
  await expect(tab(page).locator("[data-family]")).toHaveText([
    "Gia đình và tông môn",
    "Vị trí và cấu thành",
    "Thái độ và tình cảm",
  ]);
});

test("case 1: a type without an inverse shows its direction on the map", async ({
  page,
}) => {
  await open(page, LAMP);
  await showMap(page);
  const heads = map(page).locator("[data-arrow]");
  await expect(heads).toHaveCount(1);
  const reach = async () => {
    const at = middleOf(await heads.boundingBox());
    const to = (box) =>
      Math.hypot(at.x - middleOf(box).x, at.y - middleOf(box).y);
    return {
      lamp: to(await centerNode(page).boundingBox()),
      holder: to(await mapNode(page, SAU).boundingBox()),
    };
  };
  // Đầu mũi tên nằm sát vật, không sát người giữ.
  const lampSide = await reach();
  expect(lampSide.lamp).toBeLessThan(lampSide.holder);
});

test("case 2: an attitude with an unknown bound does not look like none", async ({
  page,
}) => {
  await open(page);
  await button(
    row(page, "kính trọng"),
    "Sửa khoảng: Hạnh kính trọng Ông Sáu",
  ).click();
  await choose(page, dialog(page), "Từ", "Chưa rõ");
  await choose(page, dialog(page), "Đến", BRIDGE);
  await button(dialog(page), "Lưu").click();
  await chooseMoment(page, "Bên kia mùa nước lớn");
  await showMap(page);
  const half = map(page).locator('[data-half="mine"]');
  await expect(half).toHaveAttribute("data-uncertain", "true");
  await expect(map(page).locator('[data-edge="mine"]')).toHaveText(
    "kính trọng (chưa rõ)",
  );
  const dash = (target) =>
    target.evaluate((line) => getComputedStyle(line).strokeDasharray);
  const uncertain = await dash(half);
  expect(uncertain).not.toBe("none");
  // Ở «Cầu Bến Gió», Ông Sáu không còn thái độ nào khi gỡ «nghi ngờ».
  await button(tab(page), "Gỡ: Ông Sáu nghi ngờ Hạnh").click();
  await button(dialog(page), "Gỡ quan hệ").click();
  const none = map(page).locator('[data-half="none"]');
  await expect(none).toHaveCount(1);
  expect(await dash(none)).not.toBe(uncertain);
  await expect(tab(page).locator("[data-legend] li")).toHaveCount(5);
});

test("case 4: the map opens whole and the first zoom keeps its center", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page);
  await showMap(page);
  const frame = await map(page).boundingBox();
  const inside = await map(page)
    .locator("[data-node], [data-node] b, [data-node] small")
    .evaluateAll((items) =>
      items.map((item) => {
        const { left, right, top, bottom } = item.getBoundingClientRect();
        return { left, right, top, bottom };
      }),
    );
  for (const box of inside) {
    expect(box.left).toBeGreaterThanOrEqual(frame.x);
    expect(box.top).toBeGreaterThanOrEqual(frame.y);
    expect(box.right).toBeLessThanOrEqual(frame.x + frame.width);
    expect(box.bottom).toBeLessThanOrEqual(frame.y + frame.height);
  }
  const offCenter = async () => {
    const node = middleOf(await centerNode(page).boundingBox());
    const view = middleOf(frame);
    return Math.hypot(node.x - view.x, node.y - view.y);
  };
  expect(await offCenter()).toBeLessThan(12);
  const opened = Number(await map(page).getAttribute("data-zoom"));
  await button(tab(page), "Phóng to").click();
  await expect
    .poll(async () => Number(await map(page).getAttribute("data-zoom")))
    .toBeGreaterThan(opened);
  expect(await offCenter()).toBeLessThan(12);
});

test("case 4: a map of three hundred opens readable around the profile", async ({
  page,
}) => {
  await open(page, HANH, "&state=many");
  await showMap(page);
  await expect(map(page)).toHaveAttribute("data-zoom", "0.6");
  const node = middleOf(await centerNode(page).boundingBox());
  const view = middleOf(await map(page).boundingBox());
  expect(Math.hypot(node.x - view.x, node.y - view.y)).toBeLessThan(12);
});

test("the two sides of an attitude differ at the chosen chapter and scene", async ({
  page,
}) => {
  await open(page);
  await chooseMoment(page, BRIDGE);
  await expect(rows(page)).toHaveCount(4);
  await expect(row(page, "kính trọng")).toContainText("kính trọng Ông Sáu");
  await expect(row(page, "nghi ngờ")).toContainText("Ông Sáu nghi ngờ Hạnh");
  await chooseMoment(page, "Cảnh · Đêm trước khi đi");
  await expect(row(page, "kính trọng")).toHaveCount(0);
  await expect(row(page, "đang ở")).toBeVisible();

  await chooseMoment(page, BRIDGE);
  await showMap(page);
  await expect(map(page).locator('[data-edge="mine"]')).toHaveText(
    "kính trọng",
  );
  await expect(map(page).locator('[data-edge="theirs"]')).toHaveText(
    "nghi ngờ",
  );
});

test("adds a pupil, reads the mentor side, removes and restores", async ({
  page,
}) => {
  await open(page);
  await chooseMoment(page, BRIDGE);
  await startAdding(page, "đệ tử của", "Ông Sáu");
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    `Ông Sáu sư phụ của Hạnh, từ ${BRIDGE}.`,
  );
  await save(page);
  await expect(dialog(page)).toBeHidden();
  await expect(row(page, "đệ tử của")).toContainText(
    `${BRIDGE} → Còn tiếp diễn`,
  );

  await row(page, "đệ tử của").getByRole("link", { name: "Ông Sáu" }).click();
  await expect(
    page.getByRole("heading", { name: "Quan hệ của Ông Sáu" }),
  ).toBeVisible();
  await expect(row(page, "sư phụ của")).toContainText("sư phụ của Hạnh");

  await button(row(page, "sư phụ của"), "Gỡ: Ông Sáu sư phụ của Hạnh").click();
  await expect(dialog(page).locator("[data-directions] li")).toHaveText([
    "Ông Sáu sư phụ của Hạnh",
    "Hạnh đệ tử của Ông Sáu",
  ]);
  await button(dialog(page), "Gỡ quan hệ").click();
  await expect(row(page, "sư phụ của")).toHaveCount(0);
  await removed(page).locator("summary").click();
  await button(
    removed(page).getByRole("listitem").filter({ hasText: "sư phụ của" }),
    "Lấy lại",
  ).click();
  await expect(row(page, "sư phụ của")).toBeVisible();
});

test("case 5: a third birth parent is refused and the entry stays", async ({
  page,
}) => {
  await open(page);
  await startAdding(page, "con của", "Hai Đước");
  await expect(dialog(page).getByRole("alert")).toContainText("đã đủ số");
  await save(page);
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByRole("radio", { name: "ruột" })).toBeChecked();
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    "Hai Đước cha/mẹ của Hạnh.",
  );
  await expect(rows(page)).toHaveCount(5);
});

test("editing a parent's span does not free a place for a third", async ({
  page,
}) => {
  await open(page);
  await button(
    row(page, "Cha Hạnh"),
    "Sửa khoảng: Cha Hạnh cha/mẹ của Hạnh",
  ).click();
  await choose(page, dialog(page), "Từ", BRIDGE);
  await button(dialog(page), "Lưu").click();
  await expect(row(page, "Cha Hạnh")).toContainText(BRIDGE);
  await startAdding(page, "con của", "Hai Đước");
  await expect(dialog(page).getByRole("alert")).toContainText("đã đủ số");
});

test("case 5: an adoptive parent joins the tree without a computed term", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Gia đình");
  await expect(treeNode(page, SAU)).toBeVisible();
  await expect(treeNode(page, GUEST)).toHaveCount(0);
  await startAdding(page, "con của", "Hai Đước");
  await radio(dialog(page), "nuôi").check();
  await save(page);
  await expect(treeNode(page, GUEST)).toContainText("chưa tính ở bản mẫu");
  await expect(kin(page, SAU).locator("[data-term]")).toHaveText("ông nội");
  await button(toast(page), "Hoàn tác").click();
  await expect(treeNode(page, GUEST)).toHaveCount(0);
});

test("a second spouse at the same time is added with a reminder", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Gia đình");
  await kin(page, "sample-profile-uncle").getByRole("link").click();
  await startAdding(page, "vợ chồng", "Hai Đước");
  await save(page);
  await expect(toast(page)).toContainText("Tám Lành đang có hai vợ chồng");
  await expect(row(page, "Hai Đước")).toBeVisible();
});

test("case 6: the uncle's marriage follows the chosen chapter", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Gia đình");
  const wedding = page.locator(
    '[data-family-edge="sample-relation-uncle-wife"]',
  );
  await expect(wedding).toContainText(`vợ chồng · ${BRIDGE} → Còn tiếp diễn`);
  await expect(
    map(page).locator('[data-tree-edge="sample-relation-uncle-wife"]'),
  ).toHaveText(`vợ chồng · ${BRIDGE} → Còn tiếp diễn`);
  await chooseMoment(page, FLOOD);
  await expect(wedding).toHaveCount(0);
  await expect(treeNode(page, UNCLE_WIFE)).toHaveCount(0);
  // Cảnh theo Chương chứa nó.
  await chooseMoment(page, "Cảnh · Nước dâng dưới cầu");
  await expect(treeNode(page, UNCLE_WIFE)).toContainText("bác hoặc thím");
  await expect(
    page.locator("[data-family-edge]").filter({ hasText: "Cha Hạnh vợ chồng" }),
  ).toContainText("vợ chồng, đã kết thúc");
});

test("case 7: a profile without relations still opens ranks and skills", async ({
  page,
}) => {
  await open(page, HANH, "&state=first");
  await chooseMoment(page, BRIDGE);
  await showView(page, "Cấp bậc");
  await expect(page.locator("[data-rank-now]")).toHaveText(
    "Hạnh đang ở bậc Phụ chèo.",
  );
  await showView(page, "Kỹ năng");
  await expect(skill(page, "Chèo xuồng")).toContainText("đã học");
  await showView(page, "Gia đình");
  await expect(tab(page)).toContainText("Chưa ghi cha mẹ, con hay vợ chồng");
});

test("case 8: a skill reads learned, learned early, ready, short and lost", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Kỹ năng");
  await expect(skill(page, "Vượt nước lớn")).toContainText(`học từ ${BRIDGE}`);
  await expect(tab(page)).not.toContainText("còn thiếu");
  const reads = async (states) => {
    for (const [name, mark, text] of states) {
      await expect(skill(page, name)).toHaveAttribute("data-mark", mark);
      await expect(skill(page, name).locator("span")).toHaveText(text);
      await expect(
        map(page).locator(`[data-tree-node][data-mark="${mark}"]`, {
          hasText: name,
        }),
      ).toContainText(text);
    }
  };
  await chooseMoment(page, FLOOD);
  await reads([
    ["Chèo xuồng", "learned", "đã học"],
    ["Bơi", "ready", "chưa học, đủ điều kiện"],
    ["Vượt nước lớn", "short", "chưa học, còn thiếu Đọc con nước, Bơi"],
  ]);
  await chooseMoment(page, BRIDGE);
  await reads([
    ["Vượt nước lớn", "early", "học sớm, còn thiếu Đọc con nước, Bơi"],
  ]);
  await open(page, SAU);
  await showView(page, "Kỹ năng");
  await chooseMoment(page, BRIDGE);
  await reads([["Đọc con nước", "lost", "đã mất"]]);
});

test("case 9: the tree follows removal, undo and an edited span", async ({
  page,
}) => {
  await open(page);
  const term = kin(page, SAU).locator("[data-term]");
  await button(row(page, "Cha Hạnh"), "Gỡ: Cha Hạnh cha/mẹ của Hạnh").click();
  await button(dialog(page), "Gỡ quan hệ").click();
  await expect(rows(page)).toHaveCount(4);
  await showView(page, "Gia đình");
  await expect(term).toHaveText("chưa tính ở bản mẫu");
  await expect(
    page.locator("[data-family-edge]").filter({ hasText: "cha/mẹ của Hạnh" }),
  ).toHaveCount(1);
  await button(toast(page), "Hoàn tác").click();
  await expect(term).toHaveText("ông nội");

  await showView(page, "Danh sách");
  await button(
    row(page, "Mẹ Hạnh"),
    "Sửa khoảng: Mẹ Hạnh cha/mẹ của Hạnh",
  ).click();
  await choose(page, dialog(page), "Từ", BRIDGE);
  await button(dialog(page), "Lưu").click();
  await showView(page, "Gia đình");
  await expect(
    page.locator("[data-family-edge]").filter({ hasText: "Mẹ Hạnh cha/mẹ" }),
  ).toContainText(`ruột · ${BRIDGE} → Còn tiếp diễn`);
});

test("case 10: the missing gender is asked for on the spot", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Gia đình");
  const aunt = kin(page, AUNT);
  const lacks = aunt.locator("[data-missing]");
  await expect(lacks).toHaveText("chưa ghi giới tính của Bà Tư");
  await radio(aunt, "Nam").check();
  await expect(aunt.locator("[data-term]")).toHaveText("bác hoặc chú");
  await expect(lacks).toHaveText("chưa biết ai lớn hơn");
  await radio(aunt, "Nữ").check();
  await expect(aunt.locator("[data-term]")).toHaveText("bác hoặc cô");
  await expect(lacks).toHaveText("chưa biết ai lớn hơn");
  await expect(treeNode(page, AUNT)).toContainText("bác hoặc cô");
  await button(toast(page).last(), "Hoàn tác").click();
  await expect(aunt.locator("[data-term]")).toHaveText("bác hoặc chú");
});

test("case 11: a person without a term shows the path in a tree of eighty", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, HANH, "&state=many");
  await showView(page, "Gia đình");
  await expect(map(page).locator("[data-tree-node]")).toHaveCount(80);
  await expect(kin(page, "sample-profile-5").locator("[data-term]")).toHaveText(
    "cha của ông nội",
  );
  // Hồ sơ đang mở nằm giữa khung.
  await expect(treeNode(page, HANH)).toBeInViewport();
  await noSidewaysScroll(page);
  // Phóng tới cỡ mà cây lớn hơn khung ở cả hai chiều; Hạnh ở đời cuối nên kéo xuống để xem đời trên.
  for (let step = 0; step < 4; step += 1)
    await button(tab(page), "Phóng to").click();
  await expectSmoothDrag(page, -1);
  await showView(page, "Kỹ năng");
  await expect(map(page).locator("[data-tree-node]")).toHaveCount(300);
  await expectSmoothDrag(page);
});

test("case 11: the words of a path and of open terms", async ({ page }) => {
  await open(page);
  const read = (terms, path = []) =>
    page.evaluate(
      async (kin) => {
        const { kinText } =
          await import("/src/lib/features/relations/labels.ts");
        return kinText(kin);
      },
      { terms, path },
    );
  expect(await read([], ["wife", "husbands_younger_sibling"])).toBe(
    "vợ của em chồng",
  );
  expect(await read(["father"])).toBe("cha");
});

test("ranks show who stands where, and only history at all time", async ({
  page,
}) => {
  await open(page);
  await showView(page, "Cấp bậc");
  await expect(page.locator("[data-rank-now]")).toHaveCount(0);
  await expect(page.locator("[data-holding]")).toHaveText([
    `Ông Sáu giữ bậc Lái cả từ ${FLOOD}`,
    `Ông Sáu thôi giữ bậc từ ${BRIDGE}`,
    `Hạnh giữ bậc Phụ chèo từ ${BRIDGE}`,
  ]);
  await chooseMoment(page, FLOOD);
  await expect(page.locator("[data-rank-now]")).toHaveText(
    "Hạnh chưa có bậc ở mốc này.",
  );
  await expect(page.locator("[data-rank]").first()).toHaveText(
    /Lái cả\s*Ông Sáu/,
  );
  await open(page, SAU);
  await showView(page, "Cấp bậc");
  await chooseMoment(page, BRIDGE);
  await expect(page.locator("[data-rank-now]")).toHaveText(
    "Ông Sáu không còn giữ bậc nào ở mốc này.",
  );
});

test("places say who is there at the chosen chapter", async ({ page }) => {
  await open(page);
  await showView(page, "Nơi chốn");
  const landing = page.locator('[data-place="Bến Gió"]');
  await expect(landing.locator("[data-here]")).toHaveText([
    /Hạnh\s*Chưa rõ → Bên kia mùa nước lớn/,
    /Hai Đước\s*Chưa rõ → Bên kia mùa nước lớn/,
  ]);
  await chooseMoment(page, FLOOD);
  await expect(page.locator("[data-place-now]")).toHaveText(
    "Hạnh ở Bến Gió cùng Hai Đước.",
  );
  await chooseMoment(page, BRIDGE);
  await expect(page.locator("[data-place-now]")).toHaveText(
    "Chưa ghi Hạnh ở đâu tại mốc này.",
  );
  await expect(landing).toContainText("Chưa ghi ai ở đây.");
});

test("each profile type offers its own views", async ({ page }) => {
  const offered = async (id) => {
    await open(page, id);
    await tab(page)
      .getByRole("combobox", { name: "Cách xem", exact: true })
      .click();
    const names = await page.getByRole("option").allTextContents();
    await page.keyboard.press("Escape");
    return names.map((name) => name.trim());
  };
  expect(await offered(HANH)).toEqual([
    "Danh sách",
    "Mạng quan hệ",
    "Gia đình",
    "Cấp bậc",
    "Kỹ năng",
    "Nơi chốn",
  ]);
  expect(await offered(PLACE)).toEqual([
    "Danh sách",
    "Mạng quan hệ",
    "Nơi chốn",
  ]);
  expect(await offered(LAMP)).toEqual(["Danh sách", "Mạng quan hệ"]);
});

test("the keyboard alone reaches the four views and walks a tree", async ({
  page,
}) => {
  await open(page);
  const key = (name) => page.keyboard.press(name);
  const pick = async (name, letters) => {
    await tabTo(
      page,
      tab(page).getByRole("combobox", { name, exact: true }),
      "Shift+Tab",
    );
    await key("Enter");
    await page.keyboard.type(letters);
    await key("Enter");
  };
  await tabTo(page, button(tab(page), "Thêm quan hệ"));
  await pick("Cách xem", "g");
  await tabTo(page, map(page).locator("button[tabindex='0']"));
  await expect(treeNode(page, HANH)).toBeFocused();
  await key("ArrowRight");
  await key("Enter");
  await expect(page.locator("[data-kin]")).toHaveCount(1);
  await pick("Mốc", "ca");
  await expect(
    tab(page).getByRole("combobox", { name: "Mốc", exact: true }),
  ).toContainText("Đêm trước khi đi");
  await pick("Cách xem", "k");
  await expect(skill(page, "Chèo xuồng")).toContainText("đã học");
  await pick("Cách xem", "n");
  await expect(page.locator("[data-place-now]")).toHaveText(
    "Hạnh ở Bến Gió cùng Hai Đước.",
  );
  await pick("Cách xem", "c");
  await expect(page.locator("[data-rank-now]")).toBeVisible();
});

test("no new view scrolls the page sideways at 1100 px", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  await open(page);
  for (const name of ["Gia đình", "Cấp bậc", "Kỹ năng", "Nơi chốn"]) {
    await showView(page, name);
    await noSidewaysScroll(page);
  }
});

test("a parent loop is refused and the entry stays", async ({ page }) => {
  await open(page);
  await startAdding(page, "cha/mẹ của", "Ông Sáu");
  await expect(dialog(page).getByRole("alert")).toContainText("một vòng");
  await save(page);
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    "Hạnh cha/mẹ của Ông Sáu.",
  );
  await expect(rows(page)).toHaveCount(5);
});

test("removing one attitude keeps the other side unless it is picked", async ({
  page,
}) => {
  await open(page);
  const remove = button(row(page, "kính trọng"), "Gỡ: Hạnh kính trọng Ông Sáu");
  await remove.click();
  await expect(
    dialog(page).getByRole("checkbox", { name: "Ông Sáu nghi ngờ Hạnh" }),
  ).not.toBeChecked();
  await button(dialog(page), "Gỡ quan hệ").click();
  await expect(row(page, "kính trọng")).toHaveCount(0);
  await expect(row(page, "nghi ngờ")).toBeVisible();
  await button(toast(page), "Hoàn tác").click();
  await expect(rows(page)).toHaveCount(5);

  await remove.click();
  await dialog(page)
    .getByRole("checkbox", { name: "Ông Sáu nghi ngờ Hạnh" })
    .check();
  await button(dialog(page), "Gỡ quan hệ").click();
  await expect(row(page, "nghi ngờ")).toHaveCount(0);
  await removed(page).locator("summary").click();
  await button(
    removed(page).getByRole("listitem").filter({ hasText: "kèm 1 thái độ" }),
    "Lấy lại",
  ).click();
  await expect(rows(page)).toHaveCount(5);
});

test("an item takes its holder on the right end without a side question", async ({
  page,
}) => {
  await open(page, LAMP);
  await expect(rows(page)).toHaveCount(1);
  await startAdding(page, "đang giữ", "Hạnh");
  await expect(dialog(page).getByText("Ai với ai")).toHaveCount(0);
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    "Hạnh đang giữ Đèn bão.",
  );
  await save(page);
  await expect(row(page, "Hạnh")).toContainText("Hạnh đang giữ Đèn bão");
});

test("a type without an inverse asks who when both ends match", async ({
  page,
}) => {
  await open(page);
  await startAdding(page, "bảo hộ", "Ông Sáu");
  await radio(dialog(page), "Ông Sáu với Hạnh").check();
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    "Ông Sáu bảo hộ Hạnh.",
  );
  await save(page);
  await expect(row(page, "bảo hộ")).toContainText("Ông Sáu bảo hộ Hạnh");
});

test("basic hides advanced types and brings back a removed type", async ({
  page,
}) => {
  await open(page);
  await openAdd(page);
  const type = dialog(page).getByRole("combobox", {
    name: "Loại quan hệ",
    exact: true,
  });
  await type.click();
  await expect(
    page.getByRole("option", { name: "đang giữ", exact: true }),
  ).toHaveCount(1);
  for (const name of ["trung thành với", "là một với", "bạn chèo"])
    await expect(page.getByRole("option", { name, exact: true })).toHaveCount(
      0,
    );
  await page.keyboard.press("Escape");
  await dialog(page).getByText("Loại đã bỏ (1)").click();
  await button(dialog(page), "Lấy lại").click();
  await expect(type).toBeFocused();
  await type.click();
  await expect(
    page.getByRole("option", { name: "bạn chèo", exact: true }),
  ).toHaveCount(1);
});

test("editing a span keeps the order of its two ends", async ({ page }) => {
  await open(page);
  const edit = button(
    row(page, "kính trọng"),
    "Sửa khoảng: Hạnh kính trọng Ông Sáu",
  );
  await edit.click();
  await choose(page, dialog(page), "Đến", "Bên kia mùa nước lớn");
  await button(dialog(page), "Lưu").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await choose(page, dialog(page), "Đến", "Cảnh · Nước dâng dưới cầu");
  await button(dialog(page), "Lưu").click();
  await expect(row(page, "kính trọng").locator("[data-span]")).toHaveText(
    `${BRIDGE} → Cảnh · Nước dâng dưới cầu`,
  );
  await expect(edit).toBeFocused();
});

test("the keyboard alone adds, walks the map and removes", async ({ page }) => {
  await open(page);
  const key = (name) => page.keyboard.press(name);
  await tabTo(page, button(tab(page), "Thêm quan hệ"));
  await key("Enter");
  await tabTo(
    page,
    dialog(page).getByRole("combobox", { name: "Loại quan hệ", exact: true }),
  );
  await key("Enter");
  await page.keyboard.type("de tu");
  await key("Enter");
  await key("Tab");
  await key("Tab");
  await key("Enter");
  await page.keyboard.type("ong sau");
  await key("Enter");
  await expect(dialog(page).locator("[data-preview]")).toHaveText(
    "Ông Sáu sư phụ của Hạnh.",
  );
  await tabTo(page, button(dialog(page), "Thêm"));
  await key("Enter");
  await expect(row(page, "đệ tử của")).toBeVisible();

  await tabTo(
    page,
    tab(page).getByRole("combobox", { name: "Cách xem", exact: true }),
    "Shift+Tab",
  );
  await key("Enter");
  await page.keyboard.type("m");
  await key("Enter");
  await expect(map(page)).toBeVisible();
  await tabTo(page, map(page).locator("button[tabindex='0']"));
  await key("ArrowRight");
  await expect(mapNode(page, SAU)).toBeFocused();
  await key("Enter");
  await expect(
    page.getByRole("heading", { name: "Quan hệ với Ông Sáu" }),
  ).toBeVisible();
  await expect(rows(page)).toHaveCount(3);
  await tabTo(
    page,
    button(row(page, "đệ tử của"), "Gỡ: Ông Sáu sư phụ của Hạnh"),
  );
  await key("Enter");
  await tabTo(page, button(dialog(page), "Gỡ quan hệ"));
  await key("Enter");
  await expect(row(page, "đệ tử của")).toHaveCount(0);
  await expect(tab(page).getByRole("heading", { level: 1 })).toBeFocused();
});

test("three hundred relations drag, zoom and stay reachable", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, HANH, "&state=many");
  await expect(rows(page)).toHaveCount(300);
  await showMap(page);
  await expect(map(page).locator("[data-node]")).toHaveCount(300);
  await expectSmoothDrag(page);

  await button(tab(page), "Phóng to").click();
  await expect(map(page)).toHaveAttribute("data-zoom", "0.75");
  await button(tab(page), "Vừa khung").click();
  await expect
    .poll(async () => Number(await map(page).getAttribute("data-zoom")))
    .toBeLessThan(1);
  await map(page).locator("button[tabindex='0']").focus();
  await page.keyboard.press("End");
  await expect(mapNode(page, "sample-profile-300")).toBeInViewport();
  await noSidewaysScroll(page);
});

test("dragging from a profile does not select it", async ({ page }) => {
  await open(page);
  await showMap(page);
  await button(tab(page), "Phóng to").click();
  const node = mapNode(page, SAU);
  const box = await node.boundingBox();
  await page.mouse.move(box.x + 20, box.y + 20);
  await page.mouse.down();
  // Kéo dọc trong phần cuộn được: hồ sơ đi theo chuột nên thả ra vẫn nằm trên nó.
  await page.mouse.move(box.x + 20, box.y + 50, { steps: 5 });
  expect((await node.boundingBox()).y - box.y).toBeCloseTo(30, 0);
  await page.mouse.up();
  await expect(node).toHaveAttribute("aria-pressed", "false");
  await node.click();
  await expect(node).toHaveAttribute("aria-pressed", "true");
});

test("neither view scrolls the page sideways at 1100 px", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  await open(page);
  await noSidewaysScroll(page);
  await showMap(page);
  await expect(map(page)).toBeVisible();
  await noSidewaysScroll(page);
  // Bốn đầu kia và nhãn của chúng không chồng lên nhau.
  const boxes = await map(page)
    .locator("[data-node] b, [data-node] small, [data-edge]")
    .evaluateAll((items) =>
      items.map((item) => {
        const { left, right, top, bottom } = item.getBoundingClientRect();
        return { left, right, top, bottom };
      }),
    );
  boxes.forEach((a, index) =>
    boxes.slice(index + 1).forEach((b) => {
      const apart =
        a.right <= b.left ||
        b.right <= a.left ||
        a.bottom <= b.top ||
        b.bottom <= a.top;
      expect(apart).toBe(true);
    }),
  );
});

test("changing the situation closes an open dialog", async ({ page }) => {
  await open(page);
  await openAdd(page);
  await open(page, HANH, "&state=first");
  await expect(dialog(page)).toBeHidden();
});

test("each situation keeps to what it allows", async ({ page }) => {
  await open(page, HANH, "&state=first");
  await expect(tab(page)).toContainText("Hồ sơ này chưa có quan hệ nào.");
  await expect(button(tab(page), "Thêm quan hệ")).toBeEnabled();

  await open(page, HANH, "&state=loading");
  await expect(tab(page).locator("[aria-busy='true']")).toBeVisible();
  await expect(rows(page)).toHaveCount(0);

  await open(page, HANH, "&state=read_only");
  await expect(rows(page)).toHaveCount(5);
  await expect(button(tab(page), "Thêm quan hệ")).toBeDisabled();
  await expect(
    rows(page).first().getByRole("button", { name: /^Gỡ/ }),
  ).toBeDisabled();
  await removed(page).locator("summary").click();
  await expect(button(removed(page), "Lấy lại")).toBeDisabled();

  await open(page, HANH, "&state=off");
  await expect(tab(page)).toContainText("Quan hệ đang tắt ở Truyện này.");
  await expect(rows(page)).toHaveCount(0);
});
