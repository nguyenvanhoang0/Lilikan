// Nhãn Chương: chọn, áp và hoàn tác qua mốc tiến độ của lõi (phiếu P-B79).
import type { DocId } from "../../types/gen/DocId";
import type { ProgressRow } from "../../types/gen/ProgressRow";
import type { SavedRevision, StructureChapter } from "./structure";

// Mã theo `confirm_progress` của lõi, theo thứ tự hiện trong menu.
export const STAGES = [
  "planned",
  "writing",
  "draft_done",
  "edited",
  "ready",
  "published",
] as const;

export type Stage = (typeof STAGES)[number];

// Hai nhãn này không gắn vào bản nào; bốn nhãn còn lại cần bản đã lưu.
export function needsRevision(stage: Stage): boolean {
  return stage !== "planned" && stage !== "writing";
}

// Khi Đăng kỳ bật, hai nhãn này cần đích đăng nên chỉ đặt ở tab Tiến độ.
export function needsTarget(stage: Stage): boolean {
  return stage === "ready" || stage === "published";
}

// `outdated`: đã có lần xác nhận mới hơn nên không hoàn tác.
export type StageUndoResult = "done" | "outdated";

// `before`: Chương như lúc trước khi đặt nhãn.
export type StageUndo = (before: StructureChapter) => Promise<StageUndoResult>;

export type StageCommand =
  | {
      readonly kind: "confirm";
      // `op_id` của lượt xác nhận, cũng là ID của mốc.
      readonly progress_id: string;
      readonly stage_code: Stage;
      readonly doc_id?: DocId;
      readonly revision_id?: string;
    }
  | { readonly kind: "revoke"; readonly progress_id: string };

type Marked = Pick<StructureChapter, "progress" | "revisions" | "doc_id">;

// Nhãn đang hiện là mốc xác nhận gần nhất.
export function currentMark(chapter: Marked): ProgressRow | undefined {
  return chapter.progress.reduce<ProgressRow | undefined>(
    (latest, row) =>
      latest && latest.confirmed_utc_ms >= row.confirmed_utc_ms ? latest : row,
    undefined,
  );
}

// Chưa đặt nhãn: có chữ là «Đang viết», chưa có là «Dự kiến». Tiến độ theo cùng luật ở `chapterLabels`.
export function currentStage(chapter: Marked): Stage {
  const code = currentMark(chapter)?.stage_code;
  return (
    STAGES.find((stage) => stage === code) ??
    (chapter.revisions.length > 0 ? "writing" : "planned")
  );
}

export function isPublished(chapter: Marked): boolean {
  return chapter.progress.some((row) => row.stage_code === "published");
}

// Bản đang mang nhãn hiện tại, khi đó không phải bản lưu mới nhất.
export function outdatedRevision(chapter: Marked): SavedRevision | undefined {
  const marked = currentMark(chapter)?.revision_id;
  const revision = chapter.revisions.find(
    (item) => item.revision_id === marked,
  );
  return revision === chapter.revisions.at(-1) ? undefined : revision;
}

export function stageAllowed(
  chapter: Marked,
  stage: Stage,
  pubEnabled: boolean,
): boolean {
  if (needsTarget(stage) && pubEnabled) return false;
  return !needsRevision(stage) || chapter.revisions.length > 0;
}

// `null` khi Chương đã mang đúng nhãn này ở đúng bản mới nhất.
export function applyStage(
  chapter: Marked,
  stage: Stage,
  newId: () => string,
): StageCommand | null {
  const revision = needsRevision(stage) ? chapter.revisions.at(-1) : undefined;
  const mark = currentMark(chapter);
  if (
    mark?.stage_code === stage &&
    (revision === undefined || mark.revision_id === revision.revision_id)
  )
    return null;
  return {
    kind: "confirm",
    progress_id: newId(),
    stage_code: stage,
    ...(revision && chapter.doc_id !== null
      ? { doc_id: chapter.doc_id, revision_id: revision.revision_id }
      : {}),
  };
}

// Việc đưa nhãn về như trước. Xác nhận mới đã thay mốc cùng loại ở bản cũ, nên chỉ thu hồi thì mất luôn ngày
// xong nháp đầu tiên (P-M50): phải xác nhận lại bản cũ.
export function undoStage(
  before: Marked,
  applied: StageCommand & { kind: "confirm" },
  newId: () => string,
): StageCommand[] {
  const previous = before.progress.find(
    (row) => row.stage_code === applied.stage_code && row.revision_id !== null,
  );
  if (!previous) return [{ kind: "revoke", progress_id: applied.progress_id }];
  const mark = currentMark(before);
  // Nhãn trước đó thuộc loại khác thì xác nhận lại sau cùng để nó vẫn là nhãn đang hiện.
  const rows = mark && mark !== previous ? [previous, mark] : [previous];
  return rows.map((row) => ({
    kind: "confirm",
    progress_id: newId(),
    stage_code: row.stage_code as Stage,
    ...(row.doc_id !== null && row.revision_id !== null
      ? { doc_id: row.doc_id, revision_id: row.revision_id }
      : {}),
  }));
}
