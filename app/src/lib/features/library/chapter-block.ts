// Khối danh sách Chương mà `App.svelte` ghép vào trang Truyện và trang Quyển (phiếu P-E02). Thư viện không import màn
// cấu trúc (RG-06), chỉ vẽ snippet nhận từ vỏ; không có snippet thì vẽ `ChapterList`.
import type { Snippet } from "svelte";
import type { Chapter } from "../../types/gen/Chapter";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { DocId } from "../../types/gen/DocId";
import type { VolumeId } from "../../types/gen/VolumeId";
import type { StoryRead } from "./library-adapter";

export interface ChapterBlock extends StoryRead {
  // `null`: các Chương ngoài Quyển.
  readonly volumeId: VolumeId | null;
  // Tên danh sách và câu khi chưa có Chương, đã dịch.
  readonly label: string;
  readonly empty: string;
  readonly readOnly: boolean;
  // Ô tên của một Chương trong danh sách.
  readonly name: Snippet<[ChapterId]>;
  readonly open: (docId: DocId) => void;
  // Đọc lại mà chưa đưa lên trang.
  readonly read: () => Promise<StoryRead>;
  readonly show: (read: StoryRead) => void;
  // Đọc lại tại chỗ. Trang đã gỡ thì nhờ vỏ báo trang đang hiện đọc lại.
  readonly refresh: () => Promise<void>;
  readonly focusHeading: () => void;
  // Tiêu đề khối, khi khối vẽ nút cùng hàng với nó.
  readonly heading?: Snippet;
}

// Chia Chương theo Quyển bằng một lượt duyệt.
export function chaptersByVolume(
  chapters: readonly Chapter[],
): ReadonlyMap<VolumeId | null, Chapter[]> {
  const groups = new Map<VolumeId | null, Chapter[]>();
  for (const chapter of chapters) {
    const group = groups.get(chapter.volume_id);
    if (group) group.push(chapter);
    else groups.set(chapter.volume_id, [chapter]);
  }
  return groups;
}
