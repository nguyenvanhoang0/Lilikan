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
<h2 class={["title", { "stand-in": standIn }]} data-paper-title>{title}</h2>

<style>
  .kicker {
    margin: 0 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--studio-kicker-size);
    letter-spacing: var(--kicker-tracking);
    text-transform: uppercase;
  }

  /* Kiểu nằm ở lớp chung chứ không theo thẻ, để khung nào hiện tên bài bằng thẻ khác vẫn giống (P-F63). */
  .title {
    margin: 0 0 var(--studio-title-gap);
    font-family: var(--font-writing);
    font-size: var(--paper-title-size);
    font-weight: var(--font-weight-medium);
    letter-spacing: var(--paper-title-tracking);
    line-height: 1.2;
    overflow-wrap: break-word;
  }

  .stand-in {
    color: var(--color-text-muted);
  }
</style>
