// Nghiệm thu P-F51 phần 2 ở Cài đặt › Dữ liệu › Hoạt động trên máy này, trên màn thật với cầu mẫu.
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const { stories } = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const story = stories[0];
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
