// Phần của thanh trạng thái mà vỏ app giữ (phiếu P-E26): mục đang bật, giờ và lỗi sao lưu, hai nơi bấm tới.
import type {
  BackupFailure,
  BackupRecoverySource,
  BackupScope,
  BackupSettingsCommands,
  BackupSettingsSource,
} from "../lib/bridge/backup-commands";
import { uncheckedNote } from "../lib/features/settings/backup-text";
import type { RecoveryRun } from "../lib/features/settings/recovery-run.svelte";
import { t } from "../lib/i18n/translate";
import type { StatusItemId } from "../lib/features/resume/status";
import { PARAMS } from "../lib/types/gen/params";
import type { StoryId } from "../lib/types/gen/StoryId";

export interface LastBackup {
  // Giờ công bố của thế hệ gần nhất; `null` khi chưa có bản nào hoặc nơi lưu không đọc được.
  readonly at: number | null;
  readonly failed: boolean;
  // Nơi lưu là thư mục kho và thư mục đó đang mất (P-E90).
  readonly paused: boolean;
  // Câu về bản cũ chưa kiểm được của tài liệu đang viết và của Toàn Thư viện (P-G59).
  readonly note: string | null;
}

export interface StudioStatusOptions {
  readonly enabled: Readonly<Record<StatusItemId, boolean>>;
  readonly ontoggle: (id: StatusItemId) => void;
  // Độ dài Chương dự kiến đang chạy ở Cài đặt (phiếu P-E57), tính bằng tiếng.
  readonly chapterLength: number;
  // Phạm vi của tài liệu đang viết; `null` khi chưa biết thì chỉ đọc lỗi.
  readonly readBackup: (
    scope: BackupScope | null,
  ) => Promise<LastBackup | null>;
  // Tăng sau mỗi lượt sao lưu, tay hay tự động (phiếu P-E94).
  readonly backupChanges: number;
  readonly onreview: (story: StoryId) => void;
  readonly onbackup: () => void;
  // Nối lại hoặc dựng lại thư mục kho ngay ở Soạn thảo; vắng thì thanh chỉ báo. Thẻ của lượt đang chạy do vỏ giữ.
  readonly recovery:
    | { readonly source: BackupRecoverySource; readonly run: RecoveryRun }
    | undefined;
  readonly vaultFolder: string | null;
}

// Toàn Thư viện cũng phủ tài liệu đang viết, nên giờ là giờ mới hơn của hai phạm vi. Trả `null` khi không có nơi lưu nào dùng được.
export async function readLastBackup(
  commands: BackupSettingsCommands,
  scope: BackupScope | null,
): Promise<LastBackup | null> {
  const scopes: BackupScope[] = [{ kind: "library" }];
  if (scope) scopes.push(scope);
  const listings = await Promise.all(
    scopes.map((item) => commands.vaultBackupList({ scope: item })),
  );
  if (listings.every(({ destination }) => destination === null)) return null;
  const times = listings.flatMap(({ generations }) =>
    generations.map((entry) => entry.published_utc_ms),
  );
  return {
    at: scope === null || times.length === 0 ? null : Math.max(...times),
    failed: listings.some(({ failure }) => failure !== null),
    paused: listings.some(({ unavailable }) => unavailable === "missing"),
    note: uncheckedNote(listings.flatMap(({ unreadable }) => unreadable)),
  };
}

// Gọi `handler` một lần cho các lượt sao lưu kết thúc liền nhau: tạo bù 24 Truyện báo 24 lần, mà mỗi lần đọc lại là
// một lượt hỏi cả Toàn Thư viện (P-G59, ca 9). Trả hàm gỡ.
export function onBackupsSettled(
  source: Pick<BackupSettingsSource, "onchanged">,
  handler: () => void,
): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const stop = source.onchanged(() => {
    timer ??= setTimeout(() => {
      timer = undefined;
      handler();
    }, PARAMS.goi.chu_ky_hoi_tien_do);
  });
  return () => {
    clearTimeout(timer);
    stop();
  };
}

export async function readBackupFailure(
  commands: BackupSettingsCommands,
): Promise<BackupFailure | null> {
  const { failure } = await commands.vaultBackupList({
    scope: { kind: "library" },
  });
  return failure;
}

export function failedName({ scope, title }: BackupFailure): string {
  if (scope.kind === "library") return t("settings.backup.library");
  if (title !== "") return title;
  return scope.kind === "story"
    ? t("library.story.untitled")
    : t("studio.page.draft_untitled");
}
