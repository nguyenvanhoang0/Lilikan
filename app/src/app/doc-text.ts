import {
  getSchema,
  getText,
  getTextSerializersFromSchema,
  type Editor,
} from "@tiptap/core";
import { createExtensions } from "../lib/editor/extensions";

type DocNode = Editor["state"]["doc"];
type DocContent = Parameters<DocNode["type"]["schema"]["nodeFromJSON"]>[0];

// Chữ thuần của bài: mỗi đoạn một dòng.
export function textOf(node: DocNode): string {
  return getText(node, {
    blockSeparator: "\n",
    textSerializers: getTextSerializersFromSchema(node.type.schema),
  });
}

// Chữ thuần của bản cũ, vốn không có trình soạn nào đang giữ.
export function snapshotText(content: DocContent): string {
  const schema = getSchema(createExtensions(() => "select"));
  return textOf(schema.nodeFromJSON(content));
}
