// Chỗ nối giữa ray công cụ, bảng Ghi chú và vùng viết (phiếu P-B64). Màn công cụ mở riêng ở `#/p/<id>` thì không
// có các chỗ nối này, nên hai hàm đọc đều có thể trả `undefined`.
import type { Editor } from "@tiptap/core";
import { getContext, setContext } from "svelte";
import type { AppError } from "../../types/gen/AppError";
import type { DocTarget } from "../../types/gen/DocTarget";
import type { LibDocPlaceGetRes } from "../../types/gen/LibDocPlaceGetRes";
import type { NoteBook } from "./note-book";

// Khi cửa sổ lớn mở, cột bên dưới vẫn giữ bảng: cùng một màn công cụ có hai bản chạy song song. Trạng thái cần
// giống nhau ở hai nơi (chữ gõ dở, dòng đang chọn) phải để ngoài thành phần, như `NoteBook` của bảng Ghi chú.
export interface ToolHost {
  // Đóng cửa sổ lớn nếu đang mở, rồi mới chạy `then`: hộp thoại đóng không giành lại focus của việc kế tiếp. `refocus`
  // là bộ chọn CSS của thứ vừa bấm: cửa sổ vừa đóng thì focus về đúng thứ đó ở cột (phiếu P-F79).
  leaveWindow: (then: () => void, refocus?: string) => void;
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

// Bản văn mà mục Kiểm tra đọc (phiếu P-E27): khung đang sửa, chưa khung nào sửa được thì bản chính.
export interface ChecksHost {
  readonly target: DocTarget;
  // Null khi bài chưa mở xong.
  readonly editor: Editor | null;
  // Mã BCP 47 của bài.
  readonly lang: string;
  // Độ dài Chương dự kiến (`ed.chapter_length`), như thanh trạng thái đọc (phiếu P-F79).
  readonly chapterLength: number;
  // Null khi chưa đọc được chỗ của bài.
  readonly place: LibDocPlaceGetRes | null;
  readonly placeError: AppError | null;
  retryPlace: () => void;
  // Kho mở chỉ đọc.
  readonly readOnly: boolean;
}

const TOOL_HOST = Symbol("tool-host");
const NOTES_HOST = Symbol("notes-host");
const CHECKS_HOST = Symbol("checks-host");

export const provideToolHost = (host: ToolHost) => setContext(TOOL_HOST, host);
export const toolHost = () => getContext<ToolHost | undefined>(TOOL_HOST);
export const provideNotesHost = (host: NotesHost) =>
  setContext(NOTES_HOST, host);
export const notesHost = () => getContext<NotesHost | undefined>(NOTES_HOST);
export const provideChecksHost = (host: ChecksHost) =>
  setContext(CHECKS_HOST, host);

export function checksHost(): ChecksHost {
  const host = getContext<ChecksHost | undefined>(CHECKS_HOST);
  if (host === undefined)
    throw new Error("checksHost() needs provideChecksHost() in a parent.");
  return host;
}
