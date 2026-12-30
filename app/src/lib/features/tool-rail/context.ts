// Chỗ nối giữa ray công cụ, bảng Ghi chú và vùng viết (phiếu P-B64). Màn công cụ mở riêng ở `#/p/<id>` thì không
// có các chỗ nối này, nên hai hàm đọc đều có thể trả `undefined`.
import { getContext, setContext } from "svelte";
import type { NoteBook } from "./note-book";

// Khi cửa sổ lớn mở, cột bên dưới vẫn giữ bảng: cùng một màn công cụ có hai bản chạy song song. Trạng thái cần
// giống nhau ở hai nơi (chữ gõ dở, dòng đang chọn) phải để ngoài thành phần, như `NoteBook` của bảng Ghi chú.
export interface ToolHost {
  // Đóng cửa sổ lớn nếu đang mở, rồi mới chạy `then`: hộp thoại đóng không giành lại focus của việc kế tiếp.
  leaveWindow: (then: () => void) => void;
  // Chạy một việc có thể sang tab khác mà bảng đang mở đi theo, thay vì đóng theo chỗ nhớ của tab kia.
  carry: (run: () => Promise<unknown>) => Promise<void>;
}

export interface NotesHost {
  readonly book: NoteBook;
  // `paragraph_id` của Doc đang viết, theo thứ tự.
  readonly paragraphIds: readonly string[];
  // Đoạn đang có con trỏ, hoặc đoạn có con trỏ gần nhất khi chọn cả bản văn; ghi chú mới gắn vào đây.
  readonly caretParagraph: string | undefined;
  goTo: (paragraphId: string) => void;
}

const TOOL_HOST = Symbol("tool-host");
const NOTES_HOST = Symbol("notes-host");

export const provideToolHost = (host: ToolHost) => setContext(TOOL_HOST, host);
export const toolHost = () => getContext<ToolHost | undefined>(TOOL_HOST);
export const provideNotesHost = (host: NotesHost) =>
  setContext(NOTES_HOST, host);
export const notesHost = () => getContext<NotesHost | undefined>(NOTES_HOST);
