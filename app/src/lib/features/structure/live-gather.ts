// Gom Chương vào Quyển trên kho thật (phiếu P-E11): một lượt ghi kèm dấu của danh sách đang xem, gửi lại nguyên lượt
// khi chưa biết kết quả (MHT-06), và hoàn tác bằng một lệnh của lõi.
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { LibChaptersMoveRes } from "../../types/gen/LibChaptersMoveRes";
import type { MoveVolume } from "../../types/gen/MoveVolume";
import type { OpId } from "../../types/gen/OpId";
import { surelyUnwritten, type MovePort } from "./live-moves";
import type { MoveOutcome, MoveRequest, UndoResult } from "./structure";

export interface GatherBatch {
  readonly op_id: OpId;
  readonly stamp: string;
  readonly volume: MoveVolume;
  readonly moves: MoveRequest["moves"];
}

export interface GatherPort extends Pick<
  MovePort,
  "read" | "show" | "refresh"
> {
  moveChapters(batch: GatherBatch): Promise<LibChaptersMoveRes>;
  undoMoveChapters(opId: OpId, moveOpId: OpId): Promise<unknown>;
}

// Một hộp Gom đang mở. `stamp`: dấu của danh sách mà hộp đang cho xem.
export function gatherSession(port: GatherPort) {
  // Lượt chưa rõ kết quả. Cùng nội dung thì gửi lại cả dấu cũ: lõi nhận ra lượt gửi lại trước khi so dấu.
  let unsure: { batch: GatherBatch; content: string } | null = null;

  async function send(
    request: MoveRequest,
    stamp: string,
  ): Promise<MoveOutcome> {
    const volume: MoveVolume =
      request.volume === "new"
        ? { kind: "new" }
        : request.volume === null
          ? { kind: "none" }
          : { kind: "existing", volume_id: request.volume };
    const content = JSON.stringify([volume, request.moves]);
    if (unsure && unsure.content !== content) {
      // Đổi lựa chọn: phải biết lượt trước đã ghi chưa rồi mới gửi lượt khác.
      const now = await port.read();
      unsure = null;
      if (now.stamp !== stamp) {
        port.show(now);
        return { kind: "stale" };
      }
    }
    const batch = unsure?.batch ?? {
      op_id: newOpId(),
      stamp,
      volume,
      moves: request.moves,
    };
    let moved: LibChaptersMoveRes;
    try {
      moved = await port.moveChapters(batch);
    } catch (error) {
      if (!surelyUnwritten(error)) {
        unsure = { batch, content };
        throw error;
      }
      unsure = null;
      if (!isAppError(error) || error.code !== "conflict.stale") throw error;
      port.show(await port.read());
      return { kind: "stale" };
    }
    unsure = null;
    await port.refresh();
    const { volume_id, volume_created } = moved;
    return {
      kind: "done",
      undo: undoGather(port, batch.op_id, volume_created ? volume_id : null),
      ...(volume.kind === "new" && !volume_created && volume_id !== null
        ? { reused_volume_id: volume_id }
        : {}),
    };
  }

  return async (request: MoveRequest, stamp: string): Promise<MoveOutcome> => {
    try {
      return await send(request, stamp);
    } catch (error) {
      return { kind: "failed", error, volume_left: false };
    }
  };
}

function undoGather(
  port: GatherPort,
  moveOpId: OpId,
  created: LibChaptersMoveRes["volume_id"],
): () => Promise<UndoResult> {
  const opId = newOpId();
  return async () => {
    try {
      await port.undoMoveChapters(opId, moveOpId);
      if (created === null) return "done";
      // Lệnh không trả Quyển còn hay mất. Không đọc được thì không nói gì về Quyển.
      const now = await port.read().catch(() => null);
      if (now === null) return "done";
      return now.story.volumes.some((item) => item.volume_id === created)
        ? "volume_kept"
        : "volume_removed";
    } catch (error) {
      if (isAppError(error) && error.code === "conflict.state")
        return "outdated";
      throw error;
    } finally {
      await port.refresh();
    }
  };
}
