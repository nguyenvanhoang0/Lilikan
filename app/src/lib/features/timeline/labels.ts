// Chữ có tham số của tab Timeline (phiếu P-B70).
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { foldVi } from "../../text/fold-vi";
import { shownName } from "../../text/scene-label";
import {
  arcMembers,
  numberSpan,
  type Board,
  type BoardChapter,
} from "./timeline";

export { shownName };

export function errorText(error: unknown): string {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}

export function chapterLabel({ chapter_no, title }: BoardChapter): string {
  return chapter_no === null
    ? title
    : t("timeline.chapter", { chapter: chapter_no, title });
}

// Tìm Arc theo tên, không phân biệt hoa thường và dấu.
export function matchesQuery(title: string, query: string): boolean {
  return foldVi(title).includes(foldVi(query.trim()));
}

// Dòng phụ của một Arc: dãy hoặc số Chương, số cảnh, rồi Quyển. `volumeId` thu về phần thuộc Quyển đang lọc.
export function arcSummary(
  board: Board,
  arcId: string,
  volumeId: string | null,
): string {
  const { chapters, scenes } = arcMembers(board, arcId, volumeId);
  if (chapters.length + scenes.length === 0) {
    return t(
      board.timeline.kind === "story"
        ? "timeline.arc.no_members"
        : "timeline.arc.no_members_here",
    );
  }
  const parts: string[] = [];
  const span = numberSpan(board, chapters);
  if (span && span.first === span.last) {
    parts.push(t("timeline.arc.one_chapter", { chapter: span.first }));
  } else if (span) {
    parts.push(t("timeline.arc.span", { ...span }));
  } else if (chapters.length > 0) {
    parts.push(t("timeline.arc.chapters", { count: chapters.length }));
  }
  if (scenes.length > 0) {
    parts.push(t("timeline.arc.scenes", { count: scenes.length }));
  }
  const shown = new Set<unknown>([...chapters, ...scenes]);
  const crossed = new Set(
    board.chapters
      .filter(
        (chapter) =>
          shown.has(chapter) || chapter.scenes.some((s) => shown.has(s)),
      )
      .map(({ volume_id }) => volume_id),
  );
  const volumes = board.volumes.filter(
    ({ volume_id, planned_scenes }) =>
      crossed.has(volume_id) || planned_scenes.some((s) => shown.has(s)),
  );
  if (volumes.length === 1) parts.push(volumes[0].title);
  if (volumes.length > 1) {
    parts.push(t("timeline.arc.across", { count: volumes.length }));
  }
  return parts.join(" · ");
}
