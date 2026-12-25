// Những gì mở được trong Soạn thảo nhiều tab (phiếu P-B63). Nơi đặt màn đưa vào qua props;
// phiếu nối dây thay bản mẫu bằng Doc thật và danh sách màn của vỏ.
import type { FeatureView } from "../../shell/registry";

// Màn mở được thành tab: phần của `FeatureView` mà Soạn thảo cần.
export type StudioView = Pick<FeatureView, "id" | "titleKey" | "component">;

// Trang ứng dụng mở thành tab; nội dung còn là chỗ trống. `id` có tiền tố riêng để không trùng màn do vỏ gom.
export type StudioPageEntry = Pick<FeatureView, "id" | "titleKey">;
