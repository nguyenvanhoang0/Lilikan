// Các wrapper đã sinh; bản Tauri được nối vào màn ở P-B28 sau khi kiểu của B24/A35 lên main.
export {
  cfgLocalGet,
  cfgLocalSet,
  isAppError,
  vaultBackupList,
  vaultBackupNow,
  vaultBackupRestore,
  vaultFolderRelink,
  vaultJobCancel,
  vaultJobStatus,
  vaultRebuildFolder,
} from "./gen/commands";

import type { AppError } from "../types/gen/AppError";
import type { JournalRestore } from "../types/gen/JournalRestore";
import type { OpId } from "../types/gen/OpId";
import type { VaultBackupJournal } from "../types/gen/VaultBackupJournal";
import type { VaultBackupUnreadable } from "../types/gen/VaultBackupUnreadable";
import type { VaultBackupUnavailable } from "../types/gen/VaultBackupUnavailable";
import type { VaultLaterWriting } from "../types/gen/VaultLaterWriting";

// `library_item` là một bản thảo độc lập.
export type BackupScope =
  { kind: "library" } | { kind: "story" | "library_item"; id: string };
export function scopeKey(scope: BackupScope): string {
  return scope.kind === "library" ? scope.kind : scope.id;
}

export type BackupState = "up_to_date" | "pending" | "running" | "failed";

export interface BackupGeneration {
  id: string;
  directory: string;
  commit_seq: number;
  journal: VaultBackupJournal;
  published_utc_ms: number;
  // Truyện, bản thảo rời sao lưu sau thế hệ Toàn Thư viện này; vắng khi không có (P-G72).
  later?: VaultLaterWriting;
  // Lượt sao lưu gần nhất đã kiểm đủ nội dung; sai thì mới chỉ đọc kê khai (P-G59).
  checked: boolean;
}

export interface BackupListing {
  state: BackupState;
  generations: BackupGeneration[];
  // Bản có ở nơi lưu mà không dùng được, không nằm trong `generations`.
  unreadable: VaultBackupUnreadable[];
  coverage: { generation_id: string; commit_seq: number } | null;
  // Lỗi đầu tiên còn đúng ở nơi lưu đang dùng, có thể của phạm vi khác với phạm vi được hỏi.
  failure: BackupFailure | null;
}

// Kèm nơi lưu đang dùng. Màn đọc nơi lưu ở đây, không suy từ thiết lập rỗng: rỗng nghĩa là theo thư mục kho (P-E75).
export interface ActiveBackupListing extends BackupListing {
  // `null` khi không có nơi lưu nào dùng được.
  destination: string | null;
  follows_vault: boolean;
  // Cùng ổ với vùng dữ liệu của Lilikan; `null` khi không so được.
  same_drive: boolean | null;
  unavailable: VaultBackupUnavailable | null;
  // Lý do của chính thư mục kho, có cả khi đang dùng nơi lưu khác.
  vault_folder_unavailable: VaultBackupUnavailable | null;
}

export interface BackupFailure {
  scope: BackupScope;
  // Trống khi là Toàn Thư viện hoặc phạm vi chưa đặt tên.
  title: string;
  error: AppError;
}

export interface BackupSettings {
  "backup.destination": string;
  "journal.in_backup": boolean;
}
type BackupSetting = keyof BackupSettings;

export type JobSubmission =
  { status: "accepted"; job_id: string } | { status: "cancelled" };

// Kết quả lấy kèm phần viết sau bản đã chọn. `title` trống khi chưa đặt tên hoặc không có trong kho mới.
export interface LaterOutcome {
  merged: {
    scope: BackupScope;
    title: string | null;
    created_utc_ms: number;
    // Gói mới nhất hỏng, đã lấy gói liền trước.
    fell_back: boolean;
  }[];
  skipped: { scope: BackupScope; title: string | null; error_code: string }[];
}

export interface JobReceipt {
  vault_folder?: string;
  // Nơi sao lưu riêng trước đây trên máy này; chỉ có khi cần hỏi tác giả (P-G11, ca 10).
  backup_destination?: string | null;
  // Không đọc được thiết lập cũ của máy: kho đang dùng mặc định.
  settings_lost?: boolean;
  // Lượt này thay bản làm việc hỏng của chính kho đó, và bản cũ còn ở chỗ cất.
  replaced?: boolean;
  old_copy_kept?: boolean;
  // Phần viết sau bản đã chọn (P-G72).
  later?: LaterOutcome;
  // Chỉ có ở lượt phục hồi; `null` là lượt của bản app cũ, chưa biết nhật ký có về không.
  journal?: JournalRestore | null;
}

export interface BackupJobStatus {
  phase: "queued" | "running" | "done" | "failed" | "cancelled";
  item_count: number;
  receipt: JobReceipt | null;
  error: AppError | null;
}

export interface BackupSettingsCommands {
  cfgLocalGet<K extends BackupSetting>(req: {
    key: K;
    target: null;
  }): Promise<{ value: BackupSettings[K] }>;
  cfgLocalSet<K extends BackupSetting>(req: {
    key: K;
    target: null;
    value: BackupSettings[K];
    op_id: OpId;
  }): Promise<{ value: BackupSettings[K] }>;
  // Không gửi `destination` thì đọc ở nơi lưu đang dùng, và lỗi đọc nơi đó nằm trong kết quả.
  vaultBackupList(req: {
    scope: BackupScope;
    destination?: string;
  }): Promise<ActiveBackupListing>;
  vaultBackupNow(req: {
    scope: BackupScope;
    destination?: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultBackupRestore(req: {
    package_directory: string;
    vault_folder: string | null;
    include_later?: boolean;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultJobStatus(req: { job_id: string }): Promise<BackupJobStatus>;
  vaultJobCancel(req: {
    job_id: string;
    op_id: OpId;
  }): Promise<{ cancelled: boolean }>;
}

export interface BackupRecoveryCommands {
  vaultJobStatus(req: { job_id: string }): Promise<BackupJobStatus>;
  vaultFolderRelink(req: {
    vault_folder: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultRebuildFolder(req: {
    destination: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
}

// Kiểu dữ liệu đầy đủ cho cầu mẫu dùng chung giữa Cài đặt (2d) và màn phục hồi 4c.
export interface BackupCommands
  extends BackupSettingsCommands, BackupRecoveryCommands {}

export interface BackupStory {
  id: string;
  title: string;
}

export interface BackupSettingsSource {
  commands: BackupSettingsCommands;
  folder(): string | null;
  // Thư mục kho còn dùng được không, đọc lại lúc gọi vì ổ có thể rút hay cắm lại khi app đang mở (P-E90).
  folderExists(): Promise<boolean>;
  stories(): BackupStory[];
  loadStories?(): Promise<BackupStory[]>;
  chooseFolder(kind: "backup" | "restore"): Promise<string | null>;
  // Gọi `handler` sau mỗi lượt sao lưu, tay hay tự động, xong hay lỗi. Trả hàm gỡ.
  onchanged(handler: () => void): () => void;
}

export interface BackupRecoverySource {
  commands: BackupRecoveryCommands;
  chooseFolder(kind: "relink" | "rebuild"): Promise<string | null>;
}

export interface BackupSample
  extends BackupSettingsSource, BackupRecoverySource {
  commands: BackupCommands;
  chooseFolder(
    kind: "backup" | "restore" | "relink" | "rebuild" | "vault",
  ): Promise<string | null>;
}
