<!-- Thanh nổi cạnh vùng chọn (phiếu P-B71; A25 `.fbar`). Neo là một khung vô hình trong vùng cuộn, nên thanh đi theo
     chữ khi cuộn; không chèn vào dòng chảy của bài. -->
<script lang="ts">
  import type { EditorView } from "@tiptap/pm/view";
  import type { Snippet } from "svelte";
  import { t } from "../../i18n/translate";
  import Floating from "../../ui/overlay/Floating.svelte";

  interface Props {
    open: boolean;
    // Vùng cuộn chứa bài; phải là khung định vị của `.anchor`.
    area: HTMLElement | undefined;
    view: EditorView | undefined;
    from: number;
    to: number;
    ondismiss: () => void;
    children: Snippet;
  }

  let { open, area, view, from, to, ondismiss, children }: Props = $props();

  let anchor = $state<HTMLElement>();

  function place(): void {
    if (!view || !area || !anchor || to > view.state.doc.content.size) return;
    const range = view.dom.ownerDocument.createRange();
    const start = view.domAtPos(from);
    const end = view.domAtPos(to);
    range.setStart(start.node, start.offset);
    range.setEnd(end.node, end.offset);
    const box = range.getBoundingClientRect();
    const frame = area.getBoundingClientRect();
    anchor.style.top = `${box.top - frame.top + area.scrollTop}px`;
    anchor.style.left = `${box.left - frame.left + area.scrollLeft}px`;
    anchor.style.width = `${box.width}px`;
    anchor.style.height = `${box.height}px`;
  }
</script>

<svelte:window onresize={() => open && place()} />

<span class="anchor" aria-hidden="true" bind:this={anchor}></span>
{#if open}
  <!-- Vùng chọn mới thì dựng lại: `Floating` chỉ đo neo lúc mở, khi cuộn và khi đổi cỡ. -->
  {#key `${from}-${to}`}
    {void place()}
    <Floating
      {open}
      {anchor}
      returnFocus={undefined}
      onDismiss={ondismiss}
      role="toolbar"
      aria-label={t("scene_forms.bar.label")}
      data-selection-bar
    >
      <div class="bar">{@render children()}</div>
    </Floating>
  {/key}
{/if}

<style>
  .anchor {
    position: absolute;
    pointer-events: none;
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1);
  }
</style>
