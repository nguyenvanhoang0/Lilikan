<!-- Mỗi Timeline là một màn riêng: đổi tham số thì bỏ lựa chọn, hộp và Hoàn tác của Timeline cũ (phiếu P-E19). -->
<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import LiveTimeline from "./LiveTimeline.svelte";

  let { params, onback, onopendoc }: FeatureViewProps = $props();

  const story = $derived(params.get("story"));
  const timeline = $derived(params.get("timeline"));
</script>

{#key `${story}/${timeline}`}
  <LiveTimeline {story} {timeline} {params} {onback} {onopendoc} />
{/key}
