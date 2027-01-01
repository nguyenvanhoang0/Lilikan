// Số tiếng của một mốc, đếm thẳng trên JSON nội dung để không phải dựng trình soạn cho từng mốc (phiếu P-E95).
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import { countWords } from "../../editor/word-count";

// Chữ của các nút liền nhau trong một đoạn nối thẳng, vì định dạng có thể chia đôi một tiếng.
function plainText(node: JsonValue): string {
  if (node === null || typeof node !== "object" || Array.isArray(node))
    return "";
  if (typeof node.text === "string") return node.text;
  if (!Array.isArray(node.content)) return "\n";
  return `${node.content.map(plainText).join("")}\n`;
}

export const contentWords = (content: JsonValue): number =>
  countWords(plainText(content));
