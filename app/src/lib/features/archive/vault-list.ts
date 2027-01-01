// Đọc Lưu trữ của kho theo con trỏ (phiếu P-E20). Trang đang xem luôn đọc lại từ đầu danh sách sau mỗi lượt ghi, nên
// hàng kế trượt vào đúng chỗ và tổng luôn khớp.
import type { AppCommands } from "../../bridge/app-commands";
import type { WritingCommands } from "../../bridge/commands";
import { t } from "../../i18n/translate";
import type { ArchiveCursor } from "../../types/gen/ArchiveCursor";
import type { LibraryId } from "../../types/gen/LibraryId";
import type { ReviewCount } from "../../types/gen/ReviewCount";
import type { ScopeTarget } from "../../types/gen/ScopeTarget";
import type { StoryId } from "../../types/gen/StoryId";
import type { VaultArchiveListRes } from "../../types/gen/VaultArchiveListRes";
import { ALL, FREE, type ArchiveFilter, type StoryRef } from "./archive";
import { KIND_TOOLS, vaultRow, type VaultRow } from "./vault-rows";

// Bằng mặc định của `lib.page_size` trong danh_muc_ma.toml.
export const PAGE_SIZE = 24;
// Trần `limit` của `vault_archive_list`; dùng khi phải đọc nhiều trang liền.
export const READ_LIMIT = 200;

// Phạm vi không có thật thì lõi trả danh sách rỗng, đúng với kho chưa có Thư viện.
const NO_SCOPE = "00000000-0000-0000-0000-000000000000";

export interface ArchivePlaces {
  // `null`: kho chưa có Thư viện, nên cũng chưa có mục nào ngoài Truyện.
  readonly library_id: LibraryId | null;
  readonly stories: readonly StoryRef[];
}

// Hàng của Truyện đọc theo Truyện đó. Hàng không thuộc Truyện nào đọc mức Thư viện, là mặc định cho Truyện mới.
export interface ToolOff {
  readonly module: string;
  // `null`: mức Thư viện.
  readonly story_id: string | null;
}

export interface Listing {
  readonly rows: readonly VaultRow[];
  // `null`: đã đọc hết các trang của bộ lọc.
  readonly next: ArchiveCursor | null;
  // Số mục của bộ lọc đang chọn, và của mọi loại trong cùng phạm vi, gồm cả loại trang này chưa biết tên.
  readonly matching: number;
  readonly total: number;
  // Hàng chưa khôi phục được vì công cụ của nó đang tắt, theo ID.
  readonly off: ReadonlyMap<string, ToolOff>;
  readonly request: {
    readonly scope_id: string | null;
    readonly item_kinds: string[] | null;
  };
}

export async function readPlaces(app: AppCommands): Promise<ArchivePlaces> {
  const stories: StoryRef[] = [];
  for (;;) {
    const res = await app.libShelfList({
      offset: stories.length,
      limit: null,
      sort: "title_asc",
      title_filter: null,
    });
    stories.push(
      ...res.stories.map(({ story_id, title }) => ({
        id: story_id,
        title: title.trim() || t("library.story.untitled"),
      })),
    );
    if (res.stories.length === 0 || stories.length >= res.total_stories)
      return { library_id: res.library_id, stories };
  }
}

const sum = (counts: readonly ReviewCount[], kind: string = ALL) =>
  counts.reduce(
    (total, { item_kind, count }) =>
      total + (kind === ALL || item_kind === kind ? count : 0),
    0,
  );

// Số trên tab của Thư viện: đúng bằng số hàng khi chưa lọc.
export async function countArchive(app: AppCommands): Promise<number> {
  const { counts } = await app.vaultArchiveList({
    scope_id: null,
    item_kinds: null,
    after: null,
    limit: 1,
  });
  return sum(counts);
}

// Khôi phục hàng này là gọi lệnh của công cụ nào. Hàng đi cùng Quyển thì khôi phục Quyển, không cần công cụ nào.
const toolOf = ({ target }: VaultRow) => target && KIND_TOOLS[target.kind];

// Hỏi mỗi Truyện có mặt một lần, không hỏi từng hàng. Chưa đọc được thì coi như đang bật: lõi vẫn chặn lúc khôi phục.
export async function readOff(
  app: AppCommands,
  { library_id }: ArchivePlaces,
  rows: readonly VaultRow[],
): Promise<Listing["off"]> {
  const tooled = rows.filter((row) => toolOf(row));
  const scopes = new Set(tooled.map(({ story_id }) => story_id));
  const features = Object.values(KIND_TOOLS).map(({ feature }) => feature);
  const enabled = new Map(
    await Promise.all(
      [...scopes].map(async (story_id) => {
        const target: ScopeTarget | null =
          story_id !== null
            ? { kind: "story", id: story_id as StoryId }
            : library_id && { kind: "library", id: library_id };
        const read: Partial<Record<string, boolean>> = target
          ? await app.features.read(target, features).catch(() => ({}))
          : {};
        return [story_id, read] as const;
      }),
    ),
  );
  const off = new Map<string, ToolOff>();
  for (const row of tooled) {
    const { id, story_id } = row;
    const tool = toolOf(row);
    if (tool && enabled.get(story_id)?.[tool.feature] === false)
      off.set(id, { module: tool.module, story_id });
  }
  return off;
}

export async function openListing(
  app: AppCommands,
  places: ArchivePlaces,
  filter: ArchiveFilter,
  needed: number,
): Promise<Listing> {
  const inStory = filter.story !== ALL && filter.story !== FREE;
  const request = {
    scope_id: inStory
      ? filter.story
      : filter.story === FREE
        ? (places.library_id ?? NO_SCOPE)
        : null,
    // «Tất cả» thì để trống: loại lõi thêm sau này vẫn vào danh sách và vào số đếm.
    item_kinds: filter.kind === ALL ? null : [filter.kind],
  };
  const first = await app.vaultArchiveList({
    ...request,
    after: null,
    limit: Math.min(READ_LIMIT, needed),
  });
  const listing: Listing = {
    rows: first.items.map(vaultRow),
    next: first.next,
    matching: sum(first.counts, filter.kind),
    total: sum(first.counts),
    off: new Map(),
    request,
  };
  return extendListing(app, places, listing, needed);
}

// Đọc tiếp cho tới khi có ít nhất `needed` hàng hoặc hết.
export async function extendListing(
  app: AppCommands,
  places: ArchivePlaces,
  listing: Listing,
  needed: number,
): Promise<Listing> {
  let { rows, next } = listing;
  while (next !== null && rows.length < needed) {
    const res = await app.vaultArchiveList({
      ...listing.request,
      after: next,
      limit: Math.min(READ_LIMIT, needed - rows.length),
    });
    rows = [...rows, ...res.items.map(vaultRow)];
    next = res.next;
  }
  return { ...listing, rows, next, off: await readOff(app, places, rows) };
}

// Một hàng theo ID, cho nơi chỉ cần nêu tên mục đã cất (thẻ Viết tiếp, phiếu P-F20); `null` khi mục không còn ở đó.
export async function findRow(
  commands: Pick<WritingCommands, "vaultArchiveList">,
  kind: string,
  id: string,
): Promise<VaultRow | null> {
  let after: ArchiveCursor | null = null;
  do {
    const res: VaultArchiveListRes = await commands.vaultArchiveList({
      scope_id: null,
      item_kinds: [kind],
      after,
      limit: READ_LIMIT,
    });
    const found = res.items.find(({ object_id }) => object_id === id);
    if (found) return vaultRow(found);
    after = res.next;
  } while (after !== null);
  return null;
}
