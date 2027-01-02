// Những gì mở được trong Soạn thảo nhiều tab (phiếu P-B63). Nơi đặt màn đưa vào qua props;
// phiếu nối dây thay bản mẫu bằng Doc thật và danh sách màn của vỏ.
import type { FeatureView } from "../../shell/registry";
import type { StoryId } from "../../types/gen/StoryId";
import type { LayoutId } from "../../workspace/layout";

// Màn mở được thành tab: phần của `FeatureView` mà Soạn thảo cần.
export type StudioView = Pick<
  FeatureView,
  "id" | "titleKey" | "component" | "needsStory"
>;

// Truyện mà Soạn thảo mở màn cho nó (phiếu P-E99).
export interface StudioStories {
  // Truyện của khung vừa viết; null khi khung đó không thuộc Truyện nào hoặc chưa đọc xong.
  readonly current: StoryId | null;
  // Tên để phân biệt hai tab cùng loại; chưa đọc được thì null.
  readonly titleOf: (story: StoryId) => string | null;
}

// Trang ứng dụng mở thành tab; nội dung còn là chỗ trống. `id` có tiền tố riêng để không trùng màn do vỏ gom.
export type StudioPageEntry = Pick<FeatureView, "id" | "titleKey">;

// Lối mở lại khung Chính ở ô trống khi không gian không còn khung Chính (phiếu P-F10).
export interface MainReopener {
  // Điểm Viết tiếp đã lưu; null khi chưa có hoặc chưa đọc xong.
  readonly resume: { readonly name: string; readonly open: () => void } | null;
  readonly pick: () => void;
}

// Lệnh của tab và khung mà Bảng lệnh chạy được (phiếu P-B96).
export type TabCommand =
  | "next_layout"
  | "new_tab"
  | "close_tab"
  | "rename_tab"
  | "make_main"
  | "swap"
  | { readonly layout: LayoutId };

// Nút mở danh sách đầy đủ ở ô trống (phiếu P-E84); `kind` cho biết danh sách đó gọi mục của nó là Chương hay bài.
export interface DocPicker {
  readonly kind: "chapter" | "draft";
  readonly open: () => void;
}
