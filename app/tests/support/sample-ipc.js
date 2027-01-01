// Dùng cùng móc dev của bộ lệnh mẫu trong Node và Playwright.
export function installSampleHook() {
  globalThis.lilikanSample = { faults: [], held: [], calls: [] };
}

export function sampleIpc(evaluate = (run, arg) => run(arg)) {
  function addFault(fault) {
    return evaluate((item) => {
      globalThis.lilikanSample.faults.push(item);
    }, fault);
  }

  return {
    hold: (command, callNumber, match) =>
      addFault({ command, callNumber, match, hold: true }),
    fail: (command, callNumber, code, extras = {}) =>
      addFault({ command, callNumber, code, ...extras }),
    held: () =>
      evaluate(() =>
        globalThis.lilikanSample.held.map(({ command, callNumber }) => ({
          command,
          callNumber,
        })),
      ),
    calls: () =>
      evaluate(() => structuredClone(globalThis.lilikanSample.calls)),
    async release(command, callNumber) {
      const released = await evaluate(
        ({ command, callNumber }) => {
          const held = globalThis.lilikanSample.held;
          const index = held.findIndex(
            (call) =>
              call.command === command && call.callNumber === callNumber,
          );
          if (index === -1) return false;
          const [release] = held.splice(index, 1);
          release();
          return true;
        },
        { command, callNumber },
      );
      if (!released) throw new Error(`No held call: ${command} #${callNumber}`);
    },
  };
}

export function nodeClock(t) {
  t.mock.timers.enable({ apis: ["Date", "setTimeout"] });
  return {
    async advance(ms) {
      t.mock.timers.tick(ms);
      // Xả chuỗi Promise của lượt IPC trước khi đọc nhật ký hoặc tiến giờ tiếp.
      await new Promise((resolve) => setImmediate(resolve));
    },
  };
}

// Khung Chính nhận quyền sửa thì đọc kèm bản đang viết (P-F46, ca 12c). Lượt đó không nhận quyền, không phải lượt mở.
export const isWorkingProbe = ({ is_main_pane, workspace_key }) =>
  !is_main_pane && workspace_key === null;

export async function waitFor(condition, { turns = 200, describe } = {}) {
  // Nhường lượt cho IPC mà không tiến đồng hồ giả.
  for (let turn = 0; turn < turns; turn += 1) {
    if (condition()) return;
    await new Promise(setImmediate);
  }
  if (!condition()) {
    const details = describe ? `\n${describe()}` : "";
    throw new Error(
      `Condition not met after ${turns} turns: ${condition}${details}`,
    );
  }
}

export async function freezePageClock(page) {
  const start = new Date("2026-01-01T00:00:00Z");
  await page.clock.install({ time: start });
  await page.clock.pauseAt(new Date("2026-01-01T00:00:01Z"));
}
