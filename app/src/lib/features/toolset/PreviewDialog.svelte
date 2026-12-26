<!-- Hộp xem trước một thay đổi của bộ công cụ (phiếu P-B84; A22 mục 1 `.diff`): các dòng Bật, Tắt, Đổi, Giữ. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import type { LineLabel } from "./labels";

  interface Props {
    open: boolean;
    title: string;
    scopeName: string;
    lines: readonly { readonly label: LineLabel; readonly text: string }[];
    // Không công cụ nào đổi.
    unchanged: boolean;
    // Cấu hình đã đổi ở nơi khác: phải tải lại rồi mới áp được.
    stale: boolean;
    onreload: () => void;
    onapply: () => void;
  }

  let {
    open = $bindable(),
    title,
    scopeName,
    lines,
    unchanged,
    stale,
    onreload,
    onapply,
  }: Props = $props();

  let body = $state<HTMLElement>();

  // Nút «Tải lại» biến mất sau khi bấm: đưa focus về phần xem trước để đọc lại tác động.
  function reload(): void {
    onreload();
    body?.focus();
  }

  function apply(): void {
    if (!open || stale) return;
    open = false;
    onapply();
  }
</script>

<Dialog bind:open {title} size="preview">
  <div class="content" tabindex="-1" bind:this={body} data-preview>
    <p class="crumb">{t("toolset.preview.scope", { scope: scopeName })}</p>
    {#if stale}
      <div class="stale" role="alert">
        <span>{t("toolset.preview.stale")}</span>
        <Button label={t("toolset.preview.reload")} onclick={reload} />
      </div>
    {/if}
    {#if unchanged}
      <p>{t("toolset.preview.unchanged")}</p>
    {/if}
    {#if lines.length > 0}
      <dl>
        {#each lines as { label, text }, index (index)}
          <div data-line={label}>
            <dt class={label}>{t(`toolset.preview.${label}`)}</dt>
            <dd>{text}</dd>
          </div>
        {/each}
      </dl>
    {/if}
  </div>
  {#snippet footer()}
    <Button
      label={t("toolset.preview.cancel")}
      onclick={() => (open = false)}
    />
    <Button
      variant="primary"
      label={t("toolset.preview.apply")}
      disabled={stale}
      onclick={apply}
    />
  {/snippet}
</Dialog>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .content:focus {
    outline: none;
  }

  p {
    margin: 0;
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  .stale {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-warm);
    border-radius: var(--radius-control);
  }

  .stale span {
    flex: 1 1 calc(var(--space-8) * 3);
  }

  dl {
    margin: 0;
  }

  dl div {
    display: flex;
    gap: var(--space-3);
    padding-block: var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  dl div:last-child {
    border-block-end: 0;
  }

  /* A22 `.pk`: nhãn 52 px. */
  dt {
    flex: none;
    inline-size: calc(var(--space-7) + var(--space-1));
    font-weight: var(--font-weight-strong);
  }

  .on {
    color: var(--color-accent);
  }

  .off {
    color: var(--color-error);
  }

  .change {
    color: var(--color-warm);
  }

  .keep {
    color: var(--color-text-muted);
  }

  dd {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
