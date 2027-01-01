<script lang="ts">
  type Range = readonly [number, number];
  interface Props {
    text: string;
    // Một vùng, hoặc nhiều vùng không chồng nhau theo thứ tự trong `text`.
    range: Range | readonly Range[] | null;
    // Chỗ đang xem đậm hơn các chỗ khớp khác (B5, phiếu P-E13).
    current?: boolean;
  }
  let { text, range, current = false }: Props = $props();

  const isList = (value: Range | readonly Range[]): value is readonly Range[] =>
    typeof value[0] !== "number";
  const parts = $derived.by(() => {
    const ranges = !range ? [] : isList(range) ? range : [range];
    const list: { text: string; marked: boolean }[] = [];
    let at = 0;
    for (const [start, end] of ranges) {
      if (start < at || start >= end || end > text.length) continue;
      list.push({ text: text.slice(at, start), marked: false });
      list.push({ text: text.slice(start, end), marked: true });
      at = end;
    }
    list.push({ text: text.slice(at), marked: false });
    return list;
  });
</script>

{#each parts as part, index (index)}{#if part.marked}<mark class:current>
      {part.text}
    </mark>{:else}{part.text}{/if}{/each}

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
