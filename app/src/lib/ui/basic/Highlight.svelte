<!-- Tô chữ khớp trong một dòng: kết quả của trang Tìm kiếm, cảnh ở Timeline (phiếu P-F82). -->
<script lang="ts">
  interface Props {
    text: string;
    range: readonly [number, number] | null;
    // Chỗ đang xem đậm hơn các chỗ khớp khác (B5, phiếu P-E13).
    current?: boolean;
  }
  let { text, range, current = false }: Props = $props();

  const valid = $derived(
    range && range[0] >= 0 && range[0] < range[1] && range[1] <= text.length,
  );
</script>

{#if range && valid}{text.slice(0, range[0])}<mark class:current>
    {text.slice(range[0], range[1])}
  </mark>{text.slice(range[1])}{:else}{text}{/if}

<style>
  mark {
    padding-inline: var(--border-width);
    border-radius: var(--radius-highlight);
    background: var(--color-find);
    color: var(--color-text);
  }
  .current {
    background: var(--color-find-current);
    color: var(--color-on-find-current);
  }
  /* Chế độ tương phản của Windows bỏ màu nền tự đặt: dùng màu hệ thống, như `DocEditor`. */
  @media (forced-colors: active) {
    mark {
      forced-color-adjust: none;
      background: Mark;
      color: MarkText;
    }
    .current {
      background: Highlight;
      color: HighlightText;
    }
  }
</style>
