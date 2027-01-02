// Kiểu dữ liệu đầu vào của các thành phần cơ bản (phiếu P-B06).
// Đặt ở tệp TS riêng để nơi gọi và bộ kiểm kiểu đọc được, không phụ thuộc khối module của Svelte.

// Một hàng của SelectableList.
export interface ListItem {
  readonly id: string;
  // Chữ đã dịch hoặc dữ liệu của tác giả; thành phần không giữ chữ giao diện riêng.
  readonly label: string;
  // Cột đầu, ví dụ số thứ tự Chương.
  readonly lead?: string;
  // Cột cuối, ví dụ trạng thái.
  readonly meta?: string;
}

// Một tab của Tabs.
export interface TabItem {
  readonly id: string;
  // Nhãn đã dịch hoặc tên do tác giả đặt.
  readonly label: string;
  // Nét vẽ của biểu tượng trước nhãn, khung 24 × 24.
  readonly iconPath?: string;
  // Số sau nhãn, chữ nhỏ màu nhạt; là một phần của tên tab.
  readonly count?: number;
}
