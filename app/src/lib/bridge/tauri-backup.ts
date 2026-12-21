// Nối màn Cài đặt › Dữ liệu (P-B26) với các lệnh Tauri thật của P-B24 và N6 (P-B28).
import type {
  BackupCommands,
  BackupJobStatus,
  BackupSample,
  BackupSettings,
  BackupStory,
} from "./backup-commands";
import {
  cfgLocalGet,
  cfgLocalSet,
  libShelfList,
  vaultBackupList,
  vaultBackupNow,
  vaultBackupRestore,
  vaultFolderRelink,
  vaultJobCancel,
  vaultJobStatus,
  vaultRebuildFolder,
} from "./gen/commands";
import { pickVaultFolder } from "./vault";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

// Giá trị phiên bản mặc định khớp `with_backup_request` ở `src-tauri/src/backup/manual.rs`.
const DEFAULT_POLICY_VERSION = 1;
const DEFAULT_CONFIG_VERSION = 1;

function invalidSetting(detail: string): AppError {
  return {
    code: ERROR_CODE["internal.bug"],
    retry: ERROR_RETRY["internal.bug"],
    detail,
    fields: null,
  };
}

function parseSettingValue<K extends keyof BackupSettings>(
  key: K,
  value: JsonValue,
): BackupSettings[K] {
  if (key === "backup.destination" && typeof value === "string") {
    return value as BackupSettings[K];
  }
  if (key === "journal.in_backup" && typeof value === "boolean") {
    return value as BackupSettings[K];
  }
  // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu sinh.
  throw invalidSetting(`unexpected local setting value type for ${key}`);
}

function parseReceipt(receipt: JsonValue | null): BackupJobStatus["receipt"] {
  if (
    typeof receipt === "object" &&
    receipt !== null &&
    !Array.isArray(receipt) &&
    "vault_folder" in receipt &&
    typeof receipt.vault_folder === "string"
  ) {
    return { vault_folder: receipt.vault_folder };
  }
  return null;
}

async function loadShelfStories(): Promise<BackupStory[]> {
  const collected: BackupStory[] = [];
  let offset = 0;
  for (;;) {
    const page = await libShelfList({
      offset: offset === 0 ? null : offset,
      limit: null,
      title_filter: null,
      sort: null,
    });
    for (const story of page.stories) {
      collected.push({ id: story.story_id, title: story.title });
    }
    offset += page.stories.length;
    if (page.stories.length === 0 || offset >= page.total_stories) break;
  }
  return collected;
}

export interface TauriBackupContext {
  folder(): string | null;
  folderAvailable(): boolean;
}

export function tauriBackup(context: TauriBackupContext): BackupSample {
  const commands: BackupCommands = {
    async cfgLocalGet({ key, target }) {
      const res = await cfgLocalGet({ key, target });
      return { value: parseSettingValue(key, res.value) };
    },
    async cfgLocalSet({ key, target, value, op_id }) {
      const res = await cfgLocalSet({ key, target, value, op_id });
      return { value: parseSettingValue(key, res.value) };
    },
    async vaultBackupList({ scope, destination }) {
      // Chốt 20/12 (P-B28): backup.destination rỗng thì không gọi vault_backup_list.
      if (destination === "") {
        return { state: "pending", generations: [], coverage: null };
      }
      const res = await vaultBackupList({ scope, destination });
      return {
        state: res.state,
        generations: res.generations,
        coverage: res.coverage
          ? {
              generation_id: res.coverage.generation_id,
              commit_seq: res.coverage.commit_seq,
            }
          : null,
      };
    },
    vaultBackupNow({ scope, destination, op_id }) {
      return vaultBackupNow({
        scope,
        destination: destination ?? null,
        op_id,
      });
    },
    async vaultBackupRestore({ package_directory, vault_folder, op_id }) {
      const res = await vaultBackupRestore({
        package_directory,
        vault_folder,
        op_id,
      });
      return res.status === "accepted"
        ? { status: "accepted", job_id: res.job_id }
        : { status: "cancelled" };
    },
    async vaultJobStatus({ job_id }) {
      const res = await vaultJobStatus({ job_id });
      return {
        phase: res.phase,
        item_count: res.item_count,
        receipt: parseReceipt(res.receipt),
        error: res.error,
      };
    },
    vaultJobCancel({ job_id, op_id }) {
      return vaultJobCancel({ job_id, op_id });
    },
    vaultFolderRelink({ vault_folder, op_id }) {
      return vaultFolderRelink({ vault_folder, op_id });
    },
    vaultRebuildFolder({ destination, op_id }) {
      return vaultRebuildFolder({
        destination,
        op_id,
        policy_version: DEFAULT_POLICY_VERSION,
        config_version: DEFAULT_CONFIG_VERSION,
      });
    },
  };

  return {
    commands,
    folder: () => context.folder(),
    folderAvailable: () => context.folderAvailable(),
    stories: () => [],
    loadStories: loadShelfStories,
    // Chốt 20/12 (P-B28): dùng pickVaultFolder() thay wrapper sinh bị lệch chữ ký.
    chooseFolder: () => pickVaultFolder(),
  };
}
