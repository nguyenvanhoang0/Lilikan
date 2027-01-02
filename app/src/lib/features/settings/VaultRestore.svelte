<!-- Phục hồi từ thư mục vừa chọn, khi chưa mở kho hoặc từ «Mở kho khác…» (phiếu P-E71, P-G43): chọn thế hệ, chạy việc, báo lỗi rồi làm lại được. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type {
    BackupGeneration,
    BackupJobStatus,
    BackupSettingsSource,
    JobReceipt,
  } from "../../bridge/backup-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import BackgroundJob from "../../ui/basic/BackgroundJob.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import {
    asAppError,
    backupError,
    brokenPackage,
    restoreError,
    type BackupErrorAction,
  } from "./backup-text";
  import { parentFolder } from "./vault-path";
  import { JobRun, type Job, type RestoreIntent } from "./job-run.svelte";
  import type { ReplaceTarget, VaultDamage } from "./vault-damage.svelte";

  interface Props {
    source: BackupSettingsSource;
    // Các thế hệ của thư mục đang hỏi, mới trước.
    generations: readonly BackupGeneration[];
    open: boolean;
    // Đang gửi hoặc đang chạy: màn phía sau không nhận lượt mở kho khác.
    pending: boolean;
    // Chưa mở kho nào: chữ không nhắc tới kho đang mở.
    noVault: boolean;
    // Thư mục của các kho đã có trên máy.
    taken: readonly string[];
    // Nơi đặt kho mới giữ lại khi đọc danh sách ở thư mục sao lưu khác (phiếu P-F88, ca 1b).
    place: string | null;
    // Chọn thư mục khác có bản sao lưu rồi hỏi lại từ danh sách ở đó.
    onrescan: () => void;
    // Kho có bản làm việc hỏng: có `target` thì hộp này thay đúng kho đó (phiếu P-G11).
    damage: VaultDamage;
    // Đã vào kho vừa mở: lúc đó mới đổi được nơi sao lưu và mở được chỗ cất bản cũ.
    ready: boolean;
    // Rời kho đang mở trước khi thay nó; trả sai khi chữ chưa lưu xong.
    onleave: (folder: string) => Promise<boolean>;
    onshowreplaced: () => Promise<unknown>;
    // `destination` là nơi sao lưu tác giả vừa chọn cho kho mới.
    onopen: (folder: string, destination: string | null) => void;
    onclose: () => void;
  }

  let {
    source,
    generations,
    open = $bindable(),
    pending = $bindable(),
    noVault,
    taken,
    place = $bindable(),
    onrescan,
    damage,
    ready,
    onleave,
    onshowreplaced,
    onopen,
    onclose,
  }: Props = $props();

  const run = new JobRun<RestoreIntent>();
  // Nơi đặt kho mới đã chọn. Chỉ dùng cho đúng thư mục sao lưu đang hỏi: hỏi thư mục khác thì `generations`
  // là danh sách mới, và hỏi lại nơi đặt, trừ khi đổi thư mục vì mọi bản ở đó đều hỏng (`place`).
  let picked = $state.raw<{
    generations: readonly BackupGeneration[];
    parent: string;
  } | null>(null);
  const parent = $derived(
    picked?.generations === generations ? picked.parent : place,
  );
  let restored = $state.raw<JobReceipt | null>(null);
  // Lượt thay kho hỏng đang hỏi hoặc đang chạy. Giữ qua lúc gửi, để «Chọn tệp khác…» quay lại đúng hộp.
  let replacing = $state.raw<ReplaceTarget | null>(null);
  // Hộp đã đóng vì lượt thay đang bắt đầu, không phải vì tác giả bỏ.
  let leaving = false;
  // Danh sách đang hỏi: của kho hỏng cần thay, hoặc của thư mục vừa chọn.
  const listing = $derived(replacing?.generations ?? generations);
  let destination = $state<string | null>(null);
  let minimized = $state(false);
  // Lỗi khi đọc tiến độ hoặc mở hộp chọn, khác lỗi của chính việc phục hồi.
  let readError = $state<AppError | null>(null);
  const failure = $derived(run.job?.status.error ?? null);
  // Thư mục của các bản đã thử mà không đọc được. Không dùng mã bản: bản chép sang USB giữ nguyên mã mà vẫn lành.
  const unreadable = new SvelteSet<string>();
  const shown = $derived(
    failure
      ? restoreError(
          failure,
          listing.some(({ directory }) => !unreadable.has(directory)),
        )
      : readError && backupError(readError),
  );

  // Đã sang danh sách của thư mục khác thì thẻ lỗi của lượt trước không còn đúng.
  let listed = untrack(() => generations);
  $effect(() => {
    if (generations === listed) return;
    listed = generations;
    untrack(() => {
      if (failure !== null) run.job = null;
    });
  });

  $effect(() => {
    pending = run.busy || (run.polling !== null && readError === null);
  });

  // Đọc tiến độ lỗi thì ngừng; «Thử lại» xóa lỗi và đọc lại đúng việc cũ.
  $effect(() => {
    const jobId = run.polling;
    if (jobId === null || readError !== null) return;
    return untrack(() =>
      run.poll(
        jobId,
        (req) => source.commands.vaultJobStatus(req),
        finish,
        (reason) => (readError = asAppError(reason)),
      ),
    );
  });

  function markUnreadable(directory: string, error: AppError | null) {
    if (brokenPackage(error)) unreadable.add(directory);
  }

  function finish(job: Job<RestoreIntent>, status: BackupJobStatus) {
    minimized = false;
    markUnreadable(job.intent.directory, status.error);
    const folder = status.receipt?.vault_folder;
    if (status.phase !== "done" || !folder) return;
    restored = status.receipt;
    destination = null;
    run.job = null;
    replacing = null;
    damage.reset();
    // Kho được thay là kho tác giả đang cần: mở lại luôn, hộp «Đã phục hồi» nằm trên kho đó.
    if (status.receipt?.replaced) onopen(folder, null);
  }

  $effect(() => {
    const target = damage.target;
    if (target === null) return;
    untrack(() => {
      replacing = target;
      damage.target = null;
      if (failure !== null) run.job = null;
      open = true;
    });
  });

  async function chooseDestination() {
    const chosen = await source.chooseFolder("backup");
    if (chosen === null) return;
    // Kho mới chưa mở: nơi vừa chọn được ghi ngay sau khi mở.
    if (restored?.replaced)
      await source.commands.cfgLocalSet({
        key: "backup.destination",
        target: null,
        value: chosen,
        op_id: newOpId(),
      });
    destination = chosen;
  }

  async function submit(request: RestoreIntent) {
    if (run.busy || run.polling || leaving) return;
    if (replacing !== null) {
      leaving = true;
      const left = await onleave(replacing.folder);
      leaving = false;
      if (!left) {
        replacing = null;
        return;
      }
    }
    readError = null;
    minimized = false;
    const result = await run.submit(
      request.directory,
      run.attempt(request.directory, request),
      ({ intent, opId }) =>
        source.commands.vaultBackupRestore({
          package_directory: intent.directory,
          vault_folder: intent.folder,
          include_later: intent.includeLater,
          op_id: opId,
        }),
    );
    if (result === "cancelled") onclose();
    else if (result !== "accepted") markUnreadable(request.directory, result);
  }

  function dismiss() {
    run.job = null;
    readError = null;
    picked = null;
    replacing = null;
    onclose();
  }

  async function chooseParent(): Promise<string | null> {
    try {
      const chosen = await source.chooseFolder("restore");
      if (chosen !== null) picked = { generations, parent: chosen };
      return chosen;
    } catch (reason) {
      open = false;
      readError = asAppError(reason);
      return null;
    }
  }

  // Lượt trước lỗi vì chỗ đặt: chọn lại rồi quay về hộp phục hồi.
  async function chooseAgain() {
    run.busy = true;
    const chosen = await chooseParent();
    run.busy = false;
    if (readError !== null) run.job = null;
    else if (chosen !== null) {
      run.job = null;
      open = true;
    }
  }

  // Mọi bản của kho hỏng đều không đọc được: tìm bản của đúng kho đó ở thư mục khác. Tìm thấy thì `damage.target`
  // mở hộp với danh sách mới; không dùng được thì hộp nói vì sao; hủy thì thẻ lỗi ở lại.
  async function searchForDamaged({ chapter }: ReplaceTarget) {
    run.busy = true;
    damage.problem = null;
    try {
      await damage.choose(chapter);
      if (damage.problem === null) return;
      open = true;
    } catch (reason) {
      readError = asAppError(reason);
    } finally {
      run.busy = false;
    }
    run.job = null;
  }

  function placeOf({ intent }: Job<RestoreIntent>): string | null {
    return intent.folder === null ? null : parentFolder(intent.folder);
  }

  function act(action: BackupErrorAction) {
    const job = run.job;
    if (run.polling) readError = null;
    else if (action === "choose" && replacing === null) void chooseAgain();
    else if (action === "retry" && job) void submit(job.intent);
    else if (
      action === "review" ||
      (action === "choose" && replacing !== null)
    ) {
      // Bản hỏng thì chỉ đổi bản, nơi đặt kho mới vẫn như đã chọn.
      if (job && replacing === null && failure?.code === "io.unreadable")
        place = placeOf(job);
      else picked = null;
      run.job = null;
      readError = null;
      open = true;
    } else if (action === "rescan" && replacing !== null) {
      void searchForDamaged(replacing);
    } else if (action === "rescan" && job) {
      place = placeOf(job);
      onrescan();
    } else dismiss();
  }
</script>

{#if run.job || readError}
  {@const phase = run.job?.status.phase ?? "failed"}
  <div class="job-slot">
    {#if minimized}
      <Button
        label={t("settings.restore.title")}
        onclick={() => (minimized = false)}
      />
    {:else}
      <BackgroundJob
        title={t("settings.restore.title")}
        status={phase === "running"
          ? t("settings.job.verifying")
          : t(`settings.job.${phase}`)}
        running={phase === "running"}
        failed={shown !== null}
        message={shown?.message}
        onminimize={() => (minimized = true)}
      >
        {#snippet actions()}
          {#if shown}
            {#if !run.polling}
              <Button label={t("settings.common.close")} onclick={dismiss} />
            {/if}
            {#if run.polling || shown.action !== "close"}
              <Button
                variant="primary"
                label={run.polling
                  ? t("settings.job.check_again")
                  : shown.label}
                busy={run.busy}
                onclick={() => act(shown.action)}
              />
            {/if}
          {/if}
        {/snippet}
      </BackgroundJob>
    {/if}
  </div>
{/if}

{#if open || restored !== null}
  <RestoreDialog
    bind:open
    generations={listing}
    {unreadable}
    {replacing}
    onsearch={() => damage.choose(replacing?.chapter ?? null)}
    searchProblem={damage.problem}
    {ready}
    restored={restored?.vault_folder
      ? { folder: restored.vault_folder, journal: restored.journal ?? null }
      : null}
    receipt={restored}
    later={restored?.later ?? null}
    {destination}
    onkeepdestination={() =>
      (destination = restored?.backup_destination ?? null)}
    onchoosedestination={chooseDestination}
    {onshowreplaced}
    {noVault}
    {parent}
    {taken}
    onchoose={chooseParent}
    onrestore={(
      { directory }: BackupGeneration,
      folder: string,
      includeLater: boolean,
    ) => void submit({ kind: "restore", directory, folder, includeLater })}
    onopen={(folder: string) => onopen(folder, destination)}
    onclose={() => {
      if (!leaving && run.job === null && !run.busy) replacing = null;
      restored = null;
      onclose();
    }}
  />
{/if}

<style>
  .job-slot {
    position: fixed;
    z-index: 2;
    inset-inline-end: var(--job-inset-end);
    inset-block-end: calc(var(--space-6) + var(--space-3));
    inline-size: var(--job-width);
  }
</style>
