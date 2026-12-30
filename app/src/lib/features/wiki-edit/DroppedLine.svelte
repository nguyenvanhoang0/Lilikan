<!-- Dòng gộp các mục đã bỏ, mỗi tên một nút Hiện lại (phiếu P-E31, HD-162). -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    entries: readonly { code: string; name: string }[];
    readOnly: boolean;
    onshow: (code: string) => void;
  }

  let { entries, readOnly, onshow }: Props = $props();
</script>

<div class="gone">
  <span>{t("wiki_edit.dropped", { count: entries.length })}</span>
  {#each entries as { code, name } (code)}
    <span class="entry" data-dropped={code}>
      <span>{name}</span>
      <button
        type="button"
        disabled={readOnly}
        aria-label={t("wiki_edit.show_again_named", { name })}
        onclick={() => onshow(code)}
      >
        {t("wiki_edit.show_again")}
      </button>
    </span>
  {/each}
</div>

<style>
  .gone {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    padding: var(--space-1) var(--space-4);
    border: var(--border-width) dashed var(--color-line);
    border-radius: var(--radius-control);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .entry {
    display: inline-flex;
    align-items: center;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  button {
    /* Bỏ mục thì focus về đây ngay lúc thông báo «Hoàn tác» hiện. */
    scroll-margin-block-end: var(--toast-offset);
    flex: none;
    min-block-size: var(--space-5);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-weight: var(--font-weight-strong);
    cursor: pointer;
  }

  button:hover:enabled {
    background: var(--color-selected);
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
