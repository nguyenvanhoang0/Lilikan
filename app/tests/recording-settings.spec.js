// nhóm: settings
// Nghiệm thu P-F51 phần 2 ở Cài đặt › Dữ liệu › Hoạt động trên máy này, trên màn thật với cầu mẫu.
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const { stories, volumes } = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const story = stories[0];
const volume = volumes.find(({ story_id }) => story_id === story.story_id);
const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const writes = async (p) =>
  (await ipc(p).calls())
    .filter(
      ({ command, req }) =>
        command === "cfgLocalSet" && req.key === "journal.enabled",
    )
    .map(({ req }) => req);
const library = (p) =>
  p.getByRole("switch", { name: "Ghi hoạt động trên máy" });
const own = (p) => p.getByRole("switch", { name: "Ghi hoạt động ở đây" });
const show = async (p, url = "/#/settings/data") => {
  await p.goto(url);
  await p.getByRole("tab", { name: "Hoạt động trên máy này" }).click();
  await expect(library(p)).toBeVisible();
};
const pick = async (p, name, option) => {
  await p.getByRole("combobox", { name }).click();
  await p.getByRole("option", { name: option, exact: true }).click();
};

test.beforeEach(({ page: p }) => p.addInitScript(installSampleHook));

test("turning recording off is saved for the library and survives a reload", async ({
  page: p,
}) => {
  await show(p);
  await expect(library(p)).toBeChecked();
  await library(p).click();
  await expect.poll(() => writes(p)).toHaveLength(1);
  expect((await writes(p))[0]).toMatchObject({ target: null, value: false });
  await p.reload();
  await p.getByRole("tab", { name: "Hoạt động trên máy này" }).click();
  await expect(library(p)).not.toBeChecked();
  // Ca 3b: Thư viện tắt thì ô riêng mờ, kèm lý do.
  await expect(own(p)).toBeDisabled();
  await expect(own(p)).not.toBeChecked();
  await expect(p.getByText("Bật ở Thư viện trước.")).toBeVisible();
});

// Quyết định TL 1/1 20:08, MD-380: mục đưa nhật ký vào bản sao lưu bật sẵn, nên câu không được nói ngược lại.
test("the note says the journal goes with the library backup and where to turn that off", async ({
  page: p,
}) => {
  await show(p);
  const panel = p.getByRole("tabpanel");
  await expect(panel).toContainText(
    "Nhật ký nằm trên máy này và đi theo bản sao lưu Toàn Thư viện. Không muốn vậy thì tắt «Đưa nhật ký vào bản sao lưu kho» ở Kho và sao lưu.",
  );
  await expect(panel).not.toContainText("không rời máy");
  // Mục câu đó nhắc tới có thật ở tab kia, đúng tên, và đang bật sẵn.
  await p.getByRole("tab", { name: "Kho và sao lưu" }).click();
  await expect(
    p.getByRole("switch", { name: "Đưa nhật ký vào bản sao lưu kho" }),
  ).toBeChecked();
});

test("a story is turned off alone and then follows the library again", async ({
  page: p,
}) => {
  await show(p);
  await pick(p, "Truyện", story.title);
  await expect(own(p)).toBeEnabled();
  await own(p).click();
  await expect.poll(() => writes(p)).toHaveLength(1);
  await expect(own(p)).toBeEnabled();
  await p.getByRole("combobox", { name: "Quyển" }).click();
  await p.getByRole("option").nth(1).click();
  await expect(p.getByText("Bật ở Truyện trước.")).toBeVisible();
  await expect(own(p)).toBeDisabled();
  await pick(p, "Quyển", "Cả Truyện");
  await own(p).click();
  await expect.poll(() => writes(p)).toHaveLength(2);
  const target = { kind: "story", id: story.story_id };
  // Không bao giờ ghi `true` ở phạm vi con: lõi coi khoảng tắt của Thư viện phủ mọi Truyện.
  expect(await writes(p)).toMatchObject([
    { target, value: false },
    { target, value: null },
  ]);
  await expect(library(p)).toBeChecked();
});

test("a rejected change returns the switch and says why", async ({
  page: p,
}) => {
  await show(p);
  await ipc(p).fail("cfgLocalSet", 1, "io.disk_full");
  await library(p).click();
  await expect(p.getByRole("alert")).toBeVisible();
  await expect(library(p)).toBeChecked();
  await expect(library(p)).toBeEnabled();
});

test("a lost reply is sent again with the same request", async ({
  page: p,
}) => {
  await show(p);
  await ipc(p).fail("cfgLocalSet", 1, "op.timeout", { after: true });
  await library(p).click();
  await expect.poll(() => writes(p)).toHaveLength(2);
  const [first, second] = await writes(p);
  expect(second).toEqual(first);
  await expect(library(p)).not.toBeChecked();
  await expect(p.getByRole("alert")).toHaveCount(0);
});

test("a read-only vault keeps the switches dimmed with the reason", async ({
  page: p,
}) => {
  await show(p, "/?vault=read-only#/settings/data");
  await expect(library(p)).toBeDisabled();
  await expect(
    p.getByRole("tabpanel").getByText(/^Kho đang mở chỉ đọc/),
  ).toBeVisible();
});

// Duyệt vòng 1 #1714: lõi trả giá trị đang có hiệu lực, nên ô riêng đọc lúc Thư viện tắt là «tắt» dù Truyện không có
// lựa chọn riêng. Thư viện đổi thì đọc lại Truyện và Quyển đang chọn.
const openTab = async (p) => {
  await p.getByRole("tab", { name: "Hoạt động trên máy này" }).click();
  await expect(library(p)).toBeVisible();
};
const offThenReload = async (p) => {
  await library(p).click();
  await expect.poll(() => writes(p)).not.toHaveLength(0);
  await expect(library(p)).toBeEnabled();
  await p.reload();
  await openTab(p);
  await expect(library(p)).not.toBeChecked();
};

test("turning the library on after a reload shows the story recording again", async ({
  page: p,
}) => {
  await show(p);
  await offThenReload(p);
  await pick(p, "Truyện", story.title);
  await library(p).click();
  await expect(own(p)).toBeEnabled();
  await expect(own(p)).toBeChecked();
  await pick(p, "Quyển", volume.title);
  await expect(own(p)).toBeEnabled();
  await expect(own(p)).toBeChecked();
});

test("turning the library on keeps the chosen volume and shows it recording", async ({
  page: p,
}) => {
  await show(p);
  await offThenReload(p);
  await pick(p, "Truyện", story.title);
  await pick(p, "Quyển", volume.title);
  await library(p).click();
  await expect(own(p)).toBeEnabled();
  await expect(own(p)).toBeChecked();
  await expect(p.getByRole("combobox", { name: "Quyển" })).toContainText(
    volume.title,
  );
  await expect(p.getByText("Bật ở Truyện trước.")).toHaveCount(0);
});

test("a story turned off alone stays off when the library is turned on", async ({
  page: p,
}) => {
  await show(p);
  await pick(p, "Truyện", story.title);
  await own(p).click();
  await expect.poll(() => writes(p)).toHaveLength(1);
  await expect(library(p)).toBeEnabled();
  await offThenReload(p);
  await pick(p, "Truyện", story.title);
  await library(p).click();
  await expect(own(p)).toBeEnabled();
  await expect(own(p)).not.toBeChecked();
  await pick(p, "Quyển", volume.title);
  await expect(p.getByText("Bật ở Truyện trước.")).toBeVisible();
});

test("a failed reread after turning the library on can be tried again", async ({
  page: p,
}) => {
  await show(p);
  await offThenReload(p);
  await pick(p, "Truyện", story.title);
  const reads = (await ipc(p).calls()).filter(
    ({ command }) => command === "cfgLocalGet",
  ).length;
  await ipc(p).fail("cfgLocalGet", reads + 1, "db.busy");
  await library(p).click();
  await expect(p.getByRole("alert")).toBeVisible();
  await expect(own(p)).toBeDisabled();
  await p.getByRole("button", { name: "Thử lại", exact: true }).click();
  await expect(own(p)).toBeEnabled();
  await expect(own(p)).toBeChecked();
  await expect(p.getByRole("alert")).toHaveCount(0);
});
