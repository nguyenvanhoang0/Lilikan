// Nối màn Cài đặt › Dữ liệu (P-B26) và lối nối, dựng lại thư mục kho (P-E90) với các lệnh Tauri thật.
import type {
  BackupCommands,
  BackupJobStatus,
  BackupSample,
  BackupSettings,
  BackupStory,
  LaterOutcome,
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
  vaultStatus,
} from "./gen/commands";
import { onBackupChanged } from "./runtime";
import { pickVaultFolder } from "./vault";
import type { JournalRestore } from "../types/gen/JournalRestore";
import type { AppError } from "../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../types/gen/codes";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";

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

const JOURNAL_RESULTS: readonly JournalRestore[] = [
  "restored",
  "not_included",
  "missing",
  "damaged",
  "unreadable",
  "format_newer",
];

function parseReceipt(receipt: JsonValue | null): BackupJobStatus["receipt"] {
  if (
    typeof receipt === "object" &&
    receipt !== null &&
    !Array.isArray(receipt) &&
    "vault_folder" in receipt &&
    typeof receipt.vault_folder === "string"
  ) {
    const { backup_destination } = receipt;
    const journal = JOURNAL_RESULTS.find((item) => item === receipt.journal);
    return {
      vault_folder: receipt.vault_folder,
      backup_destination:
        typeof backup_destination === "string" ? backup_destination : null,
      settings_lost: receipt.settings_lost === true,
      replaced: receipt.replaced === true,
      old_copy_kept: receipt.old_copy_kept === true,
      // Hình dạng do lõi giữ; ca `the_sample_bridge_reports_later_writing_alike` so với tệp mẫu.
      ...("later" in receipt && {
        later: receipt.later as unknown as LaterOutcome,
      }),
      journal: journal ?? null,
    };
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
}

export function tauriBackup(context: TauriBackupContext): BackupSample {
  const commands: BackupCommands = {
    async cfgLocalGet({ key, target }) {
      const res = await cfgLocalGet({ key, target });
      return { value: parseSettingValue(key, res.value) };
    },
    async cfgLocalSet({ key, target, value, op_id }) {
      // Xác thực đích qua lệnh liệt kê sẵn có trước khi ghi để không làm mất nơi lưu cũ (MHT-09, B4).
      if (
        key === "backup.destination" &&
        typeof value === "string" &&
        value !== ""
      ) {
        await vaultBackupList({
          scope: { kind: "library" },
          destination: value,
        });
      }
      const res = await cfgLocalSet({ key, target, value, op_id });
      return { value: parseSettingValue(key, res.value) };
    },
    async vaultBackupList({ scope, destination }) {
      const res = await vaultBackupList({
        scope,
        destination: destination ?? null,
      });
      return {
        destination: res.destination,
        follows_vault: res.follows_vault,
        same_drive: res.same_drive,
        unavailable: res.unavailable,
        vault_folder_unavailable: res.vault_folder_unavailable,
        state: res.state,
        // P-A35 trả thế hệ từ cũ tới mới; giao diện chọn phần tử đầu làm bản mới nhất.
        generations: [...res.generations].reverse(),
        coverage: res.coverage
          ? {
              generation_id: res.coverage.generation_id,
              commit_seq: res.coverage.commit_seq,
            }
          : null,
        failure: res.failure,
      };
    },
    vaultBackupNow({ scope, destination, op_id }) {
      return vaultBackupNow({
        scope,
        destination: destination ?? null,
        op_id,
      });
    },
    async vaultBackupRestore({
      package_directory,
      vault_folder,
      include_later = false,
      op_id,
    }) {
      const res = await vaultBackupRestore({
        package_directory,
        vault_folder,
        include_later,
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
      // Cùng hai phiên bản với lượt sao lưu tay.
      return vaultRebuildFolder({
        destination,
        op_id,
        policy_version: 1,
        config_version: 1,
      });
    },
  };

  return {
    commands,
    folder: () => context.folder(),
    folderExists: async () => (await vaultStatus({ path: null })).folder_exists,
    stories: () => [],
    loadStories: loadShelfStories,
    // Chốt 20/12 (P-B28): dùng pickVaultFolder() thay wrapper sinh bị lệch chữ ký.
    chooseFolder: () => pickVaultFolder(),
    onchanged(handler) {
      const listening = onBackupChanged(handler).catch(() => undefined);
      return () => void listening.then((stop) => stop?.());
    },
  };
}
