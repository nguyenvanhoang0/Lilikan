// Câu báo và câu xem trước của bộ danh sách (phiếu P-B78).
import { t } from "../../i18n/translate";
import {
  LIST_CODES,
  type ListChange,
  type ListCode,
  type ListItemView,
} from "./lists";

export function listName(list: ListCode): string {
  return t(`settings_writing.list.${list}`);
}

export const listOptions = LIST_CODES.map((value) => ({
  value,
  label: listName(value),
}));

// «12 hồ sơ» hoặc «18 cảnh».
export function useCount(list: ListCode, count: number): string {
  return t(`settings_writing.uses.${list === "scene" ? "scene" : "profile"}`, {
    count,
  });
}

// Câu báo sau khi thay đổi đã vào, đọc tên từ danh sách trước khi đổi.
export function changeMessage(
  items: readonly ListItemView[],
  list: ListCode,
  change: ListChange,
): string {
  const find = (id: string | null) => items.find((item) => item.id === id);
  switch (change.kind) {
    case "add":
      return t(
        change.keptBoth
          ? "settings_writing.done.added_both"
          : "settings_writing.done.added",
        { name: change.name },
      );
    case "edit":
      return t(
        change.keptBoth
          ? "settings_writing.done.edited_both"
          : "settings_writing.done.edited",
        { name: change.name },
      );
    case "merge": {
      const source = find(change.id);
      const target = find(change.target);
      const name = target?.name ?? "";
      const shown = target?.hidden ? "_shown" : "";
      return source
        ? t(`settings_writing.done.merged${shown}`, {
            from: source.name,
            name,
            uses: useCount(list, source.usedBy.length),
          })
        : t(`settings_writing.done.merged_new${shown}`, { name });
    }
    case "hide":
    case "show":
      return t(
        change.kind === "hide"
          ? "settings_writing.done.hidden"
          : "settings_writing.done.shown",
        { name: find(change.id)?.name ?? "" },
      );
  }
}
