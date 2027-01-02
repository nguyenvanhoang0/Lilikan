// Viết tên mới theo kiểu hoa thường ở từng chỗ, như `Casing::apply` của lõi (phiếu P-F21, ca 4). Dùng cho xem trước và
// cầu mẫu; chữ ghi vào bài luôn do lõi tính. Ca chung ở `m02_wiki/rename/casing_cases.json`.
import type { WikiRenameCasing } from "../types/gen/WikiRenameCasing";

export function recased(name: string, casing: WikiRenameCasing): string {
  const text = name.trim();
  if (casing === "all_upper") return text.toUpperCase();
  return text.replace(/\p{L}/u, (letter) =>
    casing === "lower" ? letter.toLowerCase() : letter.toUpperCase(),
  );
}
