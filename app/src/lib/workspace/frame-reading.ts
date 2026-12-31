// Chỗ đang đọc của một khung (phiếu P-E68, ca 12): nhớ đoạn đầu tiên còn thấy ở mép trên, và đưa khung về đúng đoạn đó
// khi mở lại.
import type { Editor } from "@tiptap/core";
import type { ReadingPlace } from "../features/studio-tabs/saved-layout";

// Khối có mã riêng: khối chữ hoặc dấu phân cảnh. Khung chứa như danh sách thì đi vào từng khối bên trong.
type Block = { readonly id: string; readonly element: HTMLElement };

// `area` là vùng cuộn chứa `editor`. `start` là chỗ cần trở về, `null` thì để nguyên vị trí. `onread` nhận chỗ mới mỗi
// lần cuộn, `null` khi đang ở đầu bài. Trả hàm dừng theo dõi.
export function followReading(
  area: HTMLElement,
  editor: Editor,
  start: ReadingPlace | null,
  onread: (place: ReadingPlace | null) => void,
): () => void {
  const { view } = editor;
  // Chỗ đang giữ: đầu giấy, dải báo và phông chữ hiện sau còn đẩy chữ đi. Thôi giữ khi tác giả cuộn hoặc bài đổi.
  let held = start;
  let applied: number | null = null;

  const edge = () => area.getBoundingClientRect().top;

  // Khối đầu tiên từ `from` mà `accept` nhận.
  function findBlock(
    from: number,
    accept: (block: Block) => boolean,
  ): Block | null {
    const { doc } = view.state;
    let found: Block | null = null;
    doc.nodesBetween(from, doc.content.size, (node, pos) => {
      if (found) return false;
      const id: unknown = node.attrs.id;
      if (typeof id !== "string" || !(node.isTextblock || node.isAtom))
        return true;
      const element = view.nodeDOM(pos);
      if (element instanceof HTMLElement && accept({ id, element }))
        found = { id, element };
      return false;
    });
    return found;
  }

  function currentPlace(): ReadingPlace | null {
    if (area.scrollTop <= 0) return null;
    const top = edge();
    const text = view.dom.getBoundingClientRect();
    const hit = view.posAtCoords({
      left: text.left + 1,
      top: Math.max(text.top, top) + 1,
    });
    const block = findBlock(
      hit?.pos ?? 0,
      ({ element }) => element.getBoundingClientRect().bottom > top + 1,
    );
    return (
      block && {
        block: block.id,
        offset: top - block.element.getBoundingClientRect().top,
      }
    );
  }

  function goBack(): void {
    if (held === null || editor.isDestroyed || area.clientHeight === 0) return;
    if (applied !== null && area.scrollTop !== applied) {
      held = null;
      return;
    }
    const { block: wanted, offset } = held;
    const block = findBlock(0, ({ id }) => id === wanted);
    if (block === null) {
      // Đoạn không còn: về đầu bài.
      held = null;
      area.scrollTop = 0;
      onread(null);
      return;
    }
    const { top, height } = block.element.getBoundingClientRect();
    // Chữ xuống dòng khác lần trước thì đoạn có thể đã thấp đi.
    area.scrollTop += top - edge() + Math.min(offset, height - 1);
    applied = area.scrollTop;
  }

  function scrolled(): void {
    if (editor.isDestroyed) return;
    // Chính lượt đặt lại cũng phát sự kiện cuộn.
    if (held !== null && area.scrollTop === applied) return;
    held = null;
    onread(currentPlace());
  }

  function edited({
    transaction,
  }: {
    transaction: { docChanged: boolean };
  }): void {
    if (transaction.docChanged) held = null;
  }

  const observer = new ResizeObserver(goBack);
  goBack();
  observer.observe(area);
  if (area.firstElementChild) observer.observe(area.firstElementChild);
  area.addEventListener("scroll", scrolled);
  editor.on("transaction", edited);
  return () => {
    observer.disconnect();
    area.removeEventListener("scroll", scrolled);
    editor.off("transaction", edited);
  };
}
