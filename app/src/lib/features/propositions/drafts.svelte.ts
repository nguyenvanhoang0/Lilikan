// Nháp của các hộp ở tab Mệnh đề (phiếu P-U14, HD-562): hộp đóng bằng Esc hay × thì điều đã nhập ở lại đây tới khi tác
// giả lưu, bấm «Hủy» hoặc rời tab. Hộp đang mở tự giữ nháp của nó, nên ở đây chỉ có nháp của hộp đã đóng.
import { SvelteMap } from "svelte/reactivity";
import { t } from "../../i18n/translate";
import { dismissToast, showToast, type ToastRequest } from "../../shell/toast";
import type { PropositionDraft, TurnDraft } from "./propositions";

export interface DraftSlot<T> {
  // Lấy nháp ra khi mở hộp.
  readonly take: () => T | null;
  // `null`: hộp còn như lúc mới mở, không có gì để giữ.
  readonly keep: (draft: T | null) => void;
  // «Hủy»: bỏ nháp, báo kèm Hoàn tác.
  readonly drop: (draft: T | null) => void;
}

interface Kept {
  // Mệnh đề có nháp, trống với hộp Thêm mệnh đề.
  readonly owner: string | null;
  readonly draft: unknown;
}

export class Drafts {
  readonly #kept = new SvelteMap<string, Kept>();
  readonly #onrestored: () => void;
  #dropped: ToastRequest | undefined;

  constructor(onrestored: () => void) {
    this.#onrestored = onrestored;
  }

  readonly question = this.#slot<PropositionDraft>("question", null);

  turn(propositionId: string): DraftSlot<TurnDraft> {
    return this.#slot(`turn:${propositionId}`, propositionId);
  }

  // Chỗ đã chọn ở hộp Chọn lại chỗ, theo từng lượt.
  place(propositionId: string, turnId: string): DraftSlot<string> {
    return this.#slot(`place:${turnId}`, propositionId);
  }

  // Nháp của mệnh đề không còn ở danh sách thì không mở lại được, nên không tính.
  isLeft(propositionIds: readonly string[]): boolean {
    return [...this.#kept.values()].some(
      ({ owner }) => owner === null || propositionIds.includes(owner),
    );
  }

  clear(): void {
    this.#kept.clear();
    this.forgetDropped();
  }

  forgetDropped(): void {
    if (this.#dropped) dismissToast(this.#dropped);
  }

  #slot<T>(key: string, owner: string | null): DraftSlot<T> {
    const keep = (draft: T | null): void => {
      if (draft === null) this.#kept.delete(key);
      else this.#kept.set(key, { owner, draft });
    };
    return {
      take: () => {
        // Hoàn tác về sau sẽ đè lên điều sắp nhập.
        this.forgetDropped();
        const draft = this.#kept.get(key)?.draft as T | undefined;
        this.#kept.delete(key);
        return draft ?? null;
      },
      keep,
      drop: (draft) => {
        if (draft === null) return;
        this.#dropped = showToast({
          message: t("propositions.toast.draft_dropped"),
          onundo: () => {
            keep(draft);
            showToast({ message: t("propositions.toast.undone") });
            this.#onrestored();
          },
        });
      },
    };
  }
}
