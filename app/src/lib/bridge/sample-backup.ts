import type {
  BackupCommands,
  BackupGeneration,
  BackupJobStatus,
  BackupListing,
  BackupSample,
  BackupScope,
  BackupSettings,
  BackupStory,
  JobSubmission,
} from "./backup-commands";
import type { AppError } from "../types/gen/AppError";
import type { OpId } from "../types/gen/OpId";
import { ERROR_RETRY } from "../types/gen/codes";
import { PARAMS } from "../types/gen/params";

const INITIAL_VAULT = "D:\\Viết\\Kho Lilikan";
const DEFAULT_DESTINATION = "D:\\Sao lưu\\Lilikan";
const STORAGE_KEY = "lilikan.backup-sample";

export interface BackupSampleOptions {
  generations?: number;
  corrupt?: boolean;
  failOnce?: boolean;
  picker?: string;
  missing?: "workspace" | "no-workspace";
}

export function backupSampleOptions(
  params: URLSearchParams,
): BackupSampleOptions {
  const count = params.get("backup-generations");
  const missing = params.get("backup-missing");
  return {
    generations:
      count !== null && /^\d$/.test(count)
        ? Math.min(Number(count), PARAMS.goi.the_he_sao_luu)
        : undefined,
    corrupt: params.get("backup-corrupt") === "1",
    failOnce: params.get("backup-failure") === "1",
    picker: params.get("backup-picker") ?? undefined,
    missing:
      missing === "workspace" || missing === "no-workspace"
        ? missing
        : undefined,
  };
}

function error(
  code: keyof typeof ERROR_RETRY,
  reason_key?: string,
  field = "destination",
): AppError {
  return {
    code,
    retry: ERROR_RETRY[code],
    detail: null,
    fields: reason_key ? [{ field, reason_key }] : null,
  };
}

const MISSING_BACKUP: BackupListing = {
  state: "pending",
  generations: [],
  coverage: null,
};

interface SampleJob {
  status: BackupJobStatus;
  scope: string | null;
  cancellable: boolean;
  onFinish: () => void;
}

function scopeKey(scope: BackupScope): string {
  return scope.kind === "library" ? "library" : scope.id;
}

export function sampleBackup(
  storage: Storage,
  options: BackupSampleOptions,
  stories: () => BackupStory[],
) {
  const stored = storage.getItem(STORAGE_KEY);
  const settings: BackupSettings =
    stored === null
      ? { "backup.destination": "", "journal.in_backup": true }
      : (JSON.parse(stored) as BackupSettings);
  let listings = new Map<string, BackupListing>();
  const jobs = new Map<string, SampleJob>();
  const submissions = new Map<OpId, JobSubmission>();
  const vaultBackups = new Map<string, Map<string, BackupListing>>();
  let activeFolder = INITIAL_VAULT;
  vaultBackups.set(activeFolder, listings);
  const fixtureTime = Date.UTC(2026, 11, 12, 4, 44);
  const failingStory = options.failOnce ? stories()[1]?.id : undefined;
  let failedOnce = false;
  function pickedFolder(kind: Parameters<BackupSample["chooseFolder"]>[0]) {
    if (options.picker === "cancel") return null;
    if (options.picker === "onedrive") return "D:\\OneDrive\\Sao lưu";
    if (options.picker === "dropbox") return "D:\\Dropbox\\Sao lưu";
    if (options.picker === "other-vault") return "E:\\Viết\\Kho khác";
    if (kind === "relink") return "E:\\Viết\\Kho Lilikan";
    if (kind === "rebuild") return "E:\\Viết\\Kho Lilikan (dựng lại)";
    return DEFAULT_DESTINATION;
  }
  const folderPicker: BackupSample["chooseFolder"] = (kind) =>
    Promise.resolve(pickedFolder(kind));

  function generation(
    commit: number,
    published: number,
    id: string,
  ): BackupGeneration {
    return {
      id,
      directory: `${DEFAULT_DESTINATION}\\${id}`,
      commit_seq: commit,
      journal_included: settings["journal.in_backup"],
      published_utc_ms: published,
    };
  }

  function seed(count: number): BackupGeneration[] {
    return Array.from({ length: count }, (_, index) =>
      generation(
        412 - index * 57,
        fixtureTime - index * 86_400_000,
        `sample-generation-${index + 1}`,
      ),
    );
  }

  function covered(
    generations: BackupGeneration[],
    state: BackupListing["state"],
  ): BackupListing {
    const first = generations[0];
    return {
      state,
      generations,
      coverage: first
        ? { generation_id: first.id, commit_seq: first.commit_seq }
        : null,
    };
  }

  listings.set(
    "library",
    covered(
      seed(options.generations ?? 3),
      options.generations === 0 ? "pending" : "up_to_date",
    ),
  );
  const story = stories()[0];
  if (story) listings.set(story.id, covered(seed(1), "pending"));

  function queue(
    opId: OpId,
    cancellable: boolean,
    onFinish: () => void,
    failure: AppError | null = null,
    receipt: BackupJobStatus["receipt"] = null,
    scope: string | null = null,
  ): JobSubmission {
    const job = {
      status: {
        phase: "queued",
        item_count: 0,
        receipt: null,
        error: null,
      } as BackupJobStatus,
      scope,
      cancellable,
      onFinish: () => {
        onFinish();
        job.status = {
          phase: failure ? "failed" : "done",
          item_count: failure ? 0 : 3,
          receipt: failure ? null : receipt,
          error: failure,
        };
      },
    };
    const result = { status: "accepted", job_id: opId } as const;
    jobs.set(opId, job);
    submissions.set(opId, result);
    const interval = PARAMS.goi.chu_ky_hoi_tien_do;
    setTimeout(() => {
      if (job.status.phase === "queued")
        job.status = { ...job.status, phase: "running", item_count: 1 };
    }, interval);
    setTimeout(() => {
      if (job.status.phase === "running") job.onFinish();
    }, 2 * interval);
    return result;
  }

  function checkDestination(path: string) {
    if (
      path
        .split(/[\\/]/)
        .some((part) => /^(OneDrive|Dropbox)(?:$|\s-)/i.test(part))
    ) {
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
      throw error("io.unreadable", "synced_destination");
    }
  }

  const commands: BackupCommands = {
    cfgLocalGet({ key }) {
      return Promise.resolve({ value: settings[key] });
    },
    cfgLocalSet({ key, value }) {
      if (key === "backup.destination" && typeof value === "string") {
        checkDestination(value);
        settings[key] = value;
      } else if (key === "journal.in_backup" && typeof value === "boolean") {
        settings[key] = value;
      }
      storage.setItem(STORAGE_KEY, JSON.stringify(settings));
      return Promise.resolve({ value });
    },
    vaultBackupList({ scope }) {
      return Promise.resolve(listings.get(scopeKey(scope)) ?? MISSING_BACKUP);
    },
    async vaultBackupNow({ scope, destination, op_id }) {
      const prior = submissions.get(op_id);
      if (prior) return prior;
      const path = destination ?? (await folderPicker("backup"));
      if (path === null) return { status: "cancelled" };
      checkDestination(path);
      const key = scopeKey(scope);
      const original = listings.get(key) ?? MISSING_BACKUP;
      listings.set(key, { ...original, state: "running" });
      const failure =
        key === failingStory && !failedOnce
          ? error("op.timeout", "share_violation")
          : null;
      if (failure) failedOnce = true;
      return queue(
        op_id,
        true,
        () => {
          if (failure) {
            listings.set(key, { ...original, state: "failed" });
            return;
          }
          const next = generation(
            (original.coverage?.commit_seq ?? 0) + 1,
            Date.now(),
            op_id,
          );
          next.directory = `${path}\\${op_id}`;
          listings.set(
            key,
            covered(
              [next, ...original.generations].slice(
                0,
                PARAMS.goi.the_he_sao_luu,
              ),
              "up_to_date",
            ),
          );
        },
        failure,
        null,
        key,
      );
    },
    vaultBackupRestore({ op_id, package_directory }) {
      const prior = submissions.get(op_id);
      if (prior) return Promise.resolve(prior);
      const selected = listings
        .get("library")
        ?.generations.find((entry) => entry.directory === package_directory);
      const failure =
        selected === undefined || options.corrupt
          ? error("io.unreadable")
          : null;
      const folder = `${INITIAL_VAULT} (${selected?.commit_seq ?? 0})`;
      return Promise.resolve(
        queue(
          op_id,
          false,
          () => {
            if (!failure && !vaultBackups.has(folder))
              vaultBackups.set(folder, new Map());
          },
          failure,
          { vault_folder: folder },
        ),
      );
    },
    vaultJobStatus({ job_id }) {
      const job = jobs.get(job_id);
      if (!job) {
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
        throw error("notfound.object");
      }
      return Promise.resolve(job.status);
    },
    vaultJobCancel({ job_id }) {
      const job = jobs.get(job_id);
      if (
        !job ||
        !job.cancellable ||
        (job.status.phase !== "queued" && job.status.phase !== "running")
      )
        return Promise.resolve({ cancelled: false });
      const backup = job.scope === null ? undefined : listings.get(job.scope);
      if (job.scope !== null && backup)
        listings.set(job.scope, { ...backup, state: "pending" });
      job.status = {
        ...job.status,
        phase: "cancelled",
        error: error("op.cancelled"),
      };
      return Promise.resolve({ cancelled: true });
    },
    vaultFolderRelink({ op_id, vault_folder }) {
      const failure =
        options.picker === "other-vault" ? error("vault.id_mismatch") : null;
      return Promise.resolve(
        submissions.get(op_id) ??
          queue(
            op_id,
            false,
            () => {
              if (!failure) activeFolder = vault_folder;
            },
            failure,
            { vault_folder },
          ),
      );
    },
    vaultRebuildFolder({ op_id, destination }) {
      return Promise.resolve(
        submissions.get(op_id) ??
          queue(
            op_id,
            false,
            () => {
              activeFolder = destination;
            },
            null,
            { vault_folder: destination },
          ),
      );
    },
  };
  return {
    commands,
    chooseFolder: folderPicker,
    folder: () => activeFolder,
    stories,
    open(folder: string | null) {
      if (folder === null) return;
      const registered = vaultBackups.get(folder);
      if (registered) listings = registered;
      else vaultBackups.set(folder, listings);
      activeFolder = folder;
    },
  };
}
