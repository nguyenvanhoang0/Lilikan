import type { StoryId } from "../../types/gen/StoryId";

// Trạng thái phân trang của Kệ. Cỡ trang chọn được ở Thư viện: 10/20/50 theo 16 §3 P01. Cỡ mặc định không đặt ở đây mà lấy từ
// adapter (`lib.page_size` trong danh_muc_ma.toml), rồi thêm vào lựa chọn nếu khác ba cỡ trên.
const PAGE_SIZE_CHOICES = [10, 20, 50] as const;

export function pageSizeChoices(current: number): number[] {
  return [...new Set<number>([...PAGE_SIZE_CHOICES, current])].sort(
    (left, right) => left - right,
  );
}

// Chỗ đang duyệt khi rời Kệ để mở Truyện, giữ ở vỏ cùng trang và cỡ trang (16 §2 Quay lại cấp trang):
// thẻ vừa mở và khoảng cách từ đỉnh khung nhìn tới cạnh trên thẻ. Lưu vị trí tương đối thay vì tọa độ
// cuộn để vẫn đúng khi cửa sổ đổi bề rộng lúc đang ở Truyện (duyệt vòng 2, B03-R1).
export interface ShelfReturn {
  storyId: StoryId;
  viewportTop: number;
}
