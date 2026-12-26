// Những gì trang Quyển cần để lưu trữ và xóa (phiếu P-B80), tính từ trạng thái của kho.
import {
  batchOf,
  isEmptyVolume,
  volumeContents,
  type ArchiveChapter,
  type ArchiveDraft,
  type ArchiveState,
  type ArchiveVolume,
} from "./archive";

export type VolumePresence = "active" | "archived" | "ungrouped" | "purged";

export interface VolumeView {
  readonly volume: ArchiveVolume;
  readonly story_title: string;
  readonly presence: VolumePresence;
  readonly chapters: readonly ArchiveChapter[];
  readonly drafts: readonly ArchiveDraft[];
  readonly archivedChapters: number;
  readonly archivedDrafts: number;
  // Không còn gì để hỏi: xóa ngay.
  readonly empty: boolean;
  // Số mục đi cùng Quyển trong lượt lưu trữ.
  readonly along: number;
  // Số các Chương đã ra ngoài Quyển và số bản thảo đã về Truyện, khi Quyển bị xóa.
  readonly released: {
    readonly chapters: readonly number[];
    readonly drafts: number;
  };
  // Quyển đang dùng khác của Truyện, để có chỗ đi khi Quyển này không còn.
  readonly fallback: ArchiveVolume | null;
}

export function volumeView(
  state: ArchiveState,
  volumeId: string,
): VolumeView | null {
  const gone = state.gone.find((item) => item.volume.id === volumeId);
  const volume =
    state.volumes.find((item) => item.id === volumeId) ?? gone?.volume;
  if (!volume) return null;
  const batch = batchOf(state, volumeId);
  const contents = volumeContents(state, volumeId);
  return {
    volume,
    story_title:
      state.stories.find((item) => item.id === volume.story_id)?.title ?? "",
    presence: gone?.how ?? (batch ? "archived" : "active"),
    chapters: contents.chapters,
    drafts: contents.drafts,
    archivedChapters: contents.archivedChapters.length,
    archivedDrafts: contents.archivedDrafts.length,
    empty: isEmptyVolume(state, volume),
    along: batch?.member_ids.length ?? 0,
    released: { chapters: gone?.chapters ?? [], drafts: gone?.drafts ?? 0 },
    fallback:
      state.volumes.find(
        (item) =>
          item.id !== volumeId &&
          item.story_id === volume.story_id &&
          !batchOf(state, item.id),
      ) ?? null,
  };
}

const ids = (items: readonly { readonly id: string }[]): string =>
  items.map(({ id }) => id).join();

export const sameContents = (left: VolumeView, right: VolumeView): boolean =>
  ids(left.chapters) === ids(right.chapters) &&
  ids(left.drafts) === ids(right.drafts) &&
  left.archivedChapters === right.archivedChapters &&
  left.archivedDrafts === right.archivedDrafts;
