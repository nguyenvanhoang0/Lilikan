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
    fail: (command, callNumber, code) =>
      addFault({ command, callNumber, code }),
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

function traceTimeouts(t, events) {
  const schedule = globalThis.setTimeout;
  const cancel = globalThis.clearTimeout;
  const ids = new Map();

  t.mock.method(globalThis, "setTimeout", (callback, delay, ...args) => {
    const id = ids.size + 1;
    const timer = schedule(
      (...callbackArgs) => {
        events.push({ event: "fire", id, at: Date.now() });
        callback(...callbackArgs);
      },
      delay,
      ...args,
    );
    ids.set(timer, id);
    events.push({
      event: "schedule",
      id,
      at: Date.now(),
      delay,
      source: new Error(),
    });
    return timer;
  });
  t.mock.method(globalThis, "clearTimeout", (timer) => {
    events.push({
      event: "cancel",
      id: ids.get(timer) ?? null,
      at: Date.now(),
      queuePosition: timer?.priorityQueuePosition,
      source: new Error(),
    });
    return cancel(timer);
  });
}

export function nodeClock(t, { timerEvents } = {}) {
  t.mock.timers.enable({ apis: ["Date", "setTimeout"] });
  // Chỉ ghi lại thao tác trên bộ hẹn giờ giả để đối chiếu với nhật ký IPC.
  if (timerEvents) traceTimeouts(t, timerEvents);
  return {
    async advance(ms) {
      t.mock.timers.tick(ms);
      // Xả chuỗi Promise của lượt IPC trước khi đọc nhật ký hoặc tiến giờ tiếp.
      await new Promise((resolve) => setImmediate(resolve));
    },
  };
}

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
