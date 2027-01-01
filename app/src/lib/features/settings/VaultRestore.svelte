<!-- Phục hồi từ thư mục vừa chọn, khi chưa mở kho hoặc từ «Mở kho khác…» (phiếu P-E71, P-G43): chọn thế hệ, chạy việc, báo lỗi rồi làm lại được. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type {
    BackupGeneration,
    BackupJobStatus,
    BackupSettingsSource,
  } from "../../bridge/backup-commands";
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
    onopen: (folder: string) => void;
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
  let restored = $state<string | null>(null);
  let minimized = $state(false);
  // Lỗi khi đọc tiến độ hoặc mở hộp chọn, khác lỗi của chính việc phục hồi.
  let readError = $state<AppError | null>(null);
  const failure = $derived(run.job?.status.error ?? null);
  // Mã các bản đã thử mà không đọc được.
  const unreadable = new SvelteSet<string>();
  const shown = $derived(
    failure
      ? restoreError(
          failure,
          generations.some(({ id }) => !unreadable.has(id)),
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
    const generation = generations.find(
      (candidate) => candidate.directory === directory,
    );
    if (generation && brokenPackage(error)) unreadable.add(generation.id);
  }

  function finish(job: Job<RestoreIntent>, status: BackupJobStatus) {
    minimized = false;
    markUnreadable(job.intent.directory, status.error);
    if (status.phase === "done" && status.receipt?.vault_folder) {
      restored = status.receipt.vault_folder;
      run.job = null;
    }
  }

  async function submit(request: RestoreIntent) {
    if (run.busy || run.polling) return;
    readError = null;
    minimized = false;
    const result = await run.submit(
      request.directory,
      run.attempt(request.directory, request),
      ({ intent, opId }) =>
        source.commands.vaultBackupRestore({
          package_directory: intent.directory,
          vault_folder: intent.folder,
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

  function placeOf({ intent }: Job<RestoreIntent>): string | null {
    return intent.folder === null ? null : parentFolder(intent.folder);
  }

  function act(action: BackupErrorAction) {
    const job = run.job;
    if (run.polling) readError = null;
    else if (action === "choose") void chooseAgain();
    else if (action === "retry" && job) void submit(job.intent);
    else if (action === "review") {
      // Bản hỏng thì chỉ đổi bản, nơi đặt kho mới vẫn như đã chọn.
      if (job && failure?.code === "io.unreadable") place = placeOf(job);
      else picked = null;
      run.job = null;
      open = true;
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
    {generations}
    {unreadable}
    {restored}
    {noVault}
    {parent}
    {taken}
    onchoose={chooseParent}
    onrestore={({ directory }: BackupGeneration, folder: string) =>
      void submit({ kind: "restore", directory, folder })}
    {onopen}
    onclose={() => {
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
