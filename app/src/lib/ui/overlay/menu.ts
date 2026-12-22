// Mục của menu nút và menu ngữ cảnh (phiếu P-B07).

export interface MenuItem {
  // Mã lệnh nơi dùng nhận lại khi chọn.
  readonly id: string;
  // Chữ hiện cho tác giả, đã qua t().
  readonly label: string;
  // Phím tắt hiện bên phải, đã qua t() (ví dụ "Ctrl+D").
  readonly shortcut?: string;
  // Mục không làm được vẫn hiện nhưng làm mờ (A12 §4 "Ô không hợp lệ vẫn hiện").
  readonly disabled?: boolean;
  // Thao tác khó hoàn tác (xóa…): tô màu lỗi.
  readonly danger?: boolean;
  // Kẻ một đường phân nhóm phía trên mục này (He-thiet-ke: phân nhóm bằng đường kẻ, không lồng khung).
  readonly separatorBefore?: boolean;
  // Tiêu đề nhóm hiện phía trên mục này (phiếu P-B63, menu Bố cục và ＋).
  readonly heading?: string;
  // Mục có dấu chọn: `radio` cho nhóm chọn một, `checkbox` cho bật tắt. Bỏ trống là lệnh thường.
  readonly choice?: "radio" | "checkbox";
  readonly checked?: boolean;
}

// Mục đầu tiên khi mở menu: ↑ mở từ cuối, còn lại mở từ đầu.
export type MenuStart = "first" | "last";
