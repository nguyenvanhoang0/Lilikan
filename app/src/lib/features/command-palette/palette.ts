// Tìm và chia nhóm kết quả của Bảng lệnh và Mở nhanh (phiếu P-B83; A24 mục 1). Không đọc bộ mẫu, không gọi dịch.
import { foldVi } from "../../text/fold-vi";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { ContextId } from "../../types/gen/ContextId";
import type { DocId } from "../../types/gen/DocId";
import type { WikiProfileListItem } from "../../types/gen/WikiProfileListItem";
import type { PaletteCommand } from "./commands";

export type PaletteMode = "commands" | "quick";

export interface ChapterItem {
  kind: "chapter";
  id: ChapterId;
  context_id: ContextId;
  doc_id: DocId;
  // Chương không số, hoặc Chương của Truyện khác mà chỉ biết tên.
  chapter_no: number | null;
  title: string;
  volume_title: string;
}

export interface DocItem {
  kind: "doc";
  context_id: ContextId;
  id: DocId;
  title: string;
}

export interface ProfileItem extends WikiProfileListItem {
  kind: "profile";
  type_name: string;
}

export interface TagItem {
  kind: "tag";
  id: string;
  title: string;
  profile_count: number;
}

// Điểm Viết tiếp trên máy này.
export interface ResumeItem {
  kind: "resume";
  target: ChapterItem | DocItem;
}

export type PaletteItem =
  ChapterItem | DocItem | ProfileItem | TagItem | ResumeItem;

// Lệnh đã dịch, vì tìm theo đúng chữ tác giả thấy.
export interface LabeledCommand {
  kind: "command";
  command: PaletteCommand;
  label: string;
  menu: string;
}

export type PaletteRow = PaletteItem | LabeledCommand;

export interface PaletteSource {
  commands: readonly LabeledCommand[];
  chapters: readonly ChapterItem[];
  docs: readonly DocItem[];
  profiles: readonly ProfileItem[];
  tags: readonly TagItem[];
  resume: ResumeItem | null;
  // Mới nhất trước.
  recentDocs: readonly (ChapterItem | DocItem)[];
  recentRows: readonly PaletteRow[];
}

export type GroupCode =
  "resume" | "recent" | "command" | "document" | "profile" | "tag";

export interface PaletteGroup {
  code: GroupCode;
  rows: readonly PaletteRow[];
  // Số kết quả khớp, gồm cả phần chưa hiện.
  total: number;
}

export type PaletteScope = "all" | "quick" | "command" | "profile" | "tag";

// Số kết quả hiện trong một nhóm (A24, «Dữ liệu nhiều»).
export const GROUP_LIMIT = 8;

const PREFIXES: Readonly<Record<string, PaletteScope>> = {
  ">": "command",
  "@": "profile",
  "#": "tag",
};

const COLLATOR = new Intl.Collator("vi", { numeric: true });

export interface PaletteQuery {
  scope: PaletteScope;
  // Đã bỏ dấu, bỏ tiền tố và khoảng trắng thừa.
  text: string;
}

export function parseQuery(mode: PaletteMode, raw: string): PaletteQuery {
  const typed = raw.trimStart();
  const scope = PREFIXES[typed.charAt(0)];
  return {
    scope: scope ?? (mode === "quick" ? "quick" : "all"),
    text: foldVi(scope ? typed.slice(1) : typed)
      .trim()
      .replace(/\s+/gu, " "),
  };
}

type Searchable<T> = readonly { value: T; text: string }[];

// Chữ đã bỏ dấu tính một lần khi nguồn đổi, để mỗi phím gõ chỉ còn so chuỗi.
export interface PaletteIndex {
  source: PaletteSource;
  commands: readonly { value: LabeledCommand; label: string; menu: string }[];
  // `label` là «chuong 12 · …», để gõ «chương 12» cũng ra.
  chapters: readonly { value: ChapterItem; text: string; label: string }[];
  docs: Searchable<DocItem>;
  // Tên chính rồi các tên khác, gồm tên của hồ sơ đã gộp vào.
  profiles: readonly { value: ProfileItem; names: readonly string[] }[];
  tags: Searchable<TagItem>;
}

function searchable<T extends { title: string }>(
  values: readonly T[],
  compare: (a: T, b: T) => number,
): Searchable<T> {
  return [...values]
    .sort(compare)
    .map((value) => ({ value, text: foldVi(value.title) }));
}

// Chương không số đứng sau, theo thứ tự nguồn đưa vào.
const byNumber = (a: ChapterItem, b: ChapterItem) =>
  a.chapter_no === b.chapter_no
    ? 0
    : (a.chapter_no ?? Infinity) - (b.chapter_no ?? Infinity);

const byTitle = (a: { title: string }, b: { title: string }) =>
  COLLATOR.compare(a.title, b.title);

export function buildIndex(
  source: PaletteSource,
  chapterLabel: (chapter: ChapterItem) => string,
): PaletteIndex {
  return {
    source,
    commands: source.commands.map((value) => ({
      value,
      label: foldVi(value.label),
      menu: foldVi(value.menu),
    })),
    chapters: searchable(source.chapters, byNumber).map((entry) => ({
      ...entry,
      label: foldVi(chapterLabel(entry.value)),
    })),
    docs: searchable(source.docs, byTitle),
    profiles: searchable(source.profiles, byTitle).map(({ value, text }) => ({
      value,
      names: [text, ...value.other_names.map((name) => foldVi(name.text))],
    })),
    tags: searchable(source.tags, byTitle),
  };
}

function withText<T>(entries: Searchable<T>, text: string): T[] {
  return entries
    .filter((entry) => entry.text.includes(text))
    .map(({ value }) => value);
}

// Tên đúng chữ đã gõ đứng đầu, rồi tên bắt đầu bằng chữ đó, để Enter mở đúng «Ông Sáu» chứ không phải «Con Ông Sáu».
function matchProfiles({ profiles }: PaletteIndex, text: string) {
  const exact: ProfileItem[] = [];
  const starting: ProfileItem[] = [];
  const containing: ProfileItem[] = [];
  for (const { value, names } of profiles) {
    if (names.includes(text)) exact.push(value);
    else if (names.some((name) => name.startsWith(text))) starting.push(value);
    else if (names.some((name) => name.includes(text))) containing.push(value);
  }
  return [...exact, ...starting, ...containing];
}

// Khớp tên đứng trước khớp menu nguồn: «>bo cuc» vẫn ra «Hai cột» thuộc menu Bố cục tab.
function matchCommands(index: PaletteIndex, text: string): LabeledCommand[] {
  const named = index.commands.filter(({ label }) => label.includes(text));
  const fromMenu = index.commands.filter(
    ({ label, menu }) => !label.includes(text) && menu.includes(text),
  );
  return [...named, ...fromMenu].map(({ value }) => value);
}

// Gõ số: đúng số, rồi số bắt đầu bằng chữ đã gõ, rồi tên có số đó. 112 không khớp «12».
function matchChapters(index: PaletteIndex, text: string): ChapterItem[] {
  if (!/^\d+$/u.test(text))
    return index.chapters
      .filter(
        ({ text: title, label }) =>
          title.includes(text) || label.startsWith(text),
      )
      .map(({ value }) => value);
  const exact: ChapterItem[] = [];
  const starting: ChapterItem[] = [];
  const titled: ChapterItem[] = [];
  for (const { value, text: title } of index.chapters) {
    const number = String(value.chapter_no ?? "");
    if (number === text) exact.push(value);
    else if (number.startsWith(text)) starting.push(value);
    else if (title.includes(text)) titled.push(value);
  }
  return [...exact, ...starting, ...titled];
}

function limited(code: GroupCode, rows: readonly PaletteRow[]): PaletteGroup {
  return { code, rows: rows.slice(0, GROUP_LIMIT), total: rows.length };
}

export function searchPalette(
  index: PaletteIndex,
  { scope, text }: PaletteQuery,
): PaletteGroup[] {
  const { source } = index;
  const groups: PaletteGroup[] = [];
  if (scope === "command") {
    groups.push(limited("command", matchCommands(index, text)));
  } else if (scope === "profile") {
    groups.push(limited("profile", matchProfiles(index, text)));
  } else if (scope === "tag") {
    groups.push(limited("tag", withText(index.tags, text)));
  } else if (text === "") {
    if (scope === "all") groups.push(limited("recent", source.recentRows));
    else {
      groups.push(limited("resume", source.resume ? [source.resume] : []));
      groups.push(limited("recent", source.recentDocs));
    }
  } else {
    const documents = [
      ...matchChapters(index, text),
      ...withText(index.docs, text),
    ];
    if (scope === "all")
      groups.push(limited("command", matchCommands(index, text)));
    groups.push(limited("document", documents));
    if (scope === "all")
      groups.push(limited("profile", matchProfiles(index, text)));
  }
  return groups.filter(({ total }) => total > 0);
}

// Bước mũi tên quay vòng: xuống ở dòng cuối về dòng đầu.
export function stepRow(count: number, current: number, step: 1 | -1): number {
  return count === 0 ? 0 : (current + step + count) % count;
}
