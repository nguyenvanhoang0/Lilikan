// Phần nhớ trong phiên của khung «danh sách và trang đọc» theo mã màn (phiếu P-F73): mở một mục rồi quay lại vẫn đúng
// mục, đúng chỗ cuộn, đúng nhóm gập, đúng chữ đang tìm. Tải lại ứng dụng thì quên.
export interface ViewMemory {
  readonly collapsed: readonly string[];
  readonly selected: readonly string[];
  readonly scrollTop: number;
  readonly query: string;
  readonly reading: boolean;
}

export const viewMemory = new Map<string, ViewMemory>();
