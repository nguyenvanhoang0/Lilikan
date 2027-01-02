<!-- Dải báo không đọc được danh sách (phiếu P-F45, hàng 7; A1.1 §6). Kho bận, kho bị giữ dùng dải chung của vỏ. -->
<script lang="ts">
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import { message } from "./idea-editor.svelte";

  interface Props {
    error: unknown;
    onretry: () => void;
  }

  let { error, onretry }: Props = $props();

  const STATES: Readonly<Record<string, ViewState>> = {
    "db.busy": "busy",
    "vault.locked": "locked",
  };
  const code = $derived(isAppError(error) ? error.code : undefined);
  const state = $derived(code ? STATES[code] : undefined);
</script>

<div role="alert">
  {#if state}
    <ViewStateNotice {state} {onretry} onreopen={onretry} />
  {:else}
    <p class="band">
      <span>
        {#if code === "module.off"}
          {t("ideas.off.title")} {t("ideas.off.description")}
        {:else}
          {message(error)}
        {/if}
      </span>
      <Button label={t("ideas.live.retry")} onclick={onretry} />
    </p>
  {/if}
  <small>{t("ideas.live.unchanged")}</small>
</div>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .band {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-error) 30%, transparent);
    border-radius: var(--radius-control);
    background: var(--color-error-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  span {
    flex: 1;
    min-inline-size: 0;
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
