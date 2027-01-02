// Đóng mở, bẫy focus và trả focus của `<dialog>` modal, dùng chung cho Dialog (P-B07) và ImageViewer (P-B58).
import { tick } from "svelte";
import { isComposing, tabbables } from "./keyboard";

// Điều khiển nhập liệu: ô chữ, ô đánh dấu, nút chọn, dropdown, công tắc.
const FIELD =
  "input, textarea, select, [contenteditable='true'], [aria-haspopup='listbox'], [role='radio'], [role='switch'], [role='checkbox']";

// Con trỏ khi hộp mở: ô nhập đầu tiên (con trỏ ở cuối chữ), ô đó và bôi sẵn chữ, hoặc nút chính (phiếu P-F42).
export type DialogStart = "field" | "select" | "primary";

function isChosen(option: HTMLElement): boolean {
  return option instanceof HTMLInputElement
    ? option.checked
    : option.ariaChecked === "true";
}

// Hộp có ô nhập thì gõ được ngay: focus vào trường đầu tiên, nhóm nút thì vào nút đang chọn. Hộp chỉ có nút thì vào
// phần tử Tab tới được đầu tiên (phiếu P-F11).
function focusFirst(node: HTMLDialogElement, start: DialogStart): void {
  const items = tabbables(node);
  if (start === "primary") {
    // Nút chính ở chân hộp; nút đó còn mờ thì tới nút đầu tiên trong thân hộp.
    const target =
      items.find((item) => item.matches("footer .primary")) ??
      items.find((item) => item.matches(".body *"));
    if (target) {
      target.focus();
      return;
    }
  }
  const first = items.find((item) => item.matches(FIELD));
  const options = first
    ?.closest<HTMLElement>("[role='radiogroup']")
    ?.querySelectorAll<HTMLElement>("input[type='radio'], [role='radio']");
  const chosen = () => Array.from(options ?? []).find(isChosen);
  const target = chosen() ?? first;
  (target ?? items[0] ?? node).focus();
  // Hộp mở cùng lúc với lượt vẽ đặt nút đang chọn: vẽ xong thì tìm lại, trừ khi focus đã sang chỗ khác (P-F88, ca 22).
  if (options)
    void tick().then(() => {
      if (node.ownerDocument.activeElement === target) chosen()?.focus();
    });
  // Ô có chữ sẵn thì gõ tiếp ở cuối. Ô ngày, ô số không có con trỏ để đặt.
  if (
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLInputElement && target.selectionStart !== null)
  )
    target.setSelectionRange(
      start === "select" ? 0 : target.value.length,
      target.value.length,
    );
}

export class ModalFocus {
  // Phần tử có focus trước khi mở; trả focus về đây khi đóng.
  #opener: HTMLElement | undefined;
  // Con trỏ trong vùng viết trước khi mở: bấm chuột trong hộp dời vùng chọn của trang, trình duyệt trả focus mà
  // không trả con trỏ (phiếu P-F88, ca 23).
  #caret: Range | undefined;
  // Như `#caret`, cho ô nhập một dòng hay nhiều dòng (phiếu P-F95, ca 2).
  #typing: FieldCaret | undefined;
  // Khung của tên sửa tại chỗ: ô tự lưu rồi đóng lúc hộp còn mở thì nơi nhận focus là tên vừa lưu (phiếu P-F95, ca 2a).
  #title: HTMLElement | null = null;

  sync(
    node: HTMLDialogElement,
    open: boolean,
    start: DialogStart = "field",
  ): void {
    if (open && !node.open) {
      const focused = node.ownerDocument.activeElement;
      this.#opener = focused instanceof HTMLElement ? focused : undefined;
      this.#caret = caretIn(this.#opener);
      this.#typing = fieldCaret(this.#opener);
      this.#title =
        this.#opener?.closest<HTMLElement>("[data-title-edit]") ?? null;
      node.showModal();
      focusFirst(node, start);
    } else if (!open && node.open) {
      node.close();
      // `close()` trả focus ngay còn sự kiện `close` tới sau: đặt con trỏ liền để phím kế tiếp không mất.
      this.#restoreCaret(node.ownerDocument);
    }
  }

  // Gọi trong sự kiện `close`, sau khi hộp đã đóng. `<dialog>` gốc đã tự trả focus trước đó; người dùng có thể đã
  // chuyển sang phần tử khác trước lúc `close` tới, khi đó không kéo focus về (phiếu P-B94).
  restore(node: HTMLDialogElement): void {
    const focused = node.ownerDocument.activeElement;
    const canRestore =
      !focused || focused === node.ownerDocument.body || node.contains(focused);
    if (canRestore) {
      if (this.#opener?.isConnected) this.#opener.focus();
      else this.#title?.querySelector<HTMLElement>("a[href], button")?.focus();
    }
    this.#restoreCaret(node.ownerDocument);
    if (this.#typing) keepTyping(this.#typing.field);
    this.#opener = undefined;
    this.#caret = undefined;
    this.#typing = undefined;
    this.#title = null;
  }

  // Vùng chọn còn nằm trong vùng viết thì nơi dùng đã tự đặt con trỏ, không kéo về chỗ cũ.
  #restoreCaret(doc: Document): void {
    const typing = this.#typing;
    if (typing && !typing.placed && doc.activeElement === typing.field) {
      typing.field.setSelectionRange(
        typing.start,
        typing.end,
        typing.direction,
      );
      // Đặt đúng một lần: sự kiện `close` tới sau, khi tác giả có thể đã gõ tiếp.
      typing.placed = true;
    }
    const text = this.#opener;
    const caret = this.#caret;
    if (!text || !caret || doc.activeElement !== text || caretIn(text)) return;
    if (text.contains(caret.commonAncestorContainer)) {
      const selection = doc.getSelection();
      selection?.removeAllRanges();
      selection?.addRange(caret);
    }
  }
}

type TextEntry = HTMLInputElement | HTMLTextAreaElement;

interface FieldCaret {
  readonly field: TextEntry;
  readonly start: number;
  readonly end: number;
  readonly direction: "forward" | "backward" | "none" | undefined;
  placed: boolean;
}

// Ô số, ô ngày không có con trỏ để nhớ.
function fieldCaret(field: HTMLElement | undefined): FieldCaret | undefined {
  if (!(
    field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement
  ))
    return undefined;
  const { selectionStart: start, selectionEnd: end } = field;
  if (start === null || end === null) return undefined;
  const direction = field.selectionDirection ?? undefined;
  return { field, start, end, direction, placed: false };
}

// Vùng viết mở lại cùng lúc hộp đóng (chọn «Ở lại» khi đóng cửa sổ) tự nhận focus ở khung hình kế. Ô đang gõ dở giữ
// focus, để chữ kế tiếp không rơi vào bài.
function keepTyping(field: TextEntry): void {
  const doc = field.ownerDocument;
  if (doc.activeElement !== field) return;
  doc.defaultView?.requestAnimationFrame(() => {
    const taken = doc.activeElement;
    if (!(taken instanceof HTMLElement) || !taken.isContentEditable) return;
    if (!field.isConnected) return;
    const { selectionStart, selectionEnd } = field;
    field.focus();
    field.setSelectionRange(selectionStart, selectionEnd);
  });
}

function caretIn(text: HTMLElement | undefined): Range | undefined {
  const selection = text?.ownerDocument.getSelection();
  if (!text?.isContentEditable || !selection?.rangeCount) return undefined;
  const range = selection.getRangeAt(0);
  return text.contains(range.commonAncestorContainer)
    ? range.cloneRange()
    : undefined;
}

// Đang chạy thì Esc không đóng hộp. Phải chặn từ phím: Esc lần hai liền nhau, Chromium đóng `<dialog>` dù sự kiện
// `cancel` bị chặn. Nghe ở cửa sổ vì focus có thể đã rơi khỏi hộp khi nút vừa bấm biến mất.
export function holdEscape(event: KeyboardEvent, busy: boolean): void {
  if (busy && event.key === "Escape") event.preventDefault();
}

// Tab và Shift+Tab quay vòng trong hộp. Esc do sự kiện `cancel` của `<dialog>` lo.
export function trapFocus(event: KeyboardEvent, node: HTMLDialogElement): void {
  if (isComposing(event)) {
    // Esc lúc đang gõ tổ hợp chỉ hủy tổ hợp: chặn yêu cầu đóng mặc định của `<dialog>` (hồi quy B07-2).
    if (event.key === "Escape") event.preventDefault();
    return;
  }
  if (event.key !== "Tab") return;
  const items = tabbables(node);
  const first = items[0];
  const last = items[items.length - 1];
  if (!first || !last) {
    event.preventDefault();
    return;
  }
  const current = node.ownerDocument.activeElement;
  if (event.shiftKey && (current === first || !node.contains(current))) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && (current === last || !node.contains(current))) {
    event.preventDefault();
    first.focus();
  }
}
