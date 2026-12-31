// Chữ có tham số của tab Timeline (phiếu P-B70).
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { foldVi } from "../../text/fold-vi";
import type { TlNarrativeChapter } from "../../types/gen/TlNarrativeChapter";
import type { TlNarrativeScene } from "../../types/gen/TlNarrativeScene";
import {
  arcMembers,
  numberSpan,
  type Board,
  type BoardChapter,
} from "./timeline";

// Tên trống của cảnh và Arc ghi nhãn như Thư viện; hộp sửa vẫn mở với tên trống.
export function shownName(title: string): string {
  return title.trim() ? title : t("library.move.untitled");
}

export function errorText(error: unknown): string {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}

// Dời cảnh bị từ chối vì cảnh mốc đã đi nơi khác hoặc hết khe chèn (phiếu P-F27).
export function moveError(error: unknown): string {
  return isAppError(error) &&
    ["input.invalid", "conflict.state"].includes(error.code)
    ? t("timeline.toast.move_stale")
    : errorText(error);
}

export function chapterLabel({ chapter_no, title }: BoardChapter): string {
  return chapter_no === null
    ? title
    : t("timeline.chapter", { chapter: chapter_no, title });
}

// Loại Chương có dãy số riêng: «1.1» của nó trùng số với Chương chính.
const SIDE_STORY = "side";

// Tên cảnh đã có bản văn, kèm số trong Chương: «12.1 · Gặp ông lái đò». Ngoại truyện ghi rõ loại; Chương không có số
// thì ghi tên Chương, vì riêng thứ tự cảnh không nói cảnh ở đâu.
export function writtenSceneLabel(
  chapter: Pick<TlNarrativeChapter, "kind_id" | "number" | "title">,
  { number, title }: Pick<TlNarrativeScene, "number" | "title">,
): string {
  const name = shownName(title);
  if (chapter.number === null)
    return t("timeline.scene.numbered_in", {
      chapter: chapter.title || t("library.chapter.untitled"),
      number,
      name,
    });
  return t(
    chapter.kind_id === SIDE_STORY
      ? "timeline.scene.numbered_side"
      : "timeline.scene.numbered",
    { number, name },
  );
}

// Loại mặc định của danh mục `[tl_scene_type]`: không ghi ở dòng cảnh, để các loại khác nổi lên.
const DEFAULT_TYPE = "action";

// Tên loại ở dòng phụ của cảnh; rỗng khi không đặt loại, là loại mặc định hoặc loại không còn trong danh mục.
export function sceneTypeName(board: Board, typeCode: string | null): string {
  if (typeCode === DEFAULT_TYPE) return "";
  return (
    board.scene_types.find(({ type_code }) => type_code === typeCode)?.name ??
    ""
  );
}

// «9 Chương, 3 cảnh» ở hộp xóa Arc, bỏ phần bằng 0.
export function arcCount(board: Board, arcId: string): string {
  const { chapters, scenes } = arcMembers(board, arcId);
  return [
    ...(chapters.length > 0
      ? [t("timeline.arc.chapters", { count: chapters.length })]
      : []),
    ...(scenes.length > 0
      ? [t("timeline.arc.scenes", { count: scenes.length })]
      : []),
  ].join(", ");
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
