// Bỏ dấu tiếng Việt cho ô lọc và nhảy chữ đầu của bộ chọn (phiếu P-B09).
// Bản TypeScript của `bo_dau()` trong docs/phat-trien/sqlite/bo_dau.py, phiên bản bộ phân tích 2 (phép này không đổi từ bản 1);
// bộ thử chạy mọi ca của `bo_dau_mau.json`. Đổi bước nào ở bản Python thì đổi đúng bước đó ở đây.
// Không dùng cho tìm kiếm toàn kho: việc đó làm ở lõi (P-C04).

// Ký tự loại Mn (dấu kết hợp không chiếm chỗ), sau khi tách NFD.
const NONSPACING_MARKS = /\p{Mn}/gu;

// đ/Đ (U+0111/U+0110) không tách được bằng NFD nên thay riêng, như `_D` của bản Python.
const STROKED_D = /[đĐ]/g;

// NFC(lower(thay_d(bỏ_dấu_kết_hợp(NFD(s))))). `toLowerCase` là chữ thường theo Unicode, không theo
// ngôn ngữ, khớp `str.lower` của Python (không casefold).
export function foldVi(text: string): string {
  return text
    .normalize("NFD")
    .replace(NONSPACING_MARKS, "")
    .replace(STROKED_D, (letter) => (letter === "đ" ? "d" : "D"))
    .toLowerCase()
    .normalize("NFC");
}
