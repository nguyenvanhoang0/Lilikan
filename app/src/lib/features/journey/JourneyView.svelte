<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import Journal from "./Journal.svelte";
  import { readPlace } from "./journey-link";
  let { params, onback }: FeatureViewProps = $props();
  const story = $derived(params.get("story"));
</script>

{#key params.toString()}
  <Journal {story} place={readPlace(params)} {onback} />
{/key}
