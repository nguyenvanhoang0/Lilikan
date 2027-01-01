<!-- Vẽ nhãn nổi của `iconTip` (phiếu P-F88, hàng 18). Vỏ gắn một lần; nằm ở lớp trên cùng nên khung cha không cắt.
     Không nhận chuột để không che nút của trang. Bấm phím, bấm chuột hay cuộn thì cất. -->
<script lang="ts">
  import { hideTip, shownTip } from "./icon-tip.svelte";
  import { placeFloating } from "./placement";

  const tip = $derived(shownTip());
  let element = $state<HTMLElement>();

  $effect(() => {
    const view = element?.ownerDocument.defaultView;
    if (!element || !view || !tip) return;
    const style = view.getComputedStyle(element);
    const spacing = (name: string) =>
      Number.parseFloat(style.getPropertyValue(name)) || 0;
    element.showPopover();
    const { top, left } = placeFloating(
      tip.anchor.getBoundingClientRect(),
      { width: element.offsetWidth, height: element.offsetHeight },
      { width: view.innerWidth, height: view.innerHeight },
      { gap: spacing("--space-1"), margin: spacing("--space-2") },
    );
    element.style.top = `${top}px`;
    element.style.left = `${left}px`;
  });
</script>

<svelte:window onresize={hideTip} />
<svelte:document
  onkeydowncapture={hideTip}
  onpointerdowncapture={hideTip}
  onscrollcapture={hideTip}
/>

{#if tip}
  <div
    bind:this={element}
    class="tip"
    popover="manual"
    aria-hidden="true"
    data-icon-tip
  >
    {tip.text}
  </div>
{/if}

<style>
  .tip {
    position: fixed;
    inset: auto;
    box-sizing: border-box;
    max-inline-size: calc(100vw - 2 * var(--space-2));
    margin: 0;
    padding: var(--space-1) var(--space-2);
    /* Tương phản cao bỏ bóng và nền: viền trong suốt khi đó hiện thành đường bao. */
    border: var(--border-width) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-toast);
    color: var(--color-on-toast);
    font-family: var(--font-ui);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
    pointer-events: none;
  }
</style>
