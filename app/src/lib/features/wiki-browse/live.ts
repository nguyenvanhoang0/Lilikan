// Chiếu kết quả IPC lên các khối đọc của P-B65, không đưa dữ liệu mẫu vào màn thật.
import type { AppCommands } from "../../bridge/app-commands";
import { t } from "../../i18n/translate";
import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
import type { WikiProfileField } from "../../types/gen/WikiProfileField";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import type { WikiTypeEntry } from "../../types/gen/WikiTypeEntry";
import type {
  WikiProfileResult,
  WikiProfileRow,
  WikiSectionContent,
  WikiSectionEntry,
} from "./sample";
import { newState } from "./browse-state";

export const profileHref = (id: string) =>
  "#/p/wiki-profile?" + new URLSearchParams({ id }).toString();
export const typesOf = (types: WikiTypeEntry[]) =>
  types.map(({ code, name, hidden }) => ({ type_code: code, name, hidden }));
export function rowOf(item: WikiProfileListItem): WikiProfileRow {
  return {
    ...item,
    summary: item.summary ?? "",
    source: item.shared
      ? { kind: "shared" }
      : {
          kind: "story",
          title: item.story_title ?? t("wiki_browse.filter.source_story"),
        },
  };
}

export interface ListData {
  // Chỉ có khi mới đọc được một phần và cần cho phép thử lại.
  retryError?: unknown;
  rows: WikiProfileRow[];
  types: ReturnType<typeof typesOf>;
}
function memory(folder: string | null) {
  return { folder, view: newState(), data: null as ListData | null };
}
const sessions = new WeakMap<AppCommands, ReturnType<typeof memory>>();
export function session(commands: AppCommands) {
  const folder = commands.vaultFolder();
  let current = sessions.get(commands);
  if (!current || current.folder !== folder) {
    current = memory(folder);
    sessions.set(commands, current);
  }
  return current;
}

type Field = NonNullable<WikiSectionContent["fields"]>[number];
function fieldOf(field: WikiProfileField): Field[] {
  const { value, unit } = field;
  const name = field.name ?? field.code;
  if (field.hidden) return [];
  if (field.unreadable) return [{ name, value: t("wiki_browse.unreadable") }];
  if (!value) return [];
  switch (value.kind) {
    case "text":
      return [{ name, value: value.text }];
    case "date":
      return [{ name, value: value.date }];
    case "number":
      return [
        {
          name,
          value: unit
            ? t("wiki_browse.quantity", { number: value.number, unit })
            : String(value.number),
        },
      ];
    case "option":
      return [{ name, value: value.name }];
    case "ref":
      return [{ name, value: "", targets: value.targets }];
  }
}
export function pageOf(p: WikiProfileGetRes, story_title: string | null) {
  const contents: WikiSectionContent[] = [];
  const catalog = new Map<string, WikiSectionEntry>();
  function add(code: string, name: string, parent?: string) {
    catalog.set(code, { section_code: code, name, applies_to: ["*"], parent });
  }
  add("overview", t("wiki_browse.group.overview"));
  for (const s of p.suggestions) add(s.code, s.name);
  for (const s of p.sections) {
    // Vẫn cần cha ẩn để xác định nhóm cho mục con, nhưng không dựng nội dung của cha.
    add(
      s.code,
      s.name ?? catalog.get(s.code)?.name ?? s.code,
      s.parent_code ?? undefined,
    );
    if (s.hidden) continue;
    const fields = s.fields.flatMap(fieldOf);
    if (fields.length) contents.push({ section_code: s.code, fields });
  }
  const row = rowOf({ ...p, types: p.type_codes, story_title });
  const result: WikiProfileResult = p.redirected_from
    ? {
        kind: "merged",
        title: p.redirected_from.title?.trim() ?? "",
        into: row,
      }
    : { kind: "profile", row, contents, archived: p.archived };
  return { result, types: typesOf(p.types), sections: [...catalog.values()] };
}
