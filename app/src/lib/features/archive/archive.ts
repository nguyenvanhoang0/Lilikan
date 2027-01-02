// Luật của Lưu trữ, xóa và khôi phục (phiếu P-B80; A20 mục 1, 8; bất biến của P-A60, P-A63). Hàm thuần: màn chỉ
// đọc kết quả, phiếu nối lệnh thay nguồn bằng lệnh của lõi.

// Loại có trong danh mục dùng đúng mã của `KIND`; Timeline và thẻ Wiki chưa có mã đối tượng ở đó.
export type ItemKind =
  | "story"
  | "volume"
  | "chapter"
  | "doc"
  | "doc_version"
  | "wiki_profile"
  | "wiki_tag"
  | "tl_timeline"
  | "tl_scene"
  | "idea"
  | "prop_proposition"
  | "asset"
  // Loại lõi trả mà bản app này chưa biết: chỉ hiện, không ghi được (phiếu P-E20).
  | "unknown";

export const ITEM_KINDS: readonly ItemKind[] = [
  "story",
  "volume",
  "chapter",
  "doc",
  "doc_version",
  "wiki_profile",
  "wiki_tag",
  "tl_timeline",
  "tl_scene",
  "idea",
  "prop_proposition",
  "asset",
];

// Loại thuộc Wiki hoặc Timeline: tắt công cụ thì không hiện, vẫn còn trong kho.
export const MODULE_KINDS: readonly ItemKind[] = [
  "wiki_profile",
  "wiki_tag",
  "tl_timeline",
  "tl_scene",
];

// Một nhóm mục đi kèm: `code` chọn chữ và biểu tượng.
export type GroupCode = ItemKind | "chapter_doc" | "chapter_note" | "anchor";
export interface Group {
  readonly code: GroupCode;
  readonly count: number;
}

export interface ArchiveVolume {
  readonly id: string;
  readonly story_id: string;
  readonly number: number;
  readonly title: string;
  // Mốc của Truyện gọi theo Quyển này, ví dụ «Đầu Quyển 3».
  readonly anchors: number;
  readonly planned_scenes: number;
  // Lần sửa cuối, đã là chữ của dữ liệu; không có thì đầu trang không ghi.
  readonly edited?: string;
}

export interface ArchiveChapter {
  readonly id: string;
  readonly story_id: string;
  readonly volume_id: string | null;
  // Số Chương khi đang dùng.
  readonly number: number;
  readonly title: string;
  // Tên ở trang Lưu trữ và trong thông báo.
  readonly label: string;
  readonly note: string;
  readonly stage: "planned" | "writing" | "drafted";
  readonly words: number | null;
  // Thứ đi theo Chương, không phải mục riêng của Lưu trữ.
  readonly attached: readonly Group[];
}

export interface ArchiveDraft {
  readonly id: string;
  readonly story_id: string;
  readonly volume_id: string | null;
  readonly title: string;
  readonly words: number;
}

// Mục không có quan hệ cần theo dõi ở phiếu này.
export interface ArchiveOther {
  readonly id: string;
  readonly kind: ItemKind;
  readonly name: string;
  // `null` là mục độc lập, không thuộc Truyện nào.
  readonly story_id: string | null;
  readonly place: string;
  readonly attached: readonly Group[];
  // Chỗ đang trỏ tới hồ sơ; xóa vĩnh viễn thì mỗi chỗ thành một việc ở Cần xử lý.
  readonly uses?: number;
}

// Một lượt đưa vào Lưu trữ. Mục thuộc Lưu trữ khi và chỉ khi có trong một lượt; đi kèm hay là gốc cũng suy từ đây.
export interface Batch {
  // Số lớn hơn là lượt mới hơn.
  readonly seq: number;
  readonly day: string;
  readonly root_id: string;
  readonly member_ids: readonly string[];
}

export interface StoryRef {
  readonly id: string;
  readonly title: string;
}

// Quyển không còn ở Truyện: trang Quyển đang mở vẫn cần nói chuyện gì đã xảy ra.
export interface GoneVolume {
  readonly volume: ArchiveVolume;
  readonly how: "ungrouped" | "purged";
  readonly chapters: readonly number[];
  readonly drafts: number;
}

export interface ArchiveState {
  readonly stories: readonly StoryRef[];
  readonly volumes: readonly ArchiveVolume[];
  readonly chapters: readonly ArchiveChapter[];
  readonly drafts: readonly ArchiveDraft[];
  readonly others: readonly ArchiveOther[];
  readonly batches: readonly Batch[];
  readonly gone: readonly GoneVolume[];
}

export interface VolumeRef {
  readonly number: number;
  readonly title: string;
}

// Một hàng của trang Lưu trữ.
export interface ArchiveRow {
  readonly id: string;
  readonly kind: ItemKind;
  readonly name: string;
  // Tên trần, không kèm số Chương hay số Quyển: trong câu phải có ngoặc «».
  readonly bare: boolean;
  readonly story_id: string | null;
  readonly story_title: string | null;
  readonly day: string;
  // Quyển cũ của Chương, bản thảo; `null` là ngoài Quyển.
  readonly volume: VolumeRef | null;
  // Vị trí cũ của loại khác, đã là chữ của dữ liệu.
  readonly place: string | null;
  readonly number: number | null;
  // Đi cùng một Quyển: chỉ về qua Quyển đó.
  readonly carrier: { readonly id: string; readonly number: number } | null;
  // Quyển cũ cũng đang ở Lưu trữ: phải hỏi trước khi khôi phục.
  readonly parent: ArchiveRow | null;
  // Quyển đang dùng đứng ngay trước khi khôi phục Quyển này.
  readonly after: number | null;
  readonly attached: readonly Group[];
  // Chương và bản thảo lưu trữ riêng của Quyển này, được giữ lại khi xóa vĩnh viễn Quyển.
  readonly kept: { readonly chapters: number; readonly drafts: number };
  readonly uses: number;
}

export type ArchiveCommand =
  | { readonly kind: "archive"; readonly id: string }
  // Bỏ nhóm Quyển, giữ nội dung.
  | { readonly kind: "ungroup"; readonly id: string }
  | {
      readonly kind: "restore";
      readonly id: string;
      readonly outside_volume: boolean;
    }
  | { readonly kind: "purge"; readonly id: string };

export type Undo = (state: ArchiveState) => ArchiveState;

export interface Applied {
  readonly state: ArchiveState;
  // `null`: lượt không hoàn tác được.
  readonly undo: Undo | null;
}

export type CommandOutcome =
  | { readonly kind: "done"; readonly undo: (() => Promise<void>) | null }
  // Chưa ghi được, gửi lại được. `message` đã qua t(), có khi lý do không phải kho bận (phiếu P-E20).
  | { readonly kind: "busy"; readonly message?: string };

export const countAll = (groups: readonly Group[]): number =>
  groups.reduce((sum, group) => sum + group.count, 0);

const batchIds = (batch: Batch): readonly string[] => [
  batch.root_id,
  ...batch.member_ids,
];

export function batchOf(state: ArchiveState, id: string): Batch | undefined {
  return state.batches.find((batch) => batchIds(batch).includes(id));
}

const isActive = (state: ArchiveState, id: string): boolean =>
  batchOf(state, id) === undefined;

const inVolume = <T extends { volume_id: string | null }>(
  items: readonly T[],
  volumeId: string,
): T[] => items.filter((item) => item.volume_id === volumeId);

// Nội dung của một Quyển, tách phần đang dùng và phần đang ở Lưu trữ.
export function volumeContents(state: ArchiveState, volumeId: string) {
  const chapters = inVolume(state.chapters, volumeId);
  const drafts = inVolume(state.drafts, volumeId);
  const active = (item: { id: string }) => isActive(state, item.id);
  const archived = (item: { id: string }) => !active(item);
  return {
    chapters: chapters
      .filter(active)
      .toSorted((left, right) => left.number - right.number),
    drafts: drafts.filter(active),
    archivedChapters: chapters.filter(archived),
    archivedDrafts: drafts.filter(archived),
  };
}

// Quyển rỗng xóa ngay, không hỏi. Còn Chương hay bản thảo ở Lưu trữ thì chưa phải rỗng.
export function isEmptyVolume(
  state: ArchiveState,
  volume: ArchiveVolume,
): boolean {
  return (
    inVolume(state.chapters, volume.id).length === 0 &&
    inVolume(state.drafts, volume.id).length === 0 &&
    volume.planned_scenes === 0
  );
}

const bySeq = (batches: readonly Batch[]): Batch[] =>
  batches.toSorted((left, right) => right.seq - left.seq);

const withoutBatch = (state: ArchiveState, batch: Batch): ArchiveState => ({
  ...state,
  batches: state.batches.filter((item) => item.seq !== batch.seq),
});

// Trả một lượt về Lưu trữ. Mục đã xóa vĩnh viễn hoặc đã vào lượt khác thì thôi.
const withBatch = (state: ArchiveState, batch: Batch): ArchiveState =>
  exists(state, batch.root_id) && isActive(state, batch.root_id)
    ? { ...state, batches: bySeq([...state.batches, batch]) }
    : state;

const exists = (state: ArchiveState, id: string): boolean =>
  [state.volumes, state.chapters, state.drafts, state.others].some((items) =>
    items.some((item) => item.id === id),
  );

// Đổi Quyển của các Chương, bản thảo có ID trong `ids`.
function setVolume(
  state: ArchiveState,
  ids: ReadonlySet<string>,
  volumeId: string | null,
): ArchiveState {
  const move = <T extends { id: string; volume_id: string | null }>(item: T) =>
    ids.has(item.id) ? { ...item, volume_id: volumeId } : item;
  return {
    ...state,
    chapters: state.chapters.map(move),
    drafts: state.drafts.map(move),
  };
}

const contentIds = (state: ArchiveState, volumeId: string): Set<string> =>
  new Set(
    [
      ...inVolume(state.chapters, volumeId),
      ...inVolume(state.drafts, volumeId),
    ].map(({ id }) => id),
  );

function archive(state: ArchiveState, id: string, day: string): Applied | null {
  if (!exists(state, id) || !isActive(state, id)) return null;
  const { chapters, drafts } = volumeContents(state, id);
  const batch: Batch = {
    seq: Math.max(0, ...state.batches.map(({ seq }) => seq)) + 1,
    day,
    root_id: id,
    member_ids: [...chapters, ...drafts].map((item) => item.id),
  };
  return {
    state: withBatch(state, batch),
    undo: (now) => withoutBatch(now, batch),
  };
}

function dropVolume(
  state: ArchiveState,
  volume: ArchiveVolume,
  how: GoneVolume["how"],
): ArchiveState {
  const { chapters, drafts } = volumeContents(state, volume.id);
  return {
    ...setVolume(state, contentIds(state, volume.id), null),
    volumes: state.volumes.filter(({ id }) => id !== volume.id),
    gone: [
      ...state.gone,
      {
        volume,
        how,
        chapters: chapters.map(({ number }) => number),
        drafts: drafts.length,
      },
    ],
  };
}

function ungroup(state: ArchiveState, id: string): Applied | null {
  const volume = state.volumes.find((item) => item.id === id);
  if (!volume || !isActive(state, id)) return null;
  const ids = contentIds(state, id);
  const at = state.volumes.indexOf(volume);
  return {
    state: dropVolume(state, volume, "ungrouped"),
    undo: (now) => ({
      ...setVolume(now, ids, id),
      volumes: now.volumes.toSpliced(at, 0, volume),
      gone: now.gone.filter((item) => item.volume.id !== id),
    }),
  };
}

// Khôi phục đi từ gốc của lượt. Quyển cũ còn ở Lưu trữ thì chỉ chạy khi bên gọi chọn đặt ngoài Quyển.
function restore(
  state: ArchiveState,
  id: string,
  outsideVolume: boolean,
): Applied | null {
  const batch = batchOf(state, id);
  if (batch?.root_id !== id) return null;
  const volumeId = [...state.chapters, ...state.drafts].find(
    (item) => item.id === id,
  )?.volume_id;
  const restored = withoutBatch(state, batch);
  if (!volumeId || isActive(state, volumeId))
    return { state: restored, undo: (now) => withBatch(now, batch) };
  if (!outsideVolume) return null;
  const ids = new Set([id]);
  return {
    state: setVolume(restored, ids, null),
    // Quyển cũ không còn thì mục về Lưu trữ mà vẫn ngoài Quyển (P-A63 bất biến 3).
    undo: (now) =>
      withBatch(
        exists(now, volumeId) ? setVolume(now, ids, volumeId) : now,
        batch,
      ),
  };
}

// Chỉ xóa từ gốc của lượt. Chương, bản thảo lưu trữ riêng của Quyển được giữ lại, thành ngoài Quyển.
function purge(state: ArchiveState, id: string): Applied | null {
  const batch = batchOf(state, id);
  if (batch?.root_id !== id) return null;
  const ids = new Set(batchIds(batch));
  const keep = (item: { id: string }) => !ids.has(item.id);
  const left: ArchiveState = {
    ...withoutBatch(state, batch),
    chapters: state.chapters.filter(keep),
    drafts: state.drafts.filter(keep),
    others: state.others.filter(keep),
  };
  const volume = state.volumes.find((item) => item.id === id);
  return {
    state: volume ? dropVolume(left, volume, "purged") : left,
    undo: null,
  };
}

// `null`: lệnh không còn hợp lệ trên trạng thái hiện tại, không ghi gì.
export function applyCommand(
  state: ArchiveState,
  command: ArchiveCommand,
  day: string,
): Applied | null {
  switch (command.kind) {
    case "archive":
      return archive(state, command.id, day);
    case "ungroup":
      return ungroup(state, command.id);
    case "restore":
      return restore(state, command.id, command.outside_volume);
    case "purge":
      return purge(state, command.id);
  }
}

// ID của mọi mục mất theo khi xóa vĩnh viễn `id`.
export function purgedIds(state: ArchiveState, id: string): readonly string[] {
  const batch = batchOf(state, id);
  return batch?.root_id === id ? batchIds(batch) : [id];
}

// Hàng của trang Lưu trữ: lượt mới trước; trong lượt gốc trước, rồi Chương theo thứ tự kể, rồi bản thảo.
export function archiveRows(state: ArchiveState): ArchiveRow[] {
  const volumes = new Map(state.volumes.map((item) => [item.id, item]));
  const stories = new Map(state.stories.map((item) => [item.id, item.title]));
  const story = (id: string | null | undefined) => ({
    story_id: id ?? null,
    story_title: id ? (stories.get(id) ?? null) : null,
  });

  function row(id: string, batch: Batch): ArchiveRow | null {
    const base = {
      id,
      bare: true,
      day: batch.day,
      volume: null,
      place: null,
      number: null,
      carrier: null,
      parent: null,
      after: null,
      attached: [],
      kept: { chapters: 0, drafts: 0 },
      uses: 0,
    };
    const other = state.others.find((item) => item.id === id);
    if (other)
      return {
        ...base,
        ...story(other.story_id),
        kind: other.kind,
        name: other.name,
        place: other.place,
        attached: other.attached,
        uses: other.uses ?? 0,
      };
    const volume = volumes.get(id);
    if (volume) {
      const members = new Set(batch.member_ids);
      const { archivedChapters, archivedDrafts } = volumeContents(state, id);
      const split = (items: readonly { id: string }[]) => {
        const along = items.filter((item) => members.has(item.id)).length;
        return { along, kept: items.length - along };
      };
      const chapters = split(archivedChapters);
      const drafts = split(archivedDrafts);
      const attached: Group[] = [
        { code: "chapter", count: chapters.along },
        { code: "doc", count: drafts.along },
      ];
      return {
        ...base,
        ...story(volume.story_id),
        kind: "volume",
        name: volume.title,
        bare: false,
        number: volume.number,
        after:
          state.volumes
            .slice(0, state.volumes.indexOf(volume))
            .filter(
              (item) =>
                item.story_id === volume.story_id && isActive(state, item.id),
            )
            .at(-1)?.number ?? null,
        attached: attached.filter(({ count }) => count > 0),
        kept: { chapters: chapters.kept, drafts: drafts.kept },
      };
    }
    const chapter = state.chapters.find((item) => item.id === id);
    const item = chapter ?? state.drafts.find((draft) => draft.id === id);
    if (!item) return null;
    const home = item.volume_id ? volumes.get(item.volume_id) : undefined;
    const root = volumes.get(batch.root_id);
    const homeBatch = home ? batchOf(state, home.id) : undefined;
    return {
      ...base,
      ...story(item.story_id),
      kind: chapter ? "chapter" : "doc",
      name: chapter ? chapter.label : item.title,
      bare: !chapter || chapter.label === chapter.title,
      number: chapter?.number ?? null,
      volume: home ? { number: home.number, title: home.title } : null,
      carrier:
        batch.root_id !== id && root
          ? { id: root.id, number: root.number }
          : null,
      parent:
        batch.root_id === id && home && homeBatch
          ? row(home.id, homeBatch)
          : null,
      attached: chapter?.attached ?? [],
    };
  }

  const order = (id: string): number => {
    const at = state.chapters.find((item) => item.id === id);
    return at ? at.number : Number.POSITIVE_INFINITY;
  };
  return bySeq(state.batches).flatMap((batch) =>
    [
      batch.root_id,
      ...batch.member_ids.toSorted((left, right) => {
        const [a, b] = [order(left), order(right)];
        return a === b ? 0 : a - b;
      }),
    ].flatMap((id) => row(id, batch) ?? []),
  );
}

export interface ArchiveFilter {
  readonly query: string;
  readonly kind: string;
  // ID Truyện, `free` là mục độc lập, `all` là không lọc.
  readonly story: string;
}

export const ALL = "all";
export const FREE = "free";
export const NO_FILTER: ArchiveFilter = { query: "", kind: ALL, story: ALL };

export const isFiltered = (filter: ArchiveFilter): boolean =>
  filter.query.trim() !== "" || filter.kind !== ALL || filter.story !== ALL;

export function filterRows(
  rows: readonly ArchiveRow[],
  filter: ArchiveFilter,
  fold: (text: string) => string,
): readonly ArchiveRow[] {
  const query = fold(filter.query.trim());
  return rows.filter(
    (row) =>
      (filter.kind === ALL || row.kind === filter.kind) &&
      (filter.story === ALL || (row.story_id ?? FREE) === filter.story) &&
      fold(row.name).includes(query),
  );
}

export const pageCount = (count: number, size: number): number =>
  Math.max(1, Math.ceil(count / size));

// Hàng nhận focus khi `id` rời danh sách: hàng kế còn lại, không có thì hàng còn lại gần nhất phía trước.
export function nextFocus(
  before: readonly { readonly id: string }[],
  after: readonly { readonly id: string }[],
  id: string,
): string | null {
  const left = new Set(after.map((item) => item.id));
  const at = before.findIndex((item) => item.id === id);
  const stays = (item: { readonly id: string }) => left.has(item.id);
  const next =
    before.slice(at + 1).find(stays) ?? before.slice(0, at).findLast(stays);
  return next?.id ?? null;
}

// Hai bản tác động giống nhau thì hộp chưa cần xem lại.
export const sameGroups = (
  left: readonly Group[],
  right: readonly Group[],
): boolean =>
  left.length === right.length &&
  left.every(
    ({ code, count }, index) =>
      code === right[index]?.code && count === right[index]?.count,
  );
