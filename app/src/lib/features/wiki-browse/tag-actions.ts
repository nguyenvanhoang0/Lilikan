// Việc ghi mà trang hồ sơ giao cho hàng Tag (phiếu P-F17).
export interface TagActions {
  // Tên các tag đang dùng trong phạm vi của hồ sơ.
  readonly known: readonly string[];
  // Lý do chưa ghi được, đã qua t(): nút vẫn hiện nhưng mờ.
  readonly blocked?: string;
  readonly onadd: (name: string) => void;
  readonly oncreate: () => void;
  readonly onremove: (name: string) => void;
}
