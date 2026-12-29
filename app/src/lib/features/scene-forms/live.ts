// Chuyển dữ liệu của kho sang kiểu của cột và hộp tạo cảnh, và gửi lượt ghi có thể gửi lại (phiếu P-B48).
import { newOpId, type WritingCommands } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { AppError } from "../../types/gen/AppError";
import type { Chapter } from "../../types/gen/Chapter";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import type { ContextId } from "../../types/gen/ContextId";
import type { OpId } from "../../types/gen/OpId";
import {
  canResend,
  TIMED_OUT,
  toAppError,
  withDeadline,
} from "../../workspace/autosave";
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

// Chờ một lượt ghi có hạn: quá hạn thành `op.timeout`, lõi nhận ra lượt gửi lại theo `op_id`.
export async function send<T>(attempt: Promise<T>): Promise<T> {
  let result;
  try {
    result = await withDeadline(attempt);
  } catch (reason) {
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Bên gọi nhận AppError như bridge.
    throw toAppError(reason);
  }
  if (result === TIMED_OUT)
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- Quá hạn đi chung nhánh lỗi với AppError.
    throw {
      code: ERROR_CODE["op.timeout"],
      retry: ERROR_RETRY["op.timeout"],
      detail: "scene command gave no result in time",
      fields: null,
    } satisfies AppError;
  return result;
}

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
      await send(commands.tlSceneArchive({ op_id, ...scene }));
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
