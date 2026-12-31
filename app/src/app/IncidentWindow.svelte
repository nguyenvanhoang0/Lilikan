<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n/translate";
  import Button from "../lib/ui/basic/Button.svelte";
  import LogoMark from "./LogoMark.svelte";

  interface Props {
    kind: "crash" | "unresponsive";
    count: number;
  }

  let { kind, count }: Props = $props();
  let primary: HTMLSpanElement;
  const crash = $derived(kind === "crash");
  const prefix = $derived(
    crash ? "incident.ui_crash_repeated" : "incident.ui_not_responding",
  );

  type Action = "close" | "logs" | "quit" | "reload" | "retry" | "wait";

  function act(action: Action) {
    // Adapter chặn đường nội bộ này ngay trong WebView sự cố; không cần quyền IPC của cửa sổ chính.
    globalThis.location.assign(`/__lilikan_incident_action__/${action}`);
  }

  function keyboard(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      act("close");
    } else if (
      event.key === "Enter" &&
      !(event.target instanceof HTMLButtonElement)
    ) {
      event.preventDefault();
      choosePrimary();
    }
  }

  function choosePrimary() {
    act(crash ? "quit" : "wait");
  }

  onMount(() => primary.querySelector("button")?.focus());
</script>

<svelte:head><title>{t("incident.window.title")}</title></svelte:head>
<svelte:window onkeydown={keyboard} />

<div
  class="incident-window"
  role="dialog"
  aria-labelledby="incident-title"
  aria-describedby="incident-body incident-detail"
>
  <!-- Kéo được ở mọi chỗ trên dải; nút Đóng không phải vùng kéo (P-F28). -->
  <header class="frame" data-tauri-drag-region="deep">
    <span class="mark" aria-hidden="true"><LogoMark size={16} /></span>
    <span>{t("incident.window.title")}</span>
    <button
      class="close"
      type="button"
      aria-label={t("shell.frame.close")}
      onclick={() => act("close")}
    >
      <svg viewBox="0 0 12 12" aria-hidden="true">
        <path d="m3.2 3.2 5.6 5.6M8.8 3.2 3.2 8.8" />
      </svg>
    </button>
  </header>
  <div class="body">
    <span class="symbol" aria-hidden="true">!</span>
    <div>
      <h1 id="incident-title">{t(`${prefix}.title`)}</h1>
      <p id="incident-body">
        {t(crash ? `${prefix}.body` : `${prefix}.intro`, { count })}
      </p>
      <p id="incident-detail" class="detail">{t(`${prefix}.detail`)}</p>
    </div>
  </div>
  <footer>
    {#if crash}
      <button type="button" class="logs" onclick={() => act("logs")}>
        {t(`${prefix}.logs`)}
      </button>
    {/if}
    <div class="choices">
      <button
        type="button"
        class="secondary"
        onclick={() => act(crash ? "retry" : "reload")}
      >
        {t(crash ? `${prefix}.retry` : `${prefix}.reload`)}
      </button>
      <span bind:this={primary}>
        <Button
          variant="primary"
          label={t(crash ? `${prefix}.quit` : `${prefix}.wait`)}
          onclick={choosePrimary}
        />
      </span>
    </div>
  </footer>
</div>

<style>
  :global(body:has(.incident-window)) {
    margin: 0;
    background: var(--color-paper);
  }

  .incident-window {
    box-sizing: border-box;
    inline-size: 100%;
    max-inline-size: calc(var(--space-8) * 7 + var(--space-4));
    margin-inline: auto;
    background: var(--color-paper);
    color: var(--color-text);
    font: var(--font-size-body) / var(--line-height-body) var(--font-ui);
  }

  .frame {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    block-size: var(--control-height);
    padding-inline-start: var(--space-3);
    background: var(--color-rail);
    color: var(--color-rail-text);
    font-size: var(--font-size-secondary);
  }

  .mark,
  .symbol {
    flex: none;
    display: grid;
    place-items: center;
    aspect-ratio: 1;
  }

  .mark {
    box-sizing: border-box;
    inline-size: 22px;
    block-size: 22px;
    border: var(--border-width) solid var(--color-logo-line);
    border-radius: 7px;
    background: var(--color-logo-bg);
    color: var(--color-logo-text);
  }

  button {
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--border-width);
  }

  .close {
    align-self: stretch;
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-6) + var(--space-2));
    margin-inline-start: auto;
    border: none;
    background: transparent;
  }

  .close:hover {
    background: var(--color-error);
    color: var(--color-on-accent);
  }

  .close:focus-visible {
    outline-offset: calc(0px - var(--focus-ring-width));
  }

  .close svg {
    inline-size: var(--space-3);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
  }

  .body {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
    padding: var(--space-4) calc(var(--space-4) + var(--space-1)) var(--space-1);
  }

  .symbol {
    inline-size: calc(var(--space-6) - var(--focus-ring-width));
    border-radius: var(--radius-pill);
    background: var(--color-error-bg);
    color: var(--color-error);
    font-weight: var(--font-weight-strong);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    margin-block-end: var(--space-1);
    font-size: var(--font-size-heading);
  }

  #incident-body {
    color: var(--color-text-soft);
  }

  .detail {
    margin-block-start: var(--space-2);
    color: var(--color-text-muted);
    font: var(--font-size-secondary) / var(--line-height-secondary)
      var(--font-ui);
  }

  footer,
  .choices {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  footer {
    padding: var(--space-3) var(--space-4) var(--space-4);
    font-size: var(--font-size-secondary);
  }

  .choices {
    margin-inline-start: auto;
  }

  footer button {
    min-block-size: var(--control-height);
    padding-inline: var(--space-2);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
  }

  footer .logs {
    color: var(--color-accent);
    font-weight: var(--font-weight-strong);
    text-decoration: underline;
  }

  footer .secondary {
    padding-inline: var(--space-4);
    border-color: var(--color-control-line);
    font-weight: var(--font-weight-strong);
  }

  @media (forced-colors: active) {
    .secondary,
    .symbol {
      border: var(--border-width) solid ButtonText;
    }
  }
</style>
