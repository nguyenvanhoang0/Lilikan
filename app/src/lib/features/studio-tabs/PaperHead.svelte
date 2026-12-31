<!-- Dòng nhỏ và tên bài ở đầu tờ giấy của một khung (A0 `.fpaper`: `.pk`, `h2`); bản mẫu và Doc thật dùng chung. -->
<script lang="ts">
  interface Props {
    kicker: string;
    title: string;
    // Tên chỉ là chữ đứng thay vì Doc chưa đặt tên.
    standIn?: boolean;
  }

  let { kicker, title, standIn = false }: Props = $props();
</script>

<p class="kicker">{kicker}</p>
<h2 class:stand-in={standIn}>{title}</h2>

<style>
  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  h2 {
    margin: 0 0 var(--space-4);
    font-family: var(--editor-font);
    font-size: calc(var(--paper-title-size) * var(--editor-scale));
    font-weight: var(--paper-title-weight);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
    overflow-wrap: break-word;
  }

  .stand-in {
    color: var(--color-text-muted);
  }
</style>
