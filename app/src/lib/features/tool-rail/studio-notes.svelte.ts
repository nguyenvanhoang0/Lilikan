// Ghi chú gõ dở trong Soạn thảo (phiếu P-G01, ca 13): hỏi một lần trước khi đóng cửa sổ, đổi màn, đổi kho, hay thay bài
// làm bài có chữ gõ dở không còn mở ở đâu. Sang tab khác thì không hỏi: bài còn mở, chữ gõ dở ở nguyên đó.
import type { DocTarget } from "../../types/gen/DocTarget";
import { askAboutForm } from "../../workspace/pending-form.svelte";
import type { SpaceChange, Workspace } from "../studio-tabs/tabs";
import { docKeyOf, type NoteShelf } from "./live-notes";

interface Studio {
  readonly shelf: NoteShelf;
  readonly readOnly: () => boolean;
  readonly space: () => Workspace;
  readonly docsOf: (space: Workspace) => readonly DocTarget[];
  // Hỏi bằng hộp chung của app. `false`: tác giả ở lại.
  readonly ask: () => Promise<boolean>;
}

export type GuardNotes = (
  change: SpaceChange,
  run: () => Promise<boolean>,
) => Promise<boolean>;

// Gọi lúc dựng Soạn thảo. Trả hàm chạy một thao tác đổi bài, sau khi hỏi nếu cần.
export function guardNotes({
  shelf,
  readOnly,
  space,
  docsOf,
  ask,
}: Studio): GuardNotes {
  askAboutForm({
    open: () => !readOnly(),
    dirty: () => shelf.dirtyDocs.length > 0,
    sending: () => shelf.sending,
    discard: () => shelf.discard(),
  });
  const keysOf = (at: Workspace) => docsOf(at).map(docKeyOf);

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
