<!--
  Dấu ghi chú ở lề bài viết (phiếu P-G01). Là lớp phủ cạnh chữ, không nằm trong cây của trình soạn: chép, xuất, bộ gõ và lịch
  sử Hoàn tác không biết tới nó. Cha phải định vị (`position: relative`) và chứa trình soạn.
  Dấu chỉ là lối tắt cho chuột; bàn phím dùng bảng Ghi chú nên dấu không vào vòng Tab.
-->
<script lang="ts">
  import type { Editor } from "@tiptap/core";
  import { untrack } from "svelte";
  import { iconTip } from "../ui/overlay/icon-tip.svelte";

  interface Mark {
    readonly paragraphId: string;
    // Tên đọc và chú giải, đã qua t().
    readonly label: string;
  }

  interface Props {
    editor: Editor;
    marks: readonly Mark[];
    onopen: (paragraphId: string) => void;
  }

  let { editor, marks, onopen }: Props = $props();

  let layer = $state<HTMLElement>();
  let tops = $state.raw<ReadonlyMap<string, number>>(new Map());

  $effect(() => {
    const area = layer;
    const wanted = new Set(marks.map(({ paragraphId }) => paragraphId));
    const current = editor;
    if (!area || wanted.size === 0) return;
    return untrack(() => {
      let waiting: number | null = null;
      const measure = () => {
        waiting = null;
        if (current.isDestroyed) return;
        const from = area.getBoundingClientRect().top;
        // eslint-disable-next-line svelte/prefer-svelte-reactivity -- Thay cả bảng mỗi lượt đo.
        const next = new Map<string, number>();
        current.state.doc.descendants((node, pos) => {
          if (!node.isTextblock) return true;
          const id = String(node.attrs.id);
          const block = wanted.has(id) ? current.view.nodeDOM(pos) : null;
          if (block instanceof HTMLElement)
            next.set(id, block.getBoundingClientRect().top - from);
          return false;
        });
        tops = next;
      };
      const later = () => {
        waiting ??= globalThis.requestAnimationFrame(measure);
      };
      measure();
      const observer = new ResizeObserver(later);
      observer.observe(current.view.dom);
      observer.observe(area);
      current.on("transaction", later);
      return () => {
        observer.disconnect();
        current.off("transaction", later);
        if (waiting !== null) globalThis.cancelAnimationFrame(waiting);
      };
    });
  });
</script>

<div class="marks" bind:this={layer} data-note-marks>
  {#each marks as { paragraphId, label } (paragraphId)}
    {@const top = tops.get(paragraphId)}
    {#if top !== undefined}
      <button
        type="button"
        tabindex="-1"
        aria-label={label}
        {@attach iconTip(label)}
        data-note-mark={paragraphId}
        style:inset-block-start={`${top}px`}
        onclick={() => onopen(paragraphId)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true">
          <path d="M5 4h14v12l-4 4H5zM15 20v-4h4M9 9h6M9 13h4" />
        </svg>
      </button>
    {/if}
  {/each}
</div>

<style>
  .marks {
    position: absolute;
    inset-block: 0;
    inset-inline-start: calc(var(--text-start) - var(--space-5));
    inline-size: var(--space-5);
    pointer-events: none;
  }

  button {
    position: absolute;
    inset-inline-start: 0;
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-5);
    block-size: 1lh;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    line-height: var(--editor-line-height, var(--line-height-writing));
    cursor: pointer;
    pointer-events: auto;
  }

  button:hover {
    color: var(--color-accent);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
  }
</style>
