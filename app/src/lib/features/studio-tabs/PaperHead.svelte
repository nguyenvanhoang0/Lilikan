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
  <div class="name" data-paper-name>{@render name()}</div>
{:else}
  <h2 class:stand-in={standIn}>{title}</h2>
{/if}

<style>
  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  h2,
  .name {
    margin: 0 0 var(--space-4);
  }

  /* `EditableTitle` mang cỡ chữ riêng của nó; trên giấy thì theo cỡ tên bài. */
  h2,
  .name :global(.editable .title) {
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--paper-title-weight);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
    overflow-wrap: break-word;
  }

  .stand-in {
    color: var(--color-text-muted);
  }
</style>
