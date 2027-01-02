// Tạo editor Tiptap cho một Doc và các lệnh định dạng của editor tối thiểu (phiếu P-B04).
// Không lưu: nơi gọi nhận nội dung qua onChange và tự quyết định ghi (P-B05).
import {
  Editor,
  Extension,
  getSchema,
  getText,
  getTextSerializersFromSchema,
  type JSONContent,
} from "@tiptap/core";
import { closeHistory } from "@tiptap/pm/history";
import { Fragment, Slice, type Schema } from "@tiptap/pm/model";
import { Plugin, PluginKey, TextSelection } from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";
import {
  inputIntent,
  keyIntent,
  MarkTracker,
  STRUCTURAL_META,
  type EditMark,
  type InputIntent,
} from "./activity-marks";
import {
  DEFAULT_AUTO_PAIR,
  DEFAULT_QUOTE_STYLE,
  type QuoteStyle,
} from "./auto-pair";
import {
  assignBlockIds,
  createExtensions,
  DEFAULT_SCENE_BREAK_BACKSPACE,
  SceneBreak,
  type HeadingLevel,
  type SceneBreakBackspace,
} from "./extensions";
import { createFinder, type Finder } from "./find-replace";
import { readDoc } from "./foreign-content";
import { dropLinkUnderline } from "./link-paste";
import { createFormatter, type Formatter } from "./format";
import { INVALID_TEXT } from "./text-guard";
import { WritingSpot } from "./writing-spot.svelte";

// Cây nội dung theo content-schema.json (khung: noi_dung.schema.json).
export type DocContent = JSONContent;

export interface EditorOptions {
  // Phần tử chứa vùng viết.
  readonly element: HTMLElement;
  // Nội dung mở đầu; bỏ trống là Doc một đoạn rỗng.
  readonly content?: DocContent;
  // Tên truy cập của vùng viết, đã dịch bởi nơi gọi (editor không giữ chữ giao diện).
  readonly label: string;
  // Ngôn ngữ tài liệu BCP 47, tách khỏi ngôn ngữ giao diện (04 §2); kiểm chính tả theo ngôn ngữ này.
  readonly lang: string;
  // Gạch chân lỗi chính tả hay không, nơi gọi tính từ thiết lập `ed.spellcheck`; vắng thì tắt.
  readonly spellcheck?: boolean;
  // Thiết lập `ed.scene_break_backspace`; P-B05 đọc qua cfg_local_get và truyền vào.
  readonly sceneBreakBackspace?: SceneBreakBackspace;
  // Thiết lập `ed.auto_pair` và `ed.quote_style` (P-F75); P-E57 đọc và truyền vào.
  readonly autoPair?: boolean;
  readonly quoteStyle?: QuoteStyle;
  // Chỉ gọi khi IME đã chốt chữ, không gửi chuỗi đang tổ hợp (17 §5.2). `marks` là dấu thao tác của các giao
  // dịch đã chốt từ lần báo trước, theo thứ tự (P-B14); thay đổi chỉ định dạng có `marks` rỗng.
  readonly onChange?: (content: DocContent, marks: EditMark[]) => void;
  // Chiều cao (px) phần mép trên cửa sổ bị thanh dính che, đọc lúc cuộn: con trỏ được cuộn ra dưới phần đó.
  readonly topInset?: () => number;
  // Vùng viết là cả trang giấy (Soạn thảo): khoảng trống (px) giữ dưới dòng đang gõ khi con trỏ ở khối cuối, đọc
  // lúc cuộn. Có khoảng này thì bấm vào giấy trắng dưới dấu phân cảnh cuối bài cũng viết được.
  readonly endRoom?: () => number;
  // Tác giả xin hộp Liên kết: Ctrl+K hoặc menu «Thêm» (P-F07).
  readonly onLinkRequest?: () => void;
  // Ctrl+bấm vào một liên kết. Địa chỉ đã qua `linkAddress`.
  readonly onLinkOpen?: (href: string) => void;
}

export interface DocEditor {
  readonly editor: Editor;
  // Tìm và thay trong Doc này (P-B74).
  readonly find: Finder;
  // Chỗ đang viết trước lượt tìm, để về lại (P-F39).
  readonly spot: WritingSpot;
  // Lệnh và trạng thái của thanh định dạng (P-B75).
  readonly format: Formatter;
  // Nội dung có dấu hay khối mà bản app này không biết: chỉ đọc, không báo thay đổi (P-F07, Bất biến 4).
  isForeign(): boolean;
  // Nội dung lạ thì trả nguyên bản gốc, không phải bản dựng để đọc.
  getContent(): DocContent;
  // Nạp lại nội dung thay toàn bộ Doc; không đi vào lịch sử hoàn tác. Giữ `attrs.id` có sẵn.
  setContent(content: DocContent): void;
  toggleBold(): void;
  toggleItalic(): void;
  setHeading(level: HeadingLevel): void;
  setParagraph(): void;
  insertSceneBreak(): void;
  undo(): void;
  redo(): void;
  focus(): void;
  // Đổi trên editor đang mở, không dựng lại (17 §5.2).
  setLabel(label: string): void;
  setLang(lang: string): void;
  setSpellcheck(on: boolean): void;
  setSceneBreakBackspace(value: SceneBreakBackspace): void;
  setAutoPair(value: boolean): void;
  setQuoteStyle(value: QuoteStyle): void;
  destroy(): void;
}

// Lề khi cuộn con trỏ vào tầm mắt, bằng mặc định của ProseMirror.
const SCROLL_MARGIN = 5;

// Dán thuần (Ctrl+Shift+V) và dán chỉ có chữ thuần: mỗi dòng là một đoạn, dòng rỗng là đoạn rỗng.
// Ngược với bộ chép chữ thuần của editor (blockSeparator "\n"), nên đoạn trống được giữ (ED-03).
function parsePlainText(text: string, schema: Schema): Slice {
  const paragraphs = text
    .replace(/\r\n?/g, "\n")
    .split("\n")
    .map((line) =>
      schema.nodes.paragraph.create(
        null,
        line.length > 0 ? schema.text(line) : null,
      ),
    );
  return new Slice(Fragment.from(paragraphs), 1, 1);
}

// Chromium dùng div chứa một br làm dòng trống. ProseMirror bỏ br ở cuối khối,
// nên biểu diễn dòng này bằng đoạn rỗng trước khi đưa HTML vào bộ đọc.
function preserveBlankHtmlParagraphs(html: string, document: Document): string {
  if (!/<div[\s>]/i.test(html)) return html;
  const template = document.createElement("template");
  template.innerHTML = html;
  let changed = false;
  for (const block of template.content.querySelectorAll("div")) {
    if (
      block.childElementCount === 1 &&
      block.firstElementChild?.tagName === "BR" &&
      !/[^\t\n\r ]/.test(block.textContent)
    ) {
      block.replaceWith(document.createElement("p"));
      changed = true;
    }
  }
  return changed ? template.innerHTML : html;
}

async function readClipboardHtml(): Promise<string | null> {
  try {
    const items = await navigator.clipboard?.read?.();
    const item = items?.find((entry) => entry.types.includes("text/html"));
    return item ? await (await item.getType("text/html")).text() : null;
  } catch {
    // Khi quyền đọc bị từ chối hoặc Clipboard đã đổi, giữ bản văn và vùng chọn.
    return null;
  }
}

export function createDocEditor(options: EditorOptions): DocEditor {
  let sceneBreakBackspace =
    options.sceneBreakBackspace ?? DEFAULT_SCENE_BREAK_BACKSPACE;
  let autoPair = options.autoPair ?? DEFAULT_AUTO_PAIR;
  let quoteStyle = options.quoteStyle ?? DEFAULT_QUOTE_STYLE;
  let literal = false;
  const attributes: Record<string, string> = {
    "aria-label": options.label,
    "aria-multiline": "true",
    role: "textbox",
    lang: options.lang,
    spellcheck: String(options.spellcheck ?? false),
  };

  // Báo nội dung khi không còn IME đang soạn; mỗi Doc khác nhau chỉ báo một lần, kèm dấu đã chốt.
  let reported: unknown = null;
  let tracker: MarkTracker | null = null;
  // Đang nạp lại nội dung: giao dịch đó không phải thao tác của tác giả, không cho dấu.
  let reloading = false;
  // Ý định của sự kiện nhập gần nhất, để phân loại dấu (B14 bất biến 2; duyệt #93 C1).
  let intent: InputIntent = "typing";
  let clipboardSource = { html: false, invalid: false };
  let plainPasteShortcut = false;
  let forcePlainPaste = false;
  let pendingPaste: Promise<string | null> | null = null;
  const checkClipboardSource = (text: string, html: boolean) => {
    // Bộ đọc HTML có thể bỏ ký tự lỗi, như NUL, trước khi dựng cây.
    clipboardSource = { html, invalid: INVALID_TEXT.test(text) };
    return text;
  };
  const report = () => {
    if (editor.view.composing) return;
    tracker?.settleComposition(editor.state.doc);
    if (editor.state.doc === reported) return;
    reported = editor.state.doc;
    options.onChange?.(editor.getJSON(), tracker?.take() ?? []);
  };

  // Lượt cuộn sắp tới do chuột đặt con trỏ hay bôi chữ. ProseMirror cuộn cả ở các giao dịch này.
  let pointing = false;
  // ProseMirror đọc từng cạnh mỗi lần cuộn con trỏ vào tầm mắt.
  const edges = (base: number) => ({
    get top() {
      return base + (options.topInset?.() ?? 0);
    },
    right: base,
    // Chỉ ở khối cuối: giữa bài mà cũng chừa thì mỗi lần gõ gần mép dưới bài lại nhảy (P-F01, ca 7 và 7b).
    // Chuột thì không chừa: chữ chạy khỏi con trỏ chuột ngay lúc nhấn, kéo hay bấm đúp sẽ bôi sai chỗ (ca 3).
    get bottom() {
      if (pointing) return base;
      const { $head } = editor.state.selection;
      const atEnd = $head.index(0) >= editor.state.doc.childCount - 1;
      return Math.max(base, atEnd ? (options.endRoom?.() ?? 0) : 0);
    },
    left: base,
  });
  // Bài kết bằng dấu phân cảnh thì dưới dấu không có chỗ đặt con trỏ, mặc định của ProseMirror là chọn cả dấu và chữ
  // gõ tiếp rơi lên cảnh trước. Thêm một đoạn trống ngay trong cú bấm để phím kế tiếp đã có chỗ vào.
  const writeAfterLastBreak = (view: EditorView, event: MouseEvent) => {
    const { doc, schema } = view.state;
    const last = view.dom.lastElementChild;
    if (
      !options.endRoom ||
      !view.editable ||
      event.button !== 0 ||
      event.shiftKey ||
      doc.lastChild?.type.name !== SceneBreak.name ||
      !last ||
      event.clientY <= last.getBoundingClientRect().bottom
    )
      return false;
    intent = "typing";
    const { tr } = view.state;
    tr.insert(doc.content.size, schema.nodes.paragraph.create());
    tr.setSelection(TextSelection.atEnd(tr.doc));
    // Nhóm hoàn tác riêng: Ctrl+Z chỉ bỏ đoạn này, không kéo theo chữ vừa gõ trước đó.
    view.dispatch(closeHistory(tr).scrollIntoView());
    view.focus();
    return true;
  };

  // Bản gốc của nội dung lạ đang hiện.
  let foreign: DocContent | null = null;
  // Khóa ở tầng trình soạn, để không nơi dùng nào mở sửa nhầm qua `setEditable`.
  const foreignLock = Extension.create({
    name: "foreignLock",
    addProseMirrorPlugins: () => [
      new Plugin({
        key: new PluginKey("foreignLock"),
        props: { editable: () => foreign === null },
        filterTransaction: (tr) =>
          foreign === null ||
          reloading ||
          !tr.docChanged ||
          tr.getMeta("preventUpdate") === true,
      }),
    ],
  });
  // Trả nội dung để hiện; nội dung lạ thì ghi lại bản gốc và khóa vùng viết.
  const admit = (schema: Schema, content: DocContent): DocContent => {
    const read = readDoc(schema, content);
    foreign = read.foreign ? content : null;
    return read.foreign ? (read.doc.toJSON() as DocContent) : content;
  };
  const extensions = [
    ...createExtensions(
      () => sceneBreakBackspace,
      {
        enabled: () => autoPair,
        quoteStyle: () => quoteStyle,
        literal: () => literal,
        wrap: (open, close) => format.run({ type: "wrap", open, close }, false),
      },
      {
        request: () => {
          format.run({ type: "link" }, true);
        },
        open: (href) => options.onLinkOpen?.(href),
      },
    ),
    foreignLock,
  ];

  const editor: Editor = new Editor({
    element: options.element,
    extensions,
    content: options.content
      ? admit(getSchema(extensions), options.content)
      : null,
    // Không tự đổi ký hiệu tác giả gõ (`*…*`, `---`, `## `) thành định dạng: A14, “Không đổi bản văn”.
    enableInputRules: false,
    enablePasteRules: false,
    coreExtensionOptions: {
      clipboardTextSerializer: { blockSeparator: "\n" },
    },
    editorProps: {
      attributes,
      scrollThreshold: edges(0),
      scrollMargin: edges(SCROLL_MARGIN),
      clipboardTextParser: (text, _context, _plain, view) =>
        parsePlainText(text, view.state.schema),
      transformPastedText: (text) => checkClipboardSource(text, false),
      transformPastedHTML: (html, view) =>
        dropLinkUnderline(
          preserveBlankHtmlParagraphs(
            checkClipboardSource(html, true),
            view.dom.ownerDocument,
          ),
          view.dom.ownerDocument,
        ),
      transformPasted: (slice, { state: { schema } }, plain) => {
        if (
          !(plain || forcePlainPaste) ||
          !clipboardSource.html ||
          slice.size === 0
        )
          return slice;
        // Ctrl+Shift+V vẫn bỏ định dạng khi clipboard chỉ có HTML.
        const text = getText(schema.nodes.doc.create(null, slice.content), {
          blockSeparator: "\n",
          textSerializers: getTextSerializersFromSchema(schema),
        });
        return text.length === 0 ? Slice.empty : parsePlainText(text, schema);
      },
      handleClick: (view, _position, event) => writeAfterLastBreak(view, event),
      handlePaste: (_view, _event, slice) => {
        let { invalid } = clipboardSource;
        clipboardSource = { html: false, invalid: false };
        // Mã thực thể HTML cũng có thể tạo ký tự lỗi sau khi giải mã.
        slice.content.descendants((node) => {
          if (node.text && INVALID_TEXT.test(node.text)) invalid = true;
          return !invalid;
        });
        return invalid || slice.size === 0;
      },
      // Chạy trước keymap, để trình duyệt gửi sự kiện dán với định dạng nó hỗ trợ.
      handleKeyDown: (_view, event) => {
        intent = keyIntent(event);
        pendingPaste = null;
        plainPasteShortcut =
          (event.ctrlKey || event.metaKey) &&
          event.shiftKey &&
          !event.altKey &&
          event.key.toLowerCase() === "v";
        return false;
      },
      handleDOMEvents: {
        keyup: () => {
          plainPasteShortcut = false;
          return false;
        },
        paste: (view, event) => {
          const plain = plainPasteShortcut;
          plainPasteShortcut = false;
          pendingPaste = null;
          if (
            !plain ||
            !event.isTrusted ||
            event.clipboardData?.types.length ||
            view.composing ||
            !view.editable
          )
            return false;

          // Clipboard chỉ có HTML có thể tới phím dán thuần dưới dạng sự kiện rỗng.
          event.preventDefault();
          const { doc, selection } = view.state;
          const request = readClipboardHtml();
          pendingPaste = request;
          void request.then((html) => {
            if (pendingPaste !== request) return;
            pendingPaste = null;
            if (
              !html ||
              view.isDestroyed ||
              !view.editable ||
              view.composing ||
              !view.hasFocus() ||
              view.state.doc !== doc ||
              !view.state.selection.eq(selection)
            )
              return;
            // Đi lại qua bộ đọc Clipboard và lịch sử dán dùng chung.
            forcePlainPaste = true;
            try {
              view.pasteHTML(html, event);
            } finally {
              forcePlainPaste = false;
            }
          });
          return true;
        },
        beforeinput: (_view, event) => {
          intent = inputIntent(event);
          return false;
        },
        // Giao dịch cuối của IME có thể đến khi cờ composing chưa tắt: báo lại sau sự kiện kết thúc.
        compositionend: () => {
          setTimeout(() => {
            report();
            format.settle();
          }, 0);
          return false;
        },
      },
    },
    onTransaction: ({ editor: current, transaction }) => {
      if (!transaction.docChanged || reloading) return;
      tracker?.observe(
        transaction,
        current.state.doc,
        current.view.composing,
        intent,
      );
    },
    onUpdate: report,
  });
  tracker = new MarkTracker(editor.state.doc);
  // Chạy trước lúc vẽ và cuộn; `onTransaction` thì sau, đã muộn.
  editor.on("beforeTransaction", ({ transaction }) => {
    pointing = transaction.getMeta("pointer") === true;
  });
  const format = createFormatter(editor, {
    beforeTyping: () => {
      intent = "typing";
    },
    literally: (insert) => {
      literal = true;
      try {
        insert();
      } finally {
        literal = false;
      }
    },
    requestLink: () => options.onLinkRequest?.(),
  });

  // Nội dung nạp lúc dựng không qua giao dịch: cấp ID cho khối thiếu ngay, không báo cập nhật.
  const initialIds = assignBlockIds([], null, editor.state);
  if (initialIds !== null)
    editor.view.dispatch(initialIds.setMeta("preventUpdate", true));
  reported = editor.state.doc;

  const setAttribute = (name: string, value: string) => {
    attributes[name] = value;
    editor.view.dom.setAttribute(name, value);
  };
  const chain = () => editor.chain().focus();
  // Lệnh cấu trúc: không cho dấu thao tác (B14-Q4).
  const structural = () => chain().setMeta(STRUCTURAL_META, true);

  return {
    editor,
    find: createFinder(editor),
    spot: new WritingSpot(editor),
    format,
    isForeign: () => foreign !== null,
    getContent: () => foreign ?? editor.getJSON(),
    setContent: (content) => {
      reloading = true;
      try {
        editor
          .chain()
          .setMeta("addToHistory", false)
          .setContent(admit(editor.schema, content), { emitUpdate: false })
          .run();
      } finally {
        reloading = false;
      }
      tracker?.reset(editor.state.doc);
      reported = editor.state.doc;
    },
    toggleBold: () => void chain().toggleBold().run(),
    toggleItalic: () => void chain().toggleItalic().run(),
    setHeading: (level) => void structural().setHeading({ level }).run(),
    setParagraph: () => void structural().setParagraph().run(),
    insertSceneBreak: () => void structural().setHorizontalRule().run(),
    undo: () => void chain().undo().run(),
    redo: () => void chain().redo().run(),
    focus: () => void editor.commands.focus(),
    setLabel: (label) => setAttribute("aria-label", label),
    setLang: (lang) => setAttribute("lang", lang),
    setSpellcheck: (on) => setAttribute("spellcheck", String(on)),
    setSceneBreakBackspace: (value) => {
      sceneBreakBackspace = value;
    },
    setAutoPair: (value) => {
      autoPair = value;
    },
    setQuoteStyle: (value) => {
      quoteStyle = value;
    },
    destroy: () => editor.destroy(),
  };
}
