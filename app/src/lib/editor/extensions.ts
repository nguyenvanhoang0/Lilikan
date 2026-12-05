// Bộ extension Tiptap của editor tối thiểu (phiếu P-B04).
// Chỉ các nút và dấu mà content-schema.json khai: đoạn, tiêu đề, dấu phân cảnh, đậm, nghiêng.
import type { Extensions } from "@tiptap/core";
import Bold from "@tiptap/extension-bold";
import Document from "@tiptap/extension-document";
import Heading from "@tiptap/extension-heading";
import HorizontalRule from "@tiptap/extension-horizontal-rule";
import Italic from "@tiptap/extension-italic";
import Paragraph from "@tiptap/extension-paragraph";
import Text from "@tiptap/extension-text";
import { UndoRedo } from "@tiptap/extensions";

// Cấp tiêu đề trong thân chương; tên chương nằm ở dữ liệu Chương, không trong Doc.
export const HEADING_LEVELS = [2, 3] as const;
export type HeadingLevel = (typeof HEADING_LEVELS)[number];

// Dấu phân cảnh là nút khối riêng, không phải đường kẻ trang trí: lưu theo nghĩa, hiển thị do CSS.
export const SceneBreak = HorizontalRule.extend({
  name: "sceneBreak",
});

export function createExtensions(): Extensions {
  return [
    Document,
    Paragraph,
    Text,
    Heading.configure({ levels: [...HEADING_LEVELS] }),
    Bold,
    Italic,
    SceneBreak,
    // Độ sâu hoàn tác dùng mặc định của Tiptap: danh mục chưa có tham số (Bàn giao P-B04).
    UndoRedo,
  ];
}
