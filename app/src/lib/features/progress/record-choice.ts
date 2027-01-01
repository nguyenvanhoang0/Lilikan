// Bản để chọn khi ghi lần đăng (phiếu P-F57): các mốc đã lưu kèm giờ, bản đã xác nhận sẵn sàng, và mốc hợp với ngày
// đăng. Không giữ trạng thái và không có chữ giao diện.
import type { ProgressChapter, ProgressData } from "./progress";

export interface RecordChoice {
  readonly revision_id: string;
  readonly version_no: number;
  // `null` khi lượt đọc không có giờ lưu của bản này.
  readonly saved_utc_ms: number | null;
  readonly confirmed: boolean;
}

// Giá trị của «Chưa rõ bản» trong ô chọn; mã bản không bao giờ trống.
export const UNKNOWN_REVISION = "";

// Bản đã xác nhận cho nơi đăng này đứng trước nếu không có giờ, còn lại mới nhất trước.
export function recordChoices(
  data: ProgressData,
  chapter: ProgressChapter,
  targetId: string,
): RecordChoice[] {
  const ready = data.readiness.find(
    (item) =>
      item.chapter_id === chapter.chapter_id && item.target_id === targetId,
  );
  const confirmed = ready?.revision_id;
  const saves = chapter.saves?.length
    ? chapter.saves
    : chapter.revisions
        .filter((item) => item.pickable !== false)
        .toReversed()
        .map((item) => ({ ...item, saved_utc_ms: null }));
  const choices = saves.map(
    ({ revision_id, version_no, saved_utc_ms }): RecordChoice => ({
      revision_id,
      version_no,
      saved_utc_ms,
      confirmed: revision_id === confirmed,
    }),
  );
  if (!ready || !confirmed || choices.some((item) => item.confirmed))
    return choices;
  const version = chapter.revisions.find(
    (item) => item.revision_id === confirmed,
  );
  if (!version) return choices;
  const saved_utc_ms =
    data.chapter_targets?.find(
      (item) =>
        item.chapter_id === chapter.chapter_id && item.target_id === targetId,
    )?.ready_saved_utc_ms ?? null;
  const older =
    saved_utc_ms === null
      ? 0
      : choices.findIndex((item) => (item.saved_utc_ms ?? 0) <= saved_utc_ms);
  return choices.toSpliced(older < 0 ? choices.length : older, 0, {
    revision_id: confirmed,
    version_no: version.version_no,
    saved_utc_ms,
    confirmed: true,
  });
}

// Hết ngày đăng theo múi giờ của máy.
export function dayEnd(ms: number): number {
  const date = new Date(ms);
  return new Date(
    date.getFullYear(),
    date.getMonth(),
    date.getDate() + 1,
  ).getTime();
}

export const savedAfter = (choice: RecordChoice, publishedMs: number) =>
  choice.saved_utc_ms !== null && choice.saved_utc_ms >= dayEnd(publishedMs);

// Bản chọn sẵn: bản đã xác nhận, rồi mốc gần nhất trước hết ngày đăng. Không bản nào hợp ngày thì `null`.
export function suggestedChoice(
  choices: readonly RecordChoice[],
  publishedMs: number,
): RecordChoice | null {
  const fitting = choices.filter((item) => !savedAfter(item, publishedMs));
  return fitting.find((item) => item.confirmed) ?? fitting[0] ?? null;
}
