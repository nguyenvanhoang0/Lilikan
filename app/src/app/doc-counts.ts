// Đếm tiếng, ký tự và vị trí đoạn của một Doc trong trình soạn (thanh trạng thái, phiếu P-E26). Nút ProseMirror
// không đổi tại chỗ, nên nhớ số theo nút: mỗi lần gõ chỉ đếm lại đoạn vừa sửa.
import type { Editor } from "@tiptap/core";
import { countWords } from "../lib/editor/word-count";
import type { DocCounts } from "./doc-pane";

const counted = new WeakMap<object, { words: number; characters: number }>();

export function docCounts({ state }: Editor): DocCounts {
  const head = state.selection.head;
  let words = 0;
  let characters = 0;
  let paragraph = 0;
  let paragraphs = 0;
  state.doc.forEach((node, offset) => {
    if (!node.isTextblock) return;
    let count = counted.get(node);
    if (count === undefined) {
      const text = node.textContent;
      count = {
        words: countWords(text),
        characters: Array.from(text).length,
      };
      counted.set(node, count);
    }
    words += count.words;
    characters += count.characters;
    if (node.type.name !== "paragraph") return;
    paragraphs += 1;
    if (offset < head) paragraph = paragraphs;
  });
  return {
    words,
    characters,
    paragraph: Math.max(Math.min(1, paragraphs), paragraph),
    paragraphs,
  };
}
