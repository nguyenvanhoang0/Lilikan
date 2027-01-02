// Dữ liệu của một dòng và một ô số ở mục Kiểm tra (phiếu P-B98).
export interface RowAction {
  readonly label: string;
  // Tên đọc đủ nghĩa khi tách khỏi dòng.
  readonly name: string;
  readonly disabled?: boolean;
  // Vì sao lệnh đang mờ.
  readonly reason?: string;
  readonly run: () => void;
}

export interface CheckRowData {
  readonly key: string;
  readonly title: string;
  readonly detail: string;
  // Từng chỗ lặp kèm tiếng bên cạnh, ở dòng riêng (phiếu P-E27).
  readonly places?: string;
  // Chú giải của phần chữ bấm được.
  readonly hint?: string;
  readonly dot?: "entry" | "pending";
  // Số nơi còn lại khi lượt đi của dòng này vừa sửa xong một nơi (phiếu P-G95).
  readonly left?: number;
  readonly actions: readonly RowAction[];
  // Có câu hỏi thì lệnh cuối mở hộp hỏi phạm vi thay vì chạy ngay.
  readonly question?: string;
  readonly scopes?: readonly RowAction[];
}

export interface TotalItem {
  readonly label: string;
  readonly value: string;
  readonly unit?: string;
}
