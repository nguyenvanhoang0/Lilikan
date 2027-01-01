// Danh sách đang xem, bộ lọc và cách nhóm của trang Tiến độ, nhớ theo Truyện trong phiên (phiếu P-F57, HD-425). Tải
// lại ứng dụng thì quên. Mục đang chọn, chữ đang tìm và chỗ cuộn do khung danh sách nhớ.
import type { ProgressFilter, ProgressGrouping, ProgressTab } from "./progress";

export const pageMemory = new Map<
  string,
  {
    readonly tab: ProgressTab;
    readonly filter: ProgressFilter;
    readonly grouping: ProgressGrouping;
  }
>();
