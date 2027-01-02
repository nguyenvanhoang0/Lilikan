// Đổi mục của `vault_archive_list` thành hàng của trang Lưu trữ (phiếu P-E20).
import { t } from "../../i18n/translate";
import type { VaultArchiveItem } from "../../types/gen/VaultArchiveItem";
import { localDay } from "../journey/journey";
import type { ArchiveRow, Group, ItemKind } from "./archive";

// Loại lõi trả được, theo thứ tự của bộ lọc.
export const VAULT_KINDS = [
  "volume",
  "chapter",
  "doc",
  "wiki_profile",
  "tl_scene",
  "idea",
  "prop_proposition",
] as const satisfies readonly ItemKind[];

// Công cụ của loại: tính năng lõi đòi bật mới khôi phục được, và dòng của nó ở Bộ công cụ.
export const KIND_TOOLS: Partial<
  Record<ItemKind, { readonly feature: string; readonly module: string }>
> = {
  wiki_profile: { feature: "wiki.prof", module: "m02_wiki" },
  tl_scene: { feature: "tl.lin", module: "m04_tl" },
  idea: { feature: "idea.quick", module: "m01_idea" },
  prop_proposition: { feature: "wiki.prop", module: "m06_prop" },
};

export interface VaultRow extends ArchiveRow {
  // Mục mà lệnh khôi phục của hàng này nhắm tới: chính nó, hoặc Quyển nó đi cùng. `null` là không khôi phục được.
  readonly target: ArchiveRow | null;
  readonly root_id: string;
}

const knownKind = (kind: string): ItemKind =>
  VAULT_KINDS.find((item) => item === kind) ?? "unknown";

export function chapterName(number: number | null, title: string): string {
  if (number === null) return title || t("library.chapter.untitled");
  const chapter = t("library.chapter.number", { number });
  return title ? t("archive.chapter_name", { chapter, title }) : chapter;
}

function nameOf(kind: ItemKind, item: VaultArchiveItem): string {
  const title = item.title.trim();
  if (kind === "volume") return title;
  if (kind === "chapter") return chapterName(item.number, title);
  return title || t("archive.untitled");
}

function placeOf(
  kind: ItemKind,
  item: VaultArchiveItem,
  story: string | null,
): string | null {
  if (item.story_id === null) return t("archive.place.library");
  // Quyển, Chương, bản thảo của Truyện: `placeText` tự ghép từ Truyện và Quyển.
  return kind === "volume" || kind === "chapter" || kind === "doc"
    ? null
    : story;
}

export function vaultRow(item: VaultArchiveItem): VaultRow {
  const kind = knownKind(item.item_kind);
  const story_title =
    item.story_id === null
      ? null
      : item.story_title?.trim() || t("library.story.untitled");
  const base = {
    story_id: item.story_id,
    story_title,
    day: localDay(item.archived_utc_ms),
    volume: null,
    place: null,
    number: null,
    carrier: null,
    parent: null,
    // Lõi không trả Quyển đứng trước và số mục đi kèm Quyển (phiếu P-E20, Chỗ lệch).
    after: null,
    attached: [],
    kept: { chapters: 0, drafts: 0 },
    uses: 0,
  };
  // Quyển dựng từ chính hàng này, vì hàng của Quyển có thể ở trang khác hoặc bị bộ lọc giấu.
  const volume = item.volume;
  const volumeRow: ArchiveRow | null = volume && {
    ...base,
    id: volume.volume_id,
    kind: "volume",
    name: volume.title.trim(),
    bare: false,
    number: volume.number,
  };
  const attached: Group[] = item.attached
    ? [
        { code: "chapter_doc", count: item.attached.docs },
        { code: "chapter_note", count: item.attached.notes },
        { code: "doc_version", count: item.attached.versions },
      ]
    : [];
  const along = item.root_id !== item.object_id;
  const row: ArchiveRow = {
    ...base,
    id: item.object_id,
    kind,
    name: nameOf(kind, item),
    bare: kind !== "volume" && !(kind === "chapter" && item.number !== null),
    number: item.number,
    volume: volume && { number: volume.number, title: volume.title.trim() },
    place: placeOf(kind, item, story_title),
    carrier:
      along && volume ? { id: item.root_id, number: volume.number } : null,
    parent: !along && volume?.archived ? volumeRow : null,
    attached: attached.filter(({ count }) => count > 0),
  };
  const target = along
    ? volume?.volume_id === item.root_id
      ? volumeRow
      : null
    : kind === "unknown"
      ? null
      : row;
  return { ...row, target, root_id: item.root_id };
}

// Hàng nhận focus sau khi một phần của `before` rời danh sách: hàng trượt vào đúng chỗ của `id`, không có thì hàng
// cuối. Danh sách đọc theo trang nên hàng kế có thể chưa có trong `before`.
export function slidIn(
  before: readonly { readonly id: string }[],
  after: readonly { readonly id: string }[],
  id: string,
): number {
  const left = new Set(after.map((row) => row.id));
  const at = before.findIndex((row) => row.id === id);
  const kept = before
    .slice(0, Math.max(at, 0))
    .filter((row) => left.has(row.id));
  return Math.min(kept.length, after.length - 1);
}
