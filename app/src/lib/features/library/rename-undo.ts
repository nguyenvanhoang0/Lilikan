// Ctrl+Z cho lượt đổi tên Truyện, Quyển, Chương (phiếu P-F74). Lõi không có lệnh hoàn tác đổi tên: nhớ tên cũ rồi đổi lại
// bằng chính lệnh đổi tên, chỉ khi tên trong kho vẫn là tên vừa đặt.
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { rememberUndo } from "../../shell/structure-undo";
import { showToast } from "../../shell/toast";
import type { OpId } from "../../types/gen/OpId";
import type { StoryId } from "../../types/gen/StoryId";
import type { LibraryAdapter, StoryRead } from "./library-adapter";

interface Titled {
  title: string;
}

export interface RenameTarget {
  // Chữ thay khi chưa đặt tên, đã qua t().
  readonly untitled: string;
  readonly find: (read: StoryRead) => Titled | undefined;
  readonly send: (
    library: LibraryAdapter,
    opId: OpId,
    title: string,
  ) => Promise<Titled>;
}

export function rememberRename(
  library: LibraryAdapter,
  storyId: StoryId,
  { untitled, find, send }: RenameTarget,
  // `to` là tên lõi đã giữ, có thể khác chữ đã gõ.
  { from, to }: { from: string; to: string },
  refresh: () => Promise<void>,
): void {
  // Lượt hoàn tác lỗi gửi lại cùng `op_id` (MHT-06).
  const opId = newOpId();
  let sent = false;
  rememberUndo({ story: storyId, inLibrary: false }, async (again) => {
    try {
      const now = find(await library.readStory(storyId))?.title;
      // Lượt trước hết hạn chờ nhưng lõi đã trả tên cũ.
      if (!(sent && now === from)) {
        if (now !== to) {
          showToast({ message: t("library.rename.undo_outdated") });
          return;
        }
        sent = true;
        await send(library, opId, from);
      }
    } catch {
      again({ message: t("library.rename.undo_failed") });
      return;
    } finally {
      await refresh();
    }
    showToast({
      message: t("library.rename.undone", {
        from: to || untitled,
        to: from || untitled,
      }),
    });
  });
}
