<!-- Phiên bản và mã bản dựng, kèm nút sao chép (phiếu P-F70, Phần 2). Không cần kho. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import ErrorState from "../../ui/basic/ErrorState.svelte";
  import { versionText, type AppVersion } from "./version";

  let { read }: { read: () => Promise<AppVersion> } = $props();

  let line = $state("");
  let error = $state.raw<unknown>(null);
  let copied = $state<"done" | "failed" | null>(null);

  async function load(): Promise<void> {
    error = null;
    try {
      line = versionText(await read());
    } catch (reason) {
      error = reason;
    }
  }
  onMount(() => void load());

  export async function copy(): Promise<void> {
    if (line === "") return;
    copied = null;
    try {
      await globalThis.navigator.clipboard.writeText(line);
      copied = "done";
    } catch {
      copied = "failed";
    }
  }
</script>

{#if error !== null}
  <ErrorState {error} onretry={() => void load()} />
{:else}
  <div class="line">
    <!-- Bôi chép tay được khi máy từ chối quyền ghi clipboard. -->
    <span class="text" data-app-version>{line}</span>
    <Button
      label={t("settings_general.help.version.copy")}
      disabled={line === ""}
      onclick={() => void copy()}
    />
  </div>
{/if}
<p role="status">
  {#if copied === "done"}
    {t("settings_general.help.version.copied")}
  {:else if copied === "failed"}
    {t("studio.copy.clipboard_error")}
  {/if}
</p>

<style>
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    padding-block: var(--space-3);
    padding-inline-start: var(--space-3);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .text {
    min-inline-size: 0;
    font-weight: var(--font-weight-strong);
    overflow-wrap: anywhere;
    user-select: text;
  }

  p {
    margin: var(--space-1) 0 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  p:empty {
    display: none;
  }
</style>
