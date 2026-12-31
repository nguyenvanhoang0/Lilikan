// Nội dung có dấu hay khối mà bản app này không biết (phiếu P-F07, Bất biến 4). Trình soạn có sẵn bỏ cả bài rồi mở
// trang trống, nên lượt tự lưu kế tiếp ghi đè mất bài. Ở đây dựng một cây chỉ để đọc, đủ chữ; bản gốc giữ nguyên.
import type { JSONContent } from "@tiptap/core";
import type { Mark, Node as PmNode, Schema } from "@tiptap/pm/model";

export interface ReadDoc {
  readonly doc: PmNode;
  // `true`: `doc` chỉ để đọc, không được lưu thay bản gốc.
  readonly foreign: boolean;
}

function knownMarks(schema: Schema, node: JSONContent): Mark[] {
  return (node.marks ?? []).flatMap(({ type, attrs }) =>
    Object.hasOwn(schema.marks, type) ? [schema.marks[type].create(attrs)] : [],
  );
}

function inlineOf(schema: Schema, nodes: readonly JSONContent[]): PmNode[] {
  return nodes.flatMap((node) => {
    if (typeof node.text === "string" && node.text.length > 0)
      return [schema.text(node.text, knownMarks(schema, node))];
    if (node.type === "hardBreak") return [schema.nodes.hardBreak.create()];
    return inlineOf(schema, node.content ?? []);
  });
}

function blocksOf(schema: Schema, nodes: readonly JSONContent[]): PmNode[] {
  const blocks: PmNode[] = [];
  // Khối lạ có thể chứa chữ trực tiếp: gom các nút chữ liền nhau vào một đoạn.
  let loose: JSONContent[] = [];
  const close = () => {
    const inline = inlineOf(schema, loose);
    if (inline.length > 0)
      blocks.push(schema.nodes.paragraph.create(null, inline));
    loose = [];
  };
  for (const node of nodes) {
    const { type = "", content = [] } = node;
    if (typeof node.text === "string" || type === "hardBreak") {
      loose.push(node);
      continue;
    }
    close();
    const known = Object.hasOwn(schema.nodes, type) ? schema.nodes[type] : null;
    if (known?.isTextblock)
      blocks.push(known.create(node.attrs, inlineOf(schema, content)));
    else if (known?.isLeaf) blocks.push(known.create(node.attrs));
    else blocks.push(...blocksOf(schema, content));
  }
  close();
  return blocks;
}

export function readDoc(schema: Schema, content: JSONContent): ReadDoc {
  try {
    return { doc: schema.nodeFromJSON(content), foreign: false };
  } catch {
    const blocks = blocksOf(schema, content.content ?? []);
    const doc = schema.nodes.doc.create(
      null,
      blocks.length > 0 ? blocks : [schema.nodes.paragraph.create()],
    );
    return { doc, foreign: true };
  }
}
