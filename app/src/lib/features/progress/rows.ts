// Kiểu của một mục ở ba danh sách, trang đọc của nó và hộp mở từ đó ở trang Tiến độ (phiếu P-B73, P-F57).
import type { ListEntry, ListRow } from "../../ui/list-reader/layout";
import type { MenuItem } from "../../ui/overlay/menu";
import type { PublicationRecord } from "./progress";

export interface RowAction {
  // Mã việc, như `id` của mục ⋯.
  readonly id: string;
  readonly label: string;
  readonly disabled?: boolean;
}

// Mọi chữ đều đã qua t().
export interface RowView extends ListEntry {
  // Tên đầy đủ «Chương 12 · Cầu Bến Gió», ở đầu trang đọc và tên của ⋯.
  readonly name: string;
  readonly row: ListRow;
  // Nhóm chứa hàng này, theo `id`.
  readonly group: { readonly id: string; readonly label: string };
  // Tình trạng ở đầu trang đọc.
  readonly status: string;
  readonly pending: boolean;
  // Lần ghi vừa bị lỗi. Chữ của nút đi tiếp: gửi lại, hoặc bỏ qua việc lõi không nhận.
  readonly failed?: string;
  readonly lines: readonly string[];
  readonly version: string;
  readonly place: string;
  // Liên kết của lần đăng, mở ở trình duyệt mặc định.
  readonly link?: string;
  // Việc chính của mục: nút ở trang đọc, cũng là Enter và bấm đúp ở danh sách.
  readonly action?: RowAction;
  // Các nút phụ cạnh việc chính.
  readonly others: readonly RowAction[];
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
