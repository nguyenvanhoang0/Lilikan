// Chiếu kết quả IPC lên các khối đọc của P-B65, không đưa dữ liệu mẫu vào màn thật.
import type { AppCommands } from "../../bridge/app-commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { vaultMemory } from "../../shell/session-memory";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { StoryId } from "../../types/gen/StoryId";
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
export const editHref = (id: string) =>
  "#/p/wiki-edit?" + new URLSearchParams({ id }).toString();
// Thay địa chỉ và giữ đường về của trang này, để Quay lại không về trang trống hay hồ sơ đã gộp đi.
export function replaceWithProfile(id: string): void {
  const { history, location } = globalThis;
  const oldURL = location.href;
  history.replaceState(history.state, "", profileHref(id));
  globalThis.dispatchEvent(
    new HashChangeEvent("hashchange", { oldURL, newURL: location.href }),
  );
}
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

const tagNames = ({ tags }: WikiProfileGetRes) => tags.map(({ name }) => name);

export interface ListData {
  // Chỉ có khi mới đọc được một phần và cần cho phép thử lại.
  retryError?: unknown;
  rows: WikiProfileRow[];
  types: ReturnType<typeof typesOf>;
}
// Hồ sơ vừa đọc cùng tên Truyện của nó, `null` khi dùng chung hoặc không cần tra.
export interface ReadProfile {
  readonly profile: WikiProfileGetRes;
  readonly storyTitle: string | null;
}
// Màn đang mở nghe lượt đọc lại sau khi ghi, kể cả khi Hoàn tác bấm lúc đã sang màn khác.
interface ProfileWatcher {
  onread(read: ReadProfile): void;
  onerror?(id: string, error: unknown): void;
  // Mở hộp thay chữ của tên cũ còn sót; `true` khi màn này đang hiện hồ sơ đó (phiếu P-F21).
  onreplace?(id: string, old: string): boolean;
}
function memory(folder: string | null) {
  return {
    folder,
    view: newState(),
    data: null as ListData | null,
    watchers: new Set<ProfileWatcher>(),
    // Lượt ghi cuối của từng hồ sơ: mỗi lúc một lượt.
    writes: new Map<string, Promise<unknown>>(),
    // Trang hồ sơ mở xong thì mở hộp thay chữ cho tên cũ này.
    replacing: null as { id: string; old: string } | null,
  };
}
export const session = (commands: AppCommands) =>
  vaultMemory(commands, "wiki-browse", memory);

export type WikiSession = ReturnType<typeof session>;

export const scopeOf = (scopeId: string, shared: boolean): ScopeTarget =>
  shared
    ? { kind: "library", id: scopeId as LibraryId }
    : { kind: "story", id: scopeId as StoryId };

// Wiki tắt: lượt ghi trả `module.off`, lượt đọc theo hợp đồng trả `contract.provider_off`.
export const isWikiOff = (error: unknown): boolean =>
  isAppError(error) &&
  (error.code === "module.off" || error.code === "contract.provider_off");

export function errorText(error: unknown): string {
  if (isWikiOff(error)) return t("loi.module.off");
  return t(`loi.${isAppError(error) ? error.code : "internal.bug"}`);
}

export async function readProfile(
  commands: AppCommands,
  id: string,
): Promise<ReadProfile> {
  const { data } = session(commands);
  const profile = await commands.wikiProfileGet({ profile_id: id });
  const source = data?.rows.find((row) => row.id === profile.id)?.source;
  if (source?.kind === "story") return { profile, storyTitle: source.title };
  if (profile.shared || profile.redirected_from)
    return { profile, storyTitle: null };
  const { story } = await commands.libStoryGet({
    story_id: profile.scope_id as StoryId,
  });
  return { profile, storyTitle: story.title };
}

// Danh sách đang nhớ đổi theo hồ sơ vừa đọc lại, để Quay lại thấy ngay hàng mới.
function remember(
  current: WikiSession,
  { profile, storyTitle }: ReadProfile,
): void {
  const { data } = current;
  if (!data) return;
  const others = data.rows.filter(({ id }) => id !== profile.id);
  const row = rowOf({
    ...profile,
    types: profile.type_codes,
    tags: tagNames(profile),
    story_title: storyTitle,
  });
  current.data = {
    ...data,
    rows: profile.archived ? others : [...others, row],
  };
}

// Đọc lại từ lõi rồi báo cho danh sách đang nhớ và màn đang mở. Đã đổi kho thì bỏ kết quả.
export async function publishProfile(
  commands: AppCommands,
  id: string,
): Promise<WikiProfileGetRes | undefined> {
  const current = session(commands);
  const stale = () => commands.vaultFolder() !== current.folder;
  try {
    const read = await readProfile(commands, id);
    if (stale()) return undefined;
    remember(current, read);
    for (const watcher of current.watchers) watcher.onread(read);
    return read.profile;
  } catch (error) {
    if (!stale())
      for (const watcher of current.watchers) watcher.onerror?.(id, error);
    return undefined;
  }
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
  const row = rowOf({
    ...p,
    types: p.type_codes,
    tags: tagNames(p),
    story_title,
  });
  const result: WikiProfileResult = p.redirected_from
    ? {
        kind: "merged",
        title: p.redirected_from.title?.trim() ?? "",
        into: row,
      }
    : { kind: "profile", row, contents, archived: p.archived };
  return { result, types: typesOf(p.types), sections: [...catalog.values()] };
}
