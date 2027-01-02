// Lượt ghi của màn khác làm đổi chữ trong bài, như đổi tên hồ sơ có thay chữ (phiếu P-F21). Khung đang mở phải lưu
// trước, rồi mở lại ở bản mới với con trỏ đúng chữ; không thì lượt tự lưu kế tiếp dựa trên bản cũ và bị từ chối.
import type { WikiChangedDoc } from "../types/gen/WikiChangedDoc";

export type OutsideWrite = <T>(
  run: () => Promise<T>,
  changedDocs: (result: T) => readonly WikiChangedDoc[],
) => Promise<T>;

let gate: OutsideWrite | null = null;

// Soạn thảo đăng ký khi đang mở. Mỗi lúc chỉ có một.
export function registerOutsideWrite(next: OutsideWrite): () => void {
  gate = next;
  return () => {
    if (gate === next) gate = null;
  };
}

// Không khung nào mở thì mọi bài đã lưu xong lúc rời Soạn thảo, nên ghi ngay.
export const writeOutside: OutsideWrite = (run, changedDocs) =>
  gate ? gate(run, changedDocs) : run();
