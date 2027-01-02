// Lối bật công cụ và chỗ báo công cụ tắt ngoài trang Bộ công cụ (phiếu P-F62). Số trong tên ca là hàng của Bảng ca.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const SAMPLE_KEY = "lilikan.sample";
const PATCH_KEY = "lilikan.sample.patch";

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await page.addInitScript(installSampleHook);
  await page.addInitScript(
    ([from, to]) => {
      const patched = sessionStorage.getItem(from);
      if (patched !== null) sessionStorage.setItem(to, patched);
      sessionStorage.removeItem(from);
    },
    [PATCH_KEY, SAMPLE_KEY],
  );
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const link = (scope, name) => scope.getByRole("link", { name, exact: true });
const toggle = (page, name) => page.getByRole("switch", { name, exact: true });
const text = (page) => page.locator(".ProseMirror").first();
const rail = (page) => page.locator("aside:has([data-rail-toolset])");
const toolsetButton = (page) => page.locator("[data-rail-toolset]");
const timelineTool = (page) => page.locator('[data-tool-button="scene-panel"]');
const column = (page) => page.locator("[data-tool-body]");
const notice = (page, module = "m04_tl") =>
  page.locator(`[data-tool-off="${module}"]:visible`);
const moduleRow = (page, id) => page.locator(`[data-module="${id}"]`);
const dialog = (page) => page.getByRole("dialog").and(page.locator("dialog"));
const ipc = (page) => sampleIpc(page.evaluate.bind(page));

// Truyện «Sông dài» có hai Quyển, mỗi Quyển một Chương. Trả ID của từng phần.
async function twoVolumes(page) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  return page.evaluate(
    async ([key, patchKey]) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const state = JSON.parse(sessionStorage.getItem(key));
      const [home] = state.stories;
      home.story.title = "Sông dài";
      home.volumes = ["", ""].map((title) => ({
        volume_id: crypto.randomUUID(),
        title,
        cover_asset_id: null,
      }));
      const store = new Map([[key, JSON.stringify(state)]]);
      const commands = sampleCommands(
        {
          getItem: (name) => store.get(name) ?? null,
          setItem: (name, value) => store.set(name, value),
        },
        { empty: false, failLibraryWith: null },
      );
      const volumes = home.volumes.map(({ volume_id }) => volume_id);
      const docs = [];
      for (const volume_id of volumes) {
        const made = await commands.libChapterCreate({
          op_id: crypto.randomUUID(),
          story_id: home.story.story_id,
          context_id: home.context_id,
          volume_id,
        });
        docs.push(made.doc_id);
      }
      sessionStorage.setItem(patchKey, store.get(key));
      return {
        story: home.story.story_id,
        context: home.context_id,
        volumes,
        docs,
      };
    },
    [SAMPLE_KEY, PATCH_KEY],
  );
}

// Ghi công tắc thẳng vào kho mẫu: `switches` là { ID của Truyện hay Quyển: { mô-đun: "off" | "basic" | "adv" } }.
async function patchTools(page, switches) {
  await page.evaluate(
    ([from, to, rows]) => {
      const state = JSON.parse(
        sessionStorage.getItem(to) ?? sessionStorage.getItem(from),
      );
      state.tools ??= { rows: {}, received: {}, turns: [] };
      for (const [id, modules] of Object.entries(rows))
        state.tools.rows[id] = { modules, features: {}, kit: null };
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [SAMPLE_KEY, PATCH_KEY, switches],
  );
}

async function goTo(page, hash) {
  await page.goto(`/?go=${Math.random()}${hash}`);
}
const openDoc = async (page, { context, docs }, number) => {
  await goTo(page, `#/studio/${context}/${docs[number - 1]}`);
  await expect(text(page)).toBeVisible();
};

test("5 a volume with Timeline on leads to it while the story is off, and the rest stays locked", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, {
    [ids.story]: { m04_tl: "off" },
    [ids.volumes[1]]: { m04_tl: "basic" },
  });
  await goTo(page, `#/story/${ids.story}/volume/${ids.volumes[0]}`);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  await expect(link(page, "Timeline")).toHaveCount(0);

  await goTo(page, `#/story/${ids.story}/volume/${ids.volumes[1]}`);
  await link(page, "Timeline").click();
  await expect(page).toHaveURL(new RegExp(`/p/timeline\\?story=${ids.story}`));
  await expect(notice(page)).toHaveCount(0);
  await expect(page.locator("[data-group-off]")).toHaveCount(1);
  await button(page, "Thêm lệnh của Timeline").click();
  await page.getByRole("menuitem", { name: "Arc…", exact: true }).click();
  await expect(page.locator("[data-arcs-off]")).toContainText(
    "Bật Timeline cho cả Truyện để dùng Arc.",
  );
  await expect(
    page.locator("[data-add-arc]").getByRole("button"),
  ).toBeDisabled();

  await goTo(page, `#/story/${ids.story}`);
  await link(page, "Timeline").click();
  await button(page, "Cảnh dự kiến").first().click();
  // Nơi nhận cảnh chỉ có Quyển đang bật.
  const created = dialog(page);
  await created.getByRole("textbox").first().fill("Bến đò");
  await expect(created).not.toContainText("Quyển 1");
  await button(created, "Thêm cảnh").click();
  await expect(created).toHaveCount(0);
  const [call] = (await (await ipc(page)).calls()).filter(({ command }) =>
    /^tlScene(Create|Plan)/u.test(command),
  );
  expect(JSON.stringify(call.req)).toContain(ids.volumes[1]);
});

test("5b the writing tools follow the volume of the chapter being written", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, {
    [ids.story]: { m04_tl: "off" },
    [ids.volumes[1]]: { m04_tl: "basic" },
  });
  await openDoc(page, ids, 1);
  await expect(toolsetButton(page)).toBeVisible();
  await expect(timelineTool(page)).toHaveCount(0);
  await openDoc(page, ids, 2);
  await expect(timelineTool(page)).toBeVisible();
});

test("10 tools of the story being written open from the rail and lead back to the caret", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, { [ids.story]: { m04_tl: "off" } });
  await openDoc(page, ids, 1);
  await text(page).click();
  await page.keyboard.insertText("Hạnh bước lên cầu.");
  for (let step = 0; step < 4; step += 1)
    await page.keyboard.press("ArrowLeft");
  const caret = () =>
    page.evaluate(() => globalThis.getSelection()?.anchorOffset);
  const before = await caret();
  await expect(timelineTool(page)).toHaveCount(0);

  // Đứng ngay trên «Sắp xếp».
  const names = await rail(page)
    .getByRole("button")
    .evaluateAll((all) =>
      all.map(
        (one) => one.getAttribute("aria-label") ?? one.textContent.trim(),
      ),
    );
  const at = names.indexOf("Bộ công cụ…");
  expect(at).toBeGreaterThan(-1);
  expect(names[at + 1]).toContain("Sắp xếp");

  await toolsetButton(page).click();
  await expect(page).toHaveURL(new RegExp(`/p/toolset\\?story=${ids.story}`));
  await toggle(page, "Timeline").click();
  await button(dialog(page), "Áp thay đổi").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(button(page, "Chương 1")).toBeVisible();
  await page.keyboard.press("Escape");

  await expect(page).toHaveURL(new RegExp(ids.docs[0]));
  await expect(timelineTool(page)).toBeVisible();
  await expect(text(page)).toContainText("Hạnh bước lên cầu.");
  await expect.poll(caret).toBe(before);
});

test("10 a loose draft greys the button out and says why", async ({ page }) => {
  await page.goto("/");
  await button(page, "+ Tạo nháp").click();
  await expect(text(page)).toBeVisible();
  await expect(toolsetButton(page)).toBeDisabled();
  await expect(rail(page)).toContainText("Bản thảo này chưa thuộc Truyện nào");
});

test("11, 13 the settings group lists the stories and takes the author back to the same link", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await goTo(page, "#/settings/tools");
  const main = page.getByRole("main");
  await expect(main).toContainText("Mỗi Truyện bật tắt công cụ riêng.");
  const story = link(main, "Sông dài");
  await expect(
    main.getByRole("listitem").filter({ has: link(page, "Sông dài") }),
  ).toContainText("Kết hợp");
  for (const leave of ["Escape", "Cài đặt"]) {
    await story.click();
    await expect(page).toHaveURL(new RegExp(`/p/toolset\\?story=${ids.story}`));
    await expect(moduleRow(page, "m04_tl")).toBeVisible();
    if (leave === "Escape") await page.keyboard.press(leave);
    else await button(page, leave).click();
    await expect(page).toHaveURL(/#\/settings\/tools$/);
    await expect(story).toBeFocused();
  }
  await link(main, "Mở Bộ công cụ cho Truyện mới").click();
  await expect(page).toHaveURL(/scope=new-story/);
  await expect(moduleRow(page, "m04_tl")).toBeVisible();
  // Hành trình viết theo cả Thư viện, không thuộc mặc định cho Truyện mới.
  await expect(moduleRow(page, "m08_journey")).toHaveCount(0);

  for (const word of ["timeline", "wiki", "bật", "công cụ"]) {
    await goTo(page, "#/settings/look");
    await page.getByRole("searchbox").fill(word);
    await expect(
      main.getByRole("button", { name: /Mặc định cho Truyện mới/u }),
    ).toBeVisible();
  }
});

test("11c, 11f, 11g the two switches of the library leave the defaults alone", async ({
  page,
}) => {
  await twoVolumes(page);
  await goTo(page, "#/settings/tools");
  const journey = toggle(page, "Hành trình viết");
  const loose = toggle(page, "Dịch bản thảo ngoài Truyện");
  await expect(loose).not.toBeChecked();
  const was = await journey.isChecked();
  await journey.click();
  await expect(journey).toBeChecked({ checked: !was });
  await loose.click();
  await expect(loose).toBeChecked();
  await page.reload();
  await expect(journey).toBeChecked({ checked: !was });
  await expect(loose).toBeChecked();

  await goTo(page, "#/p/toolset?scope=new-story");
  await expect(toggle(page, "Đối chiếu bản dịch")).not.toBeChecked();
});

test("9b a pack with the journey turns it on for the library, and one undo takes both back", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, {});
  await goTo(page, "#/settings/tools");
  const journey = toggle(page, "Hành trình viết");
  await expect(journey).toBeVisible();
  if (await journey.isChecked()) await journey.click();
  await expect(journey).not.toBeChecked();

  for (const keep of [true, false]) {
    await goTo(page, `#/p/toolset?story=${ids.story}`);
    await page.getByRole("button", { name: /^Gói/u }).click();
    await page.getByRole("option", { name: /^Đăng kỳ/u }).click();
    const choice = dialog(page).getByRole("checkbox", {
      name: "Hành trình viết: bật cho cả Thư viện",
    });
    // Ở Truyện thì chọn sẵn, bỏ được.
    await expect(choice).toBeChecked();
    if (!keep) await choice.uncheck();
    await button(dialog(page), "Áp thay đổi").click();
    await expect(dialog(page)).toHaveCount(0);
    const row = moduleRow(page, "m08_journey");
    await expect(row).toContainText("Theo cả Thư viện");
    const on = button(row, "Đổi cho cả Thư viện…");
    const off = button(row, "Bật cho cả Thư viện…");
    await expect(keep ? on : off).toBeVisible();
    await page
      .locator("[data-toast]")
      .getByRole("button", { name: "Hoàn tác" })
      .click();
    await expect(off).toBeVisible();
  }
});

test("7, 12 a page of a tool that is off names it and opens its row, then comes back", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, { [ids.story]: { m04_tl: "off" } });
  await goTo(page, `#/p/timeline?story=${ids.story}`);
  await expect(notice(page)).toContainText("Timeline đang tắt ở Truyện này.");
  await expect(notice(page)).toContainText("Dữ liệu cũ vẫn giữ.");
  await expect(button(page, "Cảnh dự kiến")).toHaveCount(0);
  await expect(page.getByRole("main")).not.toContainText(
    "Tạo cảnh từ vùng chọn",
  );
  const turnOn = link(notice(page), "Bật Timeline…");
  await turnOn.click();
  await expect(moduleRow(page, "m04_tl")).toBeVisible();
  await expect(page).toHaveURL(/focus=m04_tl/);
  await page.keyboard.press("Escape");
  await expect(turnOn).toBeFocused();
});

test("12b a volume that is off on its own opens the toolset at that volume", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await openDoc(page, ids, 1);
  await timelineTool(page).click();
  await expect(column(page)).toBeVisible();
  await patchTools(page, { [ids.volumes[0]]: { m04_tl: "off" } });
  await goTo(page, `#/p/toolset?story=${ids.story}&scope=${ids.volumes[0]}`);
  await expect(toggle(page, "Timeline")).not.toBeChecked();
  await openDoc(page, ids, 1);
  await expect(timelineTool(page)).toHaveCount(0);
  await openDoc(page, ids, 2);
  await expect(timelineTool(page)).toBeVisible();
});

test("12c with Wiki off a profile still reads and says where to turn it on", async ({
  page,
}) => {
  const story = "00000000-0000-0000-0000-000000000010";
  await page.goto("/?wiki=off#/p/wiki-new?story=" + story);
  await expect(notice(page, "m02_wiki")).toContainText(
    "Wiki đang tắt ở Truyện này. Hồ sơ vẫn nằm trong kho.",
  );
  await expect(link(notice(page, "m02_wiki"), "Bật Wiki…")).toBeVisible();
});

test("12d the journey is turned on at its switch in Settings", async ({
  page,
}) => {
  await twoVolumes(page);
  await goTo(page, "#/settings/tools");
  const journey = toggle(page, "Hành trình viết");
  await expect(journey).toBeVisible();
  if (await journey.isChecked()) await journey.click();
  await expect(journey).not.toBeChecked();

  await goTo(page, "#/p/feature-library");
  await page
    .getByRole("button", { name: /^Bật.*Hành trình viết|^Bật.*Mục tiêu/u })
    .click();
  await expect(page).toHaveURL(/#\/settings\/tools\?setting=journey$/);
  await expect(journey).toBeFocused();
  await page.goBack();
  await expect(page).toHaveURL(/feature-library/);
});

test("12f propositions tell a missing Wiki from their own switch", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await patchTools(page, { [ids.story]: { m06_prop: "off" } });
  const place = `#/p/propositions?story=${ids.story}`;
  await goTo(page, place);
  await expect(notice(page, "m06_prop")).toContainText(
    "Mệnh đề đang tắt ở Truyện này.",
  );
  await expect(link(notice(page, "m06_prop"), "Bật Mệnh đề…")).toHaveAttribute(
    "href",
    /focus=m06_prop/,
  );
  await patchTools(page, { [ids.story]: { m02_wiki: "off" } });
  await goTo(page, place);
  await expect(notice(page, "m02_wiki")).toContainText(
    "Mệnh đề cần Wiki. Wiki đang tắt ở Truyện này.",
  );
  await expect(link(notice(page, "m02_wiki"), "Bật Wiki…")).toHaveAttribute(
    "href",
    /focus=m02_wiki/,
  );
});

test("13b the list ends with a way to every feature of the same story", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await goTo(page, `#/p/toolset?story=${ids.story}`);
  const all = link(page, "Xem tất cả chức năng");
  await all.click();
  await expect(page).toHaveURL(
    new RegExp(`/p/feature-library\\?story=${ids.story}`),
  );
  await expect(page.getByRole("main")).toContainText("Sông dài");
  await page.goBack();
  await expect(all).toBeFocused();
});

test("20b a pack whose content grew since it was applied can be applied again and undone", async ({
  page,
}) => {
  const ids = await twoVolumes(page);
  await page.evaluate(
    ([to, story]) => {
      const state = JSON.parse(sessionStorage.getItem(to));
      state.tools ??= { rows: {}, received: {}, turns: [] };
      // Như lượt áp «Viết tự do» ở một bản app cũ hơn, khi bộ đó chưa có vòng đời của ý.
      state.tools.rows[story] = {
        modules: {},
        features: {},
        kit: { base: "free", packs: [], features: ["idea.quick"] },
      };
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [PATCH_KEY, ids.story],
  );
  await goTo(page, `#/p/toolset?story=${ids.story}`);
  const outdated = page.getByText("có nội dung mới", { exact: false });
  await expect(outdated).toBeVisible();
  await button(page, "Xem thay đổi…").click();
  await expect(dialog(page)).toContainText("Ý tưởng");
  await button(dialog(page), "Áp thay đổi").click();
  await expect(outdated).toHaveCount(0);
  await page
    .locator("[data-toast]")
    .getByRole("button", { name: "Hoàn tác" })
    .click();
  await expect(outdated).toBeVisible();
});
