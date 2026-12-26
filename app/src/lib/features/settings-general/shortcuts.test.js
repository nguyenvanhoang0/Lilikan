// Danh mục phím, đọc tổ hợp phím và luật gán (phiếu P-B77).
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  assignKey,
  chordOf,
  COMMANDS,
  DEFAULT_BINDINGS,
  judge,
  needsAttention,
} from "./shortcuts.ts";

const press = (modifiers, code, key) => ({
  code,
  key,
  ctrlKey: modifiers.includes("c"),
  altKey: modifiers.includes("a"),
  shiftKey: modifiers.includes("s"),
  metaKey: modifiers.includes("m"),
});

test("lists 31 commands in five groups, each default key used once", () => {
  assert.equal(COMMANDS.length, 31);
  assert.equal(new Set(COMMANDS.map(({ id }) => id)).size, 31);
  const keys = COMMANDS.map((command) => command.keys).filter(Boolean);
  assert.equal(new Set(keys).size, keys.length);
  assert.deepEqual(
    ["underline", "link", "quick_idea", "outline", "wiki_link", "redo"].map(
      (id) => DEFAULT_BINDINGS[id],
    ),
    [
      "Ctrl+U",
      "Ctrl+K",
      "Ctrl+Shift+I",
      "Ctrl+Shift+O",
      "Ctrl+Shift+K",
      "Ctrl+Y",
    ],
  );
  // Phím mặc định phải tự qua được luật gán, trừ phím cố định.
  for (const { id, keys: chord, fixed } of COMMANDS)
    if (chord && !fixed)
      assert.equal(judge(id, chord, DEFAULT_BINDINGS).refused, null, id);
});

test("reads a chord by key position when Shift or AltGr changes the character", () => {
  for (const [event, chord] of [
    [press("cs", "KeyF", "F"), "Ctrl+Shift+F"],
    [press("c", "KeyB", "b"), "Ctrl+B"],
    [press("cs", "Comma", "<"), "Ctrl+Shift+,"],
    [press("cs", "Digit2", "@"), "Ctrl+Shift+2"],
    [press("ca", "KeyM", "µ"), "Ctrl+Alt+M"],
    [press("ca", "Delete", "Delete"), "Ctrl+Alt+Del"],
    [press("c", "Space", " "), "Ctrl+Space"],
    [press("m", "KeyL", "l"), "Win+L"],
    [press("", "F11", "F11"), "F11"],
    [press("c", "ControlLeft", "Control"), null],
    [press("ca", "AltRight", "AltGraph"), null],
  ])
    assert.equal(chordOf(event), chord);
});

test("refuses system, AltGr, input method, typing and fixed keys", () => {
  for (const [chord, refused, owner] of [
    ["Alt+F4", "system", null],
    ["Ctrl+Alt+Del", "system", null],
    ["Win+L", "system", null],
    ["Ctrl+Alt+M", "altgr", null],
    ["Ctrl+Space", "input_method", null],
    ["Alt+Shift+K", "input_method", null],
    ["K", "typing", null],
    ["Shift+K", "typing", null],
    ["Ctrl+Tab", "fixed", "next_tab"],
    ["Ctrl+Shift+Tab", "fixed", "next_tab"],
    ["Ctrl+1", "fixed", "nth_tab"],
    ["Ctrl+9", "fixed", "nth_tab"],
    ["F6", "fixed", "next_region"],
    ["Shift+F6", "fixed", "previous_region"],
  ])
    assert.deepEqual(
      judge("underline", chord, DEFAULT_BINDINGS),
      { refused, owner },
      chord,
    );
});

test("warns about menu and input method digits but allows them", () => {
  const verdict = (chord) => judge("underline", chord, DEFAULT_BINDINGS);
  assert.deepEqual(verdict("Alt+I"), {
    refused: null,
    owner: null,
    warning: "menu",
  });
  assert.equal(verdict("Ctrl+Shift+2").warning, "input_method_digit");
  assert.equal(verdict("Ctrl+0").refused, null);
  assert.equal(verdict("Shift+F7").refused, null);
  assert.equal(verdict("Ctrl+B").owner, "bold");
  // Phím của chính lệnh đang gán không tính là trùng.
  assert.equal(verdict("Ctrl+U").owner, null);
  assert.deepEqual(
    ["", "Alt+I", "Ctrl+Shift+2", "Ctrl+B"].map(needsAttention),
    [true, true, true, false],
  );
});

test("moves a key from its owner and never shares it", () => {
  const next = assignKey(DEFAULT_BINDINGS, "underline", "Ctrl+B");
  assert.equal(next.underline, "Ctrl+B");
  assert.equal(next.bold, "");
  assert.equal(DEFAULT_BINDINGS.bold, "Ctrl+B");
  // Bỏ phím một lệnh không chạm các lệnh chưa gán khác.
  assert.deepEqual(assignKey(next, "underline", ""), {
    ...next,
    underline: "",
  });
});
