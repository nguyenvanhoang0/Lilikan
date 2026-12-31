// Danh sách đang xem và bộ lọc của trang Tiến độ, nhớ theo Truyện trong phiên (phiếu P-F57, HD-425). Tải lại ứng dụng
// thì quên.
import type { ProgressFilter, ProgressTab } from "./progress";

export const pageMemory = new Map<
  string,
  { readonly tab: ProgressTab; readonly filter: ProgressFilter }
>();
