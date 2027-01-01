// Kiểu của một hàng và của hộp mở từ hàng ở trang Tiến độ (phiếu P-B73).
import type { MenuItem } from "../../ui/overlay/menu";
import type { PublicationRecord } from "./progress";

export interface RowDetail {
  readonly crumb: string;
  readonly lines: readonly string[];
  // Chữ của nút việc; bỏ trống khi hàng không có việc.
  readonly action?: string;
  readonly disabled?: boolean;
  // Nút của hàng chạy thẳng việc; phần chi tiết mở từ ⋯.
  readonly direct?: boolean;
}

// Mọi chữ đều đã qua t().
export interface RowView {
  readonly key: string;
  readonly name: string;
  readonly sub: string;
  readonly place: string;
  readonly label: string | null;
  readonly tone: "accent" | "warm" | "muted" | "plain";
  readonly pending: boolean;
  readonly action: string;
  readonly actionDisabled?: boolean;
  readonly detail: RowDetail | null;
  readonly menu: readonly MenuItem[];
}

// Điều điền sẵn khi mở hộp; bỏ trống thì hộp tự chọn hoặc để tác giả chọn.
export type RecordDialogMode =
  | {
      readonly kind: "record";
      readonly chapter_id?: string;
      readonly target_id?: string;
      readonly revision_id?: string;
    }
  | { readonly kind: "bind"; readonly record: PublicationRecord }
  | { readonly kind: "confirm"; readonly chapter_id: string };
