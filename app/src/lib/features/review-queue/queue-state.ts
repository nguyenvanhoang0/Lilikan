// Chỗ đang duyệt của Cần xử lý, giữ trong một lần mở app (phiếu P-B81). Đặt ở cấp mô-đun vì vỏ hủy màn khi
// tác giả sang màn khác.
import { DEFAULT_FILTER, type ReviewFilter } from "./queue";

export interface QueueView extends ReviewFilter {
  // Trang bắt đầu từ 1.
  page: number;
}

export const queueState: { view: QueueView } = {
  view: { ...DEFAULT_FILTER, page: 1 },
};

// Vỏ xóa bảng này mỗi lần đổi kho, kể cả khi màn đã gỡ.
export const remembered = new Map<string, import("./live-list").Selection>();
