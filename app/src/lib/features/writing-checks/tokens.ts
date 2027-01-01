// Đoạn và tiếng mà các phép tính của Kiểm tra dùng chung (phiếu P-B98).
export interface CheckParagraph {
  readonly id: string;
  readonly text: string;
  // Tiêu đề trong Chương: tính vào số tiếng, không tính câu, đoạn và không báo lặp.
  readonly heading?: boolean;
}

export interface TextRange {
  readonly paragraphId: string;
  readonly start: number;
  readonly end: number;
}

export interface NumberedParagraph extends CheckParagraph {
  // Số thứ tự đếm từ 1, không đếm tiêu đề; tiêu đề là 0.
  readonly no: number;
}

export interface Token {
  readonly key: string;
  // Thứ tự của tiếng trong cả bài.
  readonly index: number;
  readonly start: number;
  readonly end: number;
  readonly paragraph: NumberedParagraph;
  // Tiếng viết hoa chữ đầu.
  readonly capital: boolean;
  // Số thứ tự câu trong cả bài; tiêu đề là -1.
  sentence: number;
  // Hư từ hoặc tên: không báo là từ lặp.
  plain: boolean;
  // Tên có hồ sơ hay chưa: không ghép với tiếng bên cạnh thành từ hai tiếng.
  name: boolean;
}

// Dạng tách dấu vẫn có chữ cái gốc viết hoa đứng đầu, nên không cần chuẩn hóa.
export const isCapital = (text: string): boolean => /^\P{L}*\p{Lu}/u.test(text);

// Khóa so khớp: NFC, chữ thường, giữ dấu, dấu nháy cong như dấu nháy thẳng.
export const wordKey = (text: string): string =>
  text.normalize("NFC").toLowerCase().replaceAll("’", "'");
