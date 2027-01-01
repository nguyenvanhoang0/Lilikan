// Kiểu của một hàng và của hộp mở từ hàng ở trang Tiến độ (phiếu P-B73).
import type { MenuItem } from "../../ui/overlay/menu";
import type { PublicationRecord } from "./progress";

export interface RowDetail {
  readonly crumb: string;
  readonly lines: readonly string[];
  // Liên kết của lần đăng, mở ở trình duyệt mặc định.
  readonly link?: string;
  // Chữ của nút việc; bỏ trống khi hàng không có việc.
  readonly action?: string;
  readonly disabled?: boolean;
}

// Mọi chữ đều đã qua t().
export interface RowView {
  readonly key: string;
  readonly name: string;
  readonly sub: string;
  readonly place: string;
  readonly label: string | null;
  // Dấu đứng sau nhãn: «Đã đăng», «Sẵn sàng đăng».
  readonly mark?: string;
  readonly tone: "accent" | "warm" | "muted" | "plain";
  readonly pending: boolean;
  // Lần ghi vừa bị lỗi. Chữ của nút đi tiếp: gửi lại, hoặc bỏ qua việc lõi không nhận.
  readonly failed?: string;
  // Câu đầu nhóm; các hàng cùng nhóm đứng liền nhau.
  readonly group?: string;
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
    }
  | {
      readonly kind: "bind" | "edit" | "void";
      readonly record: PublicationRecord;
    }
  | { readonly kind: "confirm"; readonly chapter_id: string };
