// Nhãn Chương trên kho thật (phiếu P-E11): dữ liệu nhãn của một Chương, đặt nhãn và hoàn tác đúng một mốc.
import { isAppError } from "../../bridge/gen/commands";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ChapterStages } from "../../types/gen/ChapterStages";
import type { ContextId } from "../../types/gen/ContextId";
import type { LibProgressConfirmReq } from "../../types/gen/LibProgressConfirmReq";
import type { OpId } from "../../types/gen/OpId";
import type { ProgressRow } from "../../types/gen/ProgressRow";
import { surelyUnwritten, type MovePort } from "./live-moves";
import type { StageCommand, StageUndoResult } from "./stages";
import type { SavedRevision, StructureChapter } from "./structure";

// Các bản mà màn cần nhắc tới: bản cũ đang mang nhãn trước, bản lưu mới nhất ở cuối.
export function stageFields(
  row: ChapterStages | undefined,
): Pick<StructureChapter, "revisions" | "progress"> {
  if (!row) return { revisions: [], progress: [] };
  const latest = row.latest_revision_id;
  const revisions: SavedRevision[] =
    latest === null
      ? []
      : [
          ...row.stages.flatMap(({ revision_id, revision_saved_utc_ms }) =>
            revision_id === null || revision_id === latest
              ? []
              : [{ revision_id, saved_utc_ms: revision_saved_utc_ms }],
          ),
          { revision_id: latest, saved_utc_ms: row.latest_saved_utc_ms },
        ];
  return { revisions, progress: row.stages };
}

export interface StagePort extends Pick<MovePort, "read" | "show" | "refresh"> {
  confirmStage(req: LibProgressConfirmReq): Promise<unknown>;
  undoStage(progressId: string): Promise<unknown>;
}

export function stageSession(port: StagePort, context_id: ContextId) {
  // Mốc đang có hiệu lực theo kho; đưa luôn lên màn.
  async function marksOf(id: ChapterId): Promise<ProgressRow[]> {
    const now = await port.read();
    port.show(now);
    if (now.stages === null) throw now.stages_error;
    return (
      now.stages.chapters.find((item) => item.chapter_id === id)?.stages ?? []
    );
  }

  const holds = (rows: readonly ProgressRow[], progressId: string) =>
    rows.some((row) => row.progress_id === progressId);

  async function confirm(
    id: ChapterId,
    language_tag: string,
    command: StageCommand & { kind: "confirm" },
  ): Promise<void> {
    const { progress_id, stage_code, doc_id, revision_id } = command;
    try {
      await port.confirmStage({
        op_id: progress_id as OpId,
        context_id,
        chapter_id: id,
        language_tag,
        stage_code,
        ...(doc_id && revision_id ? { doc_id, revision_id } : {}),
      });
    } catch (error) {
      if (surelyUnwritten(error)) {
        await port.refresh();
        throw error;
      }
      // Hết hạn chờ mà lõi đã ghi thì lượt này vẫn là thành công.
      const rows = await marksOf(id).catch(() => []);
      if (!holds(rows, progress_id)) throw error;
      return;
    }
    await port.refresh();
  }

  async function undo(
    before: StructureChapter,
    progressId: string,
  ): Promise<StageUndoResult> {
    try {
      await port.undoStage(progressId);
    } catch (error) {
      const rows = await marksOf(before.chapter_id).catch(() => null);
      if (rows === null || holds(rows, progressId)) throw error;
      // Mốc không còn hiệu lực: hoặc lượt trước đã hoàn tác xong, hoặc có lần xác nhận mới hơn.
      const restored =
        rows.length === before.progress.length &&
        before.progress.every((row) => holds(rows, row.progress_id));
      if (restored) return "done";
      if (isAppError(error) && error.code === "conflict.state")
        return "outdated";
      throw error;
    }
    await port.refresh();
    return "done";
  }

  return { confirm, undo };
}
