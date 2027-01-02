import {
  getSchema,
  getText,
  getTextSerializersFromSchema,
  type Editor,
} from "@tiptap/core";
import { createExtensions } from "../lib/editor/extensions";
import { readDoc } from "../lib/editor/foreign-content";

type DocNode = Editor["state"]["doc"];
type DocContent = Parameters<typeof readDoc>[1];

// Chữ thuần của bài: mỗi đoạn một dòng.
export function textOf(node: DocNode): string {
  return getText(node, {
    blockSeparator: "\n",
    textSerializers: getTextSerializersFromSchema(node.type.schema),
  });
}

// Chữ thuần của bản cũ, vốn không có trình soạn nào đang giữ. Có khối của bản mới hơn thì lấy phần chữ đọc được,
// như trình soạn (phiếu P-F88, ca 16).
export function snapshotText(content: DocContent): string {
  const schema = getSchema(createExtensions(() => "select"));
  return textOf(readDoc(schema, content).doc);
}
