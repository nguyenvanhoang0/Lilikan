// Chia Chương của bộ lệnh mẫu (phiếu P-A99), theo luật của lõi ở `n3_editor/split_text.rs`: không mất chữ, nửa trước
// giữ ID đoạn bị cắt. Bộ mẫu chỉ giữ phần của cảnh, nên số mục đi theo đều là 0.
import type { ChapterSplitCounts } from "../types/gen/ChapterSplitCounts";
import type { ChapterSplitPoint } from "../types/gen/ChapterSplitPoint";
import type { LibChapterSplitRes } from "../types/gen/LibChapterSplitRes";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import type { SampleCutParts } from "./sample-scene-parts";

interface Inline {
  type: string;
  text?: string;
  marks?: JsonValue[];
}

interface Block {
  type: string;
  attrs?: { id?: string };
  content?: Inline[];
}

export interface SampleSplit {
  point: ChapterSplitPoint;
  result: LibChapterSplitRes;
  // Thứ tự kể ngay sau lượt chia, để biết có Chương nào đã dời.
  order: string[];
  before: JsonValue;
  // Phần cảnh đã đi theo chữ (phiếu P-K46).
  scene_parts?: SampleCutParts;
}

export const NO_COUNTS: ChapterSplitCounts = {
  scenes_moved: 0,
  scenes_cut: 0,
  links_moved: 0,
  links_cut: 0,
  ideas_moved: 0,
  notes_moved: 0,
  notes_cut: 0,
  already_lost: 0,
  propositions_staying: 0,
  only_here_staying: 0,
  relations_extended: 0,
  shared_by_both: 0,
  translations_staying: 0,
};

// Lõi đếm theo Unicode scalar, ngắt mềm là một ký tự.
const inlineLength = (node: Inline) =>
  node.type === "hardBreak" ? 1 : [...(node.text ?? "")].length;

function cutBlock(block: Block, offset: number, newId: string): [Block, Block] {
  const head: Inline[] = [];
  const tail: Inline[] = [];
  let left = offset;
  for (const node of block.content ?? []) {
    const length = inlineLength(node);
    if (left >= length) head.push(node);
    else if (left <= 0) tail.push(node);
    else {
      const text = [...(node.text ?? "")];
      head.push({ ...node, text: text.slice(0, left).join("") });
      tail.push({ ...node, text: text.slice(left).join("") });
    }
    left -= length;
  }
  return [
    { ...block, content: head },
    { ...block, attrs: { ...block.attrs, id: newId }, content: tail },
  ];
}

const blocksText = (blocks: readonly Block[]) =>
  blocks
    .map((block) => (block.content ?? []).map((n) => n.text ?? "\n").join(""))
    .join("\n");

// Hai nửa và chữ của chúng; `null` khi chỗ chia không có hoặc để một nửa trống.
export function splitContent(
  content: JsonValue,
  { paragraph_id, offset }: ChapterSplitPoint,
  newId: string,
) {
  const doc = content as unknown as { type: string; content: Block[] };
  let index = doc.content.findIndex(
    (block) => block.attrs?.id === paragraph_id,
  );
  const block = doc.content[index];
  if (!block) return null;
  const length = (block.content ?? []).reduce(
    (sum, node) => sum + inlineLength(node),
    0,
  );
  if (offset < 0 || offset > length) return null;
  let at = offset;
  if (at === length && at > 0) {
    index += 1;
    at = 0;
  }
  let first = doc.content.slice(0, index);
  let second = doc.content.slice(index);
  if (at > 0) {
    const [head, tail] = cutBlock(block, at, newId);
    first = [...first, head];
    second = [tail, ...second.slice(1)];
  }
  const texts = [blocksText(first), blocksText(second)] as const;
  if (texts.some((text) => text.trim() === "")) return null;
  const half = (blocks: Block[]) =>
    ({ ...doc, content: blocks }) as unknown as JsonValue;
  return { first: half(first), second: half(second), texts };
}

export const samePoint = (a: ChapterSplitPoint, b: ChapterSplitPoint) =>
  a.context_id === b.context_id &&
  a.doc_id === b.doc_id &&
  a.expected_rev === b.expected_rev &&
  a.paragraph_id === b.paragraph_id &&
  a.offset === b.offset;
