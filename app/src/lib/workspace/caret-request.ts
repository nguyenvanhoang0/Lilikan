// Yêu cầu đặt con trỏ ở cuối một bài, dùng đúng một lần (phiếu P-F38). Màn tạo bản thảo có sẵn chữ ghi yêu cầu rồi mở
// địa chỉ; khung viết lấy ra khi nhận quyền sửa. Không qua điểm Viết tiếp: điểm đó chỉ ghi chỗ tác giả đã thật sự viết.
import type { DocTarget } from "../types/gen/DocTarget";

let wanted: DocTarget | null = null;

export function requestCaretAtEnd(target: DocTarget): void {
  wanted = target;
}

// Lượt nhận quyền sửa kế tiếp nào cũng làm yêu cầu hết hiệu lực, để mở bài ấy vào lúc khác thì về đúng chỗ viết cũ.
export function takeCaretAtEnd(target: DocTarget): boolean {
  const asked = wanted;
  wanted = null;
  return (
    asked?.context_id === target.context_id && asked.doc_id === target.doc_id
  );
}
