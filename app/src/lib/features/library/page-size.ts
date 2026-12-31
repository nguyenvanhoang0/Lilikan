import type { ShelfSort } from "../../types/gen/ShelfSort";
import type { StoryId } from "../../types/gen/StoryId";

// Trạng thái phân trang của Kệ. Bộ chọn cỡ trang luôn đúng tập 12/24/48 (16 §3 P01; bất biến vỏ 1 ở
// Tổng hợp quyết định XII, quyết định 06/12 và 07/12 trên PR #58). Cỡ mặc định không đặt ở đây mà lấy từ
// adapter (`lib.page_size` = 24 trong danh_muc_ma.toml), nằm trong tập nên luôn chọn lại được.
export const PAGE_SIZE_CHOICES = [12, 24, 48] as const;

// Điều kiện của khu Truyện, giữ ở vỏ cùng trang. `sort` trống là thứ tự Kệ (phiếu P-E73).
export interface ShelfFilter {
  readonly text: string;
  readonly sort: ShelfSort | null;
}

export const NO_SHELF_FILTER: ShelfFilter = { text: "", sort: null };

// Chỗ đang duyệt khi rời Kệ để mở Truyện, giữ ở vỏ cùng trang và cỡ trang (16 §2 Quay lại cấp trang):
// thẻ vừa mở và khoảng cách từ đỉnh khung nhìn tới cạnh trên thẻ. Lưu vị trí tương đối thay vì tọa độ
// cuộn để vẫn đúng khi cửa sổ đổi bề rộng lúc đang ở Truyện (duyệt vòng 2, B03-R1).
export interface ShelfReturn {
  storyId: StoryId;
  viewportTop: number;
}
