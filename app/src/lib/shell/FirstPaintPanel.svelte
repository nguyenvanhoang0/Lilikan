<!-- Khung cho một màn con hiện một nhịp (phiếu P-E79): giữ chỗ và trong suốt tới khi các phần của màn con đọc xong. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { firstPaint } from "./first-paint.svelte";

  interface Props {
    // Chiều cao của màn vừa rời, giữ trong lúc đợi để trang không ngắn lại rồi dài ra, làm chỗ cuộn nhảy.
    hold: number;
    children: Snippet;
  }

  let { hold, children }: Props = $props();
  const paint = firstPaint();
</script>

<div
  class:waiting={!paint.shown}
  style:min-block-size={paint.shown ? undefined : `${hold}px`}
>
  {@render children()}
</div>

<style>
  .waiting {
    opacity: 0;
  }
</style>
