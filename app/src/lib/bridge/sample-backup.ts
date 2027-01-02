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
  LaterOutcome,
} from "./backup-commands";
import type { AppError } from "../types/gen/AppError";
import type { OpId } from "../types/gen/OpId";
import type { VaultBackupUnreadable } from "../types/gen/VaultBackupUnreadable";
import type { VaultBackupUnavailable } from "../types/gen/VaultBackupUnavailable";
import type { VaultCopyOf } from "../types/gen/VaultCopyOf";
import type { VaultFolderBackup } from "../types/gen/VaultFolderBackup";
import type { VaultRegistryItem } from "../types/gen/VaultRegistryItem";
import type { VaultRegistrySetPrimaryRes } from "../types/gen/VaultRegistrySetPrimaryRes";
import type { VaultWorkspaceCheckRes } from "../types/gen/VaultWorkspaceCheckRes";
import { ERROR_RETRY } from "../types/gen/codes";
import { PARAMS } from "../types/gen/params";
import { REGISTRY_STATES, type SampleRegistryState } from "./sample-registry";

const SAMPLE_VAULT_ID = "00000000-0000-4000-8000-0000000000a1";
export const INITIAL_VAULT = "D:\\Viết\\Kho Lilikan";
const DEFAULT_DESTINATION = "D:\\Sao lưu\\Lilikan";
const STORAGE_KEY = "lilikan.backup-sample";

export interface BackupSampleOptions {
  generations?: number;
  corrupt?: boolean;
  failOnce?: boolean;
  picker?: string;
  missing?: "workspace" | "no-workspace";
  // Vì sao thư mục kho không làm nơi lưu được, kể cả khi đang có mặt (P-E75, P-F71).
  vault?: VaultBackupUnavailable;
  // Nơi lưu cùng ổ với vùng dữ liệu của Lilikan.
  sameDrive?: boolean;
  // Mở app khi chưa có kho nào; thư mục tác giả chọn có đúng thứ này (P-E71).
  found?: VaultFolderBackup["kind"] | "registered";
  // Hai Truyện đầu được sao lưu sau mọi gói cả kho. `damaged`: gói mới nhất của cả hai hỏng, chỉ Truyện
  // đầu còn gói liền trước để lấy (P-G72).
  later?: "taken" | "damaged";
  // Kho mở chỉ đọc: từ chối ghi thiết lập và sao lưu như lõi; phục hồi vẫn được vì tạo kho mới.
  readOnly?: boolean;
  // Sổ kho vừa bị mất (P-C47).
  registry?: SampleRegistryState;
  // Bản làm việc của kho lần trước đã hỏng hoặc đang bị giữ (P-G11).
  // «chapter»: kho vẫn mở được, đọc Chương mới báo hỏng.
  workspace?: "damaged" | "busy" | "chapter";
}

const VAULT_PROBLEMS: readonly VaultBackupUnavailable[] = [
  "synced",
  "no_folder",
  "not_local",
];

const FOUND_KINDS = [
  "library",
  "registered",
  "stories_only",
  "unreadable",
  "none",
] as const;

const LATER_KINDS = ["taken", "damaged"] as const;
const WORKSPACES = ["damaged", "busy", "chapter"] as const;

export function backupSampleOptions(
  params: URLSearchParams,
): BackupSampleOptions {
  const count = params.get("backup-generations");
  const missing = params.get("backup-missing");
  const found = params.get("backup-found");
  const workspace = params.get("backup-workspace");
  const vault = params.get("backup-vault");
  const later = params.get("backup-later");
  const registry = params.get("backup-registry");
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
    vault: VAULT_PROBLEMS.find((problem) => problem === vault),
    sameDrive: params.get("backup-same-drive") === "1",
    found: FOUND_KINDS.find((kind) => kind === found),
    later: LATER_KINDS.find((kind) => kind === later),
    readOnly: params.get("vault") === "read-only",
    registry: REGISTRY_STATES.find((state) => state === registry),
    workspace: WORKSPACES.find((kind) => kind === workspace),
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
  unreadable: [],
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
  // Bản cũ mà lượt này không dùng được (P-G59). Vắng thì mọi bản đều đọc được.
  readonly rejected?: VaultBackupUnreadable[];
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
  let workspace = options.workspace;
  vaultBackups.set(activeFolder, destinations);
  // Sổ kho mẫu theo luật của lõi (phiếu P-G43): thứ tự mở, và kho nào dựng từ bản sao lưu của kho đang có.
  const known = new Map<
    string,
    {
      opened: number;
      openedAt: number | null;
      copy: VaultCopyOf | null;
      replacedBy: string | null;
      // Nơi sao lưu riêng của kho khi nó không phải kho đang mở.
      backup: string;
      // Lượt lưu có chữ mới sau cùng (phiếu P-F88, ca 24).
      written?: number;
    }
  >([
    [
      activeFolder,
      {
        opened: 1,
        openedAt: Date.now(),
        copy: null,
        replacedBy: null,
        backup: "",
      },
    ],
  ]);
  let openCount = 1;

  function markOpened(folder: string) {
    openCount += 1;
    // Mỗi kho có nơi sao lưu riêng: cất của kho vừa rời, lấy của kho vừa mở.
    const leaving = known.get(activeFolder);
    if (leaving) leaving.backup = settings["backup.destination"];
    const entry = known.get(folder);
    settings["backup.destination"] = entry?.backup ?? "";
    saveSettings();
    known.set(folder, {
      copy: null,
      replacedBy: null,
      backup: "",
      ...entry,
      opened: openCount,
      openedAt: Date.now(),
    });
  }

  // Đi theo dấu tới kho không còn dấu; rỗng khi chính `folder` là kho chính.
  function primaryOf(folder: string): string | null {
    let found = folder;
    for (let step = 0; step < known.size; step += 1) {
      const entry = known.get(found);
      const next = entry?.replacedBy ?? entry?.copy?.source_folder;
      if (next === undefined || !known.has(next)) break;
      found = next;
    }
    return found === folder ? null : found;
  }

  function connectFolder(folder: string) {
    vaultBackups.delete(activeFolder);
    // Gói trong thư mục kho đi theo thư mục.
    const inside = destinations.get(activeFolder);
    destinations.delete(activeFolder);
    if (inside) destinations.set(folder, inside);
    vaultBackups.set(folder, destinations);
    const entry = known.get(activeFolder);
    known.delete(activeFolder);
    if (entry) known.set(folder, entry);
    activeFolder = folder;
    folderAvailable = true;
  }

  function vaultProblem(): VaultBackupUnavailable | null {
    return folderAvailable ? (options.vault ?? null) : "missing";
  }

  function active(): {
    path: string | null;
    follows: boolean;
    unavailable: VaultBackupUnavailable | null;
  } {
    const chosen = settings["backup.destination"];
    const unavailable = vaultProblem();
    if (chosen !== "")
      return {
        path: chosen,
        follows: false,
        // Như lõi: tác giả tự chọn đúng thư mục kho thì thư mục mất cũng là tạm dừng (P-E90).
        unavailable:
          chosen === activeFolder && unavailable === "missing"
            ? unavailable
            : null,
      };
    const follows = unavailable === null || unavailable === "missing";
    return { path: follows ? activeFolder : null, follows, unavailable };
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
  let picks = 0;
  // `denied`: hộp chọn của hệ điều hành không mở được; `denied-again`: chỉ lượt đầu mở được.
  const folderPicker: BackupSample["chooseFolder"] = (kind) => {
    picks += 1;
    if (
      options.picker === "denied" ||
      (options.picker === "denied-again" && picks > 1)
    )
      // eslint-disable-next-line @typescript-eslint/prefer-promise-reject-errors -- Bridge IPC trả lỗi theo AppError.
      return Promise.reject(error("io.permission"));
    return Promise.resolve(pickedFolder(kind));
  };

  function generation(
    commit: number,
    published: number,
    id: string,
    place = DEFAULT_DESTINATION,
  ): BackupGeneration {
    return {
      id,
      directory: `${place}\\${id}`,
      commit_seq: commit,
      journal: settings["journal.in_backup"]
        ? { status: "present", through_utc_ms: published }
        : { status: "not_included" },
      published_utc_ms: published,
      checked: true,
    };
  }

  function seed(count: number, place?: string): BackupGeneration[] {
    return Array.from({ length: count }, (_, index) =>
      generation(
        412 - index * 57,
        fixtureTime - index * 86_400_000,
        `sample-generation-${index + 1}`,
        place,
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
      unreadable: [],
      coverage: first
        ? { generation_id: first.id, commit_seq: first.commit_seq }
        : null,
      failure: null,
    };
  }

  // Kết thúc một lượt: nhớ hoặc bỏ lỗi của phạm vi rồi báo.
  function record(scope: BackupScope, title: string, failed: AppError | null) {
    const destination = active().path ?? "";
    failures = failures.filter(
      (item) => scopeKey(item.scope) !== scopeKey(scope),
    );
    if (failed) failures.push({ scope, title, error: failed, destination });
    for (const watcher of watchers) watcher();
  }

  const libraryIn = (count: number) => ({
    kind: "library" as const,
    generations: seed(count)
      .map(withLater(DEFAULT_DESTINATION))
      .map((entry) => ({ ...entry, story_count: stories().length })),
    newer_unreadable: false,
    other_vaults: false,
    registered_folder: null,
  });

  // Như adapter: lỗi đầu tiên ở nơi lưu, trừ khi hỏi dòng Toàn Thư viện mà lỗi đó là của bản thảo độc lập.
  function firstFailure(scope: BackupScope, destination: string | null) {
    const here = failures.filter((item) => item.destination === destination);
    const own =
      scope.kind === "library" && here[0]?.scope.kind === "library_item"
        ? here.find((item) => item.scope.kind === "library")
        : undefined;
    return own ?? here[0];
  }

  // Kho mẫu đã có gói ở cả thư mục kho lẫn nơi mà hộp chọn trả về.
  const story = stories()[0];
  for (const place of [INITIAL_VAULT, DEFAULT_DESTINATION]) {
    const listings = new Map<string, BackupListing>();
    destinations.set(place, listings);
    listings.set(
      "library",
      covered(
        seed(options.generations ?? 3, place),
        options.generations === 0 ? "pending" : "up_to_date",
      ),
    );
    if (story) listings.set(story.id, covered(seed(1, place), "pending"));
    if (options.later)
      for (const [index, { id }] of stories().slice(0, 2).entries()) {
        // Gói hỏng không đọc được kê khai nên danh sách của lõi cũng không có nó.
        if (options.later === "damaged" && index === 1) continue;
        const evening = fixtureTime + (index + 1) * 3_600_000;
        const next = generation(420 + index, evening, `evening-${id}`, place);
        const before = listings.get(id)?.generations ?? [];
        listings.set(id, covered([next, ...before], "up_to_date"));
      }
  }

  // Như lõi: gói mới nhất của từng phạm vi khác ở cùng nơi lưu, chỉ tính gói chụp sau `commit`.
  function laterParts(place: string, commit: number) {
    return [...(destinations.get(place) ?? [])].flatMap(([id, listing]) => {
      const newest = listing.generations[0];
      return id !== "library" && newest && newest.commit_seq > commit
        ? [{ id, newest }]
        : [];
    });
  }

  function withLater(place: string) {
    return (entry: BackupGeneration): BackupGeneration => {
      const parts = laterParts(place, entry.commit_seq);
      if (parts.length === 0) return entry;
      const known = new Set(stories().map(({ id }) => id));
      const count = parts.filter(({ id }) => known.has(id)).length;
      const last = parts.reduce((left, right) =>
        right.newest.commit_seq > left.newest.commit_seq ? right : left,
      );
      return {
        ...entry,
        later: {
          stories: count,
          library_items: parts.length - count,
          latest_utc_ms: last.newest.published_utc_ms,
        },
      };
    };
  }

  function laterOutcome(place: string, commit: number): LaterOutcome {
    const titled = (id: string) => {
      const found = stories().find((item) => item.id === id);
      const kind = found ? ("story" as const) : ("library_item" as const);
      return { scope: { kind, id }, title: found?.title || null };
    };
    const lost = options.later === "damaged" ? stories().slice(1, 2) : [];
    return {
      merged: laterParts(place, commit).map(({ id, newest }) => ({
        ...titled(id),
        created_utc_ms: newest.published_utc_ms,
        fell_back: options.later === "damaged" && id === stories()[0]?.id,
      })),
      skipped: lost.map(({ id }) => ({
        ...titled(id),
        error_code: "io.unreadable",
      })),
    };
  }

  // Mốc tăng chung cho cả kho, nên gói chụp sau luôn có mốc lớn hơn mọi gói trước.
  function nextCommit(): number {
    const taken = [...destinations.values()].flatMap((listings) =>
      [...listings.values()].flatMap(({ generations }) =>
        generations.map((entry) => entry.commit_seq),
      ),
    );
    return Math.max(0, ...taken) + 1;
  }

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
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
      if (options.readOnly) throw error("vault.read_only");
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
      const { path, follows, unavailable } = active();
      // Như lõi: gửi đúng nơi đang tạm dừng thì cũng không đọc thư mục đang mất.
      const place =
        unavailable !== null && (destination ?? path) === path
          ? null
          : (destination ?? path);
      const listings = place === null ? undefined : destinations.get(place);
      const failure =
        unavailable === "missing" ? undefined : firstFailure(scope, path);
      const listing = listings?.get(scopeKey(scope)) ?? MISSING_BACKUP;
      return Promise.resolve({
        destination: path,
        follows_vault: follows,
        same_drive: path === null ? null : options.sameDrive === true,
        unavailable,
        vault_folder_unavailable: vaultProblem(),
        ...listing,
        generations:
          scope.kind === "library" && place !== null
            ? listing.generations.map(withLater(place))
            : listing.generations,
        failure: failure
          ? { scope: failure.scope, title: failure.title, error: failure.error }
          : null,
      });
    },
    async vaultBackupNow({ scope, destination, op_id }) {
      const prior = submissions.get(op_id);
      if (prior) return prior;
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
      if (options.readOnly) throw error("vault.read_only");
      if (active().unavailable === "missing") {
        // eslint-disable-next-line @typescript-eslint/only-throw-error -- Cùng kiểu AppError với cầu thật.
        throw error("conflict.state");
      }
      const known = destination ?? active().path;
      const path = known ?? (await folderPicker("backup"));
      if (path === null) return { status: "cancelled" };
      checkDestination(path);
      if (known === null) {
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
          if (!folderAvailable && path === activeFolder) {
            listings.set(key, original);
            return { error: error("io.unreadable", "target_lost") };
          }
          if (failure) {
            listings.set(key, { ...original, state: "failed" });
            record(scope, title, failure);
            return { error: failure };
          }
          const next = generation(nextCommit(), Date.now(), op_id);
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
    vaultBackupRestore({
      op_id,
      package_directory,
      vault_folder,
      include_later = false,
    }) {
      const prior = submissions.get(op_id);
      if (prior) return Promise.resolve(prior);
      if (vault_folder !== null) checkDestination(vault_folder);
      // Lõi kiểm đích trước khi đọc gói.
      const replaced =
        vault_folder === INITIAL_VAULT &&
        (workspace === "damaged" || workspace === "chapter");
      const refusal =
        vault_folder === null || replaced
          ? null
          : known.has(vault_folder)
            ? "folder_in_use"
            : destinations.has(vault_folder)
              ? "folder_not_empty"
              : null;
      // Gói của thư mục vừa dò còn đó dù đang mở kho nào.
      const selected = [...destinations.values()]
        .flatMap((listings) => listings.get("library")?.generations ?? [])
        .concat(options.found ? seed(options.generations ?? 3) : [])
        .find((entry) => entry.directory === package_directory);
      return Promise.resolve(
        queue(op_id, () => {
          if (refusal !== null)
            return { error: error("conflict.state", refusal, "vault_folder") };
          if (selected === undefined || options.corrupt)
            return { error: error("io.unreadable") };
          const place = package_directory.slice(
            0,
            package_directory.lastIndexOf("\\"),
          );
          const later = include_later
            ? laterOutcome(place, selected.commit_seq)
            : { merged: [], skipped: [] };
          if (replaced) {
            workspace = undefined;
            return {
              receipt: {
                vault_folder,
                backup_destination: settings["backup.destination"] || null,
                settings_lost: false,
                replaced,
                old_copy_kept: true,
                later,
                // Nhật ký tại máy còn nguyên nên được giữ.
                journal: "restored",
              },
            };
          }
          const base = `${INITIAL_VAULT} (${selected.commit_seq})`;
          let folder = vault_folder ?? base;
          for (let copy = 2; vaultBackups.has(folder); copy += 1)
            folder = `${base} (${copy})`;
          vaultBackups.set(folder, new Map());
          known.set(folder, {
            opened: 0,
            openedAt: null,
            replacedBy: null,
            backup: "",
            copy: {
              source_vault_id: SAMPLE_VAULT_ID,
              source_folder: activeFolder,
              backup_utc_ms: selected.published_utc_ms,
            },
          });
          return {
            receipt: {
              vault_folder: folder,
              backup_destination: null,
              settings_lost: false,
              replaced: false,
              old_copy_kept: false,
              later,
              journal:
                selected.journal.status === "present"
                  ? "restored"
                  : selected.journal.status,
            },
          };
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
    folderExists: () => Promise.resolve(folderAvailable),
    hasDestination: () => active().path !== null,
    stories,
    registered: (folder: string) => known.has(folder),
    // Kho lần trước mở không được khi bản làm việc hỏng hay đang bị giữ.
    unreadable: (folder: string | null) =>
      (workspace === "damaged" || workspace === "busy") &&
      (folder ?? INITIAL_VAULT) === INITIAL_VAULT,
    chapterUnreadable: () => workspace === "chapter",
    // Nơi tác giả tự chỉ có đúng thứ ở `?backup-found=`; «registered» là gói của kho khác.
    check(place: string | null): VaultWorkspaceCheckRes {
      if (workspace === undefined) return { state: "ok" };
      if (workspace === "busy") return { state: "busy" };
      return {
        state: "damaged",
        vault_folder: INITIAL_VAULT,
        backup:
          place !== null && options.found
            ? this.found()
            : libraryIn(options.generations ?? 3),
        other_vault: place !== null && options.found === "registered",
        workspace_lost: false,
      };
    },
    vaults: (): VaultRegistryItem[] =>
      [...known]
        .sort(([, left], [, right]) => right.opened - left.opened)
        .map(([folder, { openedAt, copy, written }]) => ({
          vault_folder: folder,
          last_opened_utc_ms: openedAt,
          folder_exists: folder !== activeFolder || folderAvailable,
          is_current: folder === activeFolder,
          copy_of: copy,
          primary_folder: primaryOf(folder),
          last_written_utc_ms: written ?? null,
          workspace: null,
          last_modified_utc_ms: null,
          chapter_count: null,
        })),
    // Lõi chỉ ghi lượt đầu của phiên và lúc đóng kho; kho mẫu ghi mọi lượt.
    markWritten() {
      const entry = known.get(activeFolder);
      if (entry) entry.written = Date.now();
    },
    setPrimary(
      folder: string,
      take?: boolean,
    ): VaultRegistrySetPrimaryRes | null {
      const entry = known.get(folder);
      if (entry === undefined) return null;
      const previous = known.get(primaryOf(folder) ?? "");
      if (previous === undefined) return { status: "done" };
      if (previous.backup !== "" && take === undefined)
        return { status: "ask_backup", destination: previous.backup };
      if (previous.backup !== "" && take) {
        settings["backup.destination"] = previous.backup;
        saveSettings();
        previous.backup = "";
      }
      entry.copy = null;
      entry.replacedBy = null;
      previous.replacedBy = folder;
      return { status: "done" };
    },
    found(): VaultFolderBackup {
      const kind = options.found ?? "none";
      if (kind === "unreadable") {
        return { kind, error: error("io.unreadable") };
      }
      if (kind === "none" || kind === "stories_only") return { kind };
      return {
        ...libraryIn(options.generations ?? 3),
        registered_folder: kind === "registered" ? INITIAL_VAULT : null,
      };
    },
    onchanged(handler: () => void) {
      watchers.add(handler);
      return () => void watchers.delete(handler);
    },
    // Cho bộ thử: ổ chứa thư mục kho bị rút khi app đang mở.
    loseFolder() {
      folderAvailable = false;
    },
    // Cho bộ thử: kết thúc một lượt tự động ở nơi lưu đang dùng, vì cầu mẫu không tự sao lưu.
    settle({
      scope,
      title = "",
      at = Date.now(),
      error: failed = null,
      unreadable = false,
      rejected = [],
    }: SampleBackupRun) {
      const path = active().path ?? "";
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
        listings.set(key, {
          ...covered(
            [
              generation(nextCommit(), at, `automatic-${key}-${at}`),
              ...original.generations,
            ],
            "up_to_date",
          ),
          unreadable: rejected,
        });
      destinations.set(path, listings);
      record(scope, title, failed);
    },
    open(folder: string | null) {
      if (folder === null) return;
      const registered = vaultBackups.get(folder);
      if (registered) destinations = registered;
      else vaultBackups.set(folder, destinations);
      markOpened(folder);
      activeFolder = folder;
      folderAvailable = true;
    },
  };
}
