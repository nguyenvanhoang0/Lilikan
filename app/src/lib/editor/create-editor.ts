// Tạo editor Tiptap cho một Doc và các lệnh định dạng của editor tối thiểu (phiếu P-B04).
// Không lưu: nơi gọi nhận nội dung qua onChange và tự quyết định ghi (P-B05).
import {
  Editor,
  getText,
  getTextSerializersFromSchema,
  type JSONContent,
} from "@tiptap/core";
import { Fragment, Slice, type Schema } from "@tiptap/pm/model";
import {
  inputIntent,
  keyIntent,
  MarkTracker,
  STRUCTURAL_META,
  type EditMark,
  type InputIntent,
} from "./activity-marks";
import {
  assignBlockIds,
  createExtensions,
  DEFAULT_SCENE_BREAK_BACKSPACE,
  type HeadingLevel,
  type SceneBreakBackspace,
} from "./extensions";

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
  // Thiết lập `ed.scene_break_backspace`; P-B05 đọc qua cfg_local_get và truyền vào.
  readonly sceneBreakBackspace?: SceneBreakBackspace;
  // Chỉ gọi khi IME đã chốt chữ, không gửi chuỗi đang tổ hợp (17 §5.2). `marks` là dấu thao tác của các giao
  // dịch đã chốt từ lần báo trước, theo thứ tự (P-B14); thay đổi chỉ định dạng có `marks` rỗng.
  readonly onChange?: (content: DocContent, marks: EditMark[]) => void;
}

export interface DocEditor {
  readonly editor: Editor;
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
  setSceneBreakBackspace(value: SceneBreakBackspace): void;
  destroy(): void;
}

// 17 §6.8: tab và xuống dòng hợp lệ; surrogate lẻ hoặc ký tự điều khiển khác làm hỏng cả lượt dán.
const INVALID_CLIPBOARD_TEXT = /(?![\t\n\r])[\p{Cc}\p{Cs}]/u;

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

export function createDocEditor(options: EditorOptions): DocEditor {
  let sceneBreakBackspace =
    options.sceneBreakBackspace ?? DEFAULT_SCENE_BREAK_BACKSPACE;
  const attributes: Record<string, string> = {
    "aria-label": options.label,
    "aria-multiline": "true",
    role: "textbox",
    lang: options.lang,
    spellcheck: "true",
  };

  // Báo nội dung khi không còn IME đang soạn; mỗi Doc khác nhau chỉ báo một lần, kèm dấu đã chốt.
  let reported: unknown = null;
  let tracker: MarkTracker | null = null;
  // Đang nạp lại nội dung: giao dịch đó không phải thao tác của tác giả, không cho dấu.
  let reloading = false;
  // Ý định của sự kiện nhập gần nhất, để phân loại dấu (B14 bất biến 2; duyệt #93 C1).
  let intent: InputIntent = "typing";
  let clipboardSource = { html: false, invalid: false };
  const checkClipboardSource = (text: string, html: boolean) => {
    // Bộ đọc HTML có thể bỏ ký tự lỗi, như NUL, trước khi dựng cây.
    clipboardSource = { html, invalid: INVALID_CLIPBOARD_TEXT.test(text) };
    return text;
  };
  const report = () => {
    if (editor.view.composing) return;
    tracker?.settleComposition(editor.state.doc);
    if (editor.state.doc === reported) return;
    reported = editor.state.doc;
    options.onChange?.(editor.getJSON(), tracker?.take() ?? []);
  };

  const editor: Editor = new Editor({
    element: options.element,
    extensions: createExtensions(() => sceneBreakBackspace),
    content: options.content ?? null,
    // Không tự đổi ký hiệu tác giả gõ (`*…*`, `---`, `## `) thành định dạng: A14, “Không đổi bản văn”.
    enableInputRules: false,
    enablePasteRules: false,
    coreExtensionOptions: {
      clipboardTextSerializer: { blockSeparator: "\n" },
    },
    editorProps: {
      attributes,
      clipboardTextParser: (text, _context, _plain, view) =>
        parsePlainText(text, view.state.schema),
      transformPastedText: (text) => checkClipboardSource(text, false),
      transformPastedHTML: (html) => checkClipboardSource(html, true),
      transformPasted: (slice, { state: { schema } }, plain) => {
        if (!plain || !clipboardSource.html || slice.size === 0) return slice;
        // Ctrl+Shift+V vẫn bỏ định dạng khi clipboard chỉ có HTML.
        const text = getText(schema.nodes.doc.create(null, slice.content), {
          blockSeparator: "\n",
          textSerializers: getTextSerializersFromSchema(schema),
        });
        return parsePlainText(text, schema);
      },
      handlePaste: (_view, _event, slice) => {
        let { invalid } = clipboardSource;
        clipboardSource = { html: false, invalid: false };
        // Mã thực thể HTML cũng có thể tạo ký tự lỗi sau khi giải mã.
        slice.content.descendants((node) => {
          if (node.text && INVALID_CLIPBOARD_TEXT.test(node.text))
            invalid = true;
          return !invalid;
        });
        return invalid;
      },
      // Chạy trước keymap của các phần mở rộng; chỉ ghi ý định, không chặn phím.
      handleKeyDown: (_view, event) => {
        intent = keyIntent(event);
        return false;
      },
      handleDOMEvents: {
        beforeinput: (_view, event) => {
          intent = inputIntent(event);
          return false;
        },
        // Giao dịch cuối của IME có thể đến khi cờ composing chưa tắt: báo lại sau sự kiện kết thúc.
        compositionend: () => {
          setTimeout(report, 0);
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
    getContent: () => editor.getJSON(),
    setContent: (content) => {
      reloading = true;
      try {
        editor
          .chain()
          .setMeta("addToHistory", false)
          .setContent(content, { emitUpdate: false })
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
    setSceneBreakBackspace: (value) => {
      sceneBreakBackspace = value;
    },
    destroy: () => editor.destroy(),
  };
}
