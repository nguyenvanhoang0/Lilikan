// nhóm: journey, settings
// Nghiệm thu P-G98 trên màn thật với cầu mẫu: ô số phút ngừng tay, câu về cách tính phút viết, và lúc lõi im lặng.
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { PARAMS } from "../src/lib/types/gen/params";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc.js";

const { stories } = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const KEY = "journal.active_gap_min";
const WAIT = PARAMS.luu.cho_ket_qua_toi_da;
const UNSURE = "Lilikan chưa trả lời nên chưa rõ đã lưu chưa.";
const ipc = (p) => sampleIpc((run, arg) => p.evaluate(run, arg));
const writes = async (p, key = KEY) =>
  (await ipc(p).calls())
    .filter(({ command, req }) => command === "cfgLocalSet" && req.key === key)
    .map(({ req }) => req);
const library = (p) =>
  p.getByRole("switch", { name: "Ghi hoạt động trên máy" });
const gap = (p) =>
  p.getByRole("textbox", { name: "Số phút ngừng tay vẫn tính là đang viết" });
const retry = (p) => p.getByRole("button", { name: "Thử lại", exact: true });
const openTab = (p) =>
  p.getByRole("tab", { name: "Hoạt động trên máy này" }).click();
const show = async (p, url = "/#/settings/data") => {
  await p.goto(url);
  await openTab(p);
  await expect(library(p)).toBeVisible();
};
// Lõi im lặng với mọi lượt gọi `command` cho tới `answer`. Mỗi lỗi đặt sẵn chỉ dùng cho một lượt.
const silence = async (p, command, match) => {
  for (let turn = 0; turn < 9; turn += 1)
    await ipc(p).hold(command, undefined, match);
};
const answer = (p) =>
  p.evaluate(() => {
    globalThis.lilikanSample.faults = [];
  });
const pass = (p) => p.clock.runFor(WAIT);

test.beforeEach(({ page: p }) => p.addInitScript(installSampleHook));

test("case 2, 7: the sentence starts at three minutes and saves a whole number from 1 to 10", async ({
  page: p,
}) => {
  await show(p);
  await expect(gap(p)).toHaveValue("3");
  await expect(p.locator(".gap .sentence")).toHaveText(
    /Ngừng tay quá\s+phút thì thôi tính là đang viết/,
  );
  await expect(
    p.getByText("Áp dụng từ bây giờ. Số phút đã ghi giữ nguyên."),
  ).toBeVisible();
  for (const [text, minutes] of [
    ["1", 1],
    ["10", 10],
  ]) {
    await gap(p).fill(text);
    await gap(p).press("Enter");
    await expect
      .poll(async () => (await writes(p)).at(-1)?.value)
      .toBe(minutes);
    await expect(gap(p)).toBeEnabled();
  }
  expect(await writes(p)).toHaveLength(2);
  expect((await writes(p))[0].target).toBeNull();
  await p.reload();
  await openTab(p);
  await expect(gap(p)).toHaveValue("10");
});

test("case 2: a number outside the range, a blank or a word is refused in place", async ({
  page: p,
}) => {
  await show(p);
  const error = p.getByText("Nhập số nguyên từ 1 đến 10. Đang dùng 3 phút.");
  for (const text of ["0", "11", "", "ba", "2,5", "-1"]) {
    await gap(p).fill(text);
    // Báo ngay khi đang gõ, chưa cần rời ô.
    await expect(error).toBeVisible();
    await expect(gap(p)).toHaveAttribute("aria-invalid", "true");
    await expect(gap(p)).toHaveAccessibleDescription(/Nhập số nguyên từ 1/);
    await gap(p).press("Enter");
    await gap(p).blur();
  }
  expect(await writes(p)).toHaveLength(0);
  await gap(p).fill("4");
  await expect(error).toHaveCount(0);
});

test("case 6: the field is dimmed with the reason while recording is off or the vault is read-only", async ({
  page: p,
}) => {
  await show(p);
  await library(p).click();
  await expect(gap(p)).toBeDisabled();
  await expect(gap(p)).toHaveAccessibleDescription(
    /Đang tắt ghi hoạt động\. Bật «Ghi hoạt động trên máy»/,
  );
  await library(p).click();
  await expect(gap(p)).toBeEnabled();
  await show(p, "/?vault=read-only#/settings/data");
  await p.reload();
  await openTab(p);
  await expect(gap(p)).toBeDisabled();
  await expect(
    p.getByRole("tabpanel").getByText(/^Kho đang mở chỉ đọc/),
  ).toBeVisible();
});

test("case 2b: the goal dialog and the output notes name the chosen minutes", async ({
  page: p,
}) => {
  await show(p);
  await gap(p).fill("5");
  await gap(p).press("Enter");
  await expect.poll(() => writes(p)).toHaveLength(1);
  // Chưa tải lại trang: số vừa đổi phải tới hai chỗ này ngay.
  await p.evaluate((story) => {
    globalThis.location.hash = `#/p/journey?story=${story}`;
  }, stories[0].story_id);
  const sentence = "Ngừng tay quá 5 phút thì khoảng đó không tính.";
  await p.getByRole("button", { name: "Mục tiêu viết…" }).click();
  const box = p.getByRole("dialog");
  await box.getByRole("radio", { name: "Phút", exact: true }).check();
  await expect(box.getByText(sentence, { exact: false })).toBeVisible();
  await p.keyboard.press("Escape");
  await expect(box).toHaveCount(0);
  await p.getByRole("tab", { name: "Sản lượng" }).click();
  await p.getByRole("button", { name: "Chi tiết cách đọc" }).click();
  await expect(p.getByText(sentence, { exact: false })).toBeVisible();
  await expect(
    p.getByText("Số phút đã ghi trước khi đổi giữ cách tính cũ.", {
      exact: false,
    }),
  ).toBeVisible();
});

test("case 6b: a silent core while the tab opens is reported and can be read again", async ({
  page: p,
}) => {
  await p.goto("/#/settings/data");
  await expect(
    p.getByRole("tab", { name: "Hoạt động trên máy này" }),
  ).toBeVisible();
  await freezePageClock(p);
  await silence(p, "cfgLocalGet", { key: "journal.enabled" });
  await openTab(p);
  await expect(library(p)).toBeDisabled();
  await pass(p);
  await expect(p.getByRole("alert")).toContainText("mất quá nhiều thời gian");
  await answer(p);
  await retry(p).click();
  await expect(library(p)).toBeEnabled();
  await expect(library(p)).toBeChecked();
  await expect(gap(p)).toBeEnabled();
  await expect(p.getByRole("alert")).toHaveCount(0);
});

test("case 6b: turning recording off without an answer says so and retries the same request", async ({
  page: p,
}) => {
  await show(p);
  await expect(library(p)).toBeEnabled();
  await freezePageClock(p);
  await silence(p, "cfgLocalSet");
  await library(p).click();
  await pass(p);
  await expect.poll(() => writes(p, "journal.enabled")).toHaveLength(2);
  await pass(p);
  await expect(p.getByRole("alert")).toContainText(UNSURE);
  // Kho chưa đổi, nên công tắc về «bật» như vừa đọc được, và không ô nào khóa.
  await expect(library(p)).toBeChecked();
  await expect(library(p)).toBeEnabled();
  await expect(gap(p)).toBeEnabled();
  await answer(p);
  await retry(p).click();
  await expect(library(p)).not.toBeChecked();
  await expect(p.getByRole("alert")).toHaveCount(0);
  const sent = await writes(p, "journal.enabled");
  expect(sent).toHaveLength(3);
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
});

test("case 6b: silence on the reread too still ends with the message and open controls", async ({
  page: p,
}) => {
  await show(p);
  await expect(library(p)).toBeEnabled();
  await freezePageClock(p);
  await silence(p, "cfgLocalSet");
  await silence(p, "cfgLocalGet");
  await library(p).click();
  // Hai lượt gửi, lượt đọc lại công tắc, rồi lượt đọc lại Truyện và Quyển đang chọn.
  for (let turn = 0; turn < 4; turn += 1) await pass(p);
  await expect(p.getByRole("alert")).toContainText(UNSURE);
  await expect(library(p)).toBeChecked();
  await expect(library(p)).toBeEnabled();
  await expect(gap(p)).toBeEnabled();
  await answer(p);
  await retry(p).click();
  await expect(library(p)).not.toBeChecked();
  const sent = await writes(p, "journal.enabled");
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
});

test("case 6b: an unanswered number goes back to the stored one and can be sent again", async ({
  page: p,
}) => {
  await show(p);
  await expect(gap(p)).toBeEnabled();
  await freezePageClock(p);
  await silence(p, "cfgLocalSet");
  await gap(p).fill("5");
  await gap(p).press("Enter");
  await pass(p);
  await expect.poll(() => writes(p)).toHaveLength(2);
  await pass(p);
  await expect(p.getByRole("alert")).toContainText(UNSURE);
  await expect(gap(p)).toHaveValue("3");
  await expect(gap(p)).toBeEnabled();
  await answer(p);
  await retry(p).click();
  await expect(gap(p)).toHaveValue("5");
  const sent = await writes(p);
  expect(sent).toHaveLength(3);
  expect(new Set(sent.map(({ op_id }) => op_id)).size).toBe(1);
});
