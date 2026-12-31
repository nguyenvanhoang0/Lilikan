<!-- Vỏ thanh nổi cạnh vùng chọn (phiếu P-B71, P-F03; T2 §3, A0 `.selbar`). Neo là một khung vô hình trong vùng cuộn,
     nên thanh đi theo chữ khi cuộn; không chèn vào dòng chảy của bài. Thanh đứng trên vùng chọn, sát mép trên của
     khung thì xuống dưới; hai bên đều chật thì bám dòng có con trỏ, để không che dòng đó. -->
<script lang="ts">
  import type { EditorView } from "@tiptap/pm/view";
  import { untrack, type Snippet } from "svelte";
  import { t } from "../i18n/translate";
  import Floating from "../ui/overlay/Floating.svelte";

  interface Props {
    open: boolean;
    // Vùng chứa bài; phải là khung định vị của `.anchor`.
    area: HTMLElement | undefined;
    view: EditorView | undefined;
    from: number;
    to: number;
    ondismiss: () => void;
    children: Snippet;
  }

  let { open, area, view, from, to, ondismiss, children }: Props = $props();

  let anchor = $state<HTMLElement>();
  let bar = $state<HTMLElement>();
  let run = $state(0);

  const frameTop = () =>
    (
      area?.closest<HTMLElement>("[data-frame-body]") ?? area
    )?.getBoundingClientRect().top ?? 0;

  function selectionBox(editor: EditorView): DOMRect {
    const range = editor.dom.ownerDocument.createRange();
    const start = editor.domAtPos(from);
    const end = editor.domAtPos(to);
    range.setStart(start.node, start.offset);
    range.setEnd(end.node, end.offset);
    const box = range.getBoundingClientRect();
    const height =
      bar?.closest<HTMLElement>("[data-selection-bar]")?.offsetHeight ?? 0;
    const windowHeight = editor.dom.ownerDocument.defaultView?.innerHeight ?? 0;
    if (box.top - height >= frameTop() || box.bottom + height <= windowHeight)
      return box;
    const caret = editor.coordsAtPos(editor.state.selection.head);
    return new DOMRect(caret.left, caret.top, 0, caret.bottom - caret.top);
  }

  function place(): void {
    if (!view || !area || !anchor || to > view.state.doc.content.size) return;
    const box = selectionBox(view);
    const frame = area.getBoundingClientRect();
    anchor.style.top = `${box.top - frame.top + area.scrollTop}px`;
    anchor.style.left = `${box.left - frame.left + area.scrollLeft}px`;
    anchor.style.width = `${box.width}px`;
    anchor.style.height = `${box.height}px`;
    run += 1;
  }

  // Dời thanh chứ không dựng lại: nút đang có focus phải còn đó khi bọc ngoặc làm vùng chọn dịch chỗ, và thanh dựng
  // lại lúc hộp đang mở thì đứng trên hộp.
  $effect(() => {
    void from;
    void to;
    if (open) untrack(place);
  });

  function onscrollcapture({ target }: Event): void {
    if (open && !(target instanceof Node && bar?.contains(target))) place();
  }
</script>

<svelte:window onresize={() => open && place()} {onscrollcapture} />

<span class="anchor" aria-hidden="true" bind:this={anchor}></span>
{#if open}
  <Floating
    {open}
    {anchor}
    anchorRun={run}
    aboveFrom={frameTop}
    autoWidth
    returnFocus={undefined}
    onDismiss={ondismiss}
    role="toolbar"
    aria-label={t("studio.selection.toolbar")}
    data-selection-bar
  >
    <div class="bar" bind:this={bar}>{@render children()}</div>
  </Floating>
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
