import { scopeKey } from "./backup-commands";
import type {
  BackupCommands,
  BackupFailure,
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
import type { VaultFolderBackup } from "../types/gen/VaultFolderBackup";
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
  // Mở app khi chưa có kho nào; thư mục tác giả chọn có đúng thứ này (P-E71).
  found?: VaultFolderBackup["kind"] | "registered";
}

const FOUND_KINDS = [
  "library",
  "registered",
  "stories_only",
  "unreadable",
  "none",
] as const;

export function backupSampleOptions(
  params: URLSearchParams,
): BackupSampleOptions {
  const count = params.get("backup-generations");
  const missing = params.get("backup-missing");
  const found = params.get("backup-found");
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
    found: FOUND_KINDS.find((kind) => kind === found),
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
  failure: null,
};

export interface SampleBackupRun {
  readonly scope: BackupScope;
  readonly title?: string;
  // Giờ công bố của gói; chỉ dùng khi lượt thành công.
  readonly at?: number;
  readonly error?: AppError | null;
  // Nơi lưu không còn đọc được: mất cả danh sách gói của mọi phạm vi.
  readonly unreadable?: boolean;
}

interface SampleJob {
  status: BackupJobStatus;
  onCancel?: () => void;
  onFinish: () => void;
}

type VaultListings = Map<string, Map<string, BackupListing>>;
type JobOutcome = Pick<BackupJobStatus, "receipt" | "error">;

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
  let destinations: VaultListings = new Map();
  const jobs = new Map<string, SampleJob>();
  const submissions = new Map<OpId, JobSubmission>();
  const vaultBackups = new Map<string, VaultListings>();
  // Như adapter: nhớ lỗi của lượt gần nhất theo phạm vi, ở nơi lưu đang dùng.
  let failures: (BackupFailure & { destination: string })[] = [];
  const watchers = new Set<() => void>();
  let activeFolder = INITIAL_VAULT;
  let folderAvailable = options.missing === undefined;
  vaultBackups.set(activeFolder, destinations);

  function connectFolder(folder: string) {
    vaultBackups.delete(activeFolder);
    vaultBackups.set(folder, destinations);
    activeFolder = folder;
    folderAvailable = true;
  }
  const fixtureTime = Date.UTC(2026, 11, 12, 4, 44);
  const failingStory = options.failOnce ? stories()[1]?.id : undefined;
  let failedOnce = false;
  function pickedFolder(kind: Parameters<BackupSample["chooseFolder"]>[0]) {
    if (options.picker === "cancel") return null;
    if (options.picker === "onedrive") return "D:\\OneDrive\\Sao lưu";
    if (options.picker === "dropbox") return "D:\\Dropbox\\Sao lưu";
    if (options.picker === "local-other" && kind === "backup")
      return "E:\\Sao lưu";
    if (options.picker === "other-vault") return "E:\\Viết\\Kho khác";
    if (kind === "vault") return "E:\\Viết\\Kho chép sang";
    if (kind === "restore") return "E:\\Viết\\Kho phục hồi";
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
      failure: null,
    };
  }

  // Kết thúc một lượt: nhớ hoặc bỏ lỗi của phạm vi rồi báo.
  function record(scope: BackupScope, title: string, failed: AppError | null) {
    const destination = settings["backup.destination"];
    failures = failures.filter(
      (item) => scopeKey(item.scope) !== scopeKey(scope),
    );
    if (failed) failures.push({ scope, title, error: failed, destination });
    for (const watcher of watchers) watcher();
  }

  const initialListings = new Map<string, BackupListing>();
  destinations.set(DEFAULT_DESTINATION, initialListings);
  initialListings.set(
    "library",
    covered(
      seed(options.generations ?? 3),
      options.generations === 0 ? "pending" : "up_to_date",
    ),
  );
  const story = stories()[0];
  if (story) initialListings.set(story.id, covered(seed(1), "pending"));

  function queue(
    opId: OpId,
    onFinish: () => Partial<JobOutcome> | void,
    onCancel?: () => void,
  ): JobSubmission {
    const job = {
      status: {
        phase: "queued",
        item_count: 0,
        receipt: null,
        error: null,
      } as BackupJobStatus,
      onCancel,
      onFinish: () => {
        const { error: failure = null, receipt = null } = onFinish() ?? {};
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

  function saveSettings() {
    storage.setItem(STORAGE_KEY, JSON.stringify(settings));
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
      saveSettings();
      return Promise.resolve({ value });
    },
    vaultBackupList({ scope, destination }) {
      const listings = destinations.get(destination || DEFAULT_DESTINATION);
      const failure = folderAvailable
        ? failures.find(
            (item) => item.destination === settings["backup.destination"],
          )
        : undefined;
      return Promise.resolve({
        ...(listings?.get(scopeKey(scope)) ?? MISSING_BACKUP),
        failure: failure
          ? { scope: failure.scope, title: failure.title, error: failure.error }
          : null,
      });
    },
    async vaultBackupNow({ scope, destination, op_id }) {
      const prior = submissions.get(op_id);
      if (prior) return prior;
      if (!folderAvailable) {
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
        throw error("conflict.state");
      }
      const path = destination ?? (await folderPicker("backup"));
      if (path === null) return { status: "cancelled" };
      checkDestination(path);
      if (destination === undefined) {
        settings["backup.destination"] = path;
        saveSettings();
      }
      const key = scopeKey(scope);
      let listings = destinations.get(path);
      if (!listings) {
        listings = new Map();
        destinations.set(path, listings);
      }
      const original = listings.get(key) ?? MISSING_BACKUP;
      listings.set(key, { ...original, state: "running" });
      const title =
        stories().find((item) => item.id === scopeKey(scope))?.title ?? "";
      const failure =
        key === failingStory && !failedOnce
          ? error("op.timeout", "share_violation")
          : null;
      if (failure) failedOnce = true;
      return queue(
        op_id,
        () => {
          if (failure) {
            listings.set(key, { ...original, state: "failed" });
            record(scope, title, failure);
            return { error: failure };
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
          record(scope, title, null);
        },
        () => listings.set(key, { ...original, state: "pending" }),
      );
    },
    vaultBackupRestore({ op_id, package_directory, vault_folder }) {
      const prior = submissions.get(op_id);
      if (prior) return Promise.resolve(prior);
      if (vault_folder !== null) checkDestination(vault_folder);
      const selected = [...destinations.values()]
        .flatMap((listings) => listings.get("library")?.generations ?? [])
        .find((entry) => entry.directory === package_directory);
      return Promise.resolve(
        queue(op_id, () => {
          if (selected === undefined || options.corrupt)
            return { error: error("io.unreadable") };
          const base = `${INITIAL_VAULT} (${selected.commit_seq})`;
          let folder = vault_folder ?? base;
          if (vault_folder !== null && vaultBackups.has(folder))
            return { error: error("conflict.state") };
          for (let copy = 2; vaultBackups.has(folder); copy += 1)
            folder = `${base} (${copy})`;
          vaultBackups.set(folder, new Map());
          return { receipt: { vault_folder: folder } };
        }),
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
        !job.onCancel ||
        (job.status.phase !== "queued" && job.status.phase !== "running")
      )
        return Promise.resolve({ cancelled: false });
      job.onCancel();
      job.status = {
        ...job.status,
        phase: "cancelled",
        error: error("op.cancelled"),
      };
      return Promise.resolve({ cancelled: true });
    },
    vaultFolderRelink({ op_id, vault_folder }) {
      return Promise.resolve(
        submissions.get(op_id) ??
          queue(op_id, () => {
            if (options.picker === "other-vault")
              return { error: error("vault.id_mismatch") };
            connectFolder(vault_folder);
            return { receipt: { vault_folder } };
          }),
      );
    },
    vaultRebuildFolder({ op_id, destination }) {
      return Promise.resolve(
        submissions.get(op_id) ??
          queue(op_id, () => {
            connectFolder(destination);
            return { receipt: { vault_folder: destination } };
          }),
      );
    },
  };
  return {
    commands,
    chooseFolder: folderPicker,
    folder: () => activeFolder,
    folderAvailable: () => folderAvailable,
    stories,
    registered: (folder: string) => vaultBackups.has(folder),
    found(): VaultFolderBackup {
      const kind = options.found ?? "none";
      if (kind === "unreadable") {
        return { kind, error: error("io.unreadable") };
      }
      if (kind === "none" || kind === "stories_only") return { kind };
      return {
        kind: "library",
        generations: seed(options.generations ?? 3).map((entry) => ({
          ...entry,
          story_count: stories().length,
        })),
        newer_unreadable: false,
        other_vaults: false,
        registered_folder: kind === "registered" ? INITIAL_VAULT : null,
      };
    },
    onchanged(handler: () => void) {
      watchers.add(handler);
      return () => void watchers.delete(handler);
    },
    // Cho bộ thử: kết thúc một lượt tự động ở nơi lưu đang dùng, vì cầu mẫu không tự sao lưu.
    settle({
      scope,
      title = "",
      at = Date.now(),
      error: failed = null,
      unreadable = false,
    }: SampleBackupRun) {
      const path = settings["backup.destination"];
      const listings =
        destinations.get(path) ?? new Map<string, BackupListing>();
      const key = scopeKey(scope);
      const original = listings.get(key) ?? MISSING_BACKUP;
      if (unreadable) listings.clear();
      if (failed)
        listings.set(key, {
          ...MISSING_BACKUP,
          ...(unreadable ? {} : original),
          state: "failed",
        });
      else
        listings.set(
          key,
          covered(
            [
              generation(
                (original.coverage?.commit_seq ?? 0) + 1,
                at,
                `automatic-${key}-${at}`,
              ),
              ...original.generations,
            ],
            "up_to_date",
          ),
        );
      destinations.set(path, listings);
      record(scope, title, failed);
    },
    open(folder: string | null) {
      if (folder === null) return;
      const registered = vaultBackups.get(folder);
      if (registered) destinations = registered;
      else vaultBackups.set(folder, destinations);
      activeFolder = folder;
      folderAvailable = true;
    },
  };
}
