// Đọc vùng chọn theo đoạn, đổi hai biên sang neo và tô đoạn trên editor (phiếu P-B71, P-B48). Tô bằng lớp trang trí, không đổi nội dung Doc.
import type { Editor } from "@tiptap/core";
import { Plugin, PluginKey } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { scalarOffset } from "../../text/unicode-offset";
import type { TlTextBoundary } from "../../types/gen/TlTextBoundary";
import {
  hasText,
  passageOf,
  type DocParagraphs,
  type Passage,
  type SelectedBlock,
} from "./scenes";

export interface TextSelectionInfo {
  readonly passage: Passage;
  readonly text: string;
  // Hai đầu phần có chữ, để đo khung của vùng chọn.
  readonly from: number;
  readonly to: number;
}

// Null khi vùng chọn trống hoặc chỉ có khoảng trắng.
export function readSelection(editor: Editor): TextSelectionInfo | null {
  const { selection } = editor.state;
  return selection.empty
    ? null
    : readRange(editor, selection.from, selection.to);
}

// Đoạn đang có con trỏ; `null` khi đoạn trống.
export function readCaretParagraph(editor: Editor): TextSelectionInfo | null {
  const { $from } = editor.state.selection;
  return $from.parent.isTextblock
    ? readRange(editor, $from.start(), $from.end())
    : null;
}

// Cả dải đoạn, không cần tác giả bôi trước.
export function readPassage(
  editor: Editor,
  { first, last }: Passage,
): TextSelectionInfo | null {
  let start: number | undefined;
  let end = 0;
  let no = 0;
  editor.state.doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    no += 1;
    if (no === first) start = pos + 1;
    if (no === last) end = pos + 1 + node.content.size;
    return false;
  });
  return start === undefined ? null : readRange(editor, start, end);
}

function readRange(
  editor: Editor,
  rangeFrom: number,
  rangeTo: number,
): TextSelectionInfo | null {
  const { doc } = editor.state;
  const blocks: SelectedBlock[] = [];
  let from: number | undefined;
  let to = 0;
  let no = 0;
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    no += 1;
    const start = Math.max(rangeFrom, pos + 1);
    const end = Math.min(rangeTo, pos + 1 + node.content.size);
    if (start >= end) return false;
    const text = doc.textBetween(start, end, "\n", " ");
    blocks.push({ no, text });
    if (hasText(text)) {
      from ??= start;
      to = end;
    }
    return false;
  });
  const passage = passageOf(blocks);
  if (!passage || from === undefined) return null;
  return {
    passage,
    text: blocks.map((block) => block.text).join("\n"),
    from,
    to,
  };
}

// Biên của neo: ID đoạn và số Unicode scalar từ đầu đoạn. `from`, `to` của `readSelection` đã bám đoạn có chữ.
export function textBoundaries(
  editor: Editor,
  { from, to }: TextSelectionInfo,
): { start: TlTextBoundary; end: TlTextBoundary } | null {
  const { doc } = editor.state;
  const boundary = (position: number): TlTextBoundary | null => {
    const { parent, parentOffset } = doc.resolve(position);
    const id: unknown = parent.attrs.id;
    if (typeof id !== "string") return null;
    const text = parent.textBetween(0, parent.content.size, "", " ");
    return { paragraph_id: id, offset: scalarOffset(text, parentOffset) };
  };
  const start = boundary(from);
  const end = boundary(to);
  return start && end ? { start, end } : null;
}

// Các đoạn theo thứ tự; số đoạn là vị trí trong danh sách này. Đếm cùng cách với lõi: đoạn và tiêu đề.
export function docParagraphs(editor: Editor): DocParagraphs {
  const ids: string[] = [];
  const blank: string[] = [];
  editor.state.doc.descendants((node) => {
    if (!node.isTextblock) return true;
    const id = String(node.attrs.id);
    ids.push(id);
    if (!hasText(node.textContent)) blank.push(id);
    return false;
  });
  return { ids, blank };
}

const highlightKey = new PluginKey<readonly Passage[]>("scene-passage");

function decorate(
  doc: Editor["state"]["doc"],
  passages: readonly Passage[],
): DecorationSet {
  const marks: Decoration[] = [];
  let no = 0;
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    no += 1;
    if (passages.some(({ first, last }) => no >= first && no <= last))
      marks.push(
        Decoration.node(pos, pos + node.nodeSize, {
          class: "scene-passage",
          "data-scene-passage": "",
        }),
      );
    return false;
  });
  return DecorationSet.create(doc, marks);
}

export function addPassageHighlight(editor: Editor): void {
  editor.registerPlugin(
    new Plugin<readonly Passage[]>({
      key: highlightKey,
      state: {
        init: () => [],
        apply(tr, current) {
          const next = tr.getMeta(highlightKey) as
            readonly Passage[] | undefined;
          return next === undefined ? current : next;
        },
      },
      props: {
        decorations(state) {
          const passages = highlightKey.getState(state) ?? [];
          return passages.length > 0 ? decorate(state.doc, passages) : null;
        },
      },
    }),
  );
}

export function highlightPassages(
  editor: Editor,
  passages: readonly Passage[],
): void {
  editor.view.dispatch(editor.state.tr.setMeta(highlightKey, passages));
}
