// Lựa chọn của khối Quy ước biên tập và Chữ. Chưa có khóa thiết lập trong `danh_muc_ma.toml` (phiếu P-B78), nên các
// mã dưới đây chỉ sống trong bộ nhớ.
export const FONT_CODES = ["serif", "segoe", "system"] as const;
export const SIZE_CODES = ["small", "medium", "large"] as const;

export interface WritingChoices {
  readonly highlightRoles: boolean;
  readonly font: (typeof FONT_CODES)[number];
  readonly size: (typeof SIZE_CODES)[number];
}

export const INITIAL_CHOICES: WritingChoices = {
  highlightRoles: false,
  font: "serif",
  size: "medium",
};
