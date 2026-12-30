// Nghiệm thu P-B48: offset của neo đếm theo Unicode scalar, kể cả emoji và chữ có dấu tổ hợp.
import assert from "node:assert/strict";
import { test } from "node:test";
import { scalarOffset } from "./unicode-offset.ts";

test("plain Vietnamese text keeps the same offset", () => {
  assert.equal(scalarOffset("Sương xuống", 5), 5);
});

test("an emoji before the boundary counts once", () => {
  assert.equal(scalarOffset("🌊 Sương", "🌊 ".length), 2);
  assert.equal(scalarOffset("🌊 Sương", "🌊 Sương".length), 7);
});

test("a joined emoji counts each scalar", () => {
  const family = "👩‍👧";
  assert.equal(family.length, 5);
  assert.equal(scalarOffset(`${family}a`, family.length), 3);
});

test("combining marks count on their own", () => {
  const decomposed = "ế".normalize("NFD");
  assert.equal(scalarOffset(`${decomposed}m`, decomposed.length), 3);
});

test("the ends and a split pair stay inside the text", () => {
  assert.equal(scalarOffset("🌊", 0), 0);
  assert.equal(scalarOffset("🌊", 1), 0);
  assert.equal(scalarOffset("🌊", 9), 1);
});
