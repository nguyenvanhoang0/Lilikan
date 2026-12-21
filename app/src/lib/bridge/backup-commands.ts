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
import type { OpId } from "../types/gen/OpId";

export type BackupScope = { kind: "library" } | { kind: "story"; id: string };
export function scopeKey(scope: BackupScope): string {
  return scope.kind === "library" ? scope.kind : scope.id;
}

export type BackupState = "up_to_date" | "pending" | "running" | "failed";

export interface BackupGeneration {
  id: string;
  directory: string;
  commit_seq: number;
  journal_included: boolean;
  published_utc_ms: number;
}

export interface BackupListing {
  state: BackupState;
  generations: BackupGeneration[];
  coverage: { generation_id: string; commit_seq: number } | null;
}

export interface BackupSettings {
  "backup.destination": string;
  "journal.in_backup": boolean;
}
type BackupSetting = keyof BackupSettings;

export type JobSubmission =
  { status: "accepted"; job_id: string } | { status: "cancelled" };

export interface BackupJobStatus {
  phase: "queued" | "running" | "done" | "failed" | "cancelled";
  item_count: number;
  receipt: { vault_folder?: string } | null;
  error: AppError | null;
}

// Kiểu dữ liệu mà màn mẫu dùng. Các wrapper trên main hiện trả unknown;
// phiếu nối dây sẽ chuyển các kiểu sinh sang đúng dữ liệu màn cần.
export interface BackupCommands {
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
  vaultBackupList(req: {
    scope: BackupScope;
    destination: string;
  }): Promise<BackupListing>;
  vaultBackupNow(req: {
    scope: BackupScope;
    destination?: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultBackupRestore(req: {
    package_directory: string;
    vault_folder: string | null;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultJobStatus(req: { job_id: string }): Promise<BackupJobStatus>;
  vaultJobCancel(req: {
    job_id: string;
    op_id: OpId;
  }): Promise<{ cancelled: boolean }>;
  vaultFolderRelink(req: {
    vault_folder: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
  vaultRebuildFolder(req: {
    destination: string;
    op_id: OpId;
  }): Promise<JobSubmission>;
}

export interface BackupStory {
  id: string;
  title: string;
}

export interface BackupSample {
  commands: BackupCommands;
  folder(): string | null;
  folderAvailable(): boolean;
  stories(): BackupStory[];
  loadStories?(): Promise<BackupStory[]>;
  chooseFolder(
    kind: "backup" | "restore" | "relink" | "rebuild",
  ): Promise<string | null>;
}
