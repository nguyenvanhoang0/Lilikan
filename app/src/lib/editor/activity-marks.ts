// Dấu thao tác cho nhật ký (phiếu P-B14; 17 §6.6, bất biến 1–4; Hợp đồng giao tiếp §2 `cfg_activity_mark`).
// Mỗi giao dịch đã chốt của editor (sau IME) cho đúng một dấu; giao dịch không đổi văn bản không cho dấu.
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import { isHistoryTransaction } from "@tiptap/pm/history";
import type { Transaction } from "@tiptap/pm/state";
import type { TransactionKind } from "../types/gen/TransactionKind";
import { isPureDeletion, wordDelta } from "./word-count";

// Một giao dịch đã chốt. `at` là mốc theo đồng hồ đơn điệu của trang (`performance.now`); khi gửi, bên lưu
// đổi thành tuổi `age_ms` (dấu không mang giờ).
export interface EditMark {
  readonly kind: TransactionKind;
  readonly at: number;
  readonly added: number;
  readonly removed: number;
}

// Văn bản dùng để đếm: khối và dấu phân cảnh tách nhau bằng xuống dòng, nên không dính tiếng giữa hai khối.
function docText(doc: ProseMirrorNode): string {
  return doc.textBetween(0, doc.content.size, "\n", "\n");
}

// Ánh xạ loại bản 1 (bất biến 2): hoàn tác, làm lại → `undo`; dán, thả kéo → `paste`; cắt và xóa thuần →
// `delete`; còn lại (gõ, thay vùng chọn bằng gõ, xuống dòng) → `typing`. `import` không sinh từ editor.
function classify(
  tr: Transaction,
  before: string,
  after: string,
): TransactionKind {
  if (isHistoryTransaction(tr)) return "undo";
  const event: unknown = tr.getMeta("uiEvent");
  if (event === "paste" || event === "drop") return "paste";
  if (event === "cut" || isPureDeletion(before, after)) return "delete";
  return "typing";
}

// Theo dõi văn bản đã chốt của một editor và gom dấu cho tới lần báo nội dung kế tiếp.
export class MarkTracker {
  #text: string;
  // Có giao dịch đổi văn bản trong lúc IME đang soạn, chưa thành dấu.
  #composed = false;
  #pending: EditMark[] = [];

  constructor(doc: ProseMirrorNode) {
    this.#text = docText(doc);
  }

  // Nạp lại nội dung (không phải thao tác của tác giả): bỏ dấu chưa báo và lấy văn bản mới làm gốc.
  reset(doc: ProseMirrorNode): void {
    this.#text = docText(doc);
    this.#composed = false;
    this.#pending = [];
  }

  // Sau mỗi giao dịch đổi tài liệu. Đang soạn IME thì chỉ ghi nhớ; chữ chốt thành một dấu `typing`.
  observe(tr: Transaction, doc: ProseMirrorNode, composing: boolean): void {
    if (composing) {
      this.#composed = true;
      return;
    }
    const text = docText(doc);
    const kind = this.#composed ? "typing" : classify(tr, this.#text, text);
    this.#settle(text, kind);
  }

  // IME vừa kết thúc mà giao dịch cuối đến khi cờ soạn chưa tắt: chốt lượt soạn thành một dấu `typing`.
  // Lượt soạn bị hủy, văn bản như cũ, thì không có dấu.
  settleComposition(doc: ProseMirrorNode): void {
    if (this.#composed) this.#settle(docText(doc), "typing");
  }

  // Lấy các dấu đã chốt từ lần báo trước.
  take(): EditMark[] {
    const marks = this.#pending;
    this.#pending = [];
    return marks;
  }

  #settle(text: string, kind: TransactionKind): void {
    this.#composed = false;
    if (text === this.#text) return;
    const { added, removed } = wordDelta(this.#text, text);
    this.#pending.push({ kind, at: performance.now(), added, removed });
    this.#text = text;
  }
}
