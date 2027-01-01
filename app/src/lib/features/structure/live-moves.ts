// Dời Chương trên kho thật (phiếu P-E02): đọc lại ngay trước khi ghi, gửi lại cùng `op_id` khi chưa biết kết quả
// (MHT-06), và chỉ hoàn tác khi Chương còn ở đúng chỗ vừa dời tới.
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { Chapter } from "../../types/gen/Chapter";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { LibChapterStagesGetRes } from "../../types/gen/LibChapterStagesGetRes";
import type { LibStoryGetRes } from "../../types/gen/LibStoryGetRes";
import type { LibVolumeCreateRes } from "../../types/gen/LibVolumeCreateRes";
import type { OpId } from "../../types/gen/OpId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { MoveOutcome, MoveRequest, UndoResult } from "./structure";

export interface StoryRead {
  readonly story: LibStoryGetRes;
  // Mọi Chương của Truyện theo thứ tự kể.
  readonly chapters: Chapter[];
  // Dấu thứ tự kể đọc cùng lượt; đổi đúng khi vị trí kể đổi.
  readonly stamp: string | null;
  // Trống khi chưa đọc được, kèm lỗi (phiếu P-E11).
  readonly stages: LibChapterStagesGetRes | null;
  readonly first_chapter_no: number;
  readonly stages_error: unknown;
}

// `before_chapter_id`: Chương đứng ngay sau, `null` là cuối Truyện.
export interface ChapterSpot {
  readonly volume_id: VolumeId | null;
  readonly before_chapter_id: ChapterId | null;
}

export interface MovePort {
  // Đọc lại mà chưa đưa lên màn.
  read(): Promise<StoryRead>;
  show(read: StoryRead): void;
  // Đọc lại rồi đưa lên màn; lỗi đọc do trang hiện, không ném ra.
  refresh(): Promise<void>;
  moveChapter(opId: OpId, id: ChapterId, to: ChapterSpot): Promise<unknown>;
  createVolume(opId: OpId): Promise<LibVolumeCreateRes>;
  // `false`: Quyển đã có nội dung nên không xóa.
  deleteEmptyVolume(opId: OpId, id: VolumeId): Promise<boolean>;
}

export type Placed = Pick<Chapter, "chapter_id" | "volume_id">;

export function samePlaces(
  left: readonly Placed[],
  right: readonly Placed[],
): boolean {
  return (
    left.length === right.length &&
    left.every(
      (item, index) =>
        item.chapter_id === right[index]?.chapter_id &&
        item.volume_id === right[index].volume_id,
    )
  );
}

function spotOf(
  chapters: readonly Placed[],
  id: ChapterId,
): ChapterSpot | null {
  const index = chapters.findIndex((item) => item.chapter_id === id);
  const chapter = chapters[index];
  return chapter
    ? {
        volume_id: chapter.volume_id,
        before_chapter_id: chapters[index + 1]?.chapter_id ?? null,
      }
    : null;
}

const sameSpot = (left: ChapterSpot | null, right: ChapterSpot): boolean =>
  left?.volume_id === right.volume_id &&
  left.before_chapter_id === right.before_chapter_id;

// Lõi từ chối trước khi ghi. Lỗi khác, kể cả hết hạn chờ, thì chưa biết đã ghi hay chưa.
export const surelyUnwritten = (error: unknown): boolean =>
  isAppError(error) &&
  !error.retry &&
  /^(?:input|notfound|conflict)\./u.test(error.code);

interface CreatedVolume {
  readonly id: VolumeId;
  // Lõi mở lại Quyển trống có sẵn thì không phải của lượt này, không được xóa.
  readonly owned: boolean;
  readonly deleteOp: OpId;
}

// Một hộp đang mở. `seen`: các Chương tác giả đang xem lúc gọi.
export function moveSession(port: MovePort) {
  let createOp: OpId | null = null;
  let created: CreatedVolume | null = null;
  // Lượt dời chưa rõ kết quả; bấm lại cùng đích thì gửi lại cùng `op_id`.
  let pending: { id: ChapterId; to: ChapterSpot; opId: OpId } | null = null;

  async function submit(
    request: MoveRequest,
    seen: readonly Placed[],
  ): Promise<MoveOutcome> {
    const [move] = request.moves;
    const origin = move && spotOf(seen, move.chapter_id);
    if (!move || !origin) return { kind: "stale" };
    const { chapter_id, before_chapter_id } = move;

    const now = await port.read();
    if (!now.story.volumes.some((item) => item.volume_id === created?.id))
      created = null;
    const landed =
      pending?.id === chapter_id &&
      sameSpot(spotOf(now.chapters, chapter_id), pending.to) &&
      pending.to.before_chapter_id === before_chapter_id &&
      pending.to.volume_id ===
        (request.volume === "new" ? created?.id : request.volume);
    if (!landed && !samePlaces(now.chapters, seen)) {
      port.show(now);
      return { kind: "stale" };
    }

    let volume_id: VolumeId | null;
    if (request.volume === "new") {
      if (!created) {
        createOp ??= newOpId();
        const made = await port.createVolume(createOp);
        createOp = null;
        created = {
          id: made.volume_id,
          owned: !made.reused,
          deleteOp: newOpId(),
        };
      }
      volume_id = created.id;
    } else volume_id = request.volume;

    const to = { volume_id, before_chapter_id };
    if (pending?.id !== chapter_id || !sameSpot(pending.to, to))
      pending = { id: chapter_id, to, opId: newOpId() };
    // Quyển do hộp này tạo, kể cả khi sau đó tác giả chọn nó như một Quyển có sẵn.
    const own = created?.owned && created.id === volume_id ? created : null;
    try {
      await port.moveChapter(pending.opId, chapter_id, to);
    } catch (error) {
      if (!surelyUnwritten(error))
        return { kind: "failed", error, volume_left: false };
      pending = null;
      const removed =
        own === null ||
        (await port.deleteEmptyVolume(own.deleteOp, own.id).catch(() => false));
      if (own && removed) created = null;
      return { kind: "failed", error, volume_left: !removed };
    }
    pending = null;
    // Dời thành công vào chính Quyển vừa tạo thì không còn Quyển trống cần kiểm khi đóng.
    if (own) created = null;
    await port.refresh();
    return {
      kind: "done",
      undo: undoMove(port, chapter_id, origin, to, own),
      ...(request.volume === "new" && own === null && volume_id !== null
        ? { reused_volume_id: volume_id }
        : {}),
    };
  }

  async function move(
    request: MoveRequest,
    seen: readonly Placed[],
  ): Promise<MoveOutcome> {
    const outcome = await submit(request, seen).catch(
      (error: unknown): MoveOutcome => ({
        kind: "failed",
        error,
        volume_left: false,
      }),
    );
    return outcome.kind === "done"
      ? outcome
      : { ...outcome, new_volume_id: madeVolume() };
  }

  // n2_library/volume.rs: Quyển tạo mới có ID bằng op_id, nên mất phản hồi vẫn tra được trong kho.
  const madeVolume = (): VolumeId | null =>
    created?.id ?? (createOp as string | null as VolumeId | null);

  async function close(failed: boolean): Promise<VolumeId | null> {
    // n2_library/volume.rs: Quyển tạo mới có ID bằng op_id. Khi mất phản hồi,
    // chỉ dùng mã này để tra kho, không gửi lại lệnh tạo lúc đóng.
    const candidate: string | null = created?.owned ? created.id : createOp;
    if (candidate === null) {
      if (failed) await port.refresh();
      return null;
    }
    // Hết hạn chờ không chứng minh lượt dời chưa ghi. Chỉ báo theo kho, không thử xóa lúc đóng.
    const latest = await port.read().catch(() => null);
    if (!latest) {
      await port.refresh();
      return null;
    }
    port.show(latest);
    const id = latest.story.volumes.find(
      (item) => item.volume_id === candidate,
    )?.volume_id;
    return id !== undefined &&
      !latest.chapters.some((item) => item.volume_id === id)
      ? id
      : null;
  }

  return { submit: move, close };
}

function undoMove(
  port: MovePort,
  id: ChapterId,
  from: ChapterSpot,
  to: ChapterSpot,
  created: CreatedVolume | null,
): () => Promise<UndoResult> {
  const opId = newOpId();
  let sent = false;

  async function run(): Promise<UndoResult> {
    const { story, chapters } = await port.read();
    const spot = spotOf(chapters, id);
    // Lượt trước hết hạn chờ nhưng lõi đã trả Chương về.
    if (!sent || !sameSpot(spot, from)) {
      const anchored =
        (from.before_chapter_id === null ||
          chapters.some(
            (item) => item.chapter_id === from.before_chapter_id,
          )) &&
        (from.volume_id === null ||
          story.volumes.some((item) => item.volume_id === from.volume_id));
      if (!sameSpot(spot, to) || !anchored) return "outdated";
      sent = true;
      await port.moveChapter(opId, id, from);
    }
    if (!created) return "done";
    // Chương đã về chỗ cũ, nên Quyển không xóa được chỉ là còn lại, không phải hoàn tác hỏng.
    const removed = await port
      .deleteEmptyVolume(created.deleteOp, created.id)
      .catch(() => false);
    return removed ? "volume_removed" : "volume_kept";
  }

  return async () => {
    try {
      return await run();
    } finally {
      await port.refresh();
    }
  };
}
