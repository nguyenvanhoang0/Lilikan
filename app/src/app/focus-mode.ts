// Giữ dòng đang viết đứng yên khi vào, ra chế độ Tập trung (phiếu P-E87, Bất biến 1). Tính theo tọa độ của dòng sau khi
// bố cục đã yên, không cộng trừ chiều cao các thanh.
import type { Editor } from "@tiptap/core";
import { tick } from "svelte";

// Khoảng trống tạm ở đầu trang giấy (`DocFrame`): ở đầu Chương không bù được bằng cuộn.
const LEAD = "--focus-lead";
// Trình duyệt làm tròn vị trí cuộn theo điểm ảnh màn hình.
const TOLERANCE = 1;
// Cửa sổ đang ẩn thì trình duyệt không vẽ khung hình nào: không chờ mãi.
const FRAME_LIMIT = 100;

export interface FocusView {
  // Khung cuộn của bài đang xem.
  readonly area: HTMLElement;
  readonly editor: Editor | null;
  // Phần mép trên bị thanh dính che.
  readonly covered: () => number;
}

interface Line {
  // Vị trí trong bài; `null` khi khung không có trình soạn.
  readonly position: number | null;
  readonly box: () => { readonly top: number; readonly bottom: number };
}

const leadOf = (area: HTMLElement) =>
  Number.parseFloat(area.style.getPropertyValue(LEAD)) || 0;

function setLead(area: HTMLElement, lead: number): void {
  if (lead > 0) area.style.setProperty(LEAD, `${lead}px`);
  else area.style.removeProperty(LEAD);
}

// Con trỏ đang thấy thì giữ dòng của nó; không thì giữ dòng đầu tiên đang thấy.
function heldLine({ area, editor, covered }: FocusView): Line | null {
  const frame = area.getBoundingClientRect();
  const top = frame.top + covered();
  if (editor && !editor.isDestroyed) {
    const { view } = editor;
    const at = (position: number): Line => ({
      position,
      box: () =>
        view.coordsAtPos(Math.min(position, view.state.doc.content.size)),
    });
    if (editor.isEditable) {
      const caret = at(view.state.selection.head);
      const { top: caretTop, bottom } = caret.box();
      if (caretTop >= top && bottom <= frame.bottom) return caret;
    }
    const text = view.dom.getBoundingClientRect();
    const first = view.posAtCoords({
      left: text.left + 1,
      top: Math.max(text.top, top) + 1,
    });
    if (first) return at(first.pos);
  }
  const block = Array.from(
    area.querySelectorAll<HTMLElement>("p, h1, h2, h3"),
  ).find((item) => item.getBoundingClientRect().bottom > top);
  return block
    ? { position: null, box: () => block.getBoundingClientRect() }
    : null;
}

const nextFrame = () =>
  new Promise<void>((resolve) => {
    const limit = setTimeout(resolve, FRAME_LIMIT);
    requestAnimationFrame(() => {
      clearTimeout(limit);
      resolve();
    });
  });

// Chạy `settle` ngay sau khi DOM đổi, mỗi lần khung cuộn đổi cỡ trước khi vẽ, và sau khi bố cục đã yên.
async function whileSettling(
  area: HTMLElement,
  settle: () => void,
): Promise<void> {
  await tick();
  settle();
  const observer = new ResizeObserver(settle);
  observer.observe(area);
  await nextFrame();
  await nextFrame();
  observer.disconnect();
  settle();
}

export class FocusHold {
  // Chỗ cuộn lúc vào của các khung chưa được xem khi Tập trung; khung đã xem thì theo chỗ tác giả vừa cuộn tới.
  #before = new Map<HTMLElement, number>();
  // Khung đang xem lúc vào: chỗ cuộn trước khi vào, và ngay sau khi vào.
  #entered: {
    readonly area: HTMLElement;
    readonly before: number;
    readonly scrollTop: number;
    readonly position: number | null;
    // Chỗ của dòng trước khi vào.
    readonly top: number;
  } | null = null;
  #unwatch: (() => void) | null = null;

  async enter(
    view: FocusView | null,
    areas: Iterable<HTMLElement>,
    change: () => void,
  ): Promise<void> {
    this.#before = new Map(Array.from(areas, (area) => [area, area.scrollTop]));
    this.#entered = null;
    const line = view && heldLine(view);
    const top = line?.box().top ?? 0;
    const before = view?.area.scrollTop ?? 0;
    change();
    if (!view || !line) return;
    const { area } = view;
    await whileSettling(area, () => {
      area.scrollTop += line.box().top - top;
      // Đã ở đầu bài mà dòng vẫn cao hơn chỗ cũ: chừa khoảng trống cho phần còn thiếu.
      const missing = top - line.box().top;
      if (missing > 0) setLead(area, leadOf(area) + missing);
    });
    this.#entered = {
      area,
      before,
      scrollTop: area.scrollTop,
      position: line.position,
      top,
    };
    this.#watchLead(area);
  }

  // Khung vừa thành khung đang xem.
  viewed(area: HTMLElement): void {
    this.#before.delete(area);
  }

  async leave(view: FocusView | null, change: () => void): Promise<void> {
    const line = view && heldLine(view);
    const now = line?.box().top ?? 0;
    const entered = this.#entered;
    const before = this.#before;
    this.#entered = null;
    this.#before = new Map();
    // Chưa đi đâu thì về đúng chỗ cũ, để vào ra nhiều lần không lệch dồn vì làm tròn.
    const still =
      view &&
      entered?.area === view.area &&
      entered.position === line?.position &&
      Math.abs(entered.scrollTop - view.area.scrollTop) < TOLERANCE;
    const top = still && entered ? entered.top : now;
    change();
    this.dropLead();
    const settle = () => {
      for (const [area, scrollTop] of before) area.scrollTop = scrollTop;
      if (!view || !line) return;
      const { area, covered } = view;
      if (still && entered) area.scrollTop = entered.before;
      const drift = line.box().top - top;
      if (Math.abs(drift) > TOLERANCE) area.scrollTop += drift;
      // Các thanh vừa hiện có thể che dòng: cuộn vừa đủ để thấy.
      const frame = area.getBoundingClientRect();
      const box = line.box();
      const above = frame.top + covered() - box.top;
      const below = box.bottom - frame.bottom;
      if (above > 0) area.scrollTop -= above;
      else if (below > 0) area.scrollTop += below;
    };
    const area = view?.area ?? before.keys().next().value;
    if (area) await whileSettling(area, settle);
  }

  // Bỏ khoảng trống tạm mà chữ không nhảy.
  dropLead(): void {
    this.#unwatch?.();
    this.#unwatch = null;
  }

  #watchLead(area: HTMLElement): void {
    if (leadOf(area) === 0) return;
    const drop = () => {
      area.removeEventListener("scroll", scrolled);
      const lead = leadOf(area);
      const { scrollTop } = area;
      setLead(area, 0);
      area.scrollTop = Math.max(0, scrollTop - lead);
    };
    const scrolled = () => {
      if (area.scrollTop < leadOf(area)) return;
      this.dropLead();
    };
    area.addEventListener("scroll", scrolled);
    this.#unwatch = drop;
  }
}
