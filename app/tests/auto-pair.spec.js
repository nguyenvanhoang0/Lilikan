// nhóm: editor, scene-forms
// Gõ thẳng dấu ngoặc trong vùng viết (phiếu P-F75). Tên ca theo số ở Bảng ca của phiếu.
import { expect, test } from "@playwright/test";

const doc = (...paragraphs) => ({
  type: "doc",
  content: paragraphs.map((text) =>
    typeof text === "string"
      ? {
          type: "paragraph",
          ...(text && { content: [{ type: "text", text }] }),
        }
      : text,
  ),
});
const SCENE_BREAK = { type: "sceneBreak" };

// Dựng trình soạn bằng mô-đun thật trên trang gốc, như editor.spec.js.
async function mount(page, content, options = {}) {
  await page.goto("/");
  await page.evaluate(
    async ([initial, extra]) => {
      const { createDocEditor } =
        await import("/src/lib/editor/create-editor.ts");
      const host = document.createElement("div");
      document.body.append(host);
      window.changes = 0;
      window.marks = [];
      window.docEditor = createDocEditor({
        element: host,
        content: initial,
        label: "editor",
        lang: "vi",
        onChange: (_next, marks) => {
          window.changes += 1;
          window.marks.push(...marks);
        },
        ...extra,
      });
      window.docEditor.focus();
    },
    [content, options],
  );
  // `focus()` có hiệu lực ở khung hình sau; gõ trước lúc đó thì mất phím đầu.
  await expect(page.getByRole("textbox", { name: "editor" })).toBeFocused();
}

// «▏» là con trỏ, «⟦…⟧» là phần đang bôi, «⏎» là sang đoạn, «✦» là dấu phân cảnh.
const state = (page) =>
  page.evaluate(() => {
    const { doc: root, selection } = window.docEditor.editor.state;
    const { from, to, empty } = selection;
    const text = (start, end) => root.textBetween(start, end, "⏎", "✦");
    return empty
      ? `${text(0, from)}▏${text(to, root.content.size)}`
      : `${text(0, from)}⟦${text(from, to)}⟧${text(to, root.content.size)}`;
  });
const expectState = (page, expected) =>
  expect.poll(() => state(page)).toBe(expected);

// Đặt con trỏ hay vùng bôi theo vị trí chữ trong đoạn đầu; `backward` là bôi ngược.
const select = (page, from, to = from, backward = false) =>
  page.evaluate(
    ([start, end]) =>
      window.docEditor.editor
        .chain()
        .focus()
        .command(({ tr }) => {
          const { TextSelection } = window.pm;
          tr.setSelection(TextSelection.create(tr.doc, start + 1, end + 1));
          return true;
        })
        .run(),
    backward ? [to, from] : [from, to],
  );

// Lớp vùng chọn của ProseMirror lấy từ chính trạng thái đang mở, không nạp thêm mô-đun.
async function open(page, content, options) {
  await mount(page, content, options);
  await page.evaluate(() => {
    const { constructor } = window.docEditor.editor.state.selection;
    window.pm = { TextSelection: constructor };
  });
}

// Một lượt ghép chữ: các bước cập nhật rồi chốt.
async function compose(page, steps, committed) {
  const client = await page.context().newCDPSession(page);
  for (const text of steps)
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await client.send("Input.insertText", { text: committed });
}

const undo = (page) => page.keyboard.press("Control+z");

// ---------- ca 1 ----------

const WRAPS = [
  ["(", "(", ")"],
  ["[", "[", "]"],
  ["{", "{", "}"],
  ['"', "“", "”"],
  ["'", "‘", "’"],
  ["<", "«", "»"],
  ["«", "«", "»"],
  ["“", "“", "”"],
  ["‘", "‘", "’"],
  ["「", "「", "」"],
  ["『", "『", "』"],
  ["《", "《", "》"],
  ["〈", "〈", "〉"],
  ["【", "【", "】"],
];

for (const [key, before, after] of WRAPS) {
  test(`1 and 2: ${key} wraps the selection, again unwraps it, one undo step each`, async ({
    page,
  }) => {
    await open(page, doc("Trời gió chướng về."));
    await select(page, 5, 15);
    await page.keyboard.type(key);
    await expectState(page, `Trời ${before}⟦gió chướng⟧${after} về.`);
    await page.keyboard.type(key);
    await expectState(page, "Trời ⟦gió chướng⟧ về.");
    await undo(page);
    await expectState(page, `Trời ${before}⟦gió chướng⟧${after} về.`);
    await undo(page);
    await expectState(page, "Trời ⟦gió chướng⟧ về.");
  });

  // Bàn phím Pháp, Đức cũng gõ ra đúng các ký tự này: chỉ xét chữ được gõ ra.
  test(`1: ${key} with nothing selected ${key === "<" ? "stays one sign" : "gives the pair and the closing one is stepped over"}`, async ({
    page,
  }) => {
    await open(page, doc(""));
    await page.keyboard.type(key);
    if (key === "<") {
      await expectState(page, "<▏");
      return;
    }
    await expectState(page, `${before}▏${after}`);
    await page.keyboard.type("a b");
    await page.keyboard.type(key === '"' || key === "'" ? key : after);
    await expectState(page, `${before}a b${after}▏`);
    await page.keyboard.type(" c");
    await expectState(page, `${before}a b${after} c▏`);
    await undo(page);
    await undo(page);
    await expectState(page, `${before}▏${after}`);
    await undo(page);
    await expectState(page, "▏");
  });
}

// ---------- ca 2, 3, 4 ----------

test("2: selecting both signs and typing removes them, whoever typed them", async ({
  page,
}) => {
  await open(page, doc("Trời (gió) về."));
  await select(page, 5, 10);
  await page.keyboard.type("(");
  await expectState(page, "Trời ⟦gió⟧ về.");
});

test("2: signs the author typed outside the selection stay", async ({
  page,
}) => {
  await open(page, doc("Trời (gió) về."));
  await select(page, 6, 9);
  await page.keyboard.type("(");
  await expectState(page, "Trời ((⟦gió⟧)) về.");
});

test("2: a selection that only starts and ends with signs of two pairs is wrapped", async ({
  page,
}) => {
  await open(page, doc("(gió) và (mưa)"));
  await select(page, 0, 14);
  await page.keyboard.type("(");
  await expectState(page, "(⟦(gió) và (mưa)⟧)");
});

test("2: a wrap whose selection moved is no longer undone by typing again", async ({
  page,
}) => {
  await open(page, doc("gió chướng"));
  await select(page, 0, 3);
  await page.keyboard.type("(");
  await expectState(page, "(⟦gió⟧) chướng");
  await page.keyboard.press("ArrowRight");
  await expectState(page, "(gió▏) chướng");
  await select(page, 1, 4);
  await page.keyboard.type("(");
  await expectState(page, "((⟦gió⟧)) chướng");
});

test("2: nested wraps come off one by one and a backward selection stays backward", async ({
  page,
}) => {
  await open(page, doc("gió"));
  await select(page, 0, 3, true);
  await page.keyboard.type("([");
  await expectState(page, "([⟦gió⟧])");
  await page.keyboard.type("[(");
  await expectState(page, "⟦gió⟧");
  expect(
    await page.evaluate(() => {
      const { anchor, head } = window.docEditor.editor.state.selection;
      return head < anchor;
    }),
  ).toBe(true);
});

for (const key of [")", "]", "”", "»", ".", "-", "a"])
  test(`3: ${key} replaces the selection`, async ({ page }) => {
    await open(page, doc("Trời gió về."));
    await select(page, 5, 8);
    await page.keyboard.type(key);
    await expectState(page, `Trời ${key}▏ về.`);
  });

test("4: blanks at both ends stay outside, paragraphs are crossed, marks are kept", async ({
  page,
}) => {
  await open(page, doc("Trời gió về.", "Mưa to."));
  await select(page, 4, 9);
  await page.keyboard.type("(");
  await expectState(page, "Trời (⟦gió⟧) về.⏎Mưa to.");
  await undo(page);
  await select(page, 5, 17);
  await page.keyboard.type('"');
  await expectState(page, "Trời “⟦gió về.⏎Mưa⟧” to.");
  await page.keyboard.type('"');
  await expectState(page, "Trời ⟦gió về.⏎Mưa⟧ to.");
});

test("4: a bold selection takes bold signs", async ({ page }) => {
  await open(
    page,
    doc({
      type: "paragraph",
      content: [
        { type: "text", text: "Trời " },
        { type: "text", text: "gió", marks: [{ type: "bold" }] },
        { type: "text", text: " về." },
      ],
    }),
  );
  await select(page, 5, 8);
  await page.keyboard.type("(");
  await expect(page.locator(".ProseMirror strong")).toHaveText("(gió)");
  await undo(page);
  // Vùng bôi vừa chữ thường vừa chữ đậm.
  await select(page, 0, 8);
  await page.keyboard.type("(");
  await expectState(page, "(⟦Trời gió⟧) về.");
});

test("4: the whole document selected with Ctrl+A is wrapped", async ({
  page,
}) => {
  await open(page, doc("Gió.", "Mưa."));
  await page.keyboard.press("Control+a");
  await page.keyboard.type("(");
  await expectState(page, "(⟦Gió.⏎Mưa.⟧)");
});

// ---------- ca 5, 6, 7 ----------

for (const [before, right, key, expected] of [
  ["", "gió", "(", "(▏gió"],
  ["", "gió", '"', "“▏gió"],
  ["", "ở", "[", "[▏ở"],
  ["", "3 giờ", "(", "(▏3 giờ"],
  ["", "(gió)", "(", "(▏(gió)"],
  ["", "“gió”", "(", "(▏“gió”"],
  ["", '"gió"', "(", '(▏"gió"'],
  ["Trời ", " về", "(", "Trời (▏) về"],
  ["Trời ", ".", "(", "Trời (▏)."],
  ["Trời ", "…", "(", "Trời (▏)…"],
  ["[gió ", "]", "(", "[gió (▏)]"],
])
  test(`5: ${key} at «${before}▏${right}» gives «${expected}»`, async ({
    page,
  }) => {
    await open(page, doc(before + right));
    await select(page, before.length);
    await page.keyboard.type(key);
    await expectState(page, expected);
  });

test("6: a quote after a decomposed letter closes", async ({ page }) => {
  const word = "ơ\u0309";
  await open(page, doc(`${word} gió`));
  await select(page, 2);
  await page.keyboard.type('"');
  await expectState(page, `${word}”▏ gió`);
});

for (const [left, expected] of [
  ["đi rồi", "”"],
  ["“Đi đi.", "”"],
  ["“Thật sao?", "”"],
  ["“Đi đi!", "”"],
  ["“Ừ…", "”"],
  ["“Ừ,", "”"],
  ["(ừ)", "”"],
  ["năm 1975", "”"],
])
  for (const autoPair of [true, false])
    test(`6: a quote after «${left}» closes, auto pair ${autoPair}`, async ({
      page,
    }) => {
      await open(page, doc(left), { autoPair });
      await select(page, left.length);
      await page.keyboard.type('"');
      await expectState(page, `${left}${expected}▏`);
    });

for (const left of ["", "Anh nói ", "(", "- ", "–", "—", "nói\u00a0"])
  test(`6: a quote after «${left}» opens`, async ({ page }) => {
    await open(page, doc(left));
    await select(page, left.length);
    await page.keyboard.type('"');
    await expectState(page, `${left}“▏”`);
  });

test("6: a quote at the start of a line after a soft break opens", async ({
  page,
}) => {
  await open(page, doc("gió"));
  await select(page, 3);
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type('"');
  await expectState(page, "gió✦“▏”");
});

for (const [name, sign] of [
  ["Ngoặc kép mở", "“"],
  ["Ngoặc kép đóng", "”"],
  ["Ngoặc đơn mở", "‘"],
  ["Ngoặc góc mở", "«"],
])
  test(`6b: the insert menu command for ${name} puts one sign`, async ({
    page,
  }) => {
    await open(page, doc("Trời gió về."));
    const insert = (symbol) =>
      page.evaluate(
        (value) =>
          window.docEditor.format.run({ type: "symbol", symbol: value }, true),
        symbol,
      );
    await select(page, 5);
    await insert(sign);
    await expectState(page, `Trời ${sign}▏gió về.`);
    await undo(page);
    await select(page, 5, 8);
    await insert(sign);
    await expectState(page, `Trời ${sign}▏ về.`);
    // Cờ đã tắt: gõ thẳng ngay sau đó vẫn ra cặp.
    await page.keyboard.type("(");
    await expectState(page, `Trời ${sign}(▏) về.`);
  });

for (const word of ["don't", "l'homme"])
  test(`7: ${word} gets one closing sign and the same word count`, async ({
    page,
  }) => {
    await open(page, doc(""));
    await page.keyboard.type(word);
    const typed = word.replace("'", "’");
    await expectState(page, `${typed}▏`);
    const counts = await page.evaluate(
      async (texts) => {
        const { countWords } = await import("/src/lib/editor/word-count.ts");
        return texts.map((text) => countWords(text));
      },
      [word, typed],
    );
    expect(counts[0]).toBe(counts[1]);
  });

// ---------- ca 8 đến 11 ----------

test("8: Backspace right away removes both signs in one step", async ({
  page,
}) => {
  await open(page, doc("Trời "));
  await select(page, 5);
  await page.keyboard.type("(");
  await page.keyboard.press("Backspace");
  await expectState(page, "Trời ▏");
  await undo(page);
  await expectState(page, "Trời (▏)");
  await undo(page);
  await expectState(page, "Trời ▏");
});

test("8: Backspace after a letter inside only takes the letter", async ({
  page,
}) => {
  await open(page, doc(""));
  await page.keyboard.type("(ab");
  await page.keyboard.press("Backspace");
  await expectState(page, "(a▏)");
});

test("8: Backspace leaves an empty pair the author typed", async ({ page }) => {
  await open(page, doc("()"));
  await select(page, 1);
  await page.keyboard.press("Backspace");
  await expectState(page, "▏)");
});

test("9: a pair the caret has left is not stepped over", async ({ page }) => {
  await open(page, doc("Trời "));
  await select(page, 5);
  await page.keyboard.type("(gió");
  // Trong 200 ms sau khi có focus, ProseMirror coi con trỏ về đầu tài liệu là trình duyệt đặt lại vùng chọn và trả con
  // trỏ về chỗ cũ. Chờ qua khoảng đó rồi mới nhấn Home.
  await page.waitForTimeout(250);
  await page.keyboard.press("Home");
  // Chờ trình soạn nhận chỗ mới: trình duyệt báo dời con trỏ trễ một nhịp.
  await expectState(page, "▏Trời (gió)");
  await select(page, 9);
  await page.keyboard.type(")");
  await expectState(page, "Trời (gió)▏)");
});

test("9: a closing sign the author typed is not stepped over", async ({
  page,
}) => {
  await open(page, doc("(gió)"));
  await select(page, 4);
  await page.keyboard.type(")");
  await expectState(page, "(gió)▏)");
});

test("10: nested pairs are stepped over one by one", async ({ page }) => {
  await open(page, doc(""));
  await page.keyboard.type('"(chữ)"');
  await expectState(page, "“(chữ)”▏");
});

test("11: one undo after a mistaken wrap gives the selection back", async ({
  page,
}) => {
  await open(page, doc("Trời gió về."));
  await select(page, 12);
  await page.keyboard.type(" Mưa");
  await select(page, 5, 8);
  await page.keyboard.type("(");
  await undo(page);
  await expectState(page, "Trời ⟦gió⟧ về. Mưa");
});

test("a pair typed right after letters is its own undo step", async ({
  page,
}) => {
  await open(page, doc(""));
  await page.keyboard.type("gió (to");
  await undo(page);
  await expectState(page, "gió (▏)");
  await undo(page);
  await expectState(page, "gió ▏");
});

// ---------- ca 12 ----------

for (const [name, content, steps, committed, expected] of [
  ["Telex [", "t", ["ơ"], "ơ", "tơ▏"],
  ["Telex ]", "t", ["ư"], "ư", "tư▏"],
  // Bộ gõ hiện phím thô một nhịp trước khi đổi thành chữ.
  ["raw [ first", "t", ["[", "ơ"], "ơ", "tơ▏"],
  ["raw { first", "T", ["{", "Ơ"], "Ơ", "TƠ▏"],
  ["VNI", "", ["t", "to", "tơ"], "tơ", "tơ▏"],
])
  test(`12: composing with ${name} gives the letter and no signs`, async ({
    page,
  }) => {
    await open(page, doc(content));
    await select(page, content.length);
    await compose(page, steps, committed);
    await expectState(page, expected);
  });

test("12: a sign the IME itself commits stays one sign", async ({ page }) => {
  await open(page, doc(""));
  await compose(page, ["[", "["], "[");
  await expectState(page, "[▏");
  // Lượt ghép đã xong: phím thật kế tiếp lại ra cặp.
  await page.keyboard.type("(");
  await expectState(page, "[(▏)");
});

test("12: a sign the IME commits stays one sign when it is read after the composition ended", async ({
  page,
}) => {
  await open(page, doc("t"));
  await select(page, 1);
  // Cả lượt ghép chạy trong một nhịp: trình soạn chỉ đọc được chữ sau `compositionend`, khi `composing` đã tắt.
  const composing = await page.evaluate(() => {
    const { view } = window.docEditor.editor;
    const text = view.dom.querySelector("p").firstChild;
    const data = "[";
    const fire = (type) =>
      view.dom.dispatchEvent(
        new CompositionEvent(type, { data, bubbles: true }),
      );
    fire("compositionstart");
    view.dom.dispatchEvent(
      new InputEvent("beforeinput", {
        inputType: "insertCompositionText",
        data,
        bubbles: true,
      }),
    );
    text.appendData(data);
    window.getSelection().collapse(text, text.length);
    fire("compositionend");
    return view.composing;
  });
  expect(composing).toBe(false);
  await expectState(page, "t[▏");
  await page.keyboard.type("(");
  await expectState(page, "t[(▏)");
});

test("12: composing over a selection replaces it", async ({ page }) => {
  await open(page, doc("Trời gió về."));
  await select(page, 5, 8);
  await compose(page, ["[", "ơ"], "ơ");
  await expectState(page, "Trời ơ▏ về.");
});

test("12: composed words inside a pair keep the closing sign, which is still stepped over", async ({
  page,
}) => {
  await open(page, doc(""));
  await page.keyboard.type("(");
  await compose(page, ["t", "ti", "tie", "tiê", "tiế", "tiến"], "tiếng");
  await expectState(page, "(tiếng▏)");
  await page.keyboard.type(" ");
  await compose(page, ["V", "Vi", "Viê", "Việ"], "Việt");
  await page.keyboard.type(")");
  await expectState(page, "(tiếng Việt)▏");
});

test("12: Unikey rewrites a word inside a pair with Backspace and letters", async ({
  page,
}) => {
  await open(page, doc(""));
  await page.keyboard.type("(to");
  // Phím w: Unikey gửi Backspace rồi chữ đã đổi. Cũng vậy với chữ đầu tiên trong ngoặc.
  await page.keyboard.press("Backspace");
  await page.keyboard.insertText("ơ");
  await expectState(page, "(tơ▏)");
  await page.keyboard.type(") [d");
  await page.keyboard.press("Backspace");
  await page.keyboard.insertText("đ");
  await expectState(page, "(tơ) [đ▏]");
});

test("12: a Unikey letter replaces the selection", async ({ page }) => {
  await open(page, doc("Trời gió về."));
  await select(page, 5, 8);
  await page.keyboard.insertText("ơ");
  await expectState(page, "Trời ơ▏ về.");
});

// ---------- ca 13 đến 18b ----------

test("13: pasted, dropped and replaced text keep every sign", async ({
  page,
}) => {
  await open(page, doc("gió gió"));
  await select(page, 7);
  const paste = (text) =>
    page.evaluate((value) => {
      const clipboardData = new DataTransfer();
      clipboardData.setData("text/plain", value);
      window.docEditor.editor.view.dom.dispatchEvent(
        new ClipboardEvent("paste", {
          clipboardData,
          bubbles: true,
          cancelable: true,
        }),
      );
    }, text);
  await paste('("abc');
  await expectState(page, 'gió gió("abc▏');
  await paste("(");
  await expectState(page, 'gió gió("abc(▏');
  // Thả «(» vào giữa hai chữ «gió».
  await page.evaluate(() => {
    const { view } = window.docEditor.editor;
    const { left, top, bottom } = view.coordsAtPos(5);
    const dataTransfer = new DataTransfer();
    dataTransfer.setData("text/plain", "(");
    view.dom.dispatchEvent(
      new DragEvent("drop", {
        dataTransfer,
        clientX: left,
        clientY: (top + bottom) / 2,
        bubbles: true,
        cancelable: true,
      }),
    );
  });
  await expect
    .poll(async () => (await state(page)).replace(/[▏⟦⟧]/g, ""))
    .toBe('gió (gió("abc(');
  await page.evaluate(() => {
    const { find } = window.docEditor;
    find.start();
    find.setQuery("gió", false);
    find.replaceAll('"');
    find.close();
  });
  await expect
    .poll(async () => (await state(page)).replace(/[▏⟦⟧]/g, ""))
    .toBe('" ("("abc(');
});

test("14: Enter inside an empty pair splits it, and undo goes back in two steps", async ({
  page,
}) => {
  await open(page, doc(""));
  await page.keyboard.type("(");
  await page.keyboard.press("Enter");
  await expectState(page, "(⏎▏)");
  await undo(page);
  await expectState(page, "(▏)");
  await undo(page);
  await expectState(page, "▏");
  // App đã quên cặp: dấu đóng ở đoạn sau không bị bước qua.
  await page.keyboard.type("(");
  await page.keyboard.press("Enter");
  await page.keyboard.type(")");
  await expectState(page, "(⏎)▏)");
});

test("15: a read-only area ignores the signs", async ({ page }) => {
  await open(page, doc("Trời gió về."));
  await select(page, 5, 8);
  await page.evaluate(() => window.docEditor.editor.setEditable(false));
  await page.keyboard.type('("');
  await expectState(page, "Trời ⟦gió⟧ về.");
});

test("16: with auto pair off one sign is typed, and a selection is still wrapped", async ({
  page,
}) => {
  await open(page, doc(""), { autoPair: false });
  await page.keyboard.type('("a")');
  await expectState(page, "(“a”)▏");
  await select(page, 2, 3);
  await page.keyboard.type("[");
  await expectState(page, "(“[⟦a⟧]”)");
  await page.keyboard.press("ArrowRight");
  await expectState(page, "(“[a▏]”)");
  await page.keyboard.type("]");
  await expectState(page, "(“[a]▏]”)");
  // Đổi trên trình soạn đang mở.
  await page.evaluate(() => window.docEditor.setAutoPair(true));
  await page.keyboard.type("(");
  await expectState(page, "(“[a](▏)]”)");
});

test("17: straight quotes stay straight, pair, wrap and come off", async ({
  page,
}) => {
  await open(page, doc(""), { quoteStyle: "straight" });
  await page.keyboard.type('"');
  await expectState(page, '"▏"');
  await page.keyboard.type("don't");
  await page.keyboard.type('"');
  await expectState(page, '"don\'t"▏');
  await page.keyboard.type(" '");
  await expectState(page, "\"don't\" '▏'");
  await page.keyboard.press("Backspace");
  await select(page, 1, 6);
  await page.keyboard.type("'");
  await expectState(page, "\"'⟦don't⟧'\" ");
  await page.keyboard.type("'");
  await expectState(page, '"⟦don\'t⟧" ');
});

for (const [quoteStyle, key, content] of [
  ["straight", '"', "“gió”"],
  ["curly", '"', '"gió"'],
  ["straight", "'", "‘gió’"],
  ["curly", "'", "'gió'"],
  // Dấu lược trong chữ không phải dấu đóng.
  ["curly", "'", "‘don’t go’"],
])
  test(`17: ${key} in ${quoteStyle} style takes ${content} apart`, async ({
    page,
  }) => {
    await open(page, doc(content), { quoteStyle });
    await select(page, 0, content.length);
    await page.keyboard.type(key);
    await expectState(page, `⟦${content.slice(1, -1)}⟧`);
  });

test("17: straight quotes nest with other pairs", async ({ page }) => {
  await open(page, doc(""), { quoteStyle: "straight" });
  await page.keyboard.type('"(');
  await expectState(page, '"(▏)"');
  await page.keyboard.type("chữ)");
  await page.keyboard.type('"');
  await expectState(page, '"(chữ)"▏');
});

test("17: the style changes on the open editor", async ({ page }) => {
  await open(page, doc("gió"));
  await select(page, 0, 3);
  await page.keyboard.type('"');
  await expectState(page, "“⟦gió⟧”");
  await page.evaluate(() => window.docEditor.setQuoteStyle("straight"));
  await page.keyboard.type('"');
  await expectState(page, "⟦gió⟧");
  await page.keyboard.type('"');
  await expectState(page, '"⟦gió⟧"');
});

test("18: in a 20,000-word chapter an opening sign costs about one letter", async ({
  page,
}) => {
  const line = "gió chướng về sớm trên bến sông xưa ".repeat(5).trim();
  await open(page, doc(...Array.from({ length: 500 }, () => line)));
  const cost = await page.evaluate(() => {
    const { editor } = window.docEditor;
    const { view } = editor;
    const { TextSelection } = window.pm;
    const type = (text) => {
      const { from, to } = view.state.selection;
      const insert = () => view.state.tr.insertText(text);
      const start = performance.now();
      if (
        !view.someProp("handleTextInput", (handle) =>
          handle(view, from, to, text, insert),
        )
      )
        view.dispatch(insert());
      return performance.now() - start;
    };
    const median = (values) =>
      values.sort((a, b) => a - b)[Math.floor(values.length / 2)];
    const times = { a: [], "(": [] };
    for (let turn = 0; turn < 31; turn += 1)
      for (const text of ["a", "("]) {
        const end = view.state.doc.content.size - 1;
        view.dispatch(
          view.state.tr.setSelection(TextSelection.create(view.state.doc, end)),
        );
        times[text].push(type(text));
      }
    return { letter: median(times.a), sign: median(times["("]) };
  });
  // Cận rộng để máy chậm không làm đỏ; quét cả bài thêm một lượt thì vẫn vượt.
  expect(cost.sign).toBeLessThan(cost.letter * 2 + 4);
});

test("18b: a sign typed on a selected scene break goes beside it in one undo step", async ({
  page,
}) => {
  await open(page, doc("Gió.", SCENE_BREAK, ""));
  const pick = () =>
    page.evaluate(() => window.docEditor.editor.commands.setNodeSelection(6));
  await pick();
  await page.keyboard.type("(");
  await expectState(page, "Gió.⏎✦⏎(▏)");
  await undo(page);
  expect(
    await page.evaluate(() =>
      window.docEditor.getContent().content.map(({ type }) => type),
    ),
  ).toEqual(["paragraph", "sceneBreak", "paragraph"]);
});

test("18b: with no text beside the break the new paragraph and the pair are one undo step", async ({
  page,
}) => {
  await open(page, doc(SCENE_BREAK));
  await page.evaluate(() => {
    window.docEditor.editor.commands.setNodeSelection(0);
    window.changes = 0;
    window.marks = [];
  });
  await page.keyboard.type("(");
  await expectState(page, "✦⏎(▏)");
  expect(
    await page.evaluate(() => [window.changes, window.marks.length]),
  ).toEqual([1, 1]);
  await undo(page);
  await expect
    .poll(() =>
      page.evaluate(() =>
        window.docEditor.getContent().content.map(({ type }) => type),
      ),
    )
    .toEqual(["sceneBreak"]);
});

test("the brackets button takes the same signs off again and says how to type them", async ({
  page,
}) => {
  await open(page, doc("gió"));
  await select(page, 0, 3);
  const wrap = (open, close) =>
    page.evaluate(
      (signs) => window.docEditor.format.run({ type: "wrap", ...signs }, true),
      { open, close },
    );
  for (const [before, after] of [
    ["(", ")"],
    ["— ", " —"],
  ]) {
    await wrap(before, after);
    await expectState(page, `${before}⟦gió⟧${after}`);
    await wrap(before, after);
    await expectState(page, "⟦gió⟧");
  }
  await page.goto("/#/p/scene-from-text");
  const area = page.getByRole("textbox", { name: "Vùng viết" });
  await area.click();
  await page.keyboard.press("Control+a");
  await expect(
    page
      .locator("[data-selection-bar]")
      .getByRole("button", { name: "Ngoặc", exact: true }),
  ).toHaveAttribute(
    "title",
    'Bọc chữ đang bôi trong ngoặc. Gõ ( [ " cũng được.',
  );
});
