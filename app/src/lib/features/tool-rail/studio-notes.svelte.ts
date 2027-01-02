// Ghi chú gõ dở trong Soạn thảo (phiếu P-G01, ca 13): hỏi một lần trước khi đóng cửa sổ, đổi màn, đổi kho, hay thay bài
// làm bài có chữ gõ dở không còn mở ở đâu. Sang tab khác thì không hỏi: bài còn mở, chữ gõ dở ở nguyên đó.
import type { DocTarget } from "../../types/gen/DocTarget";
import { askAboutForm } from "../../workspace/pending-form.svelte";
import { docKeyOf, type NoteShelf } from "./live-notes";

// `Space`: cách bày tab và khung của Soạn thảo; ở đây chỉ cần biết bài nào đang mở.
interface Studio<Space> {
  readonly shelf: NoteShelf;
  readonly readOnly: () => boolean;
  readonly space: () => Space;
  readonly docsOf: (space: Space) => readonly DocTarget[];
  // Hỏi bằng hộp chung của app. `false`: tác giả ở lại.
  readonly ask: () => Promise<boolean>;
}

export type GuardNotes<Space> = (
  change: (space: Space) => Space,
  run: () => Promise<boolean>,
) => Promise<boolean>;

// Gọi lúc dựng Soạn thảo. Trả hàm chạy một thao tác đổi bài, sau khi hỏi nếu cần.
export function guardNotes<Space>({
  shelf,
  readOnly,
  space,
  docsOf,
  ask,
}: Studio<Space>): GuardNotes<Space> {
  askAboutForm({
    open: () => !readOnly(),
    dirty: () => shelf.dirtyDocs.length > 0,
    sending: () => shelf.sending,
    discard: () => shelf.discard(),
  });
  const keysOf = (at: Space) => docsOf(at).map(docKeyOf);

  return (change, run) => {
    const dirty = readOnly() ? [] : shelf.dirtyDocs;
    if (dirty.length === 0) return run();
    const now = space();
    const before = keysOf(now);
    const after = keysOf(change(now));
    const leaving = dirty.filter(
      (key) => before.includes(key) && !after.includes(key),
    );
    if (leaving.length === 0) return run();
    return shelf
      .leave(leaving, ask)
      .then((left) => (left ? run() : Promise.resolve(false)));
  };
}
