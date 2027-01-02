// Đọc cây nội dung của một Doc và các khối để vẽ (phiếu P-B82).
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

type JsonObject = { [key in string]: JsonValue };

export const asObject = (
  node: JsonValue | undefined,
): JsonObject | undefined =>
  typeof node === "object" && node !== null && !Array.isArray(node)
    ? node
    : undefined;

export const childrenOf = (node: JsonValue): readonly JsonValue[] => {
  const content = asObject(node)?.content;
  return Array.isArray(content) ? content : [];
};

export const typeOf = (node: JsonValue): string | undefined => {
  const type = asObject(node)?.type;
  return typeof type === "string" ? type : undefined;
};

export interface Block {
  readonly node: JsonValue;
  // Vị trí theo cách đếm của lõi: chỉ đoạn và tiêu đề. Khối khác (dấu phân cảnh) không có vị trí.
  readonly position: number | null;
}

// Các khối để vẽ một bản, theo thứ tự đọc.
export function blocksOf(content: JsonValue): Block[] {
  const blocks: Block[] = [];
  let position = 0;
  const walk = (node: JsonValue): void => {
    const type = typeOf(node);
    if (type === "paragraph" || type === "heading") {
      blocks.push({ node, position });
      position += 1;
    } else if (type === "horizontalRule") blocks.push({ node, position: null });
    for (const child of childrenOf(node)) walk(child);
  };
  walk(content);
  return blocks;
}
