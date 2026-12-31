// Liên kết trong bài (phiếu P-F07): dấu chỉ lưu `href`, mở bằng Ctrl+bấm, và phần chữ mà hộp Liên kết tác động.
import { getMarkRange } from "@tiptap/core";
import TiptapLink from "@tiptap/extension-link";
import {
  Plugin,
  PluginKey,
  Selection,
  TextSelection,
  type EditorState,
  type Transaction,
} from "@tiptap/pm/state";
import { linkAddress } from "./link-address";

export interface LinkHandlers {
  // Ctrl+K.
  readonly request: () => void;
  // Ctrl+bấm vào một liên kết.
  readonly open: (href: string) => void;
}

const anchorOf = (event: Event): HTMLAnchorElement | null =>
  event.target instanceof Element ? event.target.closest("a") : null;

// Trình duyệt tự theo liên kết khi bấm (vùng viết khóa) hoặc bấm nút giữa: chặn mọi đường, chỉ Ctrl+bấm mới mở.
function holdNavigation(event: Event): boolean {
  if (anchorOf(event) !== null) event.preventDefault();
  return false;
}

export const createLink = ({ request, open }: LinkHandlers) =>
  TiptapLink.extend({
    // Gói có sẵn ghi cả `target`, `rel`, `class`, `title` vào bản văn.
    addAttributes: () => ({ href: { default: null } }),
    parseHTML: () => [
      {
        tag: "a[href]",
        getAttrs: (element) => {
          const href = linkAddress(element.getAttribute("href"));
          return href === null ? false : { href };
        },
      },
    ],
    renderHTML({ HTMLAttributes }) {
      const href = linkAddress(HTMLAttributes.href);
      return href === null
        ? ["a", 0]
        : ["a", { href, target: "_blank", rel: "noopener noreferrer" }, 0];
    },
    addKeyboardShortcuts: () => ({
      "Mod-k": () => {
        request();
        return true;
      },
    }),
    addProseMirrorPlugins: () => [
      new Plugin({
        key: new PluginKey("linkOpen"),
        props: {
          // Trả `true` để Ctrl+bấm không chọn cả đoạn như một khối.
          handleClick(_view, _position, event) {
            if (!event.ctrlKey && !event.metaKey) return false;
            const href = linkAddress(anchorOf(event)?.getAttribute("href"));
            if (href === null) return false;
            open(href);
            return true;
          },
          handleDOMEvents: {
            click: (_view, event) => holdNavigation(event),
            auxclick: (_view, event) => holdNavigation(event),
          },
        },
      }),
    ],
  }).configure({ autolink: false, linkOnPaste: false, openOnClick: false });

// Phần chữ mà hộp Liên kết tác động; `from` bằng `to` thì phải chèn chữ mới.
export interface LinkTarget {
  readonly from: number;
  readonly to: number;
  // Địa chỉ đang có; `null` khi chưa có liên kết nào.
  readonly href: string | null;
}

// Điều tác giả chọn trong hộp; `href` rỗng (`null`) là gỡ.
export type LinkChoice =
  { readonly href: string; readonly label: string } | { readonly href: null };

export function linkTarget({
  doc,
  schema,
  selection,
}: EditorState): LinkTarget {
  const type = schema.marks.link;
  // Đang chọn dấu phân cảnh thì chữ vào chỗ viết được gần nhất, dấu không bị thay.
  const { $from, from, to, empty } =
    selection instanceof TextSelection
      ? selection
      : Selection.near(doc.resolve(selection.to));
  // Con trỏ hay vùng chọn nằm gọn trong một liên kết thì sửa cả liên kết đó.
  const whole = getMarkRange($from, type);
  if (whole && whole.from <= from && whole.to >= to) {
    const mark = doc.nodeAt(whole.from)?.marks.find((m) => m.type === type);
    return { ...whole, href: String(mark?.attrs.href ?? "") };
  }
  let href: string | null = null;
  if (!empty)
    doc.nodesBetween(from, to, (node) => {
      const mark = node.marks.find((m) => m.type === type);
      if (mark) href ??= String(mark.attrs.href ?? "");
    });
  return { from, to, href };
}

// `label` chỉ dùng khi chưa có chữ để gắn.
export function linkText(
  state: EditorState,
  { from, to }: LinkTarget,
  href: string,
  label: string,
): Transaction {
  const { schema, tr } = state;
  const mark = schema.marks.link.create({ href });
  if (from < to) return tr.addMark(from, to, mark);
  const marks = mark.addToSet(
    state.storedMarks ?? state.doc.resolve(from).marks(),
  );
  const text = label.trim() === "" ? href : label;
  tr.insert(from, schema.text(text, marks));
  return tr.setSelection(TextSelection.create(tr.doc, from + text.length));
}
