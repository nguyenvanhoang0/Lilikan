<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";

  interface Props {
    title: string;
    status: string;
    message?: string;
    running?: boolean;
    failed?: boolean;
    onminimize: () => void;
    // Nút của thẻ, gồm cả «Đóng» khi việc đã dừng: thẻ không có chỗ đóng thứ hai.
    actions: Snippet;
  }

  let {
    title,
    status,
    message,
    running = false,
    failed = false,
    onminimize,
    actions,
  }: Props = $props();
</script>

<section class="job" class:failed aria-label={t("settings.job.label")}>
  <div class="job-header">
    <div role="status">
      <strong {title}>{title}</strong><small>{status}</small>
    </div>
    <button
      type="button"
      class="minimize"
      aria-label={t("settings.job.minimize")}
      title={t("settings.job.minimize")}
      onclick={onminimize}
    >
      −
    </button>
  </div>
  {#if running}
    <div class="progress" role="progressbar" aria-label={status}>
      <span></span>
    </div>
  {/if}
  {#if message}<p role={failed ? "alert" : undefined}>{message}</p>{/if}
  <div class="actions">{@render actions()}</div>
</section>

<style>
  .job {
    box-sizing: border-box;
    inline-size: 100%;
    padding: calc(var(--space-3) + var(--space-1) / 2) var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--space-3);
    background: var(--color-paper);
    box-shadow: var(--shadow-overlay);
    color: var(--color-text);
    font: var(--font-size-secondary) / var(--line-height-secondary)
      var(--font-ui);
  }

  .failed {
    border-color: var(--color-error);
    background: var(--color-error-bg);
  }

  .job-header {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .job-header div {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  /* Tên dài cắt sau hai dòng, tên đủ ở `title`. */
  strong {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
  }

  small {
    display: block;
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  p {
    margin: var(--space-2) 0 0;
    overflow-wrap: anywhere;
  }

  .minimize {
    display: grid;
    place-items: center;
    inline-size: calc(var(--space-5) + var(--space-1) / 2);
    block-size: calc(var(--space-5) + var(--space-1) / 2);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .minimize:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .progress {
    overflow: hidden;
    block-size: calc(var(--space-1) + var(--space-1) / 2);
    margin-block-start: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-bg);
  }

  .progress span {
    display: block;
    inline-size: 35%;
    block-size: 100%;
    border-radius: inherit;
    background: var(--color-accent);
    animation: progress 1.5s ease-in-out infinite alternate;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-block-start: calc(var(--space-2) + var(--space-1) / 2);
  }

  .actions:empty {
    display: none;
  }

  @keyframes progress {
    to {
      transform: translateX(185%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .progress span {
      animation: none;
    }
  }

  @media (forced-colors: active) {
    .progress span {
      forced-color-adjust: none;
      background: Highlight;
    }
  }
</style>
