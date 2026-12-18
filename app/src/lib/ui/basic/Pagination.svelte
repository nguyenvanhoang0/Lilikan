<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "./Button.svelte";

  interface Props {
    label: string;
    summary: string;
    page: number;
    pages: number;
    onchange: (page: number) => void;
  }
  let { label, summary, page, pages, onchange }: Props = $props();
  const visible = $derived(
    [...new Set([1, page - 1, page, page + 1, pages])]
      .filter((item) => item >= 1 && item <= pages)
      .sort((a, b) => a - b),
  );
</script>

<nav aria-label={label}>
  <span class="summary">{summary}</span>
  {#snippet previous()}‹{/snippet}
  {#snippet next()}›{/snippet}
  <Button
    iconOnly
    icon={previous}
    label={t("ui.basic.pagination.previous")}
    disabled={page <= 1}
    onclick={() => onchange(page - 1)}
  />
  {#each visible as item, index (item)}
    {#if index > 0 && item - visible[index - 1] > 1}<span aria-hidden="true">
        …
      </span>{/if}
    <button
      type="button"
      aria-current={item === page ? "page" : undefined}
      onclick={() => onchange(item)}
    >
      {item}
    </button>
  {/each}
  <Button
    iconOnly
    icon={next}
    label={t("ui.basic.pagination.next")}
    disabled={page >= pages}
    onclick={() => onchange(page + 1)}
  />
</nav>

<style>
  nav {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-1);
    padding-block-start: var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
  }
  .summary {
    flex: 1 1 auto;
  }
  button {
    min-inline-size: var(--control-height);
    min-block-size: var(--control-height);
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    cursor: pointer;
  }
  button[aria-current="page"] {
    border-color: var(--color-accent);
    background: var(--color-selected);
    font-weight: var(--font-weight-strong);
  }
</style>
