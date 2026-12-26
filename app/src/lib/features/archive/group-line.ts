// Một dòng trong danh sách nhóm của hộp xem trước (A20 `.grpl li`). Chữ đã qua t().
export interface GroupLine {
  readonly icon: string;
  readonly title: string;
  readonly detail?: string;
  readonly value: string;
}
