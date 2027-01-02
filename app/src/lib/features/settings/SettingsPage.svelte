<script lang="ts">
  import { tick, untrack } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import {
    scopeKey,
    type BackupGeneration,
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
  import RecordingSettings from "./RecordingSettings.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import VaultFolderRecovery from "./VaultFolderRecovery.svelte";
  import {
    asAppError,
    backupDate,
    backupError,
    brokenPackage,
    restoreError,
    failedState,
    middlePath,
    type BackupErrorAction,
    type RestoredVault,
  } from "./backup-text";
  import { JobRun, type Job, type RestoreIntent } from "./job-run.svelte";
  import VaultList from "./VaultList.svelte";
  import type { VaultListSource } from "./vault-list";
  import { parentFolder } from "./vault-path";

  interface Props {
    active: boolean;
    sample?: BackupSample;
    vaultFolder: string | null;
    // Thư mục kho còn dùng được; độc lập với việc sao lưu có tạm dừng không (P-E90, ca 8b).
    folderAvailable: boolean;
    onconnected: (folder: string) => void;
    returnLabel: string;
    onreturn: () => void;
    onopen: (folder: string) => void;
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
    // Mở màn nhập bản thảo từ tệp (phiếu P-F66).
    onimportmanuscript?: () => void;
    // Kho chỉ đọc: lối nhập bản thảo mờ kèm lý do.
    readOnly?: boolean;
    // «Dữ liệu của bạn» ở Trợ giúp (phiếu P-F51). Có thì trang có thêm tab «Hoạt động trên máy này».
    onhelp?: () => void;
    // Nằm trong tab của Soạn thảo: tên ở thanh tab, không có lối rời trang (A1.2 #99, phiếu P-B77).
    grouped?: boolean;
    embedded?: boolean;
  }

  interface ScopeRow {
    scope: BackupScope;
    title: string;
    listing: BackupListing;
  }

  type Intent =
    { kind: "backup"; row: ScopeRow; destination: string } | RestoreIntent;

  let {
    active,
    sample,
    vaultFolder,
    folderAvailable,
    onconnected,
    returnLabel,
    onreturn,
    onopen,
    onrescan,
    vaults,
    onexport,
    onexportpackage,
    onimport,
    onimportmanuscript,
    readOnly = false,
    onhelp,
    grouped = false,
    embedded = false,
  }: Props = $props();
  const backup = $derived(sample?.commands);
  const fullScope: BackupScope = { kind: "library" };
  const emptyListing: BackupListing = {
    state: "pending",
    generations: [],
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
  let recovering = $state(false);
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
  let errorOpen = $state(false);
  let restoreOpen = $state(false);
  // Nơi đặt kho mới tác giả đã chọn; chưa chọn thì gợi ý chỗ cạnh kho đang mở.
  let restoreParent = $state<string | null>(null);
  let restored = $state.raw<RestoredVault | null>(null);
  const besideVault = $derived.by(() => {
    const current = sample?.folder() ?? vaultFolder;
    return current === null ? null : parentFolder(current);
  });
  const run = new JobRun<Intent>();
  // Thư mục của các bản đã thử phục hồi mà không đọc được.
  const unreadable = new SvelteSet<string>();
  const job = $derived(run.job);
  let minimized = $state(false);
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
  const stateLabel = $derived(
    backupState === "failed"
      ? failedState(failure)
      : t(`settings.backup.state.${backupState}`),
  );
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
  const currentVaultFolder = $derived(vaultFolder ?? sample?.folder() ?? "");
  // Vì sao không quay về thư mục kho được. Thư mục đang mất mà đầu mục đã nói tạm dừng thì không nhắc lại.
  const vaultFolderNote = $derived.by(() => {
    if (!chosenDestination || vaultFolderReason === null) return null;
    if (vaultFolderReason === "missing" && backupPaused) return null;
    return t(`settings.backup.vault_folder.${vaultFolderReason}`, {
      path: middlePath(currentVaultFolder),
    });
  });
  const backupDisabled = $derived(
    backupPaused || loading || !!polling || run.busy,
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
        showSettingsError(reason);
      }
    } finally {
      if (id === refreshId) loading = false;
    }
  }

  $effect(() => {
    if (active) {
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
    if (!backup || !sample || settingBusy) return;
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
    if (!backup || settingBusy) return;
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

  function beginBackup(row: ScopeRow) {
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
      (request.kind === "backup" && (loading || backupPaused))
    )
      return;
    const key =
      request.kind === "backup"
        ? scopeKey(request.row.scope)
        : request.directory;
    const attempt = run.attempt(key, request);
    const { intent } = attempt;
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
      restored = {
        folder: status.receipt.vault_folder,
        journal: status.receipt.journal ?? null,
      };
      run.job = null;
    }
  }

  $effect(() => {
    const jobId = polling;
    const commands = backup;
    if (jobId === null || !commands || minimized) return;
    return untrack(() =>
      run.poll(
        jobId,
        (req) => commands.vaultJobStatus(req),
        finish,
        showSettingsError,
      ),
    );
  });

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
      run.job = null;
    }
  }

  async function minimize() {
    minimized = true;
    await tick();
    jobToggle?.focus();
  }

  // Hai nút nối lại mất đi khi đã nối: focus về đầu trang thay vì rơi ra ngoài.
  async function focusLost() {
    await tick();
    const doc = heading?.ownerDocument;
    if (doc && doc.activeElement === doc.body) heading?.focus();
  }

  function coverageDate(row: ScopeRow): string {
    const published = row.listing.generations.find(
      (entry) => entry.id === row.listing.coverage?.generation_id,
    );
    return published
      ? backupDate(published.published_utc_ms)
      : t("settings.backup.never");
  }
</script>

{#snippet marker(backupState: BackupListing["state"], large = false)}
  <span class="mark" class:large data-state={backupState} aria-hidden="true">
    {#if large}<i></i>{/if}
  </span>
{/snippet}

{#snippet settingRow(
  label: string,
  description: string,
  controls: import("svelte").Snippet,
)}
  <div class="setting-row">
    <div>
      <strong>{label}</strong>
      <p>{description}</p>
    </div>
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
        <p class="lead" aria-busy={!destinationRead}>
          {#if destinationRead}
            {t(
              destination === ""
                ? "settings.page.lead_no_backup"
                : "settings.page.lead",
            )}
          {:else}
            &nbsp;
          {/if}
        </p>
        <Tabs
          label={t("settings.page.tabs")}
          tabs={[
            { id: "backup", label: t("settings.backup.tab") },
            ...(onhelp && openedFolder !== null
              ? [{ id: "activity", label: t("settings.recording.title") }]
              : []),
          ]}
        >
          {#snippet panel(tab: string)}
            {#if tab === "activity"}
              {#key openedFolder}
                <RecordingSettings row={settingRow} {onhelp} />
              {/key}
            {:else}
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
                    <p role="status">{t("shell.vault.missing_title")}</p>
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
                    added={restored?.folder ?? null}
                    {onopen}
                  />
                {/if}
              </section>
              {#if sample}
                <section class="block" aria-label={t("settings.backup.title")}>
                  <h3>{t("settings.backup.title")}</h3>
                  {#if backupPaused && destinationRead}
                    <p role="status">
                      {t(
                        destination === ""
                          ? "shell.vault.missing_hint_no_backup"
                          : "shell.vault.missing_hint",
                      )}
                    </p>
                  {/if}
                  {#if rows.length > 0}
                    <div
                      class="backup-card"
                      data-state={backupState}
                      data-backup-card
                      role="status"
                      aria-atomic="false"
                    >
                      {@render marker(backupState, true)}
                      <div class="summary">
                        <strong>
                          {t(`settings.backup.card.${backupState}`)}
                        </strong>
                        <!-- Thẻ việc nền đã đọc lý do bằng role="alert"; ở đây chỉ hiện, không đọc lần hai. -->
                        {#if failure}
                          <span data-backup-reason aria-live="off">
                            {backupError(failure).message}
                          </span>
                        {/if}
                        <span>
                          {statusRow.listing.coverage
                            ? t(`settings.backup.detail.${backupState}`, {
                                date: coverageDate(statusRow),
                              })
                            : t("settings.backup.detail.empty")}
                        </span>
                      </div>
                      <div class="controls">
                        {#if backupState === "pending"}
                          <Button
                            label={t("settings.backup.now")}
                            disabled={backupDisabled}
                            onclick={() => beginBackup(statusRow)}
                          />
                        {:else if backupState === "failed"}
                          <Button
                            variant="primary"
                            label={t("settings.backup.retry")}
                            disabled={backupDisabled}
                            onclick={() => {
                              if (
                                job?.status.phase === "failed" &&
                                job.intent.kind === "backup" &&
                                scopeKey(job.intent.row.scope) ===
                                  scopeKey(statusRow.scope)
                              )
                                jobAction("retry");
                              else beginBackup(statusRow);
                            }}
                          />
                          <Button
                            label={t("settings.backup.change_destination")}
                            onclick={() => void changeDestination()}
                          />
                        {/if}
                      </div>
                    </div>
                    <div
                      class="coverage"
                      role="table"
                      aria-label={t("settings.backup.coverage")}
                    >
                      <div class="coverage-row coverage-header" role="row">
                        <span role="columnheader">
                          {t("settings.backup.scope")}
                        </span>
                        <span role="columnheader">
                          {t("settings.backup.latest")}
                        </span>
                        <span role="columnheader">
                          {t("settings.backup.state")}
                        </span>
                        <span
                          role="columnheader"
                          aria-label={t("settings.backup.actions")}
                        ></span>
                      </div>
                      {#each rows as row (scopeKey(row.scope))}
                        <div class="coverage-row" role="row">
                          <span role="cell"><strong>{row.title}</strong></span>
                          <span role="cell" class="when">
                            {coverageDate(row)}
                          </span>
                          <span
                            role="cell"
                            class="state"
                            class:failed={row.listing.state === "failed"}
                          >
                            {@render marker(row.listing.state)}{t(
                              `settings.backup.state.${row.listing.state}`,
                            )}
                          </span>
                          <span role="cell">
                            <Button
                              label={t("settings.backup.now")}
                              disabled={row.listing.state === "running" ||
                                backupDisabled}
                              onclick={() => beginBackup(row)}
                            />
                          </span>
                        </div>
                      {/each}
                    </div>
                  {/if}

                  {#snippet location()}
                    <strong
                      class="path"
                      data-backup-destination
                      title={destination || undefined}
                    >
                      {#if followsVault}
                        {t("settings.vault.folder")}
                      {:else if destination}
                        {middlePath(destination)}
                      {:else if destinationRead}
                        {t("settings.backup.ask_destination")}
                      {/if}
                    </strong>
                    {#if chosenDestination && vaultFolderReason === null}
                      <Button
                        label={t("settings.backup.use_vault_folder")}
                        disabled={settingBusy || (loading && !listed)}
                        onclick={() => void followVault()}
                      />
                    {/if}
                    <span bind:this={changeButton}>
                      <Button
                        label={t("settings.backup.change_destination")}
                        busy={settingBusy}
                        onclick={() => void changeDestination()}
                      />
                    </span>
                  {/snippet}
                  {@render settingRow(
                    t("settings.backup.destination"),
                    t("settings.backup.destination_description"),
                    location,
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
                  {#if sameDrive && destination}
                    <div class="setting-row" data-same-drive>
                      <p>{t("settings.backup.same_drive")}</p>
                      <div class="controls">
                        <Button
                          label={t("settings.backup.choose_other_drive")}
                          disabled={settingBusy}
                          onclick={() => void changeDestination()}
                        />
                      </div>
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
                    <Switch
                      label={t("settings.backup.journal")}
                      bind:checked={journal}
                      hideLabel
                      disabled={settingBusy || loading}
                      onchange={(value: boolean) => void changeJournal(value)}
                    />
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
                        disabled={loading || !!polling || run.busy}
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
                <section
                  class="block"
                  aria-label={t("settings.transfer.title")}
                >
                  <h3>{t("settings.transfer.title")}</h3>
                  {#if onimportmanuscript}
                    {#snippet manuscriptEntry()}
                      <Button
                        label={t("settings.transfer.manuscript_entry")}
                        disabled={readOnly}
                        onclick={onimportmanuscript}
                      />
                    {/snippet}
                    {@render settingRow(
                      t("settings.transfer.manuscript"),
                      t(
                        readOnly
                          ? "loi.vault.read_only"
                          : "settings.transfer.manuscript_description",
                      ),
                      manuscriptEntry,
                    )}
                  {/if}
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
            {/if}
          {/snippet}
        </Tabs>
      </section>
    </div>
    {#if sample}
      <VaultFolderRecovery
        {sample}
        bind:relink
        bind:rebuild
        bind:pending={recovering}
        onconnected={(folder: string) => {
          onconnected(folder);
          void refresh();
        }}
        onclose={focusLost}
        ondone={focusLost}
      />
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
        {#if rows.length}
          {#if job}
            <button
              bind:this={jobToggle}
              type="button"
              aria-expanded={!minimized}
              class:failed={!minimized && backupState === "failed"}
              onclick={() => {
                minimized = !minimized;
              }}
            >
              {@render marker(backupState)}{minimized ? jobTitle : stateLabel}
            </button>
          {:else}
            <span
              role="status"
              aria-live={failure ? "off" : undefined}
              class:failed={backupState === "failed"}
            >
              {@render marker(backupState)}{stateLabel}
            </span>
          {/if}
        {/if}
      </section>
    {/if}
  </div>
{:else if job || backupState === "failed"}
  <section
    class="statusbar outside-status"
    aria-label={t("settings.page.status")}
  >
    {#if job}
      <button
        bind:this={jobToggle}
        type="button"
        aria-expanded={!minimized}
        class:failed={!minimized && backupState === "failed"}
        onclick={() => {
          minimized = !minimized;
        }}
      >
        {@render marker(backupState)}{minimized ? jobTitle : stateLabel}
      </button>
    {:else}
      <span
        role="status"
        aria-live={failure ? "off" : undefined}
        class:failed={backupState === "failed"}
      >
        {@render marker(backupState)}{stateLabel}
      </span>
    {/if}
  </section>
{/if}

{#if job && !minimized}
  <div class="job-slot">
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
        (polling
          ? t(
              job.intent.kind === "restore"
                ? "settings.job.keeps_vault"
                : "settings.job.keep_writing",
            )
          : undefined)}
      onminimize={() => void minimize()}
    >
      {#snippet actions()}
        {#if !polling}
          <Button
            label={t("settings.common.close")}
            onclick={() => {
              run.job = null;
            }}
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
        {:else if job?.intent.kind === "backup"}
          <Button
            label={t("settings.common.cancel")}
            busy={cancelling}
            onclick={() => void cancelJob()}
          />
        {/if}
      {/snippet}
    </BackgroundJob>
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
          if (polling) {
            minimized = true;
            void tick().then(() => {
              minimized = false;
            });
          } else if (presentation.action === "choose") void changeDestination();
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
  {restored}
  {backupDisabled}
  parent={restoreParent ?? besideVault}
  taken={vaults?.items.map((item) => item.vault_folder) ?? []}
  onchoose={chooseRestoreParent}
  onrestore={(generation: BackupGeneration, folder: string) =>
    void submit({
      kind: "restore",
      directory: generation.directory,
      folder,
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

  .lead {
    margin: var(--space-2) 0 calc(var(--space-4) + var(--space-1) / 2);
    max-inline-size: calc(10 * var(--space-8));
    color: var(--color-text-muted);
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
  .backup-card .controls {
    justify-content: flex-start;
  }

  /* Dấu 8 px vẽ bằng viền, không bằng nền: Tương phản cao bỏ màu nền nhưng giữ viền. Chấm đặc là đã sao lưu,
     chấm rỗng là chờ (viền điều khiển) hoặc đang chạy (màu nhấn), ô vuông là lỗi. */
  .mark:not(.large),
  .mark i {
    flex: none;
    box-sizing: border-box;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--space-1) solid var(--color-accent);
    border-radius: var(--radius-pill);
  }
  .mark:not(.large)[data-state="pending"] {
    border-width: var(--selected-ring-width);
    border-color: var(--color-control-line);
  }
  .mark:not(.large)[data-state="running"] {
    border-width: var(--selected-ring-width);
  }
  .mark:not(.large)[data-state="failed"] {
    border-radius: calc(var(--space-1) / 2);
    border-color: var(--color-error);
  }
  .mark i {
    border-color: currentColor;
  }
  .mark:is([data-state="pending"], [data-state="running"]) i {
    border-width: var(--selected-ring-width);
  }
  .mark[data-state="failed"] i {
    border-radius: calc(var(--space-1) / 2);
  }
  .mark.large {
    flex: none;
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-1) / 2);
    block-size: calc(var(--space-6) + var(--space-1) / 2);
    border-radius: var(--radius-pill);
    color: var(--color-on-accent);
    background: var(--color-accent);
  }

  .mark.large[data-state="pending"] {
    background: var(--color-bg);
    color: var(--color-text);
  }
  .mark.large[data-state="failed"] {
    border-radius: calc(var(--space-3) / 2);
    background: var(--color-error);
    color: var(--color-paper);
  }

  .coverage {
    margin-block-start: var(--space-3);
  }
  .coverage-row {
    display: grid;
    grid-template-columns:
      minmax(0, 1fr) minmax(
        0,
        calc(2 * var(--space-8) + var(--space-7) + var(--space-2))
      )
      minmax(0, calc(2 * var(--space-8) + var(--space-5) + var(--space-1) / 2))
      minmax(
        0,
        calc(
          var(--space-8) + var(--space-7) + var(--space-2) + var(--space-1) / 2
        )
      );
    box-sizing: border-box;
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--space-6) + var(--space-3));
    padding: var(--space-1) var(--space-1) var(--space-1)
      calc(var(--space-3) + var(--space-1) / 2);
    border-block-end: var(--border-width) solid var(--color-line);
    font-size: var(--font-size-secondary);
    overflow-wrap: anywhere;
  }

  .coverage-header {
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    min-block-size: calc(var(--space-6) - var(--space-1) / 2);
    color: var(--color-text-muted);
    font-weight: var(--font-weight-strong);
  }

  .when {
    color: var(--color-text-muted);
  }
  .state {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-weight: var(--font-weight-strong);
  }
  .state.failed,
  .statusbar .failed {
    color: var(--color-error-text);
    font-weight: bold;
  }

  .job-slot {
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

  @container (width < 1080px) {
    .coverage-row {
      grid-template-columns:
        minmax(0, 1.2fr) minmax(0, 1fr) minmax(0, 1fr)
        auto;
    }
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
    .coverage-row {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .coverage-header {
      padding-block: var(--space-2);
    }
    .setting-row {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-2);
    }
    .controls {
      justify-content: flex-start;
    }
    /* Lý do và câu về gói nối liền để thẻ không cao thêm. */
    .backup-card {
      gap: var(--space-2);
      padding: var(--space-3) var(--space-2);
    }
    .backup-card .controls {
      flex-basis: 100%;
    }
    .summary span {
      display: inline;
    }
  }
</style>
