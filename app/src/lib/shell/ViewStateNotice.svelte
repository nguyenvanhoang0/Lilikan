<!-- Dải báo tình trạng kho ở đầu màn (phiếu P-B62; A20 `.ban.warn`). Dùng câu của mã lỗi có sẵn để mọi màn nói
     cùng một lời; tình huống khác không có dải, màn tự vẽ. -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import Button from "../ui/basic/Button.svelte";
  import { readOnlyShown } from "./shown-notice";
  import type { ViewState } from "./view-state";

  interface Props {
    state: ViewState;
    // Kho đang bận: có thì hiện «Thử lại».
    onretry?: () => void;
    // Kho bị giữ: có thì hiện «Mở lại».
    onreopen?: () => void;
  }

  let { state, onretry, onreopen }: Props = $props();

  const MESSAGE_KEYS: Partial<Record<ViewState, string>> = {
    read_only: "loi.vault.read_only",
    busy: "loi.db.busy",
    locked: "loi.vault.locked",
  };
  const alreadyShown = readOnlyShown();
  const messageKey = $derived(
    state === "read_only" && alreadyShown() ? undefined : MESSAGE_KEYS[state],
  );
</script>

{#if messageKey}
  <div class="notice" role="status">
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d="M6 11h12v9H6zM8 11V8a4 4 0 0 1 8 0v3" />
    </svg>
    <span>{t(messageKey)}</span>
    {#if state === "busy" && onretry}
      <Button label={t("shell.vault.retry")} onclick={onretry} />
    {:else if state === "locked" && onreopen}
      <Button label={t("shell.vault.reopen")} onclick={onreopen} />
    {/if}
  </div>
{/if}

<style>
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    color: var(--color-text);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  span {
    flex: 1;
    min-inline-size: 0;
  }

  svg {
    flex: none;
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: var(--color-warm);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
