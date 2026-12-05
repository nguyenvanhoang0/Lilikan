// Tạo editor Tiptap cho một Doc và các lệnh định dạng của editor tối thiểu (phiếu P-B04).
// Không lưu: nơi gọi nhận nội dung qua onChange và tự quyết định ghi (P-B05).
import { Editor, type JSONContent } from "@tiptap/core";
import { createExtensions, type HeadingLevel } from "./extensions";

// Cây nội dung theo content-schema.json (khung: noi_dung.schema.json).
export type DocContent = JSONContent;

export interface EditorOptions {
  // Phần tử chứa vùng viết.
  readonly element: HTMLElement;
  // Nội dung mở đầu; bỏ trống là Doc một đoạn rỗng.
  readonly content?: DocContent;
  // Tên truy cập của vùng viết, đã dịch bởi nơi gọi (editor không giữ chữ giao diện).
  readonly label: string;
  // Ngôn ngữ tài liệu BCP 47, tách khỏi ngôn ngữ giao diện (04 §2).
  readonly lang: string;
  readonly onChange?: (content: DocContent) => void;
}

export interface DocEditor {
  readonly editor: Editor;
  getContent(): DocContent;
  // Nạp lại nội dung thay toàn bộ Doc; không đi vào lịch sử hoàn tác.
  setContent(content: DocContent): void;
  toggleBold(): void;
  toggleItalic(): void;
  setHeading(level: HeadingLevel): void;
  setParagraph(): void;
  insertSceneBreak(): void;
  undo(): void;
  redo(): void;
  focus(): void;
  destroy(): void;
}

export function createDocEditor(options: EditorOptions): DocEditor {
  const editor = new Editor({
    element: options.element,
    extensions: createExtensions(),
    content: options.content ?? null,
    // Không tự đổi ký hiệu tác giả gõ (`*…*`, `---`, `## `) thành định dạng: A14, “Không đổi bản văn”.
    enableInputRules: false,
    enablePasteRules: false,
    editorProps: {
      attributes: {
        "aria-label": options.label,
        "aria-multiline": "true",
        role: "textbox",
        lang: options.lang,
        spellcheck: "true",
      },
    },
    onUpdate: ({ editor: current }) => {
      options.onChange?.(current.getJSON());
    },
  });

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
    },
    toggleBold: () => void chain().toggleBold().run(),
    toggleItalic: () => void chain().toggleItalic().run(),
    setHeading: (level) => void chain().setHeading({ level }).run(),
    setParagraph: () => void chain().setParagraph().run(),
    insertSceneBreak: () => void chain().setHorizontalRule().run(),
    undo: () => void chain().undo().run(),
    redo: () => void chain().redo().run(),
    focus: () => void editor.commands.focus(),
    destroy: () => editor.destroy(),
  };
}
