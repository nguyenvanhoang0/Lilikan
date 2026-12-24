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
  let place: { position: number; top: number } | undefined;
  let width = area.clientWidth;

  const topOf = (position: number) =>
    view.coordsAtPos(position).top - area.getBoundingClientRect().top;

  // Con trỏ đang thấy thì giữ dòng có con trỏ; không thì giữ chữ ở mép trên của khung.
  function currentPlace() {
    const caret = view.state.selection.head;
    const top = topOf(caret);
    if (top >= 0 && top < area.clientHeight) return { position: caret, top };
    const text = view.dom.getBoundingClientRect();
    const first = view.posAtCoords({
      left: text.left + 1,
      top: Math.max(text.top, area.getBoundingClientRect().top) + 1,
    });
    return first && { position: first.pos, top: topOf(first.pos) };
  }

  function remember(): void {
    // Bề rộng đã đổi mà chưa bù: số đo lúc này là của bố cục mới, ghi lại thì mất chỗ cũ.
    if (area.clientWidth !== width || editor.isDestroyed) return;
    place = currentPlace() ?? undefined;
  }

  function restore(): void {
    if (area.clientWidth === width || editor.isDestroyed) return;
    width = area.clientWidth;
    if (place && place.position <= view.state.doc.content.size)
      area.scrollTop += topOf(place.position) - place.top;
    remember();
  }

  const observer = new Observer(restore);
  remember();
  observer.observe(area);
  area.addEventListener("scroll", remember);
  editor.on("transaction", remember);
  return () => {
    observer.disconnect();
    area.removeEventListener("scroll", remember);
    editor.off("transaction", remember);
  };
}
