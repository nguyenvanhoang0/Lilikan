// Phần của thanh trạng thái mà vỏ app giữ (phiếu P-E26): mục đang bật và hai nơi bấm tới.
import type { StatusItemId } from "../lib/features/resume/status";
import type { StoryId } from "../lib/types/gen/StoryId";

export interface LastBackup {
  // Giờ công bố của thế hệ gần nhất; `null` khi chưa có bản nào.
  readonly at: number | null;
  readonly failed: boolean;
}

export interface StudioStatusOptions {
  readonly enabled: Readonly<Record<StatusItemId, boolean>>;
  readonly ontoggle: (id: StatusItemId) => void;
  readonly readBackup: () => Promise<LastBackup | null>;
  readonly onreview: (story: StoryId) => void;
  readonly onbackup: () => void;
}
