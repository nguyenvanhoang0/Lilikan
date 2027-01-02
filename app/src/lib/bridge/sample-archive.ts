// Lưu trữ của cầu mẫu (phiếu P-E20): cùng thứ tự, con trỏ, phép đếm và mã lỗi với `vault_archive_list`,
// `vault_archive`, `vault_restore` của lõi. Hàng ở đây; nội dung của Truyện mẫu rời đi và trở lại qua `removal`.
import type { ArchiveCursor } from "../types/gen/ArchiveCursor";
import type { VaultArchiveItem } from "../types/gen/VaultArchiveItem";
import type { VaultArchiveListReq } from "../types/gen/VaultArchiveListReq";
import type { VaultArchiveListRes } from "../types/gen/VaultArchiveListRes";
import type { WritingCommands } from "./commands";
import type { sampleRemoval, SampleRemoved } from "./sample-removal";

// Hàng xếp sẵn theo thứ tự trong lượt; lõi suy thứ tự đó từ `sort_key`.
export interface SampleArchiveState {
  rows: VaultArchiveItem[];
  // Hàng đã rời Lưu trữ theo `op_id` của lượt khôi phục, để hoàn tác trả lại đúng chỗ.
  restored: Record<string, VaultArchiveItem[]>;
  // Nội dung Truyện mẫu đang nằm trong Lưu trữ (phiếu P-E33). Trống ở bản mẫu đã lưu trước đó.
  removed?: Record<string, SampleRemoved>;
}

type Commands = Pick<
  WritingCommands,
  | "vaultArchiveList"
  | "vaultArchivePreview"
  | "vaultArchive"
  | "vaultRestore"
  | "wikiProfileArchive"
  | "wikiProfileRestore"
  | "tlSceneArchive"
  | "tlSceneRestore"
  | "ideaArchive"
  | "ideaRestore"
>;

interface Host {
  readonly state: SampleArchiveState;
  readonly removal: ReturnType<typeof sampleRemoval>;
  readonly propositions: {
    readonly archivedRows: () => VaultArchiveItem[];
    readonly leaving: (chapters: readonly string[], hide: boolean) => void;
  };
  readonly ideas: Pick<WritingCommands, "ideaArchive" | "ideaRestore">;
  readonly scenes: Pick<WritingCommands, "tlSceneArchive" | "tlSceneRestore">;
  readonly wiki: Pick<
    WritingCommands,
    "wikiProfileArchive" | "wikiProfileRestore"
  >;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

export function archivePage(
  rows: readonly VaultArchiveItem[],
  req: VaultArchiveListReq,
): VaultArchiveListRes {
  const { scope_id, item_kinds, after, limit } = req;
  const scoped = rows
    .map((item, item_order) => ({ item, item_order }))
    .filter(({ item }) => scope_id === null || item.scope_id === scope_id);
  const counts = new Map<string, number>();
  if (after === null)
    for (const { item } of scoped)
      counts.set(item.item_kind, (counts.get(item.item_kind) ?? 0) + 1);
  const compare = (
    left: Pick<ArchiveCursor, "archived_utc_ms" | "root_id" | "item_order">,
    right: Pick<ArchiveCursor, "archived_utc_ms" | "root_id" | "item_order">,
  ) =>
    right.archived_utc_ms - left.archived_utc_ms ||
    left.root_id.localeCompare(right.root_id) ||
    left.item_order - right.item_order;
  const matching = scoped
    .map(({ item, item_order }) => ({
      item,
      key: {
        root_id: item.root_id,
        archived_utc_ms: item.archived_utc_ms,
        item_order,
      },
    }))
    .filter(
      ({ item, key }) =>
        (!item_kinds?.length || item_kinds.includes(item.item_kind)) &&
        (after === null || compare(key, after) > 0),
    )
    .sort((left, right) => compare(left.key, right.key));
  const page = matching.slice(0, limit);
  const last = page.at(-1);
  return {
    items: page.map(({ item }) => item),
    counts: Array.from(counts, ([item_kind, count]) => ({ item_kind, count })),
    next:
      matching.length > limit && last
        ? { ...last.key, sort_key: "", object_id: last.item.object_id }
        : null,
  };
}

export function sampleArchive(host: Host): Commands {
  const { state, removal, ideas, scenes, wiki, read, write, fail } = host;
  const find = (id: string) => state.rows.find((row) => row.object_id === id);

  function restore(opId: string, id: string, outside: boolean) {
    return write(opId, () => {
      const row = find(id) ?? fail("conflict.state");
      if (row.root_id !== id || (row.volume?.archived && !outside))
        fail("conflict.state");
      const back = state.rows.filter((item) => item.root_id === id);
      state.rows = state.rows
        .filter((item) => item.root_id !== id)
        .map((item) =>
          row.item_kind === "volume" && item.volume?.volume_id === id
            ? { ...item, volume: { ...item.volume, archived: false } }
            : item,
        );
      state.restored[opId] = back;
      removal.putBack(id, outside);
      return {};
    });
  }

  function putBack(opId: string, id: string, restoredBy: string | undefined) {
    return write(opId, () => {
      const back = restoredBy ? state.restored[restoredBy] : undefined;
      if (!back || find(id)) return fail("conflict.state");
      removal.remove(id);
      const archived_utc_ms = Date.now();
      state.rows = [
        ...state.rows,
        ...back.map((row) => ({ ...row, archived_utc_ms })),
      ];
      return {};
    });
  }

  function archive(opId: string, id: string, hideTurns: boolean) {
    return write(opId, () => {
      host.propositions.leaving([id], hideTurns);
      const kind = removal.preview(id).item_kind;
      if (kind === "volume") return fail("input.invalid");
      state.rows = [...state.rows, ...(removal.remove(id) ?? [])];
      return {};
    });
  }

  // Ba lệnh Lưu trữ của mô-đun không mang `undo_of_op_id`: trả lại lượt khôi phục gần nhất của mục.
  const lastRestore = (id: string) =>
    Object.keys(state.restored).findLast((opId) =>
      state.restored[opId]?.some((row) => row.object_id === id),
    );

  return {
    vaultArchiveList: (req) =>
      read(() =>
        archivePage([...state.rows, ...host.propositions.archivedRows()], req),
      ),
    vaultRestore: (req) =>
      restore(req.op_id, req.object_id, req.outside_volume),
    vaultArchivePreview: (req) => read(() => removal.preview(req.object_id)),
    vaultArchive: (req) =>
      req.undo_of_op_id === null
        ? archive(req.op_id, req.object_id, req.hide_turns === true)
        : putBack(req.op_id, req.object_id, req.undo_of_op_id),
    // Hồ sơ Wiki, cảnh của Timeline và ý tưởng mẫu ở kho riêng; ở đây chỉ nhận mục có hàng trong Lưu trữ.
    wikiProfileRestore: (req) =>
      find(req.profile_id) || state.restored[req.op_id]
        ? restore(req.op_id, req.profile_id, false)
        : wiki.wikiProfileRestore(req),
    wikiProfileArchive: (req) =>
      lastRestore(req.profile_id)
        ? putBack(req.op_id, req.profile_id, lastRestore(req.profile_id))
        : wiki.wikiProfileArchive(req),
    tlSceneRestore: (req) =>
      find(req.scene_id) || state.restored[req.op_id]
        ? restore(req.op_id, req.scene_id, false)
        : scenes.tlSceneRestore(req),
    tlSceneArchive: (req) =>
      lastRestore(req.scene_id)
        ? putBack(req.op_id, req.scene_id, lastRestore(req.scene_id))
        : scenes.tlSceneArchive(req),
    ideaRestore: (req) =>
      find(req.idea_id) || state.restored[req.op_id]
        ? restore(req.op_id, req.idea_id, false)
        : ideas.ideaRestore(req),
    ideaArchive: (req) =>
      lastRestore(req.idea_id)
        ? putBack(req.op_id, req.idea_id, lastRestore(req.idea_id))
        : ideas.ideaArchive(req),
  };
}
