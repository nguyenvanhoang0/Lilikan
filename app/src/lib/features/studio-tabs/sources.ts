// Những gì mở được trong Soạn thảo nhiều tab (phiếu P-B63). Nơi đặt màn đưa vào qua props;
// phiếu nối dây thay bản mẫu bằng Doc thật và danh sách màn của vỏ.
import type { FeatureView } from "../../shell/registry";
import type { LayoutId } from "./layout";

// Màn mở được thành tab: phần của `FeatureView` mà Soạn thảo cần.
export type StudioView = Pick<FeatureView, "id" | "titleKey" | "component">;

// Trang ứng dụng mở thành tab; nội dung còn là chỗ trống. `id` có tiền tố riêng để không trùng màn do vỏ gom.
export type StudioPageEntry = Pick<FeatureView, "id" | "titleKey">;

// Lối mở lại bản chính ở ô trống khi không gian không còn bản chính (phiếu P-F10).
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
