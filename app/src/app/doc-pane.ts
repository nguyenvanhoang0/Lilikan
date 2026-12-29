// Phần của khung viết `DocPane` mà Studio dùng (phiếu P-B95): nhận quyền sửa, và những gì đầu trang, menu ⋯ đọc.
import type { Editor } from "@tiptap/core";
import type { DocEditor } from "../lib/editor/create-editor";
import type { AppError } from "../lib/types/gen/AppError";
import type { EdDocOpenRes } from "../lib/types/gen/EdDocOpenRes";
import type { EditPane } from "../lib/workspace/edit-handover";

export interface SavedBody {
  readonly revisionId: string;
  readonly plainText: () => string;
}

// Số của bài đang trên màn, tính theo từng Doc (thanh trạng thái, phiếu P-E26).
export interface DocCounts {
  readonly words: number;
  readonly characters: number;
  // Đoạn có con trỏ, tính từ 1, và tổng số đoạn.
  readonly paragraph: number;
  readonly paragraphs: number;
}

export interface DocPaneApi extends EditPane {
  openedDoc(): EdDocOpenRes | null;
  openingLine(): string;
  counts(): DocCounts | null;
  saveState(): "saved" | "editing" | "saving" | "error";
  // Giờ lưu xong gần nhất trong lượt mở này.
  savedAt(): number | null;
  // Lỗi của lượt lưu gần nhất; `null` khi đã lưu được.
  saveError(): AppError | null;
  // Giờ của lượt lỗi đầu tiên khi app còn tự thử lại; `null` khi không lỗi hoặc đã thôi thử.
  retryingSince(): number | null;
  // Lưu lại phần chưa lưu; kết quả đọc ở `saveError`.
  saveAgain(): Promise<void>;
  hasUnsaved(): boolean;
  revisionId(): string | undefined;
  // Trình soạn mà thanh định dạng tác động: khung đang sửa được và đang thấy trên màn; không thì `null`.
  formatEditor(): DocEditor | null;
  // Khung đang thấy trên màn.
  isShown(): boolean;
  // Trình soạn của bài đang hiện, kể cả khung chỉ đọc.
  editor(): Editor | null;
  // Chốt từ đang ghép rồi lưu; trả revision vừa lưu, lỗi thì ném.
  save(): Promise<string>;
  canFind(): boolean;
  find(withReplace: boolean): Promise<void>;
  savedBody(): Promise<SavedBody | null>;
  // Chữ đang trên màn, gồm phần chưa lưu và từ đang ghép; không chạm kho (P-E93). `null`: khung chưa có bài.
  screenText(): Promise<string | null>;
}
