// Ghi trạng thái màn ở từng khung hình và giả độ trễ lệnh (phiếu P-E79). Ảnh chụp đầu và cuối không thấy phần chớp
// giữa hai lần chụp, nên đếm bằng `requestAnimationFrame`.
import { PARAMS } from "../../src/lib/types/gen/params.ts";

// Đặt trước khi trang chạy: mỗi lệnh trả sau `ms`. Dùng chung móc với `sample-ipc.js`, lỗi đặt sẵn vẫn chạy trước.
export async function installLatency(page, ms) {
  await page.addInitScript((initial) => {
    const hook = (globalThis.lilikanSample ??= {
      faults: [],
      held: [],
      calls: [],
    });
    const latency = (globalThis.lilikanLatency = { all: initial, by: {} });
    let delayed = false;
    const { faults, held } = hook;
    faults.findIndex = (match) => {
      const index = Array.prototype.findIndex.call(faults, match);
      delayed = index < 0;
      if (!delayed) return index;
      faults.push({ hold: true });
      return faults.length - 1;
    };
    held.push = (release) => {
      if (!delayed) return Array.prototype.push.call(held, release);
      const wait = latency.by[release.command] ?? latency.all;
      if (wait === 0) release();
      else globalThis.setTimeout(release, wait);
      return held.length;
    };
  }, ms);
}

export const setLatency = (page, all, by = {}) =>
  page.evaluate((next) => Object.assign(globalThis.lilikanLatency, next), {
    all,
    by,
  });

// Khoảng chờ chung của «Đang tải…» không bao giờ hết, để kết quả không theo tốc độ máy. Đặt trước khi trang chạy.
export async function holdLoadingDelay(page) {
  await page.addInitScript((delay) => {
    const { setTimeout } = globalThis;
    globalThis.setTimeout = (run, ms, ...args) =>
      setTimeout(ms === delay ? () => {} : run, ms, ...args);
  }, PARAMS.cua_so.hien_dang_tai);
}

// `probe` chạy trong trang, trả giá trị ghi được bằng JSON.
export async function startFrames(page, probe, arg) {
  await page.evaluate(
    ({ source, arg }) => {
      const read = (0, eval)(`(${source})`);
      const frames = [];
      const started = performance.now();
      let id = 0;
      const step = () => {
        frames.push({ at: performance.now() - started, value: read(arg) });
        id = requestAnimationFrame(step);
      };
      id = requestAnimationFrame(step);
      // Chờ thêm một khung: chữ vừa đổi trong trang có thể chưa kịp được ghi vào khung nào.
      globalThis.lilikanFrames = () =>
        new Promise((resolve) => {
          requestAnimationFrame(() => {
            cancelAnimationFrame(id);
            resolve(frames);
          });
        });
    },
    { source: probe.toString(), arg },
  );
}

export const stopFrames = (page) =>
  page.evaluate(() => globalThis.lilikanFrames());

// Các giá trị khác nhau liền kề, bỏ khung lặp.
export function changes(frames) {
  const seen = [];
  for (const { value } of frames) {
    const text = JSON.stringify(value);
    if (seen.at(-1) !== text) seen.push(text);
  }
  return seen.map((text) => JSON.parse(text));
}

// Chạy trong trang: chữ, nút, ảnh thật sự thấy được trong vùng trang, kèm chỗ và cỡ. Hai khung hình khác nhau ở danh
// sách này là một lần «đổi hình».
export const pageLook = () => {
  const { document } = globalThis;
  const pane = document.querySelector("[data-scroll-pane]");
  const seen = [];
  for (const node of pane?.querySelectorAll("*") ?? []) {
    const text = [...node.childNodes]
      .filter(({ nodeType }) => nodeType === 3)
      .map(({ textContent }) => textContent.trim())
      .join(" ")
      .trim();
    if (!text && !["BUTTON", "IMG", "INPUT"].includes(node.tagName)) continue;
    if (
      !node.checkVisibility({ visibilityProperty: true, opacityProperty: true })
    )
      continue;
    const { x, y, width, height } = node.getBoundingClientRect();
    if (width === 0 || height === 0) continue;
    const box = [x, y, width, height].map(Math.round).join(",");
    seen.push(`${node.tagName} ${text} ${box}`);
  }
  return seen;
};
