// Chỗ đang duyệt của danh sách Wiki, giữ trong một lần mở app (phiếu P-B65). Đặt ở cấp mô-đun vì vỏ hủy màn
// danh sách khi mở một hồ sơ.
import type { WikiProfileSearchRes } from "../../types/gen/WikiProfileSearchRes";
import type { WikiFilter } from "./browse";

export interface BrowseView extends WikiFilter {
  // Trang bắt đầu từ 1.
  page: number;
}

export interface BrowseState {
  view: BrowseView;
  // Hàng vừa mở và khoảng cách tới đỉnh khung nhìn, để đặt lại đúng chỗ kể cả khi cửa sổ đổi bề rộng.
  opened: { id: string; viewportTop: number } | null;
  // Kết quả tìm nội dung gần nhất và câu của nó, để hàng vừa mở có ngay khi quay lại (phiếu P-K19).
  found: (WikiProfileSearchRes & { readonly query: string }) | null;
}

export const newState = (): BrowseState => ({
  view: { query: "", type: "", source: "", tag: "", page: 1 },
  opened: null,
  found: null,
});
export const browseState = newState();
