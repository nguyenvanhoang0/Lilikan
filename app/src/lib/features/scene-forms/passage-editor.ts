// Đọc vùng chọn theo đoạn và tô đoạn trên editor (phiếu P-B71). Tô bằng lớp trang trí, không đổi nội dung Doc.
import type { Editor } from "@tiptap/core";
import { Plugin, PluginKey } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { hasText, passageOf, type Passage, type SelectedBlock } from "./scenes";

export interface TextSelectionInfo {
  readonly passage: Passage;
  readonly text: string;
  // Hai đầu phần có chữ, để đo khung của vùng chọn.
  readonly from: number;
  readonly to: number;
}

// Null khi vùng chọn trống hoặc chỉ có khoảng trắng.
export function readSelection(editor: Editor): TextSelectionInfo | null {
  const { doc, selection } = editor.state;
  if (selection.empty) return null;
  const blocks: SelectedBlock[] = [];
  let from: number | undefined;
  let to = 0;
  let no = 0;
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    no += 1;
    const start = Math.max(selection.from, pos + 1);
    const end = Math.min(selection.to, pos + 1 + node.content.size);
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

const highlightKey = new PluginKey<Passage | null>("scene-passage");

function decorate(
  doc: Editor["state"]["doc"],
  passage: Passage,
): DecorationSet {
  const marks: Decoration[] = [];
  let no = 0;
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    no += 1;
    if (no >= passage.first && no <= passage.last)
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
    new Plugin<Passage | null>({
      key: highlightKey,
      state: {
        init: () => null,
        apply(tr, current) {
          const next = tr.getMeta(highlightKey) as Passage | null | undefined;
          return next === undefined ? current : next;
        },
      },
      props: {
        decorations(state) {
          const passage = highlightKey.getState(state);
          return passage ? decorate(state.doc, passage) : null;
        },
      },
    }),
  );
}

export function highlightPassage(
  editor: Editor,
  passage: Passage | null,
): void {
  editor.view.dispatch(editor.state.tr.setMeta(highlightKey, passage));
}
