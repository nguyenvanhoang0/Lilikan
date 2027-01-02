// Ctrl+Z của trang Truyện, trang Quyển và Thư viện (phiếu P-F74). Tách khỏi `App.svelte` vì tệp đó đã quá lớn.
import {
  draftName,
  type DraftMoved,
  type DraftPromoted,
  type DraftRef,
} from "../lib/features/library/draft-moves";
import type { LibraryAdapter } from "../lib/features/library/library-adapter";
import { noUndoText } from "../lib/features/library/new-chapter";
import { t } from "../lib/i18n/translate";
import {
  blockUndo,
  isUndoKey,
  undoLast,
  whileWriting,
  type TurnHome,
  type UndoPlace,
} from "../lib/shell/structure-undo";
import type { Route } from "./router";

// `null`: trang này không có Ctrl+Z của cấu trúc. Tab khác của trang Truyện, và Wiki, Ý tưởng của Thư viện, có luật
// riêng.
function undoPlaceOf(route: Route): UndoPlace | null {
  switch (route.page) {
    case "library":
      return "library";
    case "feature":
      return route.id === "archive" ? "library" : null;
    case "story":
      return route.tab === undefined ? route.storyId : null;
    case "volume":
      return route.storyId;
    default:
      return null;
  }
}

// `true` khi phím là của trang đang đứng. Giữ phím chỉ tính một lần.
export function pageUndoKey(event: KeyboardEvent, route: Route): boolean {
  const place = undoPlaceOf(route);
  if (place === null || !isUndoKey(event)) return false;
  event.preventDefault();
  if (!event.repeat) void undoLast(place);
  return true;
}

// Ba lượt chưa có lệnh hoàn tác: để dấu chặn, Ctrl+Z nói rõ thay vì hoàn tác lượt trước đó.
export function draftCreated(home: TurnHome): void {
  blockUndo(home, t("library.draft.no_undo"));
}

export function draftMoved({ story_id, title }: DraftMoved, at: Route): void {
  blockUndo(
    { story: story_id, inLibrary: at.page === "library" },
    t("library.move.no_undo", { draft: draftName(title) }),
  );
}

// Hộp mở được cả từ Soạn thảo, nơi vỏ không biết Truyện của bản thảo, nên hỏi lõi Chương vừa tạo thuộc Truyện nào.
export async function draftPromoted(
  library: Pick<LibraryAdapter, "findDoc">,
  { target }: DraftRef,
  { number }: DraftPromoted,
): Promise<void> {
  const place = await whileWriting(library.findDoc(target)).catch(() => null);
  if (place?.story_id)
    blockUndo({ story: place.story_id, inLibrary: false }, noUndoText(number));
}
