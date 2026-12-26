<script lang="ts">
  import type { FeatureViewProps } from "../../shell/registry";
  import Journal from "./Journal.svelte";
  let { params }: FeatureViewProps = $props();
  const story = $derived(params.get("story"));
</script>

{#key story}<Journal {story} />{/key}
