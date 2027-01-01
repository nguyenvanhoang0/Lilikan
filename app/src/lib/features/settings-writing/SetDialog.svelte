<!-- Khung chung của ba hộp bộ danh sách (phiếu P-B78, A22 `.dlg2`): dòng đường dẫn, nội dung, chân hộp. Bước đổi
     thì focus vào phần tử có `data-focus` của bước đó. -->
<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";

  interface Props {
    title: string;
    crumb: string;
    // Mã bước đang hiện.
    step?: string;
    // Hộp đổi tên: mở ra với chữ cũ đã bôi sẵn (phiếu P-F42, hàng 6b).
    selectOnOpen?: boolean;
    // Gọi khi hộp đã đóng hẳn và focus đã về nơi mở.
    onclosed: () => void;
    children: Snippet;
    footer: Snippet;
  }

  let {
    title,
    crumb,
    step = "",
    selectOnOpen = false,
    onclosed,
    children,
    footer,
  }: Props = $props();

  let open = $state(true);
  let root: HTMLElement;

  export function close(): void {
    open = false;
  }

  $effect(() => {
    void step;
    void tick().then(() => {
      const target = root?.querySelector<HTMLElement>("[data-focus]");
      const field =
        target?.querySelector<HTMLElement>("input:checked") ??
        target?.querySelector<HTMLElement>("input");
      (field ?? target)?.focus();
    });
  });

  onMount(() => {
    // `Dialog` trả focus trong lượt xử lý `close`; chờ hết lượt đó để chỗ focus kế tiếp không bị ghi đè.
    const onClose = () => globalThis.setTimeout(onclosed);
    root.addEventListener("close", onClose, true);
    return () => root.removeEventListener("close", onClose, true);
  });
</script>

<div bind:this={root}>
  <Dialog bind:open {title} size="medium" {selectOnOpen} {footer}>
    <p class="crumb">{crumb}</p>
    {@render children()}
  </Dialog>
</div>

<style>
  .crumb {
    margin: 0 0 var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
    overflow-wrap: anywhere;
  }
</style>
