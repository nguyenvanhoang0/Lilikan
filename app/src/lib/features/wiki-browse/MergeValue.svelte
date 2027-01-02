<!-- Giá trị của một trường ở hộp Gộp: dài quá ba dòng thì cắt, kèm nút mở đủ (phiếu P-K22). -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    text: string;
    // Tên trường và tên hồ sơ, để nút có tên riêng.
    field: string;
    name: string;
  }

  let { text, field, name }: Props = $props();

  let open = $state(false);
  let long = $state(false);

  // Đo lại khi hộp đổi bề ngang, vì số dòng đổi theo.
  function measure(node: HTMLElement) {
    const check = () => {
      if (!open) long = node.scrollHeight > node.clientHeight + 1;
    };
    // Nút «Xem đủ» làm đổi bố cục, nên đợi khung hình sau để không lặp ngay trong lượt đo.
    let frame = 0;
    const observer = new ResizeObserver(() => {
      globalThis.cancelAnimationFrame(frame);
      frame = globalThis.requestAnimationFrame(check);
    });
    observer.observe(node);
    return () => {
      globalThis.cancelAnimationFrame(frame);
      observer.disconnect();
    };
  }
</script>

<span class="value" class:open {@attach measure}>{text}</span>
{#if long}
  <button
    type="button"
    aria-expanded={open}
    aria-label={t(
      open
        ? "wiki_browse.merge.fields.less_of"
        : "wiki_browse.merge.fields.more_of",
      { field, name },
    )}
    onclick={() => (open = !open)}
  >
    {t(
      open ? "wiki_browse.merge.fields.less" : "wiki_browse.merge.fields.more",
    )}
  </button>
{/if}

<style>
  .value {
    display: -webkit-box;
    overflow: hidden;
    -webkit-box-orient: vertical;
    line-clamp: 3;
    -webkit-line-clamp: 3;
    overflow-wrap: anywhere;
    white-space: pre-line;
  }

  .open {
    display: block;
  }

  button {
    align-self: flex-start;
    min-block-size: var(--space-5);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--color-accent);
    font: inherit;
    font-size: var(--font-size-secondary);
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }
</style>
