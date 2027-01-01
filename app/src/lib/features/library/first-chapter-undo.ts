// Thông báo sau khi đổi số của Chương đầu tiên, kèm Hoàn tác (phiếu P-G69). Giữ Truyện và cầu lệnh lúc đổi: Hoàn tác bấm
// được cả khi trang đã sang Truyện khác hoặc đã gỡ.
import { newOpId } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { StoryId } from "../../types/gen/StoryId";
import type { FirstChapterChange, LibraryAdapter } from "./library-adapter";

export function offerFirstChapterUndo(
  library: Pick<LibraryAdapter, "setFirstChapter">,
  storyId: StoryId,
  { number, own }: FirstChapterChange,
  onchanged: () => void,
): void {
  // Lượt hoàn tác lỗi gửi lại cùng `op_id` (MHT-06).
  const opId = newOpId();
  async function undo(): Promise<void> {
    let message: string;
    let again = false;
    try {
      await library.setFirstChapter(opId, storyId, own);
      message = t("library.settings.first_undone");
    } catch {
      message = t("library.settings.first_undo_failed");
      again = true;
    }
    onchanged();
    showToast({ message, ...(again ? { onundo: () => void undo() } : {}) });
  }
  showToast({
    message: t("library.settings.first_done", { number }),
    onundo: () => void undo(),
  });
}
