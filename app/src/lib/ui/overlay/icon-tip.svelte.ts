// Nhãn nổi của nút chỉ có hình (phiếu P-F88, hàng 18; kiểu của P-F22): hiện khi rê chuột và khi đi tới bằng bàn phím.
// Nút không đặt `title` nữa, vì chú giải của trình duyệt không hiện khi nhận focus. `IconTipLayer` vẽ nhãn.
import type { Attachment } from "svelte/attachments";

export interface IconTip {
  readonly anchor: HTMLElement;
  readonly text: string;
}

let shown = $state.raw<IconTip | null>(null);

export const shownTip = (): IconTip | null => shown;
export function hideTip(): void {
  shown = null;
}

// `text` là tên nút, hoặc tên kèm phím tắt và lý do chưa dùng được.
export function iconTip(text: string): Attachment<HTMLElement> {
  return (anchor) => {
    // `title` cũ còn cho trình đọc màn hình nghe phần nhiều hơn tên; giữ lại bằng mô tả.
    const more = text !== anchor.getAttribute("aria-label");
    if (more) anchor.setAttribute("aria-description", text);
    const show = () => (shown = { anchor, text });
    const hide = () => {
      if (shown?.anchor === anchor) shown = null;
    };
    const focused = () => {
      if (anchor.matches(":focus-visible")) show();
    };
    anchor.addEventListener("mouseenter", show);
    anchor.addEventListener("mouseleave", hide);
    anchor.addEventListener("focus", focused);
    anchor.addEventListener("blur", hide);
    return () => {
      anchor.removeEventListener("mouseenter", show);
      anchor.removeEventListener("mouseleave", hide);
      anchor.removeEventListener("focus", focused);
      anchor.removeEventListener("blur", hide);
      if (more) anchor.removeAttribute("aria-description");
      hide();
    };
  };
}
