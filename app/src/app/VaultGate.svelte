<script lang="ts">
  import type { BackupRecoverySource } from "../lib/bridge/backup-commands";
  import type { VaultDamage } from "../lib/features/settings/vault-damage.svelte";
  import VaultFolderRecovery from "../lib/features/settings/VaultFolderRecovery.svelte";
  import { onMount } from "svelte";
  import { isAppError } from "../lib/bridge/gen/commands";
  import { t } from "../lib/i18n/translate";
  import { ERROR_CODE } from "../lib/types/gen/codes";
  import Button from "../lib/ui/basic/Button.svelte";
  import ErrorState from "../lib/ui/basic/ErrorState.svelte";
  import { showVaultFolder } from "../lib/bridge/vault";
  import type { VaultRegistryItem } from "../lib/types/gen/VaultRegistryItem";
  import LogoMark from "./LogoMark.svelte";
  import RebuiltVaults from "./RebuiltVaults.svelte";

  interface Props {
    screen: "closed" | "locked" | "missing" | "failed";
    folder: string | null;
    workspaceOpened: boolean;
    // Sao lưu đang tạm dừng vì nơi lưu là thư mục đang mất; chưa đọc được thì coi như không, để không nói quá (P-B61, P-E90).
    backupPaused: boolean;
    recovery?: BackupRecoverySource;
    onconnected: (folder: string) => void;
    openingVault: boolean;
    vaultLookupError: unknown;
    // Lỗi mở hộp chọn thư mục từ hộp hỏi của màn này.
    pickError: unknown;
    // Lỗi của lượt mở kho, chỉ hiện ở màn `failed` (P-F28).
    failure: unknown;
    // Lượt kiểm bản làm việc của kho vừa mở lỗi (phiếu P-G11).
    damage: VaultDamage;
    // Lỗi của lượt tự có kho lúc khởi động, khi máy chưa mở được kho nào (phiếu P-E78, ca 5).
    firstVaultError: unknown;
    // Kho đã dựng mà lần mở đầu chưa xong; rỗng khi chưa dựng được.
    unfinishedFolder: string | null;
    canRetry: boolean;
    // Chưa từng mở kho nào trên máy: «Tạo kho mới…» là nút chính (phiếu P-E71).
    neverOpened: boolean;
    // Chữ của nút vừa bấm; nơi gọi giữ vì màn dựng lại trong lúc mở kho (phiếu P-F42).
    pressed: string | null;
    // Các kho tìm lại được khi sổ kho vừa dựng lại; rỗng khi sổ còn nguyên (phiếu P-C47).
    rebuilt: readonly VaultRegistryItem[] | null;
    // Số kho còn trên máy mà chưa đọc được nên không có trong danh sách trên.
    unreadable: number;
    openListed: (item: VaultRegistryItem) => void;
    open: () => Promise<void>;
    create: () => Promise<void>;
    restore?: () => Promise<void>;
    reopen: (folder: string) => void;
    retry: () => void;
    continueWriting: () => void;
  }

  let {
    screen,
    folder,
    workspaceOpened,
    backupPaused,
    recovery,
    onconnected,
    openingVault,
    vaultLookupError,
    pickError,
    failure,
    damage,
    firstVaultError,
    unfinishedFolder,
    canRetry,
    neverOpened,
    pressed = $bindable(),
    rebuilt,
    unreadable,
    openListed,
    open,
    create,
    restore,
    reopen,
    retry,
    continueWriting,
  }: Props = $props();
  let heading: HTMLHeadingElement;
  let primary: HTMLSpanElement;
  let footer = $state<HTMLParagraphElement>();
  let listed = $state<HTMLDivElement>();
  let desktopBusy = $state(false);
  let desktopError = $state<unknown>(null);
  const pickerError = $derived(desktopError ?? pickError);
  let relink = $state(false);
  let rebuild = $state(false);
  let recoveryBusy = $state(false);
  const canRecover = $derived(
    screen === "missing" && workspaceOpened && recovery !== undefined,
  );
  // Đã mở được bản làm việc thì «Chỉ chỗ mới…» là nút chính (P-E90); sang kho khác chỉ là liên kết phụ (P-E76).
  const canSwitch = $derived(screen === "missing" && workspaceOpened);
  // Kho do bản mới hơn tạo thì thử lại vô ích: sang kho khác là việc chính.
  const newerVault = $derived(
    screen === "failed" &&
      isAppError(failure) &&
      failure.code === ERROR_CODE["vault.format_newer"],
  );
  const found = $derived(rebuilt !== null && rebuilt.length > 0);
  const busy = $derived(openingVault || desktopBusy || recoveryBusy);

  // Lý do nói theo việc dựng kho; mã khác, và lỗi của kho đã dựng, dùng câu chung của mã.
  const FIRST_VAULT_REASONS: Record<string, string> = {
    "io.permission": "shell.vault.first_permission",
    "io.unreadable": "shell.vault.first_unusable",
    "conflict.state": "shell.vault.first_names_taken",
  };
  const firstVaultReason = $derived.by(() => {
    if (rebuilt !== null || unfinishedFolder !== null) return;
    if (!isAppError(firstVaultError)) return;
    const key = FIRST_VAULT_REASONS[firstVaultError.code];
    return key === undefined ? undefined : t(key);
  });

  let screenNode = $state<HTMLElement>();

  // Hộp của màn vừa hủy: về nút đã bấm; nút đó không còn thì về nút chính.
  export function focusBack() {
    const buttons = screenNode?.querySelectorAll<HTMLButtonElement>(
      "button:not(:disabled)",
    );
    const same = Array.from(buttons ?? []).find(
      (button) => !button.closest("dialog") && buttonText(button) === pressed,
    );
    (
      same ?? primary?.querySelector<HTMLButtonElement>("button:not(:disabled)")
    )?.focus();
  }

  const buttonText = (button: HTMLButtonElement) =>
    button.textContent?.trim() ?? "";

  function rememberPressed({ target }: MouseEvent) {
    const button = target instanceof Element ? target.closest("button") : null;
    if (button && !button.closest("dialog")) pressed = buttonText(button);
  }

  async function runDesktop(action: () => Promise<void>) {
    if (busy) return;
    desktopBusy = true;
    desktopError = null;
    try {
      await action();
    } catch (error) {
      desktopError = error;
    } finally {
      desktopBusy = false;
    }
  }

  function chooseOther() {
    const trigger = primary.querySelector("button");
    return runDesktop(async () => {
      try {
        await open();
      } finally {
        // Hủy hộp chọn giữ màn cũ. Màn mới tự nhận focus khi dựng.
        if (trigger?.isConnected) trigger.focus();
      }
    });
  }

  onMount(() => {
    const target =
      (screen === "closed" ? listed?.querySelector("button") : null) ??
      primary.querySelector<HTMLButtonElement>("button:not(:disabled)") ??
      footer?.querySelector<HTMLButtonElement>("button");
    (target ?? heading).focus();
  });
</script>

{#snippet pathText(key: string, path: string)}
  {@const [before, after] = t(key, { path: "{path}" }).split("{path}")}
  {before}<b>{path}</b>{after}
{/snippet}

<svelte:document onclickcapture={rememberPressed} />

<main
  class="vault-gate"
  aria-labelledby="vault-gate-title"
  bind:this={screenNode}
>
  <span
    data-vault-badge
    class="badge"
    class:error={screen !== "closed"}
    aria-hidden="true"
  >
    {#if screen === "closed"}
      <LogoMark size={28} />
    {:else}
      !
    {/if}
  </span>
  <h1 id="vault-gate-title" bind:this={heading} tabindex="-1">
    {t(
      screen === "closed"
        ? "shell.vault.empty_title"
        : screen === "locked"
          ? "shell.vault.locked_title"
          : screen === "failed"
            ? "shell.vault.failed_title"
            : "shell.vault.missing_title",
    )}
  </h1>
  {#if screen === "closed"}
    {#if rebuilt === null}
      <p>{t("shell.vault.empty_description")}</p>
    {:else if found}
      <p>{t("shell.vault.rebuilt")}</p>
      {#if unreadable > 0}
        <p>{t("shell.vault.some_unreadable", { count: unreadable })}</p>
      {/if}
    {/if}
    {#if rebuilt !== null && !found}
      <div class="first-error">
        <ErrorState
          error={firstVaultError}
          message={t("shell.vault.none_readable")}
        />
      </div>
    {:else if firstVaultError !== null}
      <div class="first-error" data-first-vault-error>
        <p>
          {#if unfinishedFolder === null}
            {t("shell.vault.first_failed")}
          {:else}
            {@render pathText("shell.vault.first_unopened", unfinishedFolder)}
          {/if}
        </p>
        <ErrorState error={firstVaultError} message={firstVaultReason} />
      </div>
    {/if}
  {:else if screen === "failed"}
    {#if folder !== null}<p><b>{folder}</b></p>{/if}
    <div class="cause">
      <ErrorState
        error={failure}
        message={damage.state === null
          ? undefined
          : t(
              damage.state === "damaged"
                ? "shell.vault.damaged.broken"
                : "shell.vault.damaged.busy",
            )}
      />
    </div>
  {:else}
    {#if folder !== null}
      <p>
        {@render pathText(
          screen === "locked"
            ? "shell.vault.locked_description"
            : "shell.vault.missing_description",
          folder,
        )}
      </p>
    {/if}
    {#if screen === "locked" || workspaceOpened}
      <p class="secondary">
        {t(
          screen === "locked"
            ? "shell.vault.locked_hint"
            : backupPaused
              ? "shell.vault.missing_hint"
              : "shell.vault.missing_hint_no_backup",
        )}
      </p>
    {/if}
  {/if}

  {#if found && rebuilt !== null && screen !== "missing"}
    <div class="rebuilt" bind:this={listed}>
      <RebuiltVaults vaults={rebuilt} {busy} onopen={openListed} />
    </div>
  {/if}

  <div class="actions" data-vault-actions>
    {#if screen === "closed"}
      <Button
        label={t(neverOpened ? "shell.vault.open" : "shell.vault.create")}
        {busy}
        onclick={() => void runDesktop(neverOpened ? open : create)}
      />
    {:else if newerVault}
      <Button label={t("shell.vault.retry")} {busy} onclick={retry} />
    {:else if screen === "locked" || screen === "failed"}
      <Button
        label={t("shell.vault.choose_other")}
        {busy}
        onclick={() => void runDesktop(open)}
      />
    {:else if canRecover}
      <Button
        label={t("shell.vault.close_missing")}
        {busy}
        onclick={continueWriting}
      />
    {:else if !workspaceOpened}
      <Button label={t("shell.vault.close_missing")} disabled />
    {/if}
    {#if canSwitch}
      <!-- Cắm lại ổ rồi thì vào thẳng, không phải đóng mở app (P-E76, ca 4). -->
      <Button
        label={t("shell.vault.retry")}
        disabled={!canRetry}
        {busy}
        onclick={retry}
      />
    {/if}
    <span bind:this={primary}>
      {#if screen === "closed"}
        <Button
          variant={found ? "secondary" : "primary"}
          label={t(neverOpened ? "shell.vault.create" : "shell.vault.open")}
          {busy}
          onclick={() => void runDesktop(neverOpened ? create : open)}
        />
      {:else if screen === "locked" || (screen === "failed" && !newerVault)}
        <Button
          variant="primary"
          label={t("shell.vault.retry")}
          disabled={!canRetry}
          {busy}
          onclick={retry}
        />
      {:else if canRecover}
        <Button
          variant="primary"
          label={t("settings.recovery.relink")}
          {busy}
          onclick={() => {
            relink = true;
          }}
        />
      {:else if workspaceOpened && !newerVault}
        <Button
          variant="primary"
          label={t("shell.vault.close_missing")}
          {busy}
          onclick={continueWriting}
        />
      {:else}
        <Button
          variant="primary"
          label={t("shell.vault.choose_other")}
          {busy}
          onclick={() => void chooseOther()}
        />
      {/if}
    </span>
  </div>

  {#if canRecover && recovery}
    <button
      class="link below"
      type="button"
      disabled={busy}
      onclick={() => {
        rebuild = true;
      }}
    >
      {t("settings.recovery.rebuild")}
    </button>
    <VaultFolderRecovery
      sample={recovery}
      {onconnected}
      bind:relink
      bind:rebuild
      bind:pending={recoveryBusy}
      onclose={focusBack}
      ondone={continueWriting}
    />
  {/if}

  {#if screen === "closed" && folder !== null}
    {@const recent = folder}
    <p class="footer secondary">
      {@render pathText("shell.vault.recent", recent)}
      <button
        class="link"
        type="button"
        aria-disabled={busy}
        onclick={() => {
          if (!busy) reopen(recent);
        }}
      >
        {t("shell.vault.reopen")}
      </button>
    </p>
  {:else if (screen === "locked" || screen === "missing") && (folder !== null || canSwitch)}
    <p class="footer secondary" bind:this={footer}>
      {#if folder !== null}
        {@const target = folder}
        {@const parent = screen === "missing"}
        <button
          class="link"
          type="button"
          aria-disabled={busy}
          onclick={() => void runDesktop(() => showVaultFolder(target, parent))}
        >
          {t(parent ? "shell.vault.open_parent" : "shell.vault.open_folder")}
        </button>
        {#if !parent}{t("shell.vault.locked_folder_hint")}{/if}
      {/if}
      {#if canSwitch}
        {#if folder !== null}·{/if}
        <button
          class="link"
          type="button"
          aria-disabled={busy}
          onclick={() => void runDesktop(open)}
        >
          {t("shell.vault.choose_other")}
        </button>
      {/if}
    </p>
  {/if}
  {#if screen === "failed" && damage.state === "damaged"}
    <button
      class="link below"
      type="button"
      disabled={busy}
      onclick={() => void runDesktop(() => damage.restore(null))}
    >
      {t("shell.vault.restore")}
    </button>
    {#if damage.problem !== null}
      <p class="below" role="alert">{damage.problem}</p>
    {/if}
  {/if}
  {#if screen === "closed" && restore}
    <button
      class="link below"
      type="button"
      disabled={busy}
      onclick={() => void runDesktop(restore)}
    >
      {t("shell.vault.restore")}
    </button>
  {/if}
  {#if vaultLookupError !== null}
    <div class="below">
      <ErrorState
        error={vaultLookupError}
        message={t("shell.vault.lookup_error")}
      />
    </div>
  {/if}
  {#if pickerError !== null}
    <div class="below"><ErrorState error={pickerError} /></div>
  {/if}
</main>

<style>
  .vault-gate {
    display: flex;
    min-inline-size: 0;
    flex-direction: column;
    justify-content: center;
    align-items: flex-start;
    gap: calc(var(--space-1) / 2);
    padding: calc(var(--space-5) + var(--space-1)) var(--space-6);
    background: var(--color-bg);
    color: var(--color-text);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
    overflow-wrap: anywhere;
  }

  .rebuilt {
    display: contents;
  }

  .first-error {
    display: grid;
    gap: var(--space-2);
    margin-block-start: var(--space-3);
  }

  .badge {
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-2));
    block-size: calc(var(--space-6) + var(--space-2));
    margin-block-end: var(--space-3);
    border-radius: var(--space-3);
    background: var(--color-logo-tile);
    color: var(--color-logo-text);
    font: var(--space-5) / 1 var(--font-writing);
  }

  .badge.error {
    border-radius: var(--radius-pill);
    background: var(--color-error-bg);
    color: var(--color-error);
    font: var(--font-weight-strong) var(--font-size-writing) / 1 var(--font-ui);
  }

  h1 {
    margin: 0 0 calc(var(--space-3) / 2);
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  p {
    margin: 0 0 calc(var(--space-2) + var(--space-1) / 2);
    color: var(--color-text-soft);
  }

  .secondary {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    color: var(--color-text-muted);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin-block-start: calc(var(--space-3) / 2);
    max-inline-size: 100%;
  }

  .cause {
    margin-block-end: var(--space-2);
  }

  /* Khung lỗi và liên kết đứng riêng cách phần trên 16 px, tính cả `gap` của khung (P-F28). */
  .below {
    margin-block-start: calc(var(--space-4) - var(--space-1) / 2);
  }

  .footer {
    margin-block: var(--space-4) 0;
  }

  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    font-weight: var(--font-weight-strong);
    text-decoration: underline;
    cursor: pointer;
  }

  .link:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  /* Tương phản cao của Windows bỏ màu nền, dấu cần viền để còn thấy vòng. */
  @media (forced-colors: active) {
    .badge {
      border: var(--border-width) solid ButtonText;
    }
  }
</style>
