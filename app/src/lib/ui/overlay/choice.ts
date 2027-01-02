// Quy tắc chọn mẫu cho Dropdown (P-B07) và Picker (P-B39).
// Hai ngưỡng của Dropdown là quy tắc thiết kế đã chốt:
// A12 §4 "Hơn 3 lựa chọn" (quy tắc 01/12) và A11 §3 "Trên 7 lựa chọn có ô lọc ở đầu menu".

export interface ChoiceOption {
  // Giá trị lưu, thường là mã danh mục (ví dụ `giay_am`).
  readonly value: string;
  // Chữ hiện cho tác giả, đã qua t().
  readonly label: string;
  // Dòng mô tả dưới tên (A12 P6: thẻ có mô tả chuyển sang dropdown vẫn giữ dòng mô tả).
  readonly description?: string;
  // Lùi vào một bậc trong danh sách: mục này thuộc mục đứng trên, ví dụ Quyển của một Truyện (phiếu P-F43).
  readonly indented?: boolean;
  // Hiện mờ và không chọn được; lý do nằm ở `description` (phiếu P-K22).
  readonly disabled?: boolean;
}

export interface PickerOption extends ChoiceOption {
  // Số ở đầu dùng để xếp thứ tự; hậu tố là chữ đã định dạng, ví dụ "12 lượt".
  readonly count?: string;
  readonly swatch?: `--color-${string}`;
}

export interface PickerGroup {
  readonly title: string;
  readonly options: readonly PickerOption[];
}

// Từ 4 lựa chọn trở lên dùng dropdown; 2–3 lựa chọn mới dùng nút đoạn, nút icon hoặc thẻ.
export const DROPDOWN_MIN_OPTIONS = 4;

// Từ 8 lựa chọn trở lên, dropdown có ô lọc ở đầu.
export const FILTER_MIN_OPTIONS = 8;

// Số lựa chọn đổi theo dữ liệu thì tự đổi kiểu (A12 §4): nơi dùng gọi hàm này thay vì tự so số.
export function usesDropdown(optionCount: number): boolean {
  return optionCount >= DROPDOWN_MIN_OPTIONS;
}

// A12 §3 F1–F2: chọn nhiều không nhóm tới 8 mục dùng chip hoặc hộp kiểm.
const UNGROUPED_MULTI_PICKER_MIN_OPTIONS = 9;

export function usesPicker({
  optionCount,
  multiple,
  grouped,
}: {
  optionCount: number;
  multiple: boolean;
  grouped: boolean;
}): boolean {
  return (
    grouped || (multiple && optionCount >= UNGROUPED_MULTI_PICKER_MIN_OPTIONS)
  );
}
