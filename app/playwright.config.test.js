// P-F77, hàng 8e: sót một `test.only` thì CI phải đỏ, thay vì chỉ chạy ca đó mà vẫn xanh.
import assert from "node:assert/strict";
import { test } from "node:test";

test("a leftover test.only fails on CI and stays usable on a desk", async (t) => {
  const { CI } = process.env;
  t.after(() => {
    if (CI === undefined) delete process.env.CI;
    else process.env.CI = CI;
  });
  process.env.CI = "true";
  const onCi = await import("./playwright.config.js?ci");
  assert.equal(onCi.default.forbidOnly, true);
  delete process.env.CI;
  const local = await import("./playwright.config.js?desk");
  assert.equal(local.default.forbidOnly, false);
});
