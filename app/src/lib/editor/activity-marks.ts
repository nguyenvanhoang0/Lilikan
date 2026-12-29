// Dấu thao tác cho nhật ký (phiếu P-B14; 17 §6.6, bất biến 1–4; Hợp đồng giao tiếp §2 `cfg_activity_mark`).
// Mỗi giao dịch đã chốt của editor (sau IME) cho đúng một dấu; giao dịch không đổi văn bản không cho dấu.
import type { Fragment, Node as ProseMirrorNode } from "@tiptap/pm/model";
import { isHistoryTransaction } from "@tiptap/pm/history";
import type { Transaction } from "@tiptap/pm/state";
import { ReplaceAroundStep, ReplaceStep } from "@tiptap/pm/transform";
import type { TransactionKind } from "../types/gen/TransactionKind";
import { wordDelta } from "./word-count";

// Siêu dữ liệu của giao dịch do lệnh cấu trúc tạo (chèn dấu phân cảnh, đổi kiểu khối): không cho dấu (B14-Q4).
export const STRUCTURAL_META = "activityStructural";

// Siêu dữ liệu của lượt thay chữ (P-B74), giá trị là `ReplaceKind`: lượt thay không do phím bấm trong vùng
// viết tạo ra, nên không được lấy ý định của phím bấm trước đó.
export const REPLACE_META = "activityReplace";

// Loại dấu của lượt thay: `paste` vì chữ thay không phải chữ gõ (P-E58); thay bằng ô trống là `delete`.
export type ReplaceKind = Extract<TransactionKind, "paste" | "delete">;

// Ý định của sự kiện nhập gần nhất: phím xóa hoặc `beforeinput` kiểu `delete*` là xóa; mọi phím, kiểu nhập
// khác là gõ (kể cả Enter và gõ đè vùng chọn).
export type InputIntent = "typing" | "delete";

// Ý định từ phím vừa nhấn. Phím xóa mà keymap của editor xử lý thì trình duyệt không phát `beforeinput`.
export function keyIntent(event: KeyboardEvent): InputIntent {
  return event.key === "Backspace" || event.key === "Delete"
    ? "delete"
    : "typing";
}

// Ý định từ `beforeinput` (Input Events: `deleteContentBackward`, `deleteWordForward`, `deleteByCut`…).
export function inputIntent(event: InputEvent): InputIntent {
  return event.inputType.startsWith("delete") ? "delete" : "typing";
}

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

// Tên nút dấu phân cảnh (`SceneBreak` của extensions.ts).
const SCENE_BREAK = "sceneBreak";

// Có chữ trong đoạn nội dung: nút nội dòng (chữ, xuống dòng mềm).
function hasInline(content: Fragment): boolean {
  let found = false;
  content.descendants((node) => {
    if (node.isInline) found = true;
    return !found;
  });
  return found;
}

function hasSceneBreak(content: Fragment): boolean {
  let found = false;
  content.descendants((node) => {
    if (node.type.name === SCENE_BREAK) found = true;
    return !found;
  });
  return found;
}

// Giao dịch chỉ gỡ hay chèn dấu phân cảnh, đổi kiểu khối (17 §6.6 bất biến 9), xét theo từng bước: không bước
// nào bỏ hay chèn chữ; bước thay nội dung phải bỏ hoặc chèn dấu phân cảnh (tách, gộp khối quanh dấu là một phần
// của việc chèn, gỡ dấu), bước bọc quanh nội dung giữ nguyên (`ReplaceAroundStep`) là đổi kiểu khối. Bước tách,
// gộp khối không kèm dấu phân cảnh (Enter, hoàn tác Enter) không phải thao tác cấu trúc.
function structureOnly(tr: Transaction): boolean {
  return tr.steps.every((step, index) => {
    const doc = tr.docs[index];
    if (step instanceof ReplaceStep) {
      const removed = doc.slice(step.from, step.to).content;
      const inserted = step.slice.content;
      return (
        !hasInline(removed) &&
        !hasInline(inserted) &&
        (hasSceneBreak(removed) || hasSceneBreak(inserted))
      );
    }
    if (step instanceof ReplaceAroundStep) {
      return [
        doc.slice(step.from, step.gapFrom).content,
        doc.slice(step.gapTo, step.to).content,
        step.slice.content,
      ].every((content) => !hasInline(content));
    }
    // Bước đổi định dạng hay thuộc tính không đổi chữ.
    return true;
  });
}

// Ánh xạ loại bản 1 theo siêu dữ liệu của giao dịch và sự kiện nhập tạo ra nó, không so chuỗi (bất biến 2):
// hoàn tác, làm lại → `undo`, trừ khi chỉ đổi cấu trúc (bất biến 9) thì không có dấu; lượt thay → loại nó mang; dán, thả kéo → `paste`; cắt, phím xóa → `delete`; lệnh cấu trúc → không có
// dấu; còn lại (gõ, thay vùng chọn bằng gõ, Enter) → `typing`. `import` không sinh từ editor.
function classify(
  tr: Transaction,
  intent: InputIntent,
): TransactionKind | null {
  if (tr.getMeta(STRUCTURAL_META) === true) return null;
  if (isHistoryTransaction(tr)) return structureOnly(tr) ? null : "undo";
  const replaced = tr.getMeta(REPLACE_META) as ReplaceKind | undefined;
  if (replaced !== undefined) return replaced;
  const event: unknown = tr.getMeta("uiEvent");
  if (event === "paste" || event === "drop") return "paste";
  if (event === "cut" || intent === "delete") return "delete";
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

  // Sau mỗi giao dịch đổi tài liệu, kèm ý định của sự kiện nhập gần nhất. Đang soạn IME thì chỉ ghi nhớ;
  // chữ chốt thành một dấu `typing`.
  observe(
    tr: Transaction,
    doc: ProseMirrorNode,
    composing: boolean,
    intent: InputIntent,
  ): void {
    if (composing) {
      this.#composed = true;
      return;
    }
    const kind = this.#composed ? "typing" : classify(tr, intent);
    this.#settle(docText(doc), kind);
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

  // `kind` rỗng (lệnh cấu trúc): chỉ lấy văn bản mới làm gốc.
  #settle(text: string, kind: TransactionKind | null): void {
    this.#composed = false;
    if (text === this.#text) return;
    if (kind === null) {
      this.#text = text;
      return;
    }
    const { added, removed } = wordDelta(this.#text, text);
    this.#pending.push({ kind, at: performance.now(), added, removed });
    this.#text = text;
  }
}
