// Phần tính thuần của màn Thuật ngữ bản dịch (phiếu P-E12, P-F76; A28).
import type { AppCommands } from "../../bridge/app-commands";
import type { StoryId } from "../../types/gen/StoryId";
import type { TrTermPair } from "../../types/gen/TrTermPair";
import type { TrTermRow } from "../../types/gen/TrTermRow";

// Lệnh màn cần. Bản mẫu và app thật cùng đưa vào đây, nên màn đi chung một đường mã.
export type TermCommands = Pick<
  AppCommands,
  | "trTermCopy"
  | "trTermCopyPreview"
  | "trTermList"
  | "trTermMissingList"
  | "trTermRemove"
  | "trTermSave"
  | "trTermStatusSet"
  | "wikiProfileFind"
  | "wikiProfileGet"
  | "wikiProfileList"
> & { readonly storyTitle: (storyId: StoryId) => Promise<string> };

export const TERM_STATUSES = ["pending", "approved", "rejected"] as const;

// Nội dung một thuật ngữ như lệnh lưu nhận.
export interface TermFields {
  readonly source_lang: string;
  readonly target_lang: string;
  readonly source_text: string;
  readonly target_text: string;
  readonly note: string | null;
  readonly profile_id: string | null;
}

// Việc trang nhờ danh sách làm sau một lượt ghi.
export interface TermsListHandle {
  readonly nextPending: (termId: string) => string | null;
  readonly show: (id: string) => Promise<void>;
}

// Hồ sơ hiện ở ô chọn của hộp.
export interface PickedProfile {
  readonly profile_id: string;
  readonly title: string;
}

// Việc hộp Thêm, Sửa đang làm: `row` trống là thêm mới, có thể điền sẵn từ một hồ sơ chưa có tên.
export interface TermDraft {
  readonly row: TrTermRow | null;
  readonly profile: PickedProfile | null;
  // Mở thẳng ô chọn hồ sơ, cho lệnh «Gắn hồ sơ…».
  readonly pickProfile: boolean;
  // Hai ngôn ngữ chọn sẵn khi hộp cho chọn cặp.
  readonly languages?: TrTermPair;
}

// Một thuật ngữ trong bảng của một cặp, cho lối mở từ màn khác.
export interface TermTarget {
  readonly pair: TrTermPair;
  readonly term_id: string;
}

// Tham số `source`, `target`, `term` của `#/p/translation-terms`; thiếu một phần thì mở như thường.
export function targetOf(params: URLSearchParams): TermTarget | undefined {
  const [source_lang, target_lang, term_id] = ["source", "target", "term"].map(
    (name) => params.get(name),
  );
  return source_lang && target_lang && term_id
    ? { pair: { source_lang, target_lang }, term_id }
    : undefined;
}

export function samePair(a: TrTermPair | null, b: TrTermPair | null): boolean {
  return a?.source_lang === b?.source_lang && a?.target_lang === b?.target_lang;
}

export function pairKey({ source_lang, target_lang }: TrTermPair): string {
  return `${source_lang}/${target_lang}`;
}

// So tên gốc: không phân biệt hoa thường, có phân biệt dấu.
function sourceKey(text: string): string {
  return text.trim().normalize("NFC").toLocaleLowerCase("vi");
}

export function duplicateOf(
  terms: readonly TrTermRow[],
  source: string,
  ownId: string | null,
): TrTermRow | undefined {
  const key = sourceKey(source);
  if (!key) return undefined;
  return terms.find(
    ({ term_id, source_text }) =>
      term_id !== ownId && sourceKey(source_text) === key,
  );
}

// Cách dịch đã duyệt của cùng tên gốc. Dò riêng vì `duplicateOf` trả mục trùng đầu tiên, có thể là mục đã từ chối.
export function approvedDuplicateOf(
  terms: readonly TrTermRow[],
  source: string,
): TrTermRow | undefined {
  return duplicateOf(
    terms.filter(({ status }) => status === "approved"),
    source,
    null,
  );
}

// Tên Wiki khác cách dịch của thuật ngữ. Hồ sơ có nhiều tên thì lấy tên đầu theo thứ tự của Wiki.
export function differingWikiName({
  profile,
  target_text,
}: TrTermRow): string | null {
  const name = profile?.wiki_names[0];
  return name === undefined || name === target_text ? null : name;
}

// Khóa nhớ mục chọn, nhóm gập và chữ đang tìm: mỗi cặp ngôn ngữ của một Truyện là một danh sách.
export function listView(story: StoryId, pair: TrTermPair): string {
  return `translation-terms/${story}/${pairKey(pair)}`;
}

// Nội dung đang lưu, để Hoàn tác gửi lại đúng bản cũ kể cả ID hồ sơ đã gộp hay đã xóa.
export function fieldsOf(row: TrTermRow, pair: TrTermPair): TermFields {
  return {
    source_lang: pair.source_lang,
    target_lang: pair.target_lang,
    source_text: row.source_text,
    target_text: row.target_text,
    note: row.note,
    profile_id: row.profile_id,
  };
}
