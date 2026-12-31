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
  // Tên khác cũng tìm ra lệnh này, không hiện trên dòng.
  alias?: string;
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

// Số kết quả hiện trong một nhóm (A24, «Dữ liệu nhiều»). Gõ «>» chưa có chữ thì hiện hết lệnh (phiếu P-F70).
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
  // Như `text` nhưng còn dấu, để xếp thứ tự lệnh.
  accented: string;
}

const lower = (text: string): string => text.normalize("NFC").toLowerCase();

export function parseQuery(mode: PaletteMode, raw: string): PaletteQuery {
  const typed = raw.trimStart();
  const scope = PREFIXES[typed.charAt(0)];
  const words = (scope ? typed.slice(1) : typed).trim().replace(/\s+/gu, " ");
  return {
    scope: scope ?? (mode === "quick" ? "quick" : "all"),
    text: foldVi(words),
    accented: lower(words),
  };
}

type Searchable<T> = readonly { value: T; text: string }[];

interface IndexedCommand {
  value: LabeledCommand;
  label: string;
  // Tên còn dấu.
  accented: string;
  menu: string;
  alias: string;
}

// Chữ đã bỏ dấu tính một lần khi nguồn đổi, để mỗi phím gõ chỉ còn so chuỗi.
export interface PaletteIndex {
  source: PaletteSource;
  commands: readonly IndexedCommand[];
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
      accented: lower(value.label),
      menu: foldVi(value.menu),
      alias: foldVi(value.alias ?? ""),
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

const WORD_CHARACTER = /[\p{L}\p{N}]/u;

// Chỗ khớp tốt nhất của `text` trong tên: 0 đầu tên, 1 đầu một từ, 2 giữa từ, 3 không khớp.
function matchTier(name: string, text: string): number {
  if (name.startsWith(text)) return 0;
  let at = name.indexOf(text);
  if (at < 0) return 3;
  for (; at > 0; at = name.indexOf(text, at + 1))
    if (!WORD_CHARACTER.test(name.charAt(at - 1))) return 1;
  return 2;
}

const NAME_TIERS = 3;

// Enter chạy dòng đầu, nên dòng đầu phải là lệnh vừa gõ tên chứ không phải lệnh có chữ đó ở giữa từ (HD-273). Trong
// mỗi bậc, khớp đúng dấu đứng trước. Khớp tên đứng trước khớp tên khác và menu nguồn: «>bo cuc» vẫn ra «Hai cột»
// thuộc menu Bố cục tab.
function matchCommands(
  { commands }: PaletteIndex,
  { text, accented }: PaletteQuery,
): LabeledCommand[] {
  const rank = (entry: IndexedCommand): number => {
    const tier = matchTier(entry.label, text);
    if (tier < NAME_TIERS)
      return 2 * tier + (matchTier(entry.accented, accented) === tier ? 0 : 1);
    if (entry.alias.includes(text)) return 2 * NAME_TIERS;
    return entry.menu.includes(text) ? 2 * NAME_TIERS + 1 : Infinity;
  };
  return commands
    .map((entry) => ({ value: entry.value, rank: rank(entry) }))
    .filter((entry) => entry.rank < Infinity)
    .sort((a, b) => a.rank - b.rank)
    .map(({ value }) => value);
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
  query: PaletteQuery,
): PaletteGroup[] {
  const { scope, text } = query;
  const { source } = index;
  const groups: PaletteGroup[] = [];
  if (scope === "command") {
    const rows = matchCommands(index, query);
    groups.push(
      text === ""
        ? { code: "command", rows, total: rows.length }
        : limited("command", rows),
    );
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
      groups.push(limited("command", matchCommands(index, query)));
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
