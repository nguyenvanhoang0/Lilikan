// Tạo editor Tiptap cho một Doc và các lệnh định dạng của editor tối thiểu (phiếu P-B04).
// Không lưu: nơi gọi nhận nội dung qua onChange và tự quyết định ghi (P-B05).
import { Editor, type JSONContent } from "@tiptap/core";
import { Fragment, Slice, type ResolvedPos } from "@tiptap/pm/model";
import type { EditorView } from "@tiptap/pm/view";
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
  // Chỉ gọi khi IME đã chốt chữ, không gửi chuỗi đang tổ hợp (17 §5.2).
  readonly onChange?: (content: DocContent) => void;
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

// Dán thuần (Ctrl+Shift+V) và dán chỉ có chữ thuần: mỗi dòng là một đoạn, dòng rỗng là đoạn rỗng.
// Ngược với bộ chép chữ thuần của editor (blockSeparator "\n"), nên đoạn trống được giữ (ED-03).
function parsePlainText(
  text: string,
  _context: ResolvedPos,
  _plain: boolean,
  view: EditorView,
): Slice {
  const { schema } = view.state;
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

  // Báo nội dung khi không còn IME đang soạn; mỗi Doc khác nhau chỉ báo một lần.
  let reported: unknown = null;
  const report = () => {
    if (editor.view.composing || editor.state.doc === reported) return;
    reported = editor.state.doc;
    options.onChange?.(editor.getJSON());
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
      clipboardTextParser: parsePlainText,
      handleDOMEvents: {
        // Giao dịch cuối của IME có thể đến khi cờ composing chưa tắt: báo lại sau sự kiện kết thúc.
        compositionend: () => {
          setTimeout(report, 0);
          return false;
        },
      },
    },
    onUpdate: report,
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

  return {
    editor,
    getContent: () => editor.getJSON(),
    setContent: (content) => {
      editor
        .chain()
        .setMeta("addToHistory", false)
        .setContent(content, { emitUpdate: false })
        .run();
      reported = editor.state.doc;
    },
    toggleBold: () => void chain().toggleBold().run(),
    toggleItalic: () => void chain().toggleItalic().run(),
    setHeading: (level) => void chain().setHeading({ level }).run(),
    setParagraph: () => void chain().setParagraph().run(),
    insertSceneBreak: () => void chain().setHorizontalRule().run(),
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
