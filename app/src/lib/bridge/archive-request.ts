// Yêu cầu lưu trữ mà trang Truyện, trang Quyển gửi cho luồng Lưu trữ (phiếu P-E33). Thư viện và cấu trúc không import
// màn Lưu trữ (RG-06): `App.svelte` nối `onarchive` của hai trang với `LiveArchive.svelte`.
import type { StoryId } from "../types/gen/StoryId";

export interface ArchiveResult {
  // `false`: Quyển trống đã bị xóa hẳn, không có trong Lưu trữ.
  readonly archived: boolean;
  // Số mục đi cùng.
  readonly count: number;
  // Mở trang Lưu trữ tới đúng mục; `null` khi mục không nằm ở đó.
  readonly view: (() => void) | null;
}

export interface ArchiveRequest {
  readonly kind: "chapter" | "doc" | "volume";
  readonly id: string;
  readonly story: { readonly id: StoryId; readonly title: string };
  // Tên đang lưu, trống là chưa đặt.
  readonly title: string;
  readonly number: number | null;
  // Quyển đang chứa; `null` là đặt thẳng trong Truyện, hoặc chính mục này là Quyển.
  readonly volume: { readonly number: number; readonly title: string } | null;
  // Đọc lại trang đang hiện Truyện này, kể cả khi trang gửi yêu cầu đã gỡ.
  readonly refresh: () => Promise<void>;
  // Mục đã rời trang, hoặc đã trở lại: trang tự đọc lại rồi đưa focus tới đúng chỗ.
  readonly onarchived: (result: ArchiveResult) => Promise<void>;
  readonly onundone: () => Promise<void>;
}
