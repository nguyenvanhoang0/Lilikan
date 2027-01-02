<!-- Một dòng của mục Kiểm tra: phần chữ bấm để tới chỗ trên trang, các lệnh ở cuối dòng và hộp hỏi phạm vi bỏ qua
     (phiếu P-B98; A0 `.ck-r`, `.ck-ask`). -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import { isComposing } from "../../ui/overlay/keyboard";
  import type { ActiveWalk } from "./live-text";
  import type { CheckRowData } from "./rows";

  interface Props {
    row: CheckRowData;
    asking?: boolean;
    // Dòng đang được tô trên trang; bấm lại thì thôi tô.
    active?: ActiveWalk;
    onstep?: (by: -1 | 1) => void;
    // Thiếu thì dòng chỉ để đọc.
    ongo?: () => void;
    onask?: (open: boolean) => void;
    // Lượt ghi vừa hỏng của chính dòng này.
    failure?: Snippet;
  }

  let {
    row,
    asking = false,
    active,
    onstep,
    ongo,
    onask,
    failure,
  }: Props = $props();

  const id = $props.id();
  let ask = $state<HTMLButtonElement>();

  function onkeydown(event: KeyboardEvent): void {
    if (!asking || event.key !== "Escape" || isComposing(event)) return;
    event.preventDefault();
    event.stopPropagation();
    onask?.(false);
    ask?.focus();
  }
</script>

{#snippet text()}
  {#if row.dot}<span class="dot {row.dot}" aria-hidden="true"></span>{/if}
  <span class="text">
    <b>{row.title}</b>
    {#if row.places}<small data-check-places>{row.places}</small>{/if}
    <small>{row.detail}</small>
  </span>
{/snippet}

<li data-check-row={row.key}>
  <div role="presentation" {onkeydown}>
    <div class="line" class:wrap={row.actions.length > 1}>
      {#if ongo}
        <button
          type="button"
          class="go"
          aria-pressed={active !== undefined}
          title={row.hint}
          data-go
          onclick={ongo}
        >
          {@render text()}
        </button>
      {:else}
        <div class="go">{@render text()}</div>
      {/if}
      {#each row.actions as action, index (action.label)}
        {#if row.scopes && index === row.actions.length - 1}
          <button
            type="button"
            class="action"
            bind:this={ask}
            aria-label={action.name}
            aria-expanded={asking}
            aria-controls={asking ? id : undefined}
            disabled={action.disabled}
            title={action.disabled ? action.reason : undefined}
            onclick={() => onask?.(!asking)}
          >
            {action.label}
          </button>
        {:else}
          <button
            type="button"
            class="action"
            aria-label={action.name}
            title={action.disabled ? action.reason : undefined}
            disabled={action.disabled}
            onclick={action.run}
          >
            {action.label}
          </button>
        {/if}
      {/each}
    </div>
    {@render failure?.()}
    {#if active?.many}
      <div class="walk" data-check-walk>
        <span role="status">
          {#if active.total === 0}
            {row.left
              ? t("writing_checks.walk.done_here", { count: row.left })
              : t("writing_checks.walk.done")}
          {:else if active.at === null}
            {t("writing_checks.walk.left", { count: active.total })}
          {:else}
            {t("writing_checks.walk.at", {
              at: active.at,
              count: active.total,
            })}
          {/if}
        </span>
        {#if active.total > 0}
          <button
            type="button"
            class="step"
            aria-label={t("writing_checks.walk.previous")}
            title={t("writing_checks.walk.previous")}
            onclick={() => onstep?.(-1)}
          >
            ‹
          </button>
          <button
            type="button"
            class="step"
            aria-label={t("writing_checks.walk.next")}
            title={t("writing_checks.walk.next")}
            onclick={() => onstep?.(1)}
          >
            ›
          </button>
        {/if}
      </div>
    {/if}
    {#if asking && row.scopes}
      <div class="ask" {id} role="group" aria-label={row.question}>
        <span>{row.question}</span>
        {#each row.scopes as scope (scope.label)}
          <button type="button" class="scope" onclick={scope.run}>
            {scope.label}
          </button>
        {/each}
      </div>
    {/if}
  </div>
</li>

<style>
  li {
    padding-block: var(--space-1);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .wrap {
    flex-wrap: wrap;
  }

  .wrap .go {
    flex-basis: 100%;
  }

  .go {
    display: flex;
    flex: 1;
    align-items: flex-start;
    gap: var(--space-2);
    box-sizing: border-box;
    min-inline-size: 0;
    min-block-size: var(--control-height);
    padding: var(--space-1);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: start;
  }

  button {
    cursor: pointer;
  }

  button:hover:enabled {
    background: var(--color-selected);
  }

  /* Còn thấy dòng nào đang tô sau khi rời chuột. */
  .go[aria-pressed="true"] {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .text {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  b,
  small {
    display: block;
  }

  b {
    font-size: var(--font-size-body);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-body);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .dot {
    flex: none;
    box-sizing: border-box;
    inline-size: calc(var(--space-2) + var(--space-1) / 2);
    block-size: calc(var(--space-2) + var(--space-1) / 2);
    margin-block-start: var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--color-accent);
  }

  .dot.pending {
    border: var(--focus-ring-width) dashed var(--color-warm);
    border-radius: var(--border-width);
    background: transparent;
  }

  /* Chế độ tương phản của Windows bỏ màu nền tự đặt. */
  @media (forced-colors: active) {
    .dot:not(.pending) {
      forced-color-adjust: none;
      background: CanvasText;
    }
  }

  .action,
  .scope {
    flex: none;
    min-block-size: calc(var(--space-5) + var(--space-1));
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-label);
    white-space: nowrap;
  }

  .action:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }

  .walk {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    padding-inline-start: var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-variant-numeric: tabular-nums;
  }

  .step {
    flex: none;
    min-inline-size: calc(var(--space-5) + var(--space-1));
    min-block-size: calc(var(--space-5) + var(--space-1));
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-body);
  }

  .ask {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
    margin-block: var(--space-1);
    padding: var(--space-2);
    border-radius: var(--radius-control);
    background: var(--color-selected);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .ask span {
    flex-basis: 100%;
    overflow-wrap: anywhere;
  }

  .scope {
    border: var(--border-width) solid var(--color-control-line);
    background: var(--color-paper);
    color: inherit;
  }
</style>
