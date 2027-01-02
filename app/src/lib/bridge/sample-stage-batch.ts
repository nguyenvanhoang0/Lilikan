// Đặt nhãn nhiều Chương một lượt và hai cờ «đã sửa» của bộ lệnh mẫu (phiếu P-G61), theo cùng luật với
// `progress_batch.rs` và `edited.rs` của lõi.
import type { ChapterId } from "../types/gen/ChapterId";
import type { ChapterTarget } from "../types/gen/ChapterTarget";
import type { EditedSince } from "../types/gen/EditedSince";
import type { FieldError } from "../types/gen/FieldError";
import type { LibProgressConfirmManyReq } from "../types/gen/LibProgressConfirmManyReq";
import { PARAMS } from "../types/gen/params";
import type { ProgressBlockedChapter } from "../types/gen/ProgressBlockedChapter";
import type { PubStoryProgressGetRes } from "../types/gen/PubStoryProgressGetRes";
import { undoMark, type SampleMark } from "./sample-structure";

const WRITING_STAGES = ["planned", "writing", "draft_done", "edited"];

export interface BatchChapter {
  title: string;
  archived: boolean;
  written: boolean;
}

// Trường sai của yêu cầu, `null` khi đúng hợp đồng.
export function wrongBatchField(
  req: Pick<LibProgressConfirmManyReq, "chapter_ids" | "stage_code">,
): string | null {
  if (!WRITING_STAGES.includes(req.stage_code)) return "stage_code";
  const { length } = req.chapter_ids;
  return length === 0 ||
    length > PARAMS.thu_vien.nhan_chuong_moi_luot ||
    new Set(req.chapter_ids).size !== length
    ? "chapter_ids"
    : null;
}

export function blockedChapters(
  req: Pick<LibProgressConfirmManyReq, "chapter_ids" | "stage_code">,
  find: (id: ChapterId) => BatchChapter | undefined,
): ProgressBlockedChapter[] {
  const needsText = ["draft_done", "edited"].includes(req.stage_code);
  return req.chapter_ids.flatMap((chapter_id) => {
    const chapter = find(chapter_id);
    if (!chapter) return [{ chapter_id, reason: "missing" }];
    const { title } = chapter;
    if (chapter.archived) return [{ chapter_id, title, reason: "archived" }];
    return needsText && !chapter.written
      ? [{ chapter_id, title, reason: "empty" }]
      : [];
  });
}

// Chương có nhãn đặt sau lượt còn hiệu lực. Nhãn của lượt đã hết hiệu lực thì chỉ tính khi nó bị nhãn cùng mức thay,
// không tính khi đã hoàn tác riêng.
export function newerStages(
  marks: readonly SampleMark[],
  batch: readonly SampleMark[],
): FieldError[] {
  return batch
    .filter((mark) => {
      const others = marks.filter(
        (later) => later !== mark && later.chapter_id === mark.chapter_id,
      );
      const replaced = others.some(
        (later) =>
          later.stage_code === mark.stage_code &&
          later.confirmed_utc_ms === mark.revoked_utc_ms,
      );
      return (
        (mark.revoked_utc_ms === null || replaced) &&
        others.some(
          (later) =>
            later.revoked_utc_ms === null &&
            WRITING_STAGES.includes(later.stage_code) &&
            later.confirmed_utc_ms > mark.confirmed_utc_ms,
        )
      );
    })
    .map((mark) => ({ field: mark.chapter_id, reason_key: "newer_stage" }));
}

export function undoBatch(
  marks: SampleMark[],
  batch: readonly SampleMark[],
): void {
  for (const mark of batch)
    if (mark.revoked_utc_ms === null) undoMark(marks, mark.progress_id);
}

// `compare` so bản đang viết của Chương với một bản đã lưu theo nội dung, không biết bản đó thì `unknown`.
export type ReadySave = Pick<
  ChapterTarget,
  "ready_saved_utc_ms" | "ready_version_no" | "ready_version_label"
>;

export function chapterTargets(
  page: Pick<
    PubStoryProgressGetRes,
    "records" | "readiness" | "targets" | "untargeted"
  >,
  chapterIds: readonly ChapterId[],
  compare: (chapterId: ChapterId, revisionId: string) => EditedSince,
  // Bản đã xác nhận sẵn sàng; không còn trong sổ thì thiếu cả ba trường, như lõi.
  savedOf: (chapterId: ChapterId, revisionId: string) => ReadySave | undefined,
): ChapterTarget[] {
  return chapterIds.flatMap((chapter_id) => {
    const own = <T extends { chapter_id: ChapterId }>(rows: readonly T[]) =>
      rows.filter((row) => row.chapter_id === chapter_id);
    const edited = (row?: { revision_id: string | null }): EditedSince => {
      if (!row) return "no";
      return row.revision_id === null
        ? "unknown"
        : compare(chapter_id, row.revision_id);
    };
    const marks = own(page.untargeted);
    const pairs = [
      ...page.targets.map(({ target_id }) => {
        const last = own(page.records).findLast(
          (row) => row.target_id === target_id,
        );
        return {
          target_id,
          published: last?.record_kind === "unpublish" ? undefined : last,
          ready: own(page.readiness).find((row) => row.target_id === target_id),
        };
      }),
      {
        target_id: null,
        published: marks.find((row) => row.stage === "published"),
        ready: marks.find((row) => row.stage === "ready"),
      },
    ];
    return pairs
      .filter((pair) => pair.published ?? pair.ready)
      .map(({ target_id, published, ready }) => ({
        chapter_id,
        target_id,
        edited_after_published: edited(published),
        edited_after_ready: edited(ready),
        ...(ready?.revision_id ? savedOf(chapter_id, ready.revision_id) : {}),
      }));
  });
}
