// Giữ chỗ đang đọc khi vùng viết đổi bề rộng (phiếu P-B64). Mở hay kéo cột công cụ làm chữ xuống dòng lại: giữ
// nguyên `scrollTop` thì dòng đang viết trôi khỏi khung nhìn.
import type { Editor } from "@tiptap/core";

// `area` là khung cuộn chứa editor. Trả hàm dừng theo dõi.
export function keepReadingPlace(
  area: HTMLElement,
  editor: Editor,
): () => void {
  const { view } = editor;
  const Observer = area.ownerDocument.defaultView?.ResizeObserver;
  if (!Observer) return () => {};
  let place:
    | { position: number; top: number; caret: boolean; atStart: boolean }
    | undefined;
  let width = area.clientWidth;

  const topOf = (position: number) =>
    view.coordsAtPos(position).top - area.getBoundingClientRect().top;

  const lineShown = (position: number) =>
    topOf(position) >= 0 &&
    view.coordsAtPos(position).bottom - area.getBoundingClientRect().top <=
      area.clientHeight;

  // Con trỏ đang thấy thì giữ dòng có con trỏ; không thì giữ chữ ở mép trên của khung.
  function currentPlace() {
    const caret = view.state.selection.head;
    const top = topOf(caret);
    if (top >= 0 && top < area.clientHeight)
      return { position: caret, top, caret: true };
    const text = view.dom.getBoundingClientRect();
    // Vùng viết có thể chạy hết bề ngang giấy, lề là đệm của nó (P-F01): đo ở cột chữ, không đo trong đệm.
    const side =
      Number.parseFloat(getComputedStyle(view.dom).paddingInlineStart) || 0;
    const first = view.posAtCoords({
      left: text.left + side + 1,
      top: Math.max(text.top, area.getBoundingClientRect().top) + 1,
    });
    return (
      first && { position: first.pos, top: topOf(first.pos), caret: false }
    );
  }

  function remember(): void {
    // Bề rộng đã đổi mà chưa bù: số đo lúc này là của bố cục mới, ghi lại thì mất chỗ cũ.
    if (area.clientWidth !== width || editor.isDestroyed) return;
    const now = currentPlace();
    place = now ? { ...now, atStart: area.scrollTop <= 0 } : undefined;
  }

  function restore(): void {
    if (editor.isDestroyed) return;
    if (area.clientWidth === width) {
      // Chữ trong khung cao lên hay thấp đi mà khung không đổi: tên bài vừa hiện, dải báo vừa đóng (P-F10).
      remember();
      return;
    }
    width = area.clientWidth;
    if (place && place.position <= view.state.doc.content.size) {
      // Đang ở đầu bài thì ở lại đầu bài, trừ khi làm khuất con trỏ đang thấy.
      const stays =
        place.atStart && (!place.caret || lineShown(place.position));
      if (!stays) area.scrollTop += topOf(place.position) - place.top;
    }
    remember();
  }

  const observer = new Observer(restore);
  remember();
  observer.observe(area);
  if (area.firstElementChild) observer.observe(area.firstElementChild);
  area.addEventListener("scroll", remember);
  editor.on("transaction", remember);
  return () => {
    observer.disconnect();
    area.removeEventListener("scroll", remember);
    editor.off("transaction", remember);
  };
}
