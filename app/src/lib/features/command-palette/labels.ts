// Chữ của từng dòng kết quả (phiếu P-B83; bản thử A24 mục 1).
import { t } from "../../i18n/translate";
import type { PaletteCommand } from "./commands";
import type {
  ChapterItem,
  DocItem,
  LabeledCommand,
  PaletteRow,
} from "./palette";

export function labelCommand(command: PaletteCommand): LabeledCommand {
  const { labelKey, viewTitleKey, menuKey } = command;
  return {
    kind: "command",
    command,
    label: t(labelKey, viewTitleKey ? { view: t(viewTitleKey) } : {}),
    menu: t(menuKey),
  };
}

export function chapterLabel({ chapter_no, title }: ChapterItem): string {
  return chapter_no === null
    ? title
    : t("command_palette.row.chapter", { number: chapter_no, title });
}

export const targetLabel = (target: ChapterItem | DocItem): string =>
  target.kind === "chapter" ? chapterLabel(target) : target.title;

export interface RowText {
  title: string;
  detail: string;
  shortcut?: string;
}

export function rowText(row: PaletteRow): RowText {
  switch (row.kind) {
    case "command":
      return {
        title: row.label,
        detail: row.menu,
        shortcut: row.command.shortcut,
      };
    case "chapter":
      return { title: chapterLabel(row), detail: row.volume_title };
    case "doc":
      return { title: row.title, detail: t("command_palette.row.doc") };
    case "profile":
      return {
        title: row.title,
        detail: t("command_palette.row.profile", { type: row.type_name }),
      };
    case "tag":
      return {
        title: `#${row.title}`,
        detail: t("command_palette.row.tag", { count: row.profile_count }),
      };
    case "resume":
      return {
        title: t("command_palette.row.resume", {
          target: targetLabel(row.target),
        }),
        detail: t("command_palette.row.resume_place"),
        shortcut: "Enter",
      };
  }
}
