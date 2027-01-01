<!-- Câu có câu tìm bên trong: câu tìm dài thì cắt bằng «…», đủ câu ở chú giải (phiếu P-F43). -->
<script lang="ts">
  import { QUERY_MARK } from "./results";

  interface Props {
    // Câu đã dịch, chỗ câu tìm là `«QUERY_MARK»`.
    text: string;
    query: string;
  }
  let { text, query }: Props = $props();

  const parts = $derived(text.split(`«${QUERY_MARK}»`));
</script>

{#each parts as part, index (index)}{#if index}<span
      class="query"
      title={query}
    >
      «{query}»
    </span>{/if}{part}{/each}

<style>
  .query {
    display: inline-block;
    max-inline-size: min(100%, calc(var(--space-8) * 4));
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    vertical-align: bottom;
  }
</style>
