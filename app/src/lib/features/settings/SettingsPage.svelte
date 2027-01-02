<script lang="ts">
  import { tick, untrack } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import {
    scopeKey,
    type BackupGeneration,
    type JobReceipt,
  } from "../../bridge/backup-commands";
  import type {
    BackupJobStatus,
    BackupListing,
    BackupScope,
    BackupSample,
  } from "../../bridge/backup-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { VaultBackupUnavailable } from "../../types/gen/VaultBackupUnavailable";
  import { PARAMS } from "../../types/gen/params";
  import BackgroundJob from "../../ui/basic/BackgroundJob.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import Tabs from "../../ui/basic/Tabs.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import BackupWaiting from "./BackupWaiting.svelte";
  import CoverageTable from "./CoverageTable.svelte";
  import { topWork, type SlotWork } from "../../shell/work-slot";
  import RecoveryCard from "./RecoveryCard.svelte";
  import type { RecoveryKind, RecoveryRun } from "./recovery-run.svelte";
  import RecordingSettings from "./RecordingSettings.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import VaultFolderRecovery from "./VaultFolderRecovery.svelte";
  import {
    asAppError,
    backupDate,
    backupDay,
    backupError,
    brokenPackage,
    restoreError,
    failedState,
    middlePath,
    type BackupErrorAction,
  } from "./backup-text";
  import { JobRun, type Job, type RestoreIntent } from "./job-run.svelte";
  import type { ScopeRow } from "./scope-rows";
  import StateMark from "./StateMark.svelte";
  import VaultList from "./VaultList.svelte";
  import type { VaultRegistryItem } from "../../types/gen/VaultRegistryItem";
  import type { VaultListSource } from "./vault-list";
  import { parentFolder } from "./vault-path";

  interface Props {
    active: boolean;
    sample?: BackupSample;
    vaultFolder: string | null;
    // Thư mục kho còn dùng được; độc lập với việc sao lưu có tạm dừng không (P-E90, ca 8b).
    folderAvailable: boolean;
    // Kho mở chỉ đọc: không sao lưu, không đổi thiết lập được; phục hồi vẫn được vì tạo kho mới.
    readOnly?: boolean;
    onconnected: (folder: string) => void;
    // Lượt nối lại, dựng lại thư mục kho; vỏ giữ vì Soạn thảo cũng bắt đầu được.
    recovery?: RecoveryRun;
    // Việc nền của màn khác mà tác giả đang không ở đó: ô ở góc dưới nói cả các việc này.
    awayWork?: readonly SlotWork[];
    // Đóng thẻ lúc đang ở màn khác: nơi đó nhận lại con trỏ.
    onleave?: () => void;
    returnLabel: string;
    onreturn: () => void;
    onopen: (folder: string) => void;
    // Mở một kho trong danh sách trên máy.
    onopenlisted: (item: VaultRegistryItem) => void;
    // Mọi bản sao lưu ở nơi lưu đều hỏng: tìm ở thư mục khác, giữ nơi đặt kho mới đã chọn (phiếu P-F88, ca 1).
    onrescan: (place: string | null) => void;
    // Các kho trên máy và lối mở kho khác (phiếu P-G43).
    vaults?: VaultListSource;
    // Mở màn xuất Markdown (phiếu P-B97); không có thì ẩn khối «Nhập và xuất».
    onexport?: () => void;
    // Mở màn đó ngay ở khối «Xuất gói Truyện» (phiếu P-A90).
    onexportpackage?: () => void;
    // Mở màn nhập gói (phiếu P-E28).
    onimport?: () => void;
    // «Dữ liệu của bạn» ở Trợ giúp (phiếu P-F51). Có thì trang có thêm tab «Hoạt động trên máy này».
    onhelp?: () => void;
    // Nằm trong tab của Soạn thảo: tên ở thanh tab, không có lối rời trang (A1.2 #99, phiếu P-B77).
    grouped?: boolean;
    embedded?: boolean;
  }

  type Intent =
    { kind: "backup"; row: ScopeRow; destination: string } | RestoreIntent;

  let {
    active,
    sample,
    vaultFolder,
    folderAvailable,
    readOnly = false,
    onconnected,
    recovery,
    awayWork = [],
    onleave,
    returnLabel,
    onreturn,
    onopen,
    onopenlisted,
    onrescan,
    vaults,
    onexport,
    onexportpackage,
    onimport,
    onhelp,
    grouped = false,
    embedded = false,
  }: Props = $props();
  const backup = $derived(sample?.commands);
  const fullScope: BackupScope = { kind: "library" };
  const emptyListing: BackupListing = {
    state: "pending",
    generations: [],
    unreadable: [],
    coverage: null,
    failure: null,
  };

  let heading = $state<HTMLElement>();
  // Nơi lưu đang dùng; rỗng khi không có nơi nào dùng được.
  let destination = $state("");
  let followsVault = $state(false);
  // Nơi lưu trước lượt đổi, khi ở đó đã có bản sao lưu (phiếu P-F88, ca 4c).
  let formerDestination = $state<string | null>(null);
  // Nơi vừa đổi sang chưa có gói Toàn Thư viện: sao lưu ngay khi không còn lượt nào đang chạy.
  let firstBackupDue = $state(false);
  let sameDrive = $state(false);
  // Nơi lưu là thư mục kho và thư mục đó đang mất.
  let backupPaused = $state(false);
  // Lý do thư mục kho không làm nơi lưu được, có cả khi đang dùng nơi khác.
  let vaultFolderReason = $state<VaultBackupUnavailable | null>(null);
  let relink = $state(false);
  let rebuild = $state(false);
  let choosing = $state(false);
  const recovering = $derived(choosing || (recovery?.pending ?? false));
  // Đã đọc xong danh sách ở `destination`.
  let listed = $state(false);
  // Câu mở đầu nói về nơi lưu nên chờ đọc xong lần đầu.
  let destinationRead = $state(false);
  let journal = $state(true);
  let rows = $state.raw<ScopeRow[]>([]);
  let loading = $state(false);
  let refreshId = 0;
  let settingBusy = $state(false);
  let settingsError = $state<AppError | null>(null);
  // Đọc trạng thái sao lưu bị lỗi: nói ngay tại thẻ, không mở hộp.
  let listError = $state<AppError | null>(null);
  let errorOpen = $state(false);
  let restoreOpen = $state(false);
  // Nơi đặt kho mới tác giả đã chọn; chưa chọn thì gợi ý chỗ cạnh kho đang mở.
  let restoreParent = $state<string | null>(null);
  let restored = $state.raw<JobReceipt | null>(null);
  const besideVault = $derived.by(() => {
    const current = sample?.folder() ?? vaultFolder;
    return current === null ? null : parentFolder(current);
  });
  const run = new JobRun<Intent>();
  // Thư mục của các bản đã thử phục hồi mà không đọc được.
  const unreadable = new SvelteSet<string>();
  const job = $derived(run.job);
  let minimized = $state(false);
  // Kho vừa phục hồi xong lúc tác giả đang ở chỗ khác: mở thẻ mới hiện kết quả.
  let restoredAway = $state.raw<JobReceipt | null>(null);
  let cancelling = $state(false);
  // Lỗi của lượt sao lưu gần nhất theo phạm vi, còn cả khi đã đóng thẻ việc nền (phiếu P-E16). Ghi kèm nơi lưu
  // để lý do của ổ cũ không hiện cho ổ mới.
  const failures = new SvelteMap<
    string,
    { destination: string; error: AppError }
  >();
  // Lượt đầu tiên chọn nơi lưu ngay lúc chạy: nơi lưu chỉ biết sau lần đọc lại thiết lập.
  let firstFailure: { key: string; error: AppError } | null = null;
  let restoreButton = $state<HTMLElement>();
  // Dòng tác giả vừa bấm «Sao lưu ngay», và phạm vi vừa «Thử lại» ở thẻ: bảng giữ dòng đó, thẻ nói về phạm vi đó trước.
  let kept = $state<string | null>(null);
  let retried = $state<string | null>(null);
  // Nút đã mở việc đang hiện ở thẻ, để đóng thẻ thì con trỏ về lại đó.
  let opener: HTMLElement | null = null;
  let changeButton = $state<HTMLElement>();
  let jobToggle = $state<HTMLButtonElement>();

  const libraryRow = $derived(
    rows[0] ?? {
      scope: fullScope,
      title: t("settings.backup.library"),
      listing: emptyListing,
    },
  );
  const statusRow = $derived(
    rows.find(({ scope }) => scopeKey(scope) === retried) ??
      rows.find(({ listing }) => listing.state === "running") ??
      rows.find(({ listing }) => listing.state === "failed") ??
      rows.find(({ listing }) => listing.state === "pending") ??
      libraryRow,
  );
  const backupState = $derived(statusRow.listing.state);
  const failure = $derived.by(() => {
    if (backupState !== "failed") return undefined;
    const last = failures.get(scopeKey(statusRow.scope));
    return last?.destination === destination
      ? last.error
      : ownFailure(statusRow);
  });
  // Nhiều Truyện cùng chờ thì thẻ nói chung một câu và sao lưu cả Thư viện một lượt.
  const waiting = $derived(
    backupState === "pending" && scopeKey(statusRow.scope) !== retried
      ? rows.filter(
          ({ scope, listing }) =>
            scope.kind === "story" && listing.state === "pending",
        ).length
      : 0,
  );
  const cardRow = $derived(waiting > 1 ? libraryRow : statusRow);
  // Trạng thái ở thanh dưới, cùng câu với thanh của Soạn thảo.
  const stateLabel = $derived.by(() => {
    if (backupPaused) return t("resume.status.backup_paused");
    if (backupState === "failed") return failedState(failure);
    const at = lastPackage(statusRow)?.published_utc_ms;
    if (backupState === "pending" && at === undefined)
      return t("settings.backup.state.none");
    if (backupState !== "up_to_date" || at === undefined)
      return t(`settings.backup.state.${backupState}`);
    const { today, time } = backupDay(at);
    return t(`resume.status.item.last_backup${today ? "" : "_earlier"}`, {
      time,
    });
  });
  const cardTitle = $derived.by(() => {
    if (backupPaused) return t("settings.backup.card.paused");
    if (waiting > 1)
      return t("settings.backup.card.pending_many", { count: waiting });
    if (backupState === "up_to_date" && retried === null)
      return t("settings.backup.card.up_to_date");
    return t(
      `settings.backup.card.${backupState === "up_to_date" ? "done" : backupState}`,
      { scope: statusRow.title },
    );
  });
  const cardDetail = $derived.by(() => {
    if (backupPaused) return null;
    if (lastPackage(cardRow))
      return t(
        `settings.backup.detail.${waiting > 1 ? "pending_many" : backupState}`,
        { date: coverageDate(cardRow) },
      );
    return t(
      destination === ""
        ? "settings.backup.detail.empty_manual"
        : "settings.backup.detail.empty",
      { scope: cardRow.title },
    );
  });
  const reasonText = $derived(failure ? backupError(failure).message : null);
  const polling = $derived(run.polling);
  const jobError = $derived(
    job?.status.error
      ? job.intent.kind === "restore"
        ? restoreError(
            job.status.error,
            libraryRow.listing.generations.some(
              ({ directory }) => !unreadable.has(directory),
            ),
          )
        : backupError(job.status.error)
      : null,
  );
  const jobTitle = $derived(
    job?.intent.kind === "backup"
      ? t("settings.job.backup", { scope: job.intent.row.title })
      : t("settings.restore.title"),
  );

  // Ô ở góc dưới khi thẻ đã thu gọn: nói về đúng việc đó, kể cả lúc đã xong hay lỗi.
  const jobState = $derived.by((): BackupListing["state"] => {
    if (run.unread) return "pending";
    if (job?.status.phase === "failed") return "failed";
    if (job?.status.phase === "done") return "up_to_date";
    return job?.status.phase === "cancelled" ? "pending" : "running";
  });
  const jobLabel = $derived.by(() => {
    if (run.unread) return t("settings.job.unread");
    if (job === null || polling || run.busy) return jobTitle;
    if (job.intent.kind === "restore")
      return t(`settings.restore.slot.${job.status.phase}`);
    return job.status.phase === "failed"
      ? failedState(job.status.error ?? undefined, job.intent.row.title)
      : t(`settings.job.slot.${job.status.phase}`, {
          scope: job.intent.row.title,
        });
  });
  const slotWork = $derived(
    topWork([
      job && minimized
        ? {
            label: jobLabel,
            state: jobState,
            order: run.order,
            open: openCard,
          }
        : null,
      recovery?.work ?? null,
      ...awayWork,
    ]),
  );

  // Lõi trả lỗi đầu tiên của mọi phạm vi, nên chỉ nhận khi đúng dòng này. Bản thảo độc lập thuộc dòng Toàn Thư viện.
  function ownFailure({ scope, listing }: ScopeRow): AppError | undefined {
    if (!listing.failure) return undefined;
    const failed = listing.failure.scope;
    const own =
      scopeKey(failed) === scopeKey(scope) ||
      (scope.kind === "library" && failed.kind === "library_item");
    return own ? listing.failure.error : undefined;
  }

  const hasGenerations = $derived(
    rows.some(({ listing }) => listing.generations.length > 0),
  );
  // Câu nói bản sao lưu nằm đâu ở mục Kho. Đang đọc hoặc đọc lỗi thì không hiện.
  const vaultNote = $derived.by(() => {
    if (!listed) return null;
    if (!followsVault)
      return destination === "" || !hasGenerations
        ? null
        : "settings.vault.backup_elsewhere";
    const failed = rows.some(({ listing }) => listing.state === "failed");
    return hasGenerations || failed || backupPaused
      ? null
      : "settings.vault.no_backup";
  });
  const chosenDestination = $derived(destination !== "" && !followsVault);
  const sameDriveWarning = $derived(
    sameDrive && destination !== "" ? t("settings.backup.same_drive") : null,
  );
  // Chưa đọc xong mà thư mục kho đang mất: gói nằm trong đó thì lượt đọc sẽ báo tạm dừng, nên khung chờ giữ chỗ cho
  // câu đó.
  const expectsPause = $derived(
    loading && !listed && !folderAvailable && !chosenDestination,
  );
  const currentVaultFolder = $derived(vaultFolder ?? sample?.folder() ?? "");
  // Vì sao không quay về thư mục kho được. Thư mục đang mất mà đầu mục đã nói tạm dừng thì không nhắc lại.
  const vaultFolderNote = $derived.by(() => {
    if (!chosenDestination || vaultFolderReason === null) return null;
    if (vaultFolderReason === "missing" && backupPaused) return null;
    return t(`settings.backup.vault_folder.${vaultFolderReason}`, {
      path: middlePath(currentVaultFolder),
    });
  });
  // Vì sao chưa sao lưu được: chú giải của các nút mờ.
  const readOnlyReason = $derived(
    readOnly ? t("loi.vault.read_only") : undefined,
  );
  const blocked = $derived(
    readOnly
      ? readOnlyReason
      : backupPaused
        ? t("resume.status.backup_paused")
        : undefined,
  );
  const backupDisabled = $derived(
    readOnly || backupPaused || loading || !!polling || run.busy,
  );

  // Ghi lỗi của một lượt sao lưu. Nơi lưu là thư mục kho, kể cả do tác giả tự chọn, thì đọc lại trước: thư mục vừa
  // mất là tạm dừng, không phải lỗi.
  async function recordFailure(
    { row, destination: place }: Extract<Intent, { kind: "backup" }>,
    error: AppError | null,
  ) {
    if (followsVault || (place !== "" && place === currentVaultFolder)) {
      await refresh(followsVault ? "" : place);
      if (backupPaused || place !== destination) return;
    }
    if (error) failures.set(scopeKey(row.scope), { destination, error });
    markScope(row.scope, "failed");
  }

  function markScope(scope: BackupScope, next: BackupListing["state"]) {
    rows = rows.map((row) =>
      scopeKey(row.scope) === scopeKey(scope)
        ? { ...row, listing: { ...row.listing, state: next } }
        : row,
    );
  }

  function showSettingsError(reason: unknown) {
    settingsError = asAppError(reason);
    errorOpen = true;
  }

  function showDestination(location: string) {
    if (location !== destination) {
      rows = [];
      listed = false;
    }
    destination = location;
    if (firstFailure) {
      failures.set(firstFailure.key, {
        destination: location,
        error: firstFailure.error,
      });
      firstFailure = null;
    }
    destinationRead = true;
  }

  // `restart`: lượt đang đọc đã cũ nên đọc lại từ đầu, không chờ nó.
  async function refresh(
    savedDestination?: string,
    restart = savedDestination !== undefined,
  ) {
    if (!backup || !sample || (loading && !restart)) return;
    const id = ++refreshId;
    loading = true;
    listError = null;
    try {
      // Nơi tác giả chọn; rỗng thì nơi lưu đang dùng nằm trong kết quả của lệnh liệt kê.
      const [chosen, include] = await Promise.all([
        savedDestination ??
          backup
            .cfgLocalGet({ key: "backup.destination", target: null })
            .then(({ value }) => value),
        backup.cfgLocalGet({ key: "journal.in_backup", target: null }),
      ]);
      if (id !== refreshId) return;
      if (chosen !== "") {
        followsVault = false;
        showDestination(chosen);
      }
      journal = include.value;
      const storyList = sample.loadStories
        ? await sample.loadStories()
        : sample.stories();
      if (id !== refreshId) return;
      const scopes: Omit<ScopeRow, "listing">[] = [
        { scope: fullScope, title: t("settings.backup.library") },
        ...storyList.map(({ id, title }) => ({
          scope: { kind: "story" as const, id },
          title,
        })),
      ];
      const listings = await Promise.all(
        scopes.map(async (row) => ({
          ...row,
          listing: await backup.vaultBackupList({
            scope: row.scope,
            ...(chosen === "" ? {} : { destination: chosen }),
          }),
        })),
      );
      if (id === refreshId) {
        const active = listings[0]?.listing;
        followsVault = active?.follows_vault === true;
        sameDrive = active?.same_drive === true;
        backupPaused = active?.unavailable === "missing";
        vaultFolderReason = active?.vault_folder_unavailable ?? null;
        showDestination(active?.destination ?? "");
        listed = true;
        rows = listings;
        // Kho không còn báo lỗi, hoặc báo lý do mới hơn của chính dòng này: bỏ lý do cũ.
        for (const row of listings)
          if (row.listing.state !== "failed" || ownFailure(row))
            failures.delete(scopeKey(row.scope));
      }
    } catch (reason) {
      if (id === refreshId) {
        listed = false;
        listError = asAppError(reason);
      }
    } finally {
      if (id === refreshId) loading = false;
    }
  }

  $effect(() => {
    if (active) {
      retried = null;
      heading?.focus();
      untrack(() => void refresh());
    }
  });

  // Thư mục kho vừa mất hoặc vừa trở lại lúc trang đang mở: sao lưu tạm dừng hay chạy tiếp theo đó.
  let readWithFolder: boolean | undefined;
  $effect(() => {
    const available = folderAvailable;
    if (!active) return;
    if (readWithFolder !== undefined && readWithFolder !== available)
      untrack(() => void refresh(undefined, true));
    readWithFolder = available;
  });

  // Bỏ nơi lưu riêng: nơi lưu lại theo thư mục kho. Nút vừa bấm biến mất nên focus sang nút còn lại của hàng.
  async function followVault() {
    await changeDestination(() => Promise.resolve(""));
    await tick();
    const { document } = globalThis;
    if (document.activeElement === document.body)
      changeButton?.querySelector("button")?.focus();
  }

  async function changeDestination(
    choose = () =>
      sample?.chooseFolder("backup") ?? Promise.resolve<string | null>(null),
  ) {
    if (!backup || !sample || settingBusy || readOnly) return;
    errorOpen = false;
    settingBusy = true;
    const former = { destination, hasGenerations };
    try {
      const path = await choose();
      if (path !== null) {
        const { value } = await backup.cfgLocalSet({
          key: "backup.destination",
          target: null,
          value: path,
          op_id: newOpId(),
        });
        if (value !== destination) {
          rows = [];
          failures.clear();
        }
        firstFailure = null;
        if (value !== "") destination = value;
        firstBackupDue = false;
        await refresh(value);
        if (destination !== former.destination) {
          if (former.hasGenerations) formerDestination = former.destination;
          firstBackupDue =
            listed && libraryRow.listing.generations.length === 0;
        }
        if (formerDestination === destination) formerDestination = null;
      }
    } catch (reason) {
      showSettingsError(reason);
    } finally {
      settingBusy = false;
    }
  }

  // Bản mẫu không truyền `vaultFolder`; đổi kho thì đọc lại thiết lập ghi.
  const openedFolder = $derived(vaultFolder ?? sample?.folder() ?? null);

  async function changeJournal(value: boolean) {
    if (!backup || settingBusy || readOnly) return;
    journal = !value;
    settingBusy = true;
    try {
      journal = (
        await backup.cfgLocalSet({
          key: "journal.in_backup",
          target: null,
          value,
          op_id: newOpId(),
        })
      ).value;
    } catch (reason) {
      showSettingsError(reason);
    } finally {
      settingBusy = false;
    }
  }

  function beginBackup(row: ScopeRow, retry = false) {
    kept = scopeKey(row.scope);
    retried = retry ? kept : null;
    void submit({ kind: "backup", row, destination });
  }

  $effect(() => {
    if (!firstBackupDue || backupDisabled) return;
    untrack(() => {
      firstBackupDue = false;
      beginBackup(libraryRow);
    });
  });

  async function submit(request: Intent) {
    if (
      !backup ||
      run.busy ||
      polling ||
      (request.kind === "backup" && (loading || backupPaused || readOnly))
    )
      return;
    const key =
      request.kind === "backup"
        ? scopeKey(request.row.scope)
        : request.directory;
    const attempt = run.attempt(key, request);
    const { intent } = attempt;
    rememberOpener();
    minimized = false;
    const original =
      intent.kind === "backup"
        ? (rows.find(
            ({ scope }) => scopeKey(scope) === scopeKey(intent.row.scope),
          )?.listing.state ?? intent.row.listing.state)
        : null;
    const priorFailure = failures.get(key);
    if (intent.kind === "backup" && intent.destination === destination) {
      failures.delete(key);
      markScope(intent.row.scope, "running");
    }
    const result = await run.submit(key, attempt, ({ intent, opId }) =>
      intent.kind === "backup"
        ? backup.vaultBackupNow({
            scope: intent.row.scope,
            ...(intent.destination === ""
              ? {}
              : { destination: intent.destination }),
            op_id: opId,
          })
        : backup.vaultBackupRestore({
            package_directory: intent.directory,
            vault_folder: intent.folder,
            include_later: intent.includeLater,
            op_id: opId,
          }),
    );
    if (intent.kind === "restore" && result !== "cancelled")
      markUnreadable(intent, result === "accepted" ? null : result);
    if (intent.kind !== "backup" || intent.destination !== destination) return;
    if (result === "cancelled") {
      // Đóng hộp chọn nơi lưu không phải một lượt sao lưu: trả lại cả lý do.
      if (original) {
        if (priorFailure) failures.set(key, priorFailure);
        markScope(intent.row.scope, original);
      }
    } else if (result !== "accepted") {
      await recordFailure(intent, result);
    }
  }

  function markUnreadable(intent: RestoreIntent, error: AppError | null) {
    if (brokenPackage(error)) unreadable.add(intent.directory);
  }

  function finish(current: Job<Intent>, status: BackupJobStatus) {
    if (current.intent.kind === "restore")
      markUnreadable(current.intent, status.error);
    if (current.intent.kind === "backup") {
      const key = scopeKey(current.intent.row.scope);
      if (status.phase === "failed" && current.intent.destination !== "") {
        if (current.intent.destination === destination)
          void recordFailure(current.intent, status.error);
      } else {
        if (status.phase === "failed" && status.error)
          firstFailure = { key, error: status.error };
        void refresh();
      }
    } else if (status.phase === "done" && status.receipt?.vault_folder) {
      const { receipt } = status;
      if (minimized || !active) {
        minimized = true;
        restoredAway = receipt;
      } else showRestored(receipt);
    }
  }

  function showRestored(vault: JobReceipt) {
    restoredAway = null;
    run.job = null;
    restored = vault;
  }

  $effect(() => {
    const jobId = polling;
    const commands = backup;
    if (jobId === null || !commands) return;
    return untrack(() =>
      run.poll(
        jobId,
        (req) => commands.vaultJobStatus(req),
        finish,
        showSettingsError,
        { minimized: () => minimized, quiet: () => minimized || !active },
      ),
    );
  });

  $effect(() => {
    const current = recovery;
    const jobId = current?.run.polling;
    if (!current || !jobId) return;
    return untrack(() => current.poll(jobId, folderFound));
  });

  function folderFound(folder: string) {
    onconnected(folder);
    void refresh();
    // Hai nút nối lại vừa mất, có thể cùng với con trỏ.
    if (active) void focusLost();
  }

  function closeRecovery() {
    if (recovery) recovery.run.job = null;
    if (active) void focusLost();
    else onleave?.();
  }

  function chooseAgain(kind: RecoveryKind) {
    if (recovery) recovery.run.job = null;
    if (kind === "relink") relink = true;
    else rebuild = true;
  }

  async function cancelJob() {
    if (!backup || !polling || cancelling) return;
    cancelling = true;
    try {
      await backup.vaultJobCancel({ job_id: polling, op_id: newOpId() });
    } catch (reason) {
      showSettingsError(reason);
    } finally {
      cancelling = false;
    }
  }

  function startRestore() {
    restored = null;
    restoreOpen = true;
  }

  async function chooseRestoreFolder(current: Job<Intent>) {
    if (!sample || run.busy) return;
    run.busy = true;
    try {
      const parent = await sample.chooseFolder("restore");
      if (parent !== null && job === current) {
        run.job = null;
        restoreParent = parent;
        startRestore();
      }
    } catch (reason) {
      showSettingsError(reason);
    } finally {
      run.busy = false;
    }
  }

  async function chooseRestoreParent(): Promise<string | null> {
    if (!sample) return null;
    try {
      const parent = await sample.chooseFolder("restore");
      if (parent !== null) restoreParent = parent;
      return parent;
    } catch (reason) {
      restoreOpen = false;
      showSettingsError(reason);
      return null;
    }
  }

  function jobAction(action: BackupErrorAction) {
    const current = job;
    if (!current) return;
    if (action === "retry") {
      if (current.intent.kind === "backup")
        retried = kept = scopeKey(current.intent.row.scope);
      void submit(
        current.intent.kind === "backup"
          ? { ...current.intent, destination }
          : current.intent,
      );
    } else if (action === "choose") {
      if (current.intent.kind === "restore") void chooseRestoreFolder(current);
      else void changeDestination();
    } else if (action === "review") {
      run.job = null;
      if (current.intent.kind === "restore") startRestore();
      else void refresh();
    } else if (action === "rescan") {
      onrescan(restoreParent ?? besideVault);
    } else {
      void closeCard();
    }
  }

  function openCard() {
    if (restoredAway !== null) {
      showRestored(restoredAway);
      return;
    }
    minimized = false;
    // Chưa đọc được thì để tác giả bấm «Thử lại» ở thẻ, không tự mở hộp lỗi.
    if (!run.unread) run.askNow();
  }

  // Nút của thẻ biến mất cùng thẻ nên không tính là nơi để quay về.
  function rememberOpener() {
    const { activeElement } = globalThis.document;
    if (
      activeElement instanceof HTMLElement &&
      activeElement !== globalThis.document.body &&
      !activeElement.closest(".job-slot, dialog")
    )
      opener = activeElement;
  }

  async function closeCard() {
    run.job = null;
    await tick();
    if (!active) return;
    if (opener?.isConnected) opener.focus();
    await focusLost();
  }

  async function focusSlot() {
    await tick();
    jobToggle?.focus();
  }

  function minimize() {
    minimized = true;
    run.slowDown();
    void focusSlot();
  }

  function minimizeRecovery() {
    recovery?.minimize();
    void focusSlot();
  }

  // Hai nút nối lại mất đi khi đã nối: focus về đầu trang thay vì rơi ra ngoài.
  async function focusLost() {
    await tick();
    const doc = heading?.ownerDocument;
    if (doc && doc.activeElement === doc.body) heading?.focus();
  }

  // Đọc lại thì thẻ lỗi biến mất cùng nút vừa bấm: giữ con trỏ ở trang.
  async function retryList() {
    await refresh();
    await focusLost();
  }

  function lastPackage({ listing }: ScopeRow): BackupGeneration | undefined {
    return listing.generations.find(
      ({ id }) => id === listing.coverage?.generation_id,
    );
  }

  function coverageDate(row: ScopeRow): string {
    const published = lastPackage(row);
    return published
      ? backupDate(published.published_utc_ms)
      : t("settings.backup.never");
  }
</script>

{#snippet jobSlot()}
  <!-- Thẻ đang mở thì thẻ đã tự đọc; ô chỉ đọc khi nói về một việc không có thẻ trên màn. -->
  <span role="status" aria-live={slotWork ? undefined : "off"}>
    <button
      bind:this={jobToggle}
      type="button"
      aria-expanded={slotWork?.action ? undefined : slotWork === null}
      class:failed={(slotWork?.state ?? backupState) === "failed"}
      onclick={() => {
        if (slotWork) slotWork.open();
        else minimize();
      }}
    >
      <StateMark state={slotWork?.state ?? backupState} />{slotWork?.label ??
        stateLabel}
      {#if slotWork?.action}<strong>{slotWork.action}</strong>{/if}
    </button>
  </span>
{/snippet}

{#snippet settingRow(
  label: string,
  description: string,
  controls: import("svelte").Snippet,
  warning?: string | null,
)}
  <!-- `warning` chỉ biết sau khi đọc xong: có tham số này, kể cả `null`, thì hàng chừa sẵn một dòng cho nó. -->
  <div class="setting-row" class:with-warning={warning !== undefined}>
    <div>
      <strong>{label}</strong>
      <p>{description}</p>
    </div>
    {#if warning !== undefined}
      <div class="warning-line">
        {#if warning}<p data-same-drive title={warning}>{warning}</p>{/if}
      </div>
    {/if}
    <div class="controls">{@render controls()}</div>
  </div>
{/snippet}

{#if active}
  <div class="settings-body" class:grouped>
    <div
      class="settings-page"
      role={embedded ? "region" : undefined}
      aria-label={embedded ? t("shell.nav.settings") : undefined}
    >
      {#if !grouped}<aside
          data-settings-sidebar
          aria-label={t("settings.page.groups")}
        >
          {#if !embedded}
            <h1>{t("shell.nav.settings")}</h1>
          {/if}
          <nav aria-label={t("settings.page.groups")}>
            <a
              class="group"
              href="#/settings/data"
              aria-current="page"
              onclick={(event) => {
                if (embedded) event.preventDefault();
              }}
            >
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path
                  d="M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3ZM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"
                />
              </svg>
              <span>
                <strong>{t("settings.page.data")}</strong><small>
                  {t("settings.page.group_description")}
                </small>
              </span>
            </a>
          </nav>
          {#if !embedded}
            <div class="return">
              <Button label={returnLabel} onclick={onreturn} />
            </div>
          {/if}
        </aside>{/if}
      <section class="settings-content" aria-labelledby="settings-data-title">
        <h2 id="settings-data-title" bind:this={heading} tabindex="-1">
          {t("settings.page.data")}
        </h2>
        <!-- Chưa biết nơi lưu thì câu vẫn giữ chỗ nhưng chưa hiện, để trang không dịch xuống khi đọc xong. -->
        <p
          class="lead"
          class:unknown={!destinationRead}
          aria-busy={loading && !destinationRead}
        >
          {t(
            destinationRead && destination === ""
              ? "settings.page.lead_no_backup"
              : "settings.page.lead",
          )}
        </p>
        {#snippet backupPanel()}
          {#if readOnly}
            <div class="read-only"><ViewStateNotice state="read_only" /></div>
          {/if}
          <section class="block" aria-label={t("settings.vault.title")}>
            <h3>{t("settings.vault.title")}</h3>
            {#snippet path()}
              {@const value = vaultFolder ?? sample?.folder()}
              <strong class="path" title={value ?? undefined}>
                {value ? middlePath(value) : t("settings.backup.never")}
              </strong>
            {/snippet}
            {@render settingRow(
              t("settings.vault.folder"),
              t("settings.vault.description"),
              path,
            )}
            {#if sample && !folderAvailable}
              <div class="setting-row" data-vault-missing>
                <p class="missing" role="status">
                  <span class="warning-mark" aria-hidden="true">!</span>
                  {t("shell.vault.missing_title")}
                </p>
                <div class="controls">
                  <Button
                    variant="primary"
                    label={t("settings.recovery.relink")}
                    busy={recovering}
                    onclick={() => {
                      relink = true;
                    }}
                  />
                  <Button
                    label={t("settings.recovery.rebuild")}
                    disabled={recovering}
                    onclick={() => {
                      rebuild = true;
                    }}
                  />
                </div>
              </div>
            {/if}
            {#if vaultNote}
              <p class="note" data-vault-note>{t(vaultNote)}</p>
            {/if}
            {#if vaults}
              <VaultList
                source={vaults}
                current={vaultFolder}
                added={restored?.vault_folder ?? null}
                onopen={onopenlisted}
              />
            {/if}
          </section>
          {#if sample}
            <section class="block" aria-label={t("settings.backup.title")}>
              <h3>{t("settings.backup.title")}</h3>
              {#if backupPaused || expectsPause}
                <p role="status" class:unknown={expectsPause}>
                  {t(
                    !expectsPause && destination === ""
                      ? "shell.vault.missing_hint_no_backup"
                      : "shell.vault.missing_hint",
                  )}
                </p>
              {/if}
              {#if listError}
                <div
                  class="backup-card"
                  data-state="pending"
                  data-backup-unread
                  role="alert"
                >
                  <StateMark state="pending" large />
                  <div class="summary">
                    <strong>{t("settings.backup.unread")}</strong>
                    <span>{backupError(listError).message}</span>
                  </div>
                  <div class="controls">
                    <Button
                      label={t("settings.backup.retry")}
                      onclick={() => void retryList()}
                    />
                  </div>
                </div>
              {/if}
              {#if rows.length > 0 && !listError}
                <div
                  class="backup-card"
                  data-state={backupState}
                  data-backup-card
                  role="status"
                  aria-atomic="false"
                >
                  <StateMark state={backupState} large />
                  <div class="summary">
                    <strong title={cardTitle}>{cardTitle}</strong>
                    {#if reasonText || cardDetail}
                      <span
                        class="detail"
                        title={[reasonText, cardDetail]
                          .filter(Boolean)
                          .join(" ")}
                      >
                        <!-- Thẻ việc nền đã đọc lý do bằng role="alert"; ở đây chỉ hiện, không đọc lần hai. -->
                        {#if reasonText}
                          <span data-backup-reason aria-live="off">
                            {reasonText}
                          </span>
                        {/if}
                        {cardDetail}
                      </span>
                    {/if}
                  </div>
                  <div class="controls" title={blocked}>
                    {#if backupState === "pending"}
                      <Button
                        label={t(
                          waiting > 1
                            ? "settings.restore.backup_library"
                            : "settings.backup.now",
                        )}
                        target={waiting > 1 ? undefined : cardRow.title}
                        atLimit={backupDisabled}
                        onclick={() => beginBackup(cardRow)}
                      />
                    {:else if backupState === "failed"}
                      <Button
                        variant="primary"
                        label={t("settings.backup.retry")}
                        atLimit={backupDisabled}
                        onclick={() => {
                          if (
                            job?.status.phase === "failed" &&
                            job.intent.kind === "backup" &&
                            scopeKey(job.intent.row.scope) ===
                              scopeKey(statusRow.scope)
                          )
                            jobAction("retry");
                          else beginBackup(statusRow, true);
                        }}
                      />
                      <Button
                        label={t("settings.backup.change_destination")}
                        atLimit={readOnly}
                        onclick={() => void changeDestination()}
                      />
                    {/if}
                  </div>
                </div>
              {/if}
              {#if rows.length > 0}
                <CoverageTable
                  {rows}
                  unread={backupPaused}
                  disabled={backupDisabled}
                  reason={blocked}
                  {kept}
                  onbackup={beginBackup}
                />
              {:else if loading && !listError}
                <BackupWaiting stories={sample.stories().length} />
              {/if}

              {#snippet location()}
                <strong
                  class="path"
                  class:unknown={!destinationRead}
                  data-backup-destination
                  title={destination || undefined}
                >
                  {#if followsVault || !destinationRead}
                    {t("settings.vault.folder")}
                  {:else if destination}
                    {middlePath(destination)}
                  {:else}
                    {t("settings.backup.ask_destination")}
                  {/if}
                </strong>
                {#if chosenDestination && vaultFolderReason === null}
                  <Button
                    label={t("settings.backup.use_vault_folder")}
                    atLimit={readOnly || settingBusy || (loading && !listed)}
                    onclick={() => void followVault()}
                  />
                {/if}
                <!-- Nút «Chọn nơi khác ổ…» luôn giữ chỗ, chỉ hiện và bấm được khi có cảnh báo, để hàng không cao thêm lúc
                     đọc xong. -->
                <div class="place-buttons">
                  <span class:unknown={!sameDriveWarning}>
                    <Button
                      label={t("settings.backup.choose_other_drive")}
                      atLimit={readOnly || settingBusy}
                      onclick={() => void changeDestination()}
                    />
                  </span>
                  <span bind:this={changeButton} title={readOnlyReason}>
                    <Button
                      label={t("settings.backup.change_destination")}
                      atLimit={readOnly}
                      busy={settingBusy}
                      onclick={() => void changeDestination()}
                    />
                  </span>
                </div>
              {/snippet}
              {@render settingRow(
                t("settings.backup.destination"),
                t("settings.backup.destination_description"),
                location,
                sameDriveWarning,
              )}
              {#if formerDestination}
                <p class="note" data-former-destination>
                  {t("settings.backup.former_destination", {
                    path: formerDestination,
                  })}
                </p>
              {/if}
              {#if vaultFolderNote}
                <div class="setting-row" data-vault-folder-reason>
                  <p>{vaultFolderNote}</p>
                </div>
              {/if}
              {#snippet generations()}
                <strong>
                  {t("settings.backup.retention_count", {
                    count: PARAMS.goi.the_he_sao_luu,
                  })}
                  <br />
                  {t("settings.backup.retention_library", {
                    automatic: PARAMS.goi.the_he_toan_thu_vien,
                    manual: PARAMS.goi.the_he_sao_luu,
                  })}
                </strong>
              {/snippet}
              {@render settingRow(
                t("settings.backup.retention"),
                t("settings.backup.retention_description"),
                generations,
              )}
              {#snippet journalControl()}
                <span title={readOnlyReason}>
                  <Switch
                    label={t("settings.backup.journal")}
                    bind:checked={journal}
                    hideLabel
                    disabled={readOnly || (loading && !listed)}
                    busy={settingBusy || loading}
                    onchange={(value: boolean) => void changeJournal(value)}
                  />
                </span>
              {/snippet}
              {@render settingRow(
                t("settings.backup.journal"),
                t("settings.backup.journal_description"),
                journalControl,
              )}
              {#snippet recover()}
                <span bind:this={restoreButton}>
                  <Button
                    label={t("settings.restore.entry")}
                    atLimit={loading || !!polling || run.busy}
                    onclick={() => startRestore()}
                  />
                </span>
              {/snippet}
              {@render settingRow(
                t("settings.restore.confirm"),
                t("settings.restore.description"),
                recover,
              )}
            </section>
          {/if}
          {#if onexport}
            <section class="block" aria-label={t("settings.transfer.title")}>
              <h3>{t("settings.transfer.title")}</h3>
              {#if onimport}
                {#snippet importEntry()}
                  <Button
                    label={t("settings.transfer.import_entry")}
                    onclick={onimport}
                  />
                {/snippet}
                {@render settingRow(
                  t("settings.transfer.import"),
                  t("settings.transfer.import_description"),
                  importEntry,
                )}
              {/if}
              {#snippet exportEntry()}
                <Button
                  label={t("settings.transfer.export_entry")}
                  onclick={onexport}
                />
              {/snippet}
              {@render settingRow(
                t("settings.transfer.export"),
                t("settings.transfer.export_description"),
                exportEntry,
              )}
              {#if onexportpackage}
                {#snippet packageEntry()}
                  <Button
                    label={t("transfer.package.submit")}
                    onclick={onexportpackage}
                  />
                {/snippet}
                {@render settingRow(
                  t("transfer.package.title"),
                  t("transfer.package.lead"),
                  packageEntry,
                )}
              {/if}
            </section>
          {/if}
        {/snippet}
        <!-- Chỉ có một mục con thì không vẽ thanh tab (phiếu P-F42, Phần 2 hàng 10). -->
        {#if onhelp && openedFolder !== null}
          <Tabs
            label={t("settings.page.tabs")}
            tabs={[
              { id: "backup", label: t("settings.backup.tab") },
              { id: "activity", label: t("settings.recording.title") },
            ]}
          >
            {#snippet panel(tab: string)}
              {#if tab === "activity"}
                {#key openedFolder}
                  <RecordingSettings row={settingRow} {onhelp} />
                {/key}
              {:else}
                {@render backupPanel()}
              {/if}
            {/snippet}
          </Tabs>
        {:else}
          {@render backupPanel()}
        {/if}
      </section>
    </div>
    {#if sample}
      <section class="statusbar" aria-label={t("settings.page.status")}>
        <span>
          {t(settingBusy ? "settings.page.saving" : "settings.page.saved")}
        </span>
        {#if chosenDestination || !journal}
          <span>
            {t("settings.page.changed", {
              count: Number(chosenDestination) + Number(!journal),
            })}
          </span>
        {/if}
        {#if rows.length || job || slotWork}
          {#if job || slotWork}
            {@render jobSlot()}
          {:else}
            <span
              role="status"
              aria-live={failure ? "off" : undefined}
              class:failed={backupState === "failed"}
            >
              <StateMark state={backupState} />{stateLabel}
            </span>
          {/if}
        {/if}
      </section>
    {/if}
  </div>
{:else if job || slotWork || backupState === "failed"}
  <section
    class="statusbar outside-status"
    aria-label={t("settings.page.status")}
  >
    {#if job || slotWork}
      {@render jobSlot()}
    {:else}
      <span
        role="status"
        aria-live={failure ? "off" : undefined}
        class:failed={backupState === "failed"}
      >
        <StateMark state={backupState} />{stateLabel}
      </span>
    {/if}
  </section>
{/if}

{#if sample && recovery}
  <!-- Ở ngoài trang: «Chọn thư mục khác…» của thẻ dùng được từ mọi màn. -->
  <VaultFolderRecovery
    {sample}
    background={recovery}
    bind:relink
    bind:rebuild
    bind:pending={choosing}
    onclose={() => (active ? void focusLost() : onleave?.())}
    ondone={focusLost}
  />
{/if}

{#if recovery?.shown || (job && !minimized)}
  <div class="job-slot">
    {#if recovery?.shown}
      <RecoveryCard
        {recovery}
        onminimize={minimizeRecovery}
        onclose={closeRecovery}
        onchoose={chooseAgain}
      />
    {/if}
    {#if job && !minimized}
      <BackgroundJob
        title={jobTitle}
        status={job.status.phase === "running" && job.intent.kind === "restore"
          ? t("settings.job.verifying")
          : t(`settings.job.${job.status.phase}`, {
              count: job.status.item_count,
            })}
        running={job.status.phase === "running"}
        failed={job.status.phase === "failed"}
        message={jobError?.message ??
          (run.unread
            ? t("settings.job.unread")
            : polling
              ? t(
                  job.intent.kind === "restore"
                    ? "settings.job.keeps_vault"
                    : "settings.job.keep_writing",
                )
              : undefined)}
        onminimize={minimize}
      >
        {#snippet actions()}
          {#if !polling}
            <Button
              label={t("settings.common.close")}
              onclick={() => void closeCard()}
            />
            {#if jobError && jobError.action !== "close"}
              <Button
                variant="primary"
                label={jobError.label}
                busy={run.busy}
                disabled={jobError.action === "retry" &&
                  job?.intent.kind === "backup" &&
                  backupPaused}
                onclick={() => jobAction(jobError.action)}
              />
            {/if}
          {:else}
            {#if job?.intent.kind === "backup"}
              <Button
                label={t("settings.common.cancel")}
                busy={cancelling}
                onclick={() => void cancelJob()}
              />
            {/if}
            {#if run.unread}
              <Button
                variant="primary"
                label={t("settings.backup.retry")}
                onclick={() => run.askNow()}
              />
            {/if}
          {/if}
        {/snippet}
      </BackgroundJob>
    {/if}
  </div>
{/if}

{#if settingsError}
  {@const presentation = backupError(settingsError)}
  <Dialog bind:open={errorOpen} title={t("settings.backup.error_title")}>
    <p role="alert">{presentation.message}</p>
    {#snippet footer()}
      <Button
        variant="primary"
        label={polling ? t("settings.backup.retry") : presentation.label}
        onclick={() => {
          errorOpen = false;
          if (polling) run.askNow();
          else if (presentation.action === "choose") void changeDestination();
          else if (presentation.action === "retry") void refresh();
        }}
      />
    {/snippet}
  </Dialog>
{/if}

<RestoreDialog
  bind:open={restoreOpen}
  generations={libraryRow.listing.generations}
  {unreadable}
  restored={restored?.vault_folder
    ? { folder: restored.vault_folder, journal: restored.journal ?? null }
    : null}
  later={restored?.later ?? null}
  {backupDisabled}
  onrelink={backupPaused && !folderAvailable
    ? () => {
        relink = true;
      }
    : undefined}
  parent={restoreParent ?? besideVault}
  taken={vaults?.items.map((item) => item.vault_folder) ?? []}
  onchoose={chooseRestoreParent}
  onrestore={(
    generation: BackupGeneration,
    folder: string,
    includeLater: boolean,
  ) =>
    void submit({
      kind: "restore",
      directory: generation.directory,
      folder,
      includeLater,
    })}
  onbackup={() => beginBackup(libraryRow)}
  {onopen}
  onclose={() => {
    restored = null;
    restoreButton?.querySelector("button")?.focus();
  }}
/>

<style>
  .settings-body.grouped {
    container-type: normal;
    flex: 1;
  }
  .settings-body {
    container-type: inline-size;
    min-inline-size: 0;
    display: flex;
    flex-direction: column;
    block-size: calc(100dvh - var(--frame-height));
    background: var(--color-bg);
    color: var(--color-text);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
  }

  .settings-page {
    flex: 1;
    min-block-size: 0;
    display: flex;
  }

  aside {
    box-sizing: border-box;
    flex: 0 0 calc(3 * var(--space-8) + var(--space-7) + var(--space-2));
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-5) calc(var(--space-3) + var(--space-1) / 2)
      calc(var(--space-3) + var(--space-1) / 2);
    border-inline-end: var(--border-width) solid var(--color-line);
    background: var(--color-bg-side);
  }

  h1 {
    margin: 0 var(--space-2);
    font-family: var(--font-writing);
    font-weight: var(--font-weight-medium);
    line-height: 1.15;
    font-size: calc(
      var(--font-size-page-title) - var(--space-2) - var(--space-1) / 2
    );
  }

  h2 {
    margin: 0;
    font-size: var(--font-size-page-title);
    line-height: var(--line-height-page-title);
    outline: 0;
  }

  .group {
    display: flex;
    align-items: center;
    gap: calc(var(--space-2) + var(--space-1) / 2);
    box-sizing: border-box;
    min-block-size: calc(var(--space-7) + var(--space-1) / 2);
    padding: calc(var(--space-3) / 2) calc(var(--space-2) + var(--space-1) / 2);
    border-radius: var(--radius-control);
    box-shadow: inset calc(var(--space-3) / 4) 0 var(--color-accent);
    background: var(--color-paper);
    color: inherit;
    text-decoration: none;
  }

  .group svg {
    inline-size: calc(var(--space-4) + var(--space-1));
    block-size: calc(var(--space-4) + var(--space-1));
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
  }

  .group small,
  .summary span {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .return {
    margin-block-start: auto;
  }
  .group:focus-visible,
  .statusbar button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .settings-content {
    flex: 1;
    min-inline-size: 0;
    overflow: auto;
    padding: calc(var(--space-5) + var(--space-1))
      calc(var(--space-6) + var(--space-2))
      calc(var(--space-8) + var(--space-7));
  }

  .unknown {
    visibility: hidden;
  }

  .lead {
    margin: var(--space-2) 0 calc(var(--space-4) + var(--space-1) / 2);
    max-inline-size: calc(10 * var(--space-8));
    /* Hai dòng cho cả câu ngắn «chưa có nơi sao lưu»: chưa đọc xong thì chưa biết hiện câu nào. */
    min-block-size: calc(2 * var(--line-height-body));
    color: var(--color-text-muted);
  }

  .read-only {
    margin-block-end: var(--space-3);
  }

  .block {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
    margin-block-start: var(--space-5);
  }

  h3 {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .setting-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, max-content);
    align-items: center;
    gap: calc(var(--space-4) + var(--space-1) / 2);
    padding: var(--space-3) 0 var(--space-3)
      calc(var(--space-3) + var(--space-1) / 2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .setting-row p {
    margin: calc(var(--space-1) / 2) 0 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  /* Cột phải không đổi theo nội dung và đủ chỗ cho hai nút cạnh nhau: thêm nút thì chữ bên trái không bị ép. */
  .setting-row.with-warning {
    grid-template-columns:
      minmax(0, 3fr)
      minmax(calc(4 * var(--space-8) + var(--space-4)), 2fr);
    row-gap: 0;
  }
  .with-warning .controls {
    grid-area: 1 / 2;
  }
  .place-buttons {
    flex: 0 0 100%;
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
  .warning-line {
    grid-area: 2 / 1 / auto / -1;
    min-block-size: var(--line-height-secondary);
  }
  .setting-row .warning-line p {
    overflow: hidden;
    margin: 0;
    color: var(--color-warning);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .setting-row .missing {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--color-warning);
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }
  .warning-mark {
    display: grid;
    place-items: center;
    flex: none;
    box-sizing: border-box;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    border: var(--border-width) solid currentColor;
    border-radius: var(--radius-pill);
    font-size: var(--font-size-label);
    line-height: 1;
  }

  .note {
    margin: var(--space-2) 0 0 calc(var(--space-3) + var(--space-1) / 2);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .path {
    max-inline-size: calc(4 * var(--space-8));
    overflow-wrap: anywhere;
  }

  /* Hẹp thì nút xuống hàng dưới, chữ không bị ép thành cột. */
  .backup-card {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: calc(var(--space-3) + var(--space-1) / 2);
    margin-block-start: var(--space-2);
    padding: calc(var(--space-3) + var(--space-1) / 2) var(--space-4);
    border: var(--selected-ring-width) solid var(--color-accent);
    border-radius: var(--space-3);
    background: var(--color-paper);
  }

  .backup-card:is([data-state="pending"], [data-state="running"]) {
    border-color: var(--color-control-line);
  }
  .backup-card[data-state="failed"] {
    border-color: var(--color-error);
    background: var(--color-error-bg);
  }
  .backup-card[data-state="failed"] strong {
    color: var(--color-error-text);
  }
  .summary {
    flex: 1 1 calc(3 * var(--space-8) - var(--space-4));
    min-inline-size: 0;
  }
  /* Luôn là tên và hai dòng chữ, nên khung chờ (`BackupWaiting`) cao đúng bằng thẻ dù câu dài, ngắn hay có lý do
     lỗi; đủ câu ở chú giải. */
  .backup-card .summary {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: center;
    min-block-size: calc(3 * var(--line-height-body));
  }
  .summary .detail {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
  }
  .detail span {
    display: inline;
  }
  /* Tên Truyện dài cắt bằng «…» để thẻ không cao thêm; đủ tên ở chú giải. */
  .summary strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .backup-card .controls {
    justify-content: flex-start;
  }

  .statusbar .failed {
    color: var(--color-error-text);
    font-weight: bold;
  }

  .statusbar button strong {
    flex: none;
    text-decoration: underline;
  }

  .job-slot {
    display: grid;
    gap: var(--space-2);
    position: fixed;
    z-index: 2;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: calc(var(--space-6) + var(--space-3));
    inline-size: var(--job-width);
  }

  .statusbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    box-sizing: border-box;
    min-block-size: calc(var(--space-6) - var(--space-1) / 2);
    padding-inline: var(--space-4);
    border-block-start: var(--border-width) solid var(--color-line);
    background: var(--color-bg-side);
    font-size: var(--font-size-label);
  }

  .outside-status {
    position: fixed;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: 0;
    max-inline-size: var(--job-max-width);
    z-index: 2;
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control) var(--radius-control) 0 0;
    color: var(--color-text);
    font: var(--font-size-label) / var(--line-height-label) var(--font-ui);
  }

  .statusbar span,
  .statusbar button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .statusbar button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  @container (width < 840px) {
    .settings-page {
      flex-direction: column;
      overflow: auto;
    }
    aside {
      flex: none;
      display: grid;
      grid-template-columns: 1fr auto;
      align-items: center;
      border-inline-end: none;
      border-block-end: var(--border-width) solid var(--color-line);
    }
    aside nav {
      grid-row: 2;
      grid-column: 1 / -1;
    }
    .return {
      margin: 0;
    }
    .settings-content {
      flex: none;
      overflow: visible;
      padding: var(--space-5) var(--space-4) var(--space-7);
    }
  }

  @container (width < 540px) {
    .setting-row {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-2);
    }
    .setting-row.with-warning {
      grid-template-columns: minmax(0, 1fr);
      row-gap: var(--space-2);
    }
    .warning-line,
    .with-warning .controls {
      grid-area: auto;
    }
    .setting-row .warning-line p {
      white-space: normal;
    }
    .controls {
      justify-content: flex-start;
    }
    /* Nút luôn hiện đứng trước, để chỗ của nút kia không thành khoảng trống ở đầu dòng. */
    .place-buttons {
      flex-direction: row-reverse;
    }
    /* Lý do và câu về gói nối liền để thẻ không cao thêm. */
    .backup-card {
      gap: var(--space-2);
      padding: var(--space-3) var(--space-2);
    }
    .backup-card .controls {
      flex-basis: 100%;
    }
    .backup-card .summary {
      display: block;
    }
    .summary span,
    .summary .detail {
      display: inline;
    }
    .summary strong {
      display: inline-block;
      max-inline-size: 55%;
      vertical-align: bottom;
    }
  }

  @media (forced-colors: active) {
    .group[aria-current="page"] {
      border-inline-start: calc(var(--space-3) / 4) solid Highlight;
    }

    .group:hover {
      outline: var(--border-width) solid ButtonText;
      outline-offset: calc(-1 * var(--border-width));
    }
  }
</style>
