<!-- Thanh lệnh của các cảnh đang chọn (phiếu P-F82): dính ở chân danh sách nên hiện ra không làm dòng nào nhảy chỗ. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import { PARAMS } from "../../types/gen/params";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    count: number;
    // Số cảnh đang chọn đã gắn vào Chương: chỗ của chúng theo bản văn nên không dời được.
    written: number;
    // Thiếu thì không có lệnh đó.
    onmove?: () => void;
    onarcs: () => void;
    onclear: () => void;
  }

  let { count, written, onmove, onarcs, onclear }: Props = $props();

  const max = PARAMS.timeline.canh_doi_moi_luot;
  const reason = $derived(
    !onmove
      ? ""
      : written > 0
        ? t("timeline.select.written", { count: written })
        : count > max
          ? t("timeline.select.too_many", { max })
          : "",
  );
</script>

<div
  class="bar"
  role="group"
  aria-label={t("timeline.select.label")}
  data-selection-bar
>
  <span class="count" role="status">
    {t("timeline.select.count", { count })}
  </span>
  {#if onmove}
    <Button
      label={t("timeline.scene.move")}
      disabled={reason !== ""}
      onclick={onmove}
    />
  {/if}
  <Button label={t("timeline.scene.arcs")} onclick={onarcs} />
  <Button label={t("timeline.select.clear")} onclick={onclear} />
  {#if reason}<small>{reason}</small>{/if}
</div>

<style>
  .bar {
    position: sticky;
    inset-block-end: var(--space-3);
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
  }

  .count {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
