import type { MenuItem } from "../../ui/overlay/menu";

// Phần mà nơi dùng thêm vào menu ⋯ của dải tab (phiếu P-F63). Mã lệnh không trùng `rename`, `close` của tab.
export interface StripMenu {
  // Tên truy cập của nút ⋯, đã qua t().
  readonly label: string;
  // Nhóm của tài liệu, đứng trước nhóm của tab.
  readonly items: readonly MenuItem[];
  // Lệnh đứng cuối menu.
  readonly after: readonly MenuItem[];
  readonly onselect: (id: string) => void;
}
