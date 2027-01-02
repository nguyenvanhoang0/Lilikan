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
import { readShelfStories } from "../../workspace/shelf-pages";
import { ALL, FREE, type ArchiveFilter, type StoryRef } from "./archive";
import {
  KIND_FEATURES,
  VAULT_KINDS,
  vaultRow,
  type VaultRow,
} from "./vault-rows";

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

type Kind = (typeof VAULT_KINDS)[number];

export interface Listing {
  readonly rows: readonly VaultRow[];
  // `null`: đã đọc hết các trang của bộ lọc.
  readonly next: ArchiveCursor | null;
  // Số mục của bộ lọc đang chọn, và của mọi loại đang hiện trong cùng phạm vi.
  readonly matching: number;
  readonly total: number;
  // Loại có mục nhưng không hiện vì công cụ đang tắt.
  readonly hidden: readonly Kind[];
  readonly kinds: readonly Kind[];
  // Loại thực sự đã lọc: loại vừa bị tắt thì về «Tất cả».
  readonly kind: string;
  readonly request: {
    readonly scope_id: string | null;
    readonly item_kinds: string[] | null;
  };
}

export async function readPlaces(app: AppCommands): Promise<ArchivePlaces> {
  const { library_id, stories } = await readShelfStories(
    (req) => app.libShelfList(req),
    "title_asc",
  );
  return {
    library_id,
    stories: stories.map(({ story_id, title }) => ({
      id: story_id,
      title: title.trim() || t("library.story.untitled"),
    })),
  };
}

const sum = (counts: readonly ReviewCount[], keep: (kind: string) => boolean) =>
  counts.reduce(
    (total, { item_kind, count }) => total + (keep(item_kind) ? count : 0),
    0,
  );

export async function openListing(
  app: AppCommands,
  places: ArchivePlaces,
  filter: ArchiveFilter,
  needed: number,
): Promise<Listing> {
  const inStory = filter.story !== ALL && filter.story !== FREE;
  const target: ScopeTarget | null = inStory
    ? { kind: "story", id: filter.story as StoryId }
    : places.library_id && { kind: "library", id: places.library_id };
  const enabled: Partial<Record<string, boolean>> = target
    ? await app.features.read(target, Object.values(KIND_FEATURES))
    : {};
  const isOn = (kind: Kind) => {
    // Mệnh đề chỉ có công tắc ở Truyện: đứng ngoài một Truyện thì luôn hiện (phiếu P-F62, hàng 11).
    if (!inStory && kind === "prop_proposition") return true;
    const feature = KIND_FEATURES[kind];
    return feature === undefined || enabled[feature] !== false;
  };
  const kinds = VAULT_KINDS.filter(isOn);
  const kind = kinds.some((item) => item === filter.kind) ? filter.kind : ALL;
  const isOff = (name: string) =>
    VAULT_KINDS.some((item) => item === name && !isOn(item));
  const request = {
    scope_id: inStory
      ? filter.story
      : filter.story === FREE
        ? (places.library_id ?? NO_SCOPE)
        : null,
    // Lọc ở lõi, không lọc sau khi nhận: trang phải đủ mục dù loại đang tắt chiếm hết các mục mới nhất.
    item_kinds:
      kind !== ALL ? [kind] : kinds.length < VAULT_KINDS.length ? kinds : null,
  };
  const first = await app.vaultArchiveList({
    ...request,
    after: null,
    limit: Math.min(READ_LIMIT, needed),
  });
  const listing: Listing = {
    rows: first.items.map(vaultRow),
    next: first.next,
    matching: sum(first.counts, (name) =>
      kind === ALL ? !isOff(name) : name === kind,
    ),
    total: sum(first.counts, (name) => !isOff(name)),
    hidden: VAULT_KINDS.filter(
      (item) =>
        !isOn(item) &&
        first.counts.some(
          ({ item_kind, count }) => item_kind === item && count > 0,
        ),
    ),
    kinds,
    kind,
    request,
  };
  return extendListing(app, listing, needed);
}

// Đọc tiếp cho tới khi có ít nhất `needed` hàng hoặc hết.
export async function extendListing(
  app: AppCommands,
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
  return { ...listing, rows, next };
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
