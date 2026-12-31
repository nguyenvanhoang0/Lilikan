<!-- Dòng nhỏ và tên bài ở đầu tờ giấy của một khung (A0 `.fpaper`: `.pk`, `h2`); bản mẫu và Doc thật dùng chung. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    kicker: string;
    title: string;
    // Tên chỉ là chữ đứng thay vì Doc chưa đặt tên.
    standIn?: boolean;
    // Tên đổi được tại chỗ, vẽ thay chữ tên (phiếu P-F63).
    name?: Snippet;
  }

  let { kicker, title, standIn = false, name }: Props = $props();
</script>

<p class="kicker">{kicker}</p>
{#if name}
  <div class="title" data-paper-name>{@render name()}</div>
{:else}
  <h2 class="title" class:stand-in={standIn}>{title}</h2>
{/if}

<style>
  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--studio-kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  /* Kiểu chữ của tên bài chỉ đặt ở đây, cho cả khung Chính (ô đổi tên) lẫn khung phụ (`h2`). */
  .title {
    margin: 0 0 var(--studio-title-gap);
    font-family: var(--editor-font);
    font-size: calc(var(--paper-title-size) * var(--editor-scale));
    font-weight: var(--font-weight-medium);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
    overflow-wrap: break-word;
  }

  /* `EditableTitle` mang cỡ chữ riêng của nó; trên giấy thì lấy theo lớp chung. */
  .title :global(.editable .title) {
    font: inherit;
  }

  .stand-in {
    color: var(--color-text-muted);
  }
</style>
