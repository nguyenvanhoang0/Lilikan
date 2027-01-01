<!-- Lối về chỗ đang viết sau khi tìm, đứng dưới thanh định dạng (phiếu P-F39, ca 12). -->
<script lang="ts">
  import { t } from "../i18n/translate";
  import type { WritingSpot } from "./writing-spot.svelte";

  let { spot }: { spot: WritingSpot | null } = $props();
</script>

{#if spot?.offered}
  <!-- Giữ tiêu điểm ở vùng viết lúc nhấn chuột, để dòng này không tự mất trước khi nhận lượt bấm. -->
  <div class="spot" data-writing-spot>
    <button
      type="button"
      onmousedown={(event) => event.preventDefault()}
      onclick={() => spot.goBack()}
    >
      {t("studio.find.back_to_writing")}
    </button>
  </div>
{/if}

<style>
  .spot {
    position: sticky;
    z-index: 1;
    inset-block-start: var(--cause-height, 0);
    background: var(--color-paper);
  }

  button {
    min-block-size: var(--compact-control);
    padding: 0;
    border: 0;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    cursor: pointer;
  }

  button:hover {
    text-decoration: underline;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: calc(-1 * var(--focus-ring-width));
  }
</style>
