<!-- Mở lại từ đầu khi tab đổi Truyện, để câu lọc và mệnh đề của Truyện trước không còn trên màn. -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import LivePropositions from "./LivePropositions.svelte";

  let { params, shown = true }: FeatureViewProps = $props();

  const story = $derived(params.get("story"));
</script>

{#key story}
  <LivePropositions
    {story}
    {shown}
    initialId={params.get("proposition")}
    initialTurn={params.get("turn")}
  />
{/key}
