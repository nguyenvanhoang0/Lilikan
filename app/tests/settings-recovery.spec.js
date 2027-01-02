// nhóm: settings-general
import { test, expect } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import {
  freezePageClock,
  installSampleHook,
  sampleIpc,
} from "./support/sample-ipc";

test.beforeEach(async ({ page }) => {
  await page.goto("/#/settings");
  await page.locator("[data-setting=theme]").waitFor();
  await page.evaluate(installSampleHook);
  await page.evaluate(async () => {
    const { sampleCommands } =
      await import("/src/lib/bridge/sample-commands.ts");
    const { liveSettings } =
      await import("/src/lib/features/settings-general/live.ts");
    const { DEFAULT_APPEARANCE } =
      await import("/src/lib/features/settings-general/settings.ts");
    const commands = sampleCommands(sessionStorage, {});
    const fixture = { commands, errors: [], current: DEFAULT_APPEARANCE };
    fixture.open = async (name) =>
      commands.vaultOpen({
        vault_folder: "D:\\" + name,
        op_id: crypto.randomUUID(),
      });
    fixture.prefs = liveSettings(
      commands,
      DEFAULT_APPEARANCE,
      (next) => (fixture.current = next),
      (error) => fixture.errors.push(error),
    );
    fixture.choose = (theme) =>
      fixture.prefs.change({ ...fixture.current, theme });
    globalThis.fixture = fixture;
    await fixture.open("A");
    await fixture.prefs.load();
  });
});
for (const [field, key, a, b, c] of [
  ["theme", "ui.theme", "nga", "dark", "sang"],
  ["scrollbar", "ui.scrollbar", "hover", "hide", "thin"],
  ["pageSize", "lib.page_size", "48", "12", "24"],
]) {
  test(`B1 rolls back ${field} in B after a failed read and write`, async ({
    page,
  }) => {
    const ipc = sampleIpc(page.evaluate.bind(page));
    await page.evaluate(
      async ({ field, a, b }) => {
        const f = globalThis.fixture;
        for (const [folder, value] of [
          ["B", b],
          ["A", a],
        ]) {
          await f.open(folder);
          await f.prefs.load();
          f.prefs.change({ ...f.current, [field]: value });
          await f.prefs.drain();
        }
        await f.open("B");
      },
      { field, a, b },
    );
    await ipc.fail("cfgLocalGet", undefined, "db.busy", { match: { key } });
    await ipc.fail("cfgLocalSet", undefined, "db.disk_full", {
      match: { key },
    });
    const outcome = await page.evaluate(
      async ({ field, c }) => {
        const f = globalThis.fixture;
        await f.prefs.load();
        const errors = f.errors.length;
        f.prefs.change({ ...f.current, [field]: c });
        await f.prefs.drain();
        return [errors, f.current[field], f.errors.length];
      },
      { field, c },
    );
    expect(outcome).toEqual([1, b, 2]);
  });
}
const writes = async (ipc) =>
  (await ipc.calls())
    .filter((c) => c.command === "cfgLocalSet")
    .map((c) => c.req);
test("B1 no previous cache is treated as a successful read", async ({
  page,
}) => {
  const ipc = sampleIpc(page.evaluate.bind(page));
  await page.evaluate(async () => {
    const f = globalThis.fixture;
    f.choose("nga");
    await f.prefs.drain();
    await f.open("B");
  });
  for (let i = 0; i < 3; i++)
    await ipc.fail("cfgLocalGet", undefined, "db.busy", {
      match: { key: "ui.theme" },
    });
  await page.evaluate(async () => {
    const f = globalThis.fixture;
    await f.prefs.load();
    f.choose("sang");
    await f.prefs.drain();
  });
  expect((await writes(ipc)).map((r) => r.value)).toEqual(["nga"]);
  expect(await page.evaluate(() => globalThis.fixture.current.theme)).toBe(
    "sys",
  );
});
for (const lost of ["internal.bug", "op.timeout", "no reply"]) {
  test(`B2 resends before later changes on ${lost}`, async ({ page }) => {
    const ipc = sampleIpc(page.evaluate.bind(page));
    const limit = PARAMS.luu.cho_ket_qua_toi_da;
    if (lost === "no reply") {
      await freezePageClock(page);
      await ipc.fail("cfgLocalSet", 1, "internal.bug", { hold: true });
    } else await ipc.fail("cfgLocalSet", 1, lost);
    await page.evaluate(() => {
      const f = globalThis.fixture;
      f.choose("nga");
      f.choose("dark");
    });
    if (lost === "no reply") {
      await expect.poll(ipc.held).toHaveLength(1);
      await page.clock.runFor(limit - 1);
      expect(await writes(ipc)).toHaveLength(1);
      await page.clock.runFor(1);
    }
    const requests = await writes(ipc);
    expect(requests.map((r) => r.value)).toEqual(["nga", "nga", "dark"]);
    expect(requests[0]).toEqual(requests[1]);
    expect(requests[2].op_id).not.toBe(requests[0].op_id);
    if (lost === "no reply") await ipc.release("cfgLocalSet", 1);
    await page.evaluate(() => globalThis.fixture.prefs.drain());
    expect(
      await page.evaluate(() => [
        globalThis.fixture.current.theme,
        globalThis.fixture.errors.length,
      ]),
    ).toEqual(["dark", 0]);
  });
}
test("B2 late completion of the first send leaves the last choice in storage", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await ipc.hold("cfgLocalSet", 1);
  await page.evaluate(() => {
    const f = globalThis.fixture;
    f.choose("nga");
    f.choose("dark");
  });
  await expect.poll(ipc.held).toHaveLength(1);
  await page.clock.runFor(PARAMS.luu.cho_ket_qua_toi_da);
  await expect.poll(async () => (await writes(ipc)).length).toBe(3);
  await ipc.release("cfgLocalSet", 1);
  await expect
    .poll(async () =>
      (await ipc.calls()).filter((c) => c.command === "cfgLocalSet" && c.done),
    )
    .toHaveLength(3);
  await page.evaluate(() => globalThis.fixture.prefs.load());
  expect(await page.evaluate(() => globalThis.fixture.current.theme)).toBe(
    "dark",
  );
});
test("B2 two unanswered attempts finish and allow the next choice", async ({
  page,
}) => {
  await freezePageClock(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  for (const n of [1, 2])
    await ipc.fail("cfgLocalSet", n, "internal.bug", { hold: true });
  await page.evaluate(() => globalThis.fixture.choose("nga"));
  for (const n of [1, 2]) {
    await expect.poll(ipc.held).toHaveLength(n);
    await page.clock.runFor(PARAMS.luu.cho_ket_qua_toi_da);
  }
  await expect
    .poll(() => page.evaluate(() => globalThis.fixture.errors))
    .toEqual(["write"]);
  await page.evaluate(async () => {
    const f = globalThis.fixture;
    f.choose("dark");
    await f.prefs.drain();
  });
  expect((await writes(ipc)).map((r) => r.value)).toEqual([
    "nga",
    "nga",
    "dark",
  ]);
  for (const n of [1, 2]) await ipc.release("cfgLocalSet", n);
});

for (const vault of ["A", "B"]) {
  for (const order of [
    [1, 2],
    [2, 1],
  ]) {
    test(`C1 late successes ${order.join(",")} preserve the newer theme in ${vault}`, async ({
      page,
    }) => {
      await freezePageClock(page);
      const ipc = sampleIpc(page.evaluate.bind(page));
      for (const n of [1, 2]) await ipc.hold("cfgLocalSet", n);
      await page.evaluate(() => globalThis.fixture.choose("nga"));
      for (const n of [1, 2]) {
        await expect.poll(ipc.held).toHaveLength(n);
        await page.clock.runFor(PARAMS.luu.cho_ket_qua_toi_da);
      }
      await page.evaluate(async (vault) => {
        const f = globalThis.fixture;
        await f.prefs.drain();
        if (vault === "B") {
          await f.open(vault);
          await f.prefs.load();
        }
        f.choose("dark");
        await f.prefs.drain();
      }, vault);
      const [first, retry, last] = await writes(ipc);
      expect(retry).toEqual(first);
      expect(last.op_id).not.toBe(first.op_id);
      const theme = () =>
        page.evaluate(async () => {
          const f = globalThis.fixture;
          const { value } = await f.commands.cfgLocalGet({
            key: "ui.theme",
            target: null,
          });
          return [f.current.theme, value];
        });
      expect(await theme()).toEqual(["dark", "dark"]);
      for (const n of order) {
        await ipc.release("cfgLocalSet", n);
        await expect
          .poll(
            async () =>
              (await ipc.calls()).find(
                (c) => c.command === "cfgLocalSet" && c.callNumber === n,
              )?.done,
          )
          .toBe(true);
        expect.soft(await theme()).toEqual(["dark", "dark"]);
      }
      await page.evaluate(async (vault) => {
        const f = globalThis.fixture;
        await f.open(vault);
        await f.prefs.load();
      }, vault);
      expect(await theme()).toEqual(["dark", "dark"]);
      if (vault === "B") {
        await page.evaluate(async () => {
          const f = globalThis.fixture;
          await f.open("A");
          await f.prefs.load();
        });
        expect(await theme()).toEqual(["nga", "nga"]);
      }
    });
  }
}
