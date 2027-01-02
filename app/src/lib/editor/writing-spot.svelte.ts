// Chỗ đang viết trước khi tìm (phiếu P-F39, hàng 2 và ca 12, 13). Tìm tới chỗ khớp thì con trỏ ở lại đó; chỗ cũ được
// nhớ ở đây để về bằng một lần bấm. Chỉ sống trong trình soạn: không ghi kho, không thành điểm Viết tiếp.
import type { Editor } from "@tiptap/core";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import {
  Plugin,
  PluginKey,
  TextSelection,
  type Transaction,
} from "@tiptap/pm/state";
import { flushSync } from "svelte";
import { REPLACE_META } from "./activity-marks";

export interface Spot {
  readonly position: number;
  // Khoảng từ mép trên vùng cuộn tới dòng có con trỏ, để về thì dòng đó ở đúng chỗ cũ trên màn.
  readonly top: number;
}

const key = new PluginKey("writing-spot");
// Giao dịch do chính việc tìm gây ra: dời con trỏ mà không phải ý của tác giả.
export const SEARCH_MOVE = "searchMove";

// Chữ quanh chỗ cũ bị thay hết thì về đầu đoạn đó, đoạn cũng mất thì đầu đoạn gần nhất.
function mapped(position: number, tr: Transaction): number {
  const result = tr.mapping.mapResult(position);
  if (!result.deletedAcross) return result.pos;
  return blockStart(tr.doc, result.pos);
}

function blockStart(doc: ProseMirrorNode, position: number): number {
  return TextSelection.near(doc.resolve(position)).$from.start();
}

export class WritingSpot {
  readonly #editor: Editor;
  #spot: Spot | null = null;
  #offered = $state(false);

  constructor(editor: Editor) {
    this.#editor = editor;
    editor.registerPlugin(
      new Plugin({
        key,
        state: {
          init: () => null,
          apply: (tr) => {
            this.#follow(tr);
            return null;
          },
        },
      }),
    );
  }

  // Dòng «Về chỗ đang viết» đang hiện.
  get offered(): boolean {
    return this.#offered;
  }

  #follow(tr: Transaction): void {
    if (this.#spot === null) return;
    if (tr.docChanged && tr.getMeta(REPLACE_META) !== undefined)
      this.#spot = { ...this.#spot, position: mapped(this.#spot.position, tr) };
    // Gõ hay bấm chỗ khác: chỗ đó mới là chỗ đang viết.
    else if (tr.docChanged || (tr.selectionSet && !tr.getMeta(SEARCH_MOVE)))
      this.forget();
  }

  #area(): HTMLElement | null {
    return this.#editor.view.dom.closest<HTMLElement>("[data-frame-body]");
  }

  #topOf(position: number): number {
    const top = this.#area()?.getBoundingClientRect().top ?? 0;
    return this.#editor.view.coordsAtPos(position).top - top;
  }

  // Chỗ con trỏ đang đứng.
  here(): Spot {
    const position = this.#editor.state.selection.head;
    return { position, top: this.#topOf(position) };
  }

  // Gọi trước lượt tìm. Đang nhớ chỗ của lượt tìm trước thì giữ chỗ đó.
  remember(): void {
    this.#offered = false;
    if (this.#spot === null && this.#editor.isEditable)
      this.#spot = this.here();
  }

  // Tìm xong, con trỏ đã ở chỗ khớp. `covered`: phần mép trên vùng viết bị các thanh che.
  offer(covered = 0): void {
    if (this.#spot === null) return;
    const { position } = this.#spot;
    const top = this.#topOf(position);
    const height = this.#area()?.clientHeight ?? 0;
    if (
      position === this.#editor.state.selection.head ||
      (top >= covered && top < height)
    )
      this.forget();
    else this.#offered = true;
  }

  // Như `offer`, kể cả khi chỗ cũ còn trong tầm nhìn: tới từ màn khác thì tác giả chưa thấy chỗ cũ (hàng 2).
  offerFrom(spot: Spot): void {
    this.#offered = spot.position !== this.#editor.state.selection.head;
    this.#spot = this.#offered ? spot : null;
  }

  forget(): void {
    this.#spot = null;
    this.#offered = false;
  }

  goBack(): void {
    const spot = this.#spot;
    this.forget();
    if (spot === null) return;
    // Dòng này chiếm chỗ trong trang: gỡ xong mới đo.
    flushSync();
    const { state, view } = this.#editor;
    view.dispatch(
      state.tr
        .setSelection(TextSelection.create(state.doc, spot.position))
        .setMeta("addToHistory", false),
    );
    view.focus();
    const area = this.#area();
    if (area) area.scrollTop += this.#topOf(spot.position) - spot.top;
  }
}
