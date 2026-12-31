// Lệnh và trạng thái của thanh định dạng (phiếu P-B75). Chỉ có định dạng mà content-schema.json lưu được.
// Trong lúc IME đang soạn, lệnh chờ chốt chữ rồi mới áp lên vùng chọn lúc đó.
import type { Editor } from "@tiptap/core";
import { closeHistory, redoDepth, undoDepth } from "@tiptap/pm/history";
import { TextSelection } from "@tiptap/pm/state";
import { STRUCTURAL_META } from "./activity-marks";
import type { HeadingLevel } from "./extensions";
import { linkTarget, linkText, type LinkTarget } from "./link";
import { selectedText } from "./selection";

// `null` ở `level` là đoạn thường.
export type FormatCommand =
  | { readonly type: "undo" | "redo" | "sceneBreak" }
  | { readonly type: "bold" | "italic" | "underline" | "strike" }
  // Bỏ mọi dấu ở vùng chọn, giữ kiểu đoạn.
  | { readonly type: "clear" }
  // Mở hộp Liên kết.
  | { readonly type: "link" }
  | { readonly type: "style"; readonly level: HeadingLevel | null }
  | { readonly type: "symbol"; readonly symbol: string }
  // Bọc phần chữ đang chọn; vùng chọn vẫn là chữ cũ.
  | { readonly type: "wrap"; readonly open: string; readonly close: string };

export interface FormatSnapshot {
  readonly editable: boolean;
  readonly canUndo: boolean;
  readonly canRedo: boolean;
  readonly bold: boolean;
  readonly italic: boolean;
  readonly underline: boolean;
  readonly strike: boolean;
  // Cấp chung của mọi khối chữ trong vùng chọn; `undefined` khi các khối khác kiểu hoặc không có khối chữ.
  readonly level: HeadingLevel | null | undefined;
}

export const LOCKED_FORMAT: FormatSnapshot = {
  editable: false,
  canUndo: false,
  canRedo: false,
  bold: false,
  italic: false,
  underline: false,
  strike: false,
  level: undefined,
};

export interface Formatter {
  snapshot(): FormatSnapshot;
  // Báo sau mỗi giao dịch (kể cả chỉ dời con trỏ) và khi vùng viết khóa hay mở khóa.
  subscribe(listener: () => void): () => void;
  // `focusEditor`: đưa focus về vùng viết sau khi áp (bấm bằng chuột, hoặc lệnh chèn).
  run(command: FormatCommand, focusEditor: boolean): void;
  // IME vừa kết thúc một lượt soạn: áp các lệnh đang chờ.
  settle(): void;
  // Phần chữ mà hộp Liên kết sắp tác động.
  linkTarget(): LinkTarget;
  setLink(target: LinkTarget, href: string, label: string): void;
  removeLink(target: LinkTarget): void;
}

function selectedLevel(editor: Editor): HeadingLevel | null | undefined {
  const { doc, selection } = editor.state;
  const levels = new Set<HeadingLevel | null>();
  for (const { $from, $to } of selection.ranges) {
    doc.nodesBetween($from.pos, $to.pos, (node) => {
      if (node.isTextblock)
        levels.add(
          node.type.name === "heading"
            ? (node.attrs.level as HeadingLevel)
            : null,
        );
      return !node.isTextblock;
    });
  }
  return levels.size === 1 ? [...levels][0] : undefined;
}

// Chèn như một lượt gõ: chạy `handleTextInput` trước để đang chọn dấu phân cảnh thì chữ vào đoạn kế bên.
function typeText(editor: Editor, text: string): void {
  const { view } = editor;
  const { from, to } = view.state.selection;
  const insert = () => view.state.tr.insertText(text).scrollIntoView();
  const handled = view.someProp("handleTextInput", (handle) =>
    handle(view, from, to, text, insert),
  );
  if (!handled) view.dispatch(insert());
}

// Dấu mở vào đoạn đầu, dấu đóng vào đoạn cuối; mỗi dấu mang định dạng của chữ kề nó trong vùng chọn.
function wrapText(editor: Editor, open: string, close: string): void {
  const { state, view } = editor;
  const range = selectedText(state);
  if (range === null) return;
  const { from, to } = range;
  const { doc, schema, selection, tr } = state;
  const marksAt = (position: number) => doc.nodeAt(position)?.marks;
  tr.insert(to, schema.text(close, marksAt(to - 1)));
  tr.insert(from, schema.text(open, marksAt(from)));
  const start = from + open.length;
  const end = to + open.length;
  const backward = selection.head < selection.anchor;
  tr.setSelection(
    TextSelection.create(
      tr.doc,
      backward ? end : start,
      backward ? start : end,
    ),
  );
  view.dispatch(tr.scrollIntoView());
}

// `beforeTyping` chạy ngay trước lượt chèn chữ, để dấu thao tác không lấy ý định của phím bấm trước đó.
export function createFormatter(
  editor: Editor,
  beforeTyping: () => void,
  requestLink: () => void,
): Formatter {
  let waiting: { command: FormatCommand; focusEditor: boolean }[] = [];

  const splitHistory = () =>
    editor.view.dispatch(closeHistory(editor.state.tr));

  // Lượt bấm nút là một bước hoàn tác riêng, không dính vào chữ vừa gõ ngay trước hay ngay sau.
  const separately = (change: () => void) => {
    splitHistory();
    change();
    splitHistory();
  };
  const structural = () => editor.chain().setMeta(STRUCTURAL_META, true);

  const apply = (command: FormatCommand) => {
    switch (command.type) {
      case "undo":
        editor.commands.undo();
        break;
      case "redo":
        editor.commands.redo();
        break;
      case "bold":
        editor.commands.toggleBold();
        break;
      case "italic":
        editor.commands.toggleItalic();
        break;
      case "underline":
        editor.commands.toggleUnderline();
        break;
      case "strike":
        editor.commands.toggleStrike();
        break;
      case "clear":
        separately(() => {
          const { state, view } = editor;
          const { tr } = state;
          for (const { $from, $to } of state.selection.ranges)
            tr.removeMark($from.pos, $to.pos);
          view.dispatch(tr.setStoredMarks([]));
        });
        break;
      case "link":
        requestLink();
        break;
      case "symbol":
        separately(() => {
          beforeTyping();
          typeText(editor, command.symbol);
        });
        break;
      case "wrap":
        separately(() => {
          beforeTyping();
          wrapText(editor, command.open, command.close);
        });
        break;
      case "sceneBreak":
        separately(() => structural().setHorizontalRule().run());
        break;
      case "style": {
        const { level } = command;
        separately(() =>
          level === null
            ? structural().setParagraph().run()
            : structural().setHeading({ level }).run(),
        );
        break;
      }
    }
  };

  // Khóa giữa chừng thì bỏ lệnh đang chờ, để mở khóa không áp một lượt bấm đã cũ.
  editor.on("update", () => {
    if (!editor.isEditable) waiting = [];
  });

  const usable = () => !editor.isDestroyed && editor.isEditable;
  const run = (command: FormatCommand, focusEditor: boolean) => {
    if (!usable()) return;
    if (editor.view.composing) {
      waiting.push({ command, focusEditor });
      return;
    }
    if (focusEditor) editor.view.focus();
    apply(command);
  };

  return {
    snapshot: () => ({
      editable: editor.isEditable,
      canUndo: undoDepth(editor.state) > 0,
      canRedo: redoDepth(editor.state) > 0,
      bold: editor.isActive("bold"),
      italic: editor.isActive("italic"),
      underline: editor.isActive("underline"),
      strike: editor.isActive("strike"),
      level: selectedLevel(editor),
    }),
    subscribe: (listener) => {
      // Tiptap báo đổi quyền sửa qua `update`, không qua giao dịch.
      editor.on("transaction", listener);
      editor.on("update", listener);
      return () => {
        editor.off("transaction", listener);
        editor.off("update", listener);
      };
    },
    run,
    settle: () => {
      // Lượt soạn mới đã bắt đầu ngay sau lượt cũ: chờ tiếp.
      if (waiting.length === 0 || (usable() && editor.view.composing)) return;
      const ready = waiting;
      waiting = [];
      for (const { command, focusEditor } of ready) run(command, focusEditor);
    },
    linkTarget: () => linkTarget(editor.state),
    setLink: (target, href, label) => {
      if (!usable()) return;
      separately(() => {
        beforeTyping();
        editor.view.dispatch(
          linkText(editor.state, target, href, label).scrollIntoView(),
        );
      });
    },
    removeLink: ({ from, to }) => {
      if (!usable()) return;
      separately(() => {
        const { schema, tr } = editor.state;
        editor.view.dispatch(tr.removeMark(from, to, schema.marks.link));
      });
    },
  };
}
