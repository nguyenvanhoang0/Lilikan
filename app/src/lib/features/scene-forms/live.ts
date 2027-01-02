// Chuyển dữ liệu của kho sang kiểu của cột và hộp tạo cảnh, và thông báo Hoàn tác (phiếu P-B48).
import { newOpId, type WritingCommands } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { AppError } from "../../types/gen/AppError";
import type { Chapter } from "../../types/gen/Chapter";
import type { ContextId } from "../../types/gen/ContextId";
import type { OpId } from "../../types/gen/OpId";
import { answered } from "../../bridge/deadline";
import { canResend, toAppError } from "../../workspace/autosave";
import type { ChapterItem } from "./scenes";

export const chapterItem = ({
  chapter_id,
  chapter_no,
  title,
}: Pick<Chapter, "chapter_id" | "chapter_no" | "title">): ChapterItem => ({
  chapter_id,
  chapter_no,
  title: title || t("library.chapter.untitled"),
});

// Tên Timeline chính là tên Truyện.
export const storyTimelineName = (storyTitle: string | null): string =>
  storyTitle || t("library.story.untitled");

export const errorText = (error: AppError): string => t(`loi.${error.code}`);

// Thông báo kèm Hoàn tác: bỏ cảnh vừa tạo. Hoàn tác lỗi thì báo lỗi, còn gửi lại được thì giữ nút với cùng `op_id`.
export function toastSceneMade(
  commands: Pick<WritingCommands, "tlSceneArchive">,
  scene: { context_id: ContextId; scene_id: string },
  made: string,
  undone: string,
  onundone: () => void,
): void {
  const op_id: OpId = newOpId();
  const undo = async () => {
    try {
      await answered(
        "tlSceneArchive",
        commands.tlSceneArchive({ op_id, ...scene }),
      );
      showToast({ message: undone });
    } catch (reason) {
      const error = toAppError(reason);
      showToast({
        message: errorText(error),
        ...(canResend(error) ? { onundo: () => void undo() } : {}),
      });
    }
    onundone();
  };
  showToast({ message: made, onundo: () => void undo() });
}
