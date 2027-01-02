// Nội dung có dấu, khối (phiếu P-F07, Bất biến 4) hay thuộc tính (phiếu P-K36) mà bản app này không biết. Trình soạn có
// sẵn bỏ cả bài rồi mở trang trống, hoặc bỏ riêng thuộc tính mà không báo, nên lượt tự lưu kế tiếp ghi đè mất phần đó.
// Ở đây dựng một cây chỉ để đọc, đủ chữ; bản gốc giữ nguyên.
import type { JSONContent } from "@tiptap/core";
import type {
  Mark,
  MarkType,
  Node as PmNode,
  NodeType,
  Schema,
} from "@tiptap/pm/model";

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

// Thuộc tính cũ bỏ được mà không mất gì, dạng `<nút hay dấu>.<thuộc tính>`, mỗi dòng kèm lý do. Còn trống: chưa bản
// app nào ghi ra thuộc tính ngoài lược đồ hiện tại.
const DROPPABLE: ReadonlySet<string> = new Set<string>();

function hasUnknownAttr(
  { name, spec }: NodeType | MarkType,
  attrs: JSONContent["attrs"],
): boolean {
  // `null` nghĩa là «như cũ»: bản app mới hơn ghi ra cả thuộc tính còn trống.
  return Object.entries(attrs ?? {}).some(
    ([attr, value]) =>
      value !== null &&
      !Object.hasOwn(spec.attrs ?? {}, attr) &&
      !DROPPABLE.has(`${name}.${attr}`),
  );
}

// Xem trên nội dung gốc, vì cây đã dựng không còn thuộc tính lạ. Chỉ gọi khi mọi nút và dấu đều có trong lược đồ.
function losesAttrs(schema: Schema, node: JSONContent): boolean {
  return (
    hasUnknownAttr(schema.nodes[node.type ?? ""], node.attrs) ||
    (node.marks ?? []).some(({ type, attrs }) =>
      hasUnknownAttr(schema.marks[type], attrs),
    ) ||
    (node.content ?? []).some((child) => losesAttrs(schema, child))
  );
}

export function readDoc(schema: Schema, content: JSONContent): ReadDoc {
  try {
    const doc = schema.nodeFromJSON(content);
    return { doc, foreign: losesAttrs(schema, content) };
  } catch {
    const blocks = blocksOf(schema, content.content ?? []);
    const doc = schema.nodes.doc.create(
      null,
      blocks.length > 0 ? blocks : [schema.nodes.paragraph.create()],
    );
    return { doc, foreign: true };
  }
}
