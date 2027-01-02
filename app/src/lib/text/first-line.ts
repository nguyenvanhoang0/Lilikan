// Dòng đầu của một bản thảo chưa đặt tên; danh sách, đầu Studio và bộ lệnh mẫu dùng chung (phiếu P-B59, P-C43).
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

// Như `first_text` của `lib_draft_list`, để đầu Studio và danh sách hiện cùng một chữ.
const FIRST_LINE_LIMIT = 80;

// Chữ của khối đầu tiên, dừng ở ngắt dòng; khối đầu trống thì trả chuỗi trống.
export function firstLine(content: JsonValue): string {
  const line: string[] = [];
  collect(content, line);
  return line.join("");
}

// `true` khi dòng đã đủ và phải dừng.
function collect(node: JsonValue | undefined, line: string[]): boolean {
  if (typeof node !== "object" || node === null || Array.isArray(node))
    return false;
  if (node.type === "hardBreak") return true;
  if (typeof node.text === "string") {
    for (const char of node.text) {
      if (line.length === FIRST_LINE_LIMIT || char === "\r" || char === "\n")
        return true;
      line.push(char);
    }
  }
  if (
    Array.isArray(node.content) &&
    node.content.some((child) => collect(child, line))
  )
    return true;
  return (
    node.type === "paragraph" ||
    node.type === "heading" ||
    node.type === "codeBlock"
  );
}
