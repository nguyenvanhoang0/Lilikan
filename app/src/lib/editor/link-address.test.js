import assert from "node:assert/strict";
import { test } from "node:test";
import { linkAddress } from "./link-address.ts";

// P-F07, Bất biến 3 và ca 5: chỉ `http`, `https`, `mailto`.
test("accepts only web and mail addresses", () => {
  for (const address of [
    "https://example.com/",
    "http://example.com/a(b)?q=1#x",
    "HTTPS://Example.com",
    "https://example.com/a b",
    "mailto:gio@example.com?subject=Bến",
  ])
    assert.equal(linkAddress(address), address);
  assert.equal(
    linkAddress("  https://example.com/ \n"),
    "https://example.com/",
  );
});

test("refuses every other kind of address", () => {
  for (const address of [
    "javascript:alert(1)",
    "java\tscript:alert(1)",
    "https://example.com/\u0000",
    "https://exa\nmple.com/",
    "file:///C:/truyen.docx",
    "ftp://example.com/",
    "tel:+84123",
    "sms:+84123",
    "data:text/html,x",
    "lilikan.vn",
    "/chuong-1",
    "#dau-trang",
    "https://",
    "https:///chuong",
    "http:example.com",
    "mailto:",
    "",
    "   ",
    null,
    undefined,
    7,
  ])
    assert.equal(linkAddress(address), null, String(address));
});
