<script lang="ts">
  import { untrack } from "svelte";
  import type {
    BackupRecoverySource,
    JobSubmission,
  } from "../../bridge/backup-commands";
  import { newOpId } from "../../bridge/commands";
  import { t } from "../../i18n/translate";
  import type { AppError } from "../../types/gen/AppError";
  import type { OpId } from "../../types/gen/OpId";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import {
    asAppError,
    backupError,
    middlePath,
    unansweredSubmission,
    type BackupErrorAction,
  } from "./backup-text";
  import type { RecoveryKind, RecoveryRun } from "./recovery-run.svelte";

  interface Props {
    sample: BackupRecoverySource;
    // Chạy nền: gửi xong thì đóng hộp, thẻ việc nền lo phần còn lại (phiếu P-F42). Không có thì hộp ở lại tới khi xong.
    background?: RecoveryRun;
    // Hộp chọn lối nối tại chỗ, có đúng các lối của màn 4c (P-E90).
    ask?: boolean;
    // Đường dẫn cũ, để hộp nói rõ thư mục nào không thấy.
    folder?: string | null;
    relink?: boolean;
    rebuild?: boolean;
    pending?: boolean;
    // Kho đã trỏ sang `folder`; gọi ngay khi xong, trước khi tác giả đóng hộp kết quả. Chạy nền thì nơi hỏi tiến độ báo.
    onconnected?: (folder: string) => void;
    onclose: () => void;
    // Đóng hộp kết quả; chạy nền thì là lúc đã gửi.
    ondone: () => void;
  }

  let {
    sample,
    background,
    ask = $bindable(false),
    folder = null,
    relink = $bindable(false),
    rebuild = $bindable(false),
    pending = $bindable(false),
    onconnected,
    onclose,
    ondone,
  }: Props = $props();
  let destination = $state<string | null>(null);
  let error = $state<AppError | null>(null);
  let failureOpen = $state(false);
  let result = $state<string | null>(null);
  let resultOpen = $state(false);
  let asked = false;
  // Chỉ dựng hộp khi có người mở: hai nơi dùng còn lại không có hộp này.
  let askShown = $state(false);
  interface RecoveryAttempt {
    kind: RecoveryKind;
    folder: string;
    opId: OpId;
    jobId: string | null;
  }

  let retryKind = $state<RecoveryKind>("relink");
  let attempt: RecoveryAttempt | null = null;

  // Hộp đang mở ở lại trong lúc chạy, để tác giả thấy việc chưa xong.
  function closeChoices() {
    ask = false;
    rebuild = false;
  }

  function showError(failure: AppError) {
    closeChoices();
    error = failure;
    failureOpen = true;
  }

  async function runResult(jobId: string) {
    const req = { job_id: jobId };
    let status = await sample.commands.vaultJobStatus(req);
    while (status.phase === "queued" || status.phase === "running") {
      await new Promise<void>((resolve) =>
        globalThis.setTimeout(resolve, PARAMS.goi.chu_ky_hoi_tien_do),
      );
      status = await sample.commands.vaultJobStatus(req);
    }
    attempt = null;
    if (status.error) {
      showError(status.error);
    } else if (status.phase === "done" && status.receipt?.vault_folder) {
      closeChoices();
      result = status.receipt.vault_folder;
      resultOpen = true;
      onconnected?.(result);
    } else {
      // Thư mục cũ vừa trở lại nên không có gì để nối.
      closeChoices();
      onclose();
    }
  }

  async function runInBackground(run: RecoveryRun, kind: RecoveryKind) {
    if (pending || run.pending) return;
    pending = true;
    try {
      if (!(await run.resume(kind))) {
        const folder =
          kind === "relink" ? await sample.chooseFolder("relink") : destination;
        if (folder === null) {
          if (!ask) onclose();
          return;
        }
        await run.submit({ kind, folder });
      }
      closeChoices();
      destination = null;
      ondone();
    } catch (reason) {
      // Hộp chọn thư mục của hệ điều hành không mở được: chưa có việc nào để lên thẻ.
      retryKind = kind;
      showError(asAppError(reason));
    } finally {
      pending = false;
    }
  }

  async function recover(kind: RecoveryKind) {
    if (background) {
      await runInBackground(background, kind);
      return;
    }
    if (pending) return;
    if (attempt !== null && attempt.kind !== kind) {
      failureOpen = true;
      return;
    }
    pending = true;
    retryKind = kind;
    try {
      if (attempt === null) {
        const folder =
          kind === "relink" ? await sample.chooseFolder("relink") : destination;
        if (folder === null) {
          if (!ask) onclose();
          return;
        }
        attempt = { kind, folder, opId: newOpId(), jobId: null };
      }
      if (attempt.jobId === null) {
        const { folder, opId } = attempt;
        let submission: JobSubmission;
        try {
          submission = await (kind === "relink"
            ? sample.commands.vaultFolderRelink({
                vault_folder: folder,
                op_id: opId,
              })
            : sample.commands.vaultRebuildFolder({
                destination: folder,
                op_id: opId,
              }));
        } catch (reason) {
          const failure = asAppError(reason);
          // Giữ cả đích lẫn ID tới khi có kết quả cho lượt gửi (MHT-06).
          if (!unansweredSubmission(failure)) attempt = null;
          showError(failure);
          return;
        }
        if (submission.status === "cancelled") {
          attempt = null;
          if (!ask) onclose();
          return;
        }
        attempt.jobId = submission.job_id;
      }
      // Có biên nhận rồi thì lỗi đọc chỉ yêu cầu đọc lại việc cũ.
      await runResult(attempt.jobId);
    } catch (reason) {
      showError(asAppError(reason));
    } finally {
      pending = false;
    }
  }

  $effect(() => {
    if (ask) askShown = true;
  });

  $effect(() => {
    if (relink) {
      relink = false;
      untrack(() => void recover("relink"));
    }
  });

  async function choose() {
    destination = (await sample.chooseFolder("rebuild")) ?? destination;
  }

  function startRebuild() {
    void recover("rebuild");
  }

  function closeRebuild() {
    rebuild = false;
    destination = null;
    // Mở từ hộp chọn lối hay từ thẻ thì nút đã bấm không còn; nơi khác hộp tự trả focus về nút mở nó.
    if (asked || background) onclose();
    asked = false;
  }

  function afterFailure(action: BackupErrorAction) {
    failureOpen = false;
    // Lượt chưa có câu trả lời thì gửi lại đúng lượt đó.
    if (attempt !== null) void recover(attempt.kind);
    else if (action === "close" || action === "review") onclose();
    else if (retryKind === "relink") void recover("relink");
    else {
      if (action === "choose") destination = null;
      rebuild = true;
    }
  }
</script>

{#if askShown}
  <Dialog
    bind:open={ask}
    primaryOnOpen
    title={t("shell.vault.missing_title")}
    size="medium"
    busy={pending}
    oncancel={onclose}
  >
    {#if folder}
      <p>{t("shell.vault.missing_description", { path: folder })}</p>
    {/if}
    <p>{t("shell.vault.missing_hint")}</p>
    {#snippet footer()}
      <Button
        label={t("shell.vault.close_missing")}
        disabled={pending}
        onclick={() => {
          ask = false;
          onclose();
        }}
      />
      <Button
        variant="primary"
        label={t("settings.recovery.relink")}
        busy={pending}
        onclick={() => void recover("relink")}
      />
      <!-- Lối phụ là dòng liên kết dưới hàng nút, như màn 4c (HD-333). -->
      <button
        type="button"
        class="link"
        disabled={pending}
        onclick={() => {
          ask = false;
          asked = true;
          rebuild = true;
        }}
      >
        {t("settings.recovery.rebuild")}
      </button>
    {/snippet}
  </Dialog>
{/if}

<Dialog
  bind:open={rebuild}
  primaryOnOpen
  title={t("settings.recovery.rebuild_title")}
  busy={pending}
  oncancel={closeRebuild}
>
  <p>{t("settings.recovery.rebuild_description")}</p>
  <div class="target">
    <strong>{t("settings.recovery.destination")}</strong>
    <span class="path" title={destination ?? undefined}>
      {destination
        ? middlePath(destination)
        : t("settings.recovery.no_destination")}
    </span>
    <Button
      label={t("settings.recovery.choose")}
      disabled={pending}
      onclick={() => void choose()}
    />
  </div>
  {#snippet footer()}
    <Button
      label={t("settings.common.cancel")}
      disabled={pending}
      onclick={closeRebuild}
    />
    <Button
      variant="primary"
      label={t("settings.recovery.rebuild_confirm")}
      disabled={destination === null}
      busy={pending}
      onclick={startRebuild}
    />
  {/snippet}
</Dialog>

{#if error}
  {@const presentation = backupError(error)}
  <Dialog
    bind:open={failureOpen}
    primaryOnOpen
    title={error.code === "vault.id_mismatch"
      ? t("settings.recovery.mismatch")
      : t("settings.backup.error_title")}
    oncancel={onclose}
  >
    <p role="alert">
      {error.code === "vault.id_mismatch"
        ? t("settings.recovery.mismatch_description")
        : presentation.message}
    </p>
    {#snippet footer()}
      <Button
        label={t("settings.common.cancel")}
        onclick={() => {
          failureOpen = false;
          onclose();
        }}
      />
      <Button
        variant="primary"
        label={presentation.action === "review"
          ? t("settings.common.close")
          : presentation.label}
        onclick={() => afterFailure(presentation.action)}
      />
    {/snippet}
  </Dialog>
{/if}

{#if result !== null}
  <Dialog
    bind:open={resultOpen}
    primaryOnOpen
    title={t(
      retryKind === "relink"
        ? "settings.recovery.relinked"
        : "settings.recovery.rebuilt",
    )}
    oncancel={ondone}
  >
    <p>{t("settings.recovery.success", { path: result })}</p>
    {#snippet footer()}
      <Button
        variant="primary"
        label={t("settings.common.done")}
        onclick={() => {
          resultOpen = false;
          ondone();
        }}
      />
    {/snippet}
  </Dialog>
{/if}

<style>
  .target {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
  .path {
    flex: 1;
    min-inline-size: 0;
    padding: calc(var(--space-1) + var(--border-width)) var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
  }
  .link {
    flex-basis: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    font-weight: var(--font-weight-strong);
    text-align: end;
    text-decoration: underline;
    cursor: pointer;
  }
  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
  p,
  span {
    overflow-wrap: anywhere;
  }
</style>
