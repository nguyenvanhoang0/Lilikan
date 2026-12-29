<!-- Thanh trang của danh sách đọc theo con trỏ: chỉ đi được sang trang kề (phiếu P-E20). -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    // Đã qua t().
    label: string;
    summary: string;
    page: number;
    pages: number;
    busy: boolean;
    onchange: (page: number) => Promise<void>;
  }

  let { label, summary, page, pages, busy, onchange }: Props = $props();
  let nav: HTMLElement;

  // Tới trang đầu hay trang cuối thì nút vừa bấm mờ đi, bàn phím không dùng được nữa: chuyển sang nút còn lại.
  async function go(next: number): Promise<void> {
    await onchange(next);
    await tick();
    const focused = nav.ownerDocument.activeElement;
    if (focused === nav.ownerDocument.body || focused?.matches(":disabled"))
      nav.querySelector<HTMLButtonElement>("button:enabled")?.focus();
  }
</script>

<nav aria-label={label} bind:this={nav}>
  <span class="summary">{summary}</span>
  {#snippet previous()}‹{/snippet}
  {#snippet next()}›{/snippet}
  <Button
    iconOnly
    icon={previous}
    label={t("ui.basic.pagination.previous")}
    disabled={page <= 1}
    {busy}
    onclick={() => void go(page - 1)}
  />
  <span role="status">{t("archive.list.page_of", { page, pages })}</span>
  <Button
    iconOnly
    icon={next}
    label={t("ui.basic.pagination.next")}
    disabled={page >= pages}
    {busy}
    onclick={() => void go(page + 1)}
  />
</nav>

<style>
  /* Cùng hình với `ui/basic/Pagination`. */
  nav {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding-block-start: var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-variant-numeric: tabular-nums;
  }

  .summary {
    flex: 1 1 auto;
  }
</style>
