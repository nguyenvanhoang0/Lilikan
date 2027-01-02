// Câu và lối đi khi chưa khôi phục được vì công cụ đang tắt (phiếu P-F97).
import { t } from "../../i18n/translate";
import type { ItemKind } from "./archive";
import type { ToolOff } from "./vault-list";

export interface OffPlace extends ToolOff {
  // Truyện đang bật, chỉ Quyển của mục là tắt.
  readonly in_volume?: boolean;
}

export function offText(
  kind: ItemKind,
  { story_id, in_volume = false }: OffPlace,
): string {
  const tool = t(`archive.list.tool.${kind}`);
  if (in_volume) return t("archive.row.off_volume", { tool });
  return t(
    story_id === null ? "archive.row.off_library" : "archive.row.off_story",
    { tool },
  );
}

// Trang Bộ công cụ ở đúng phạm vi và đúng dòng của công cụ.
export const toolsetParams = ({ story_id, module }: ToolOff): URLSearchParams =>
  new URLSearchParams({
    ...(story_id === null ? { scope: "new-story" } : { story: story_id }),
    focus: module,
  });

export const toolsetHref = (off: ToolOff): string =>
  `#/p/toolset?${toolsetParams(off)}`;
